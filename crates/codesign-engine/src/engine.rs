use crate::motion_eval::{evaluate_at, EvaluatedFrame};
use codesign_ir::{
    is_valid_color_token, validate_document_semantics, DesignDocument, DesignNode,
    InteractionState, NodeKind, PatchOp, PatchRequest, RgbaColor, ValidationIssue,
};
use codesign_layout::{solve_layout, ComputedBox, LayoutResult};
use codesign_linter::{lint_document, LintReport, LintSeverity, LintSummary};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PatchError {
    #[error("Patch must contain 1..=20 operations (got {0})")]
    InvalidOpCount(usize),
    #[error("Revision conflict: baseRevision={expected}, currentRevision={actual}")]
    RevisionConflict { expected: u64, actual: u64 },
    #[error("Operation targets human-locked subtree: {locked_node_ids:?}")]
    LockedSubtree {
        locked_node_ids: Vec<String>,
        attempted_ops: usize,
    },
    #[error("Semantic validation failed with {} issue(s)", .0.len())]
    SemanticValidation(Vec<ValidationIssue>),
    #[error("Patch execution error: {0}")]
    Execution(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyPatchResult {
    pub revision: u64,
    pub dry_run: bool,
    pub summary: String,
    pub lint_summary: LintSummary,
    pub applied_ops: usize,
    pub affected_node_ids: Vec<String>,
    pub relocked_node_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevisionEntry {
    pub revision: u64,
    pub summary: String,
    pub ops: Vec<PatchOp>,
    pub lint_summary: LintSummary,
    #[serde(skip)]
    pub snapshot: Option<DesignDocument>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeInspectNode {
    pub id: String,
    pub name: String,
    pub kind_type: String,
    pub semantic_role: String,
    pub locked_by_human: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_preview: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub computed_box: Option<ComputedBox>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TreeInspectNode>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, Vec<TreeInspectNode>>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub truncated_children: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DesignSystemSwapStrategy {
    Replace,
    MergeTokens,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwappedDesignSystemSpec {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub theme: Option<codesign_ir::ThemeMode>,
    #[serde(default)]
    pub token_overrides: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwapDesignSystemResult {
    pub design_system_id: String,
    pub strategy: DesignSystemSwapStrategy,
    pub theme: codesign_ir::ThemeMode,
    pub applied_token_count: usize,
    pub lint_summary: LintSummary,
}

pub struct DesignEngine {
    doc: DesignDocument,
    layout: LayoutResult,
    lint: LintReport,
    history: BTreeMap<u64, RevisionEntry>,
    active_design_system_id: String,
    saved_default_snapshot: Option<(codesign_ir::ThemeMode, BTreeMap<String, String>)>,
}

impl DesignEngine {
    pub fn new(doc: DesignDocument) -> Self {
        let layout = solve_layout(&doc);
        let lint = lint_document(&doc, &layout, None, LintSeverity::Info);
        let mut history = BTreeMap::new();
        history.insert(
            doc.revision,
            RevisionEntry {
                revision: doc.revision,
                summary: "Initial document".to_string(),
                ops: vec![],
                lint_summary: lint.summary(),
                snapshot: Some(doc.clone()),
            },
        );
        Self {
            doc,
            layout,
            lint,
            history,
            active_design_system_id: "codesign-default".to_string(),
            saved_default_snapshot: None,
        }
    }

    pub fn document(&self) -> &DesignDocument {
        &self.doc
    }

    pub fn layout(&self) -> &LayoutResult {
        &self.layout
    }

    pub fn lint(&self) -> &LintReport {
        &self.lint
    }

    pub fn active_design_system_id(&self) -> &str {
        &self.active_design_system_id
    }

    pub fn swap_design_system(
        &mut self,
        next_spec: SwappedDesignSystemSpec,
        strategy: DesignSystemSwapStrategy,
    ) -> SwapDesignSystemResult {
        if self.saved_default_snapshot.is_none() {
            self.saved_default_snapshot =
                Some((self.doc.theme.clone(), self.doc.token_overrides.clone()));
        }

        if let Some(theme) = next_spec.theme {
            self.doc.theme = theme;
        }

        match strategy {
            DesignSystemSwapStrategy::Replace => {
                self.doc.token_overrides = next_spec.token_overrides;
            }
            DesignSystemSwapStrategy::MergeTokens => {
                for (k, v) in next_spec.token_overrides {
                    self.doc.token_overrides.insert(k, v);
                }
            }
        }

        self.active_design_system_id = next_spec.id.clone();
        self.layout = solve_layout(&self.doc);
        self.lint = lint_document(&self.doc, &self.layout, None, LintSeverity::Info);

        SwapDesignSystemResult {
            design_system_id: self.active_design_system_id.clone(),
            strategy,
            theme: self.doc.theme.clone(),
            applied_token_count: self.doc.token_overrides.len(),
            lint_summary: self.lint.summary(),
        }
    }

    pub fn rollback_design_system(&mut self) -> Option<SwapDesignSystemResult> {
        let (theme, token_overrides) = self.saved_default_snapshot.take()?;
        self.doc.theme = theme;
        self.doc.token_overrides = token_overrides;
        self.active_design_system_id = "codesign-default".to_string();
        self.layout = solve_layout(&self.doc);
        self.lint = lint_document(&self.doc, &self.layout, None, LintSeverity::Info);

        Some(SwapDesignSystemResult {
            design_system_id: self.active_design_system_id.clone(),
            strategy: DesignSystemSwapStrategy::Replace,
            theme: self.doc.theme.clone(),
            applied_token_count: self.doc.token_overrides.len(),
            lint_summary: self.lint.summary(),
        })
    }

    pub fn history_entries(&self) -> Vec<RevisionEntry> {
        self.history
            .values()
            .map(|h| RevisionEntry {
                revision: h.revision,
                summary: h.summary.clone(),
                ops: h.ops.clone(),
                lint_summary: h.lint_summary.clone(),
                snapshot: None,
            })
            .collect()
    }

    pub fn evaluate_motion(
        &self,
        state: InteractionState,
        t: f32,
        reduced_motion: bool,
    ) -> EvaluatedFrame {
        evaluate_at(&self.doc, &self.layout, state, t, reduced_motion)
    }

    pub fn validate(&self, node_id: Option<&str>, rules: Option<&[String]>, min_severity: LintSeverity) -> LintReport {
        let report = lint_document(&self.doc, &self.layout, rules, min_severity);
        if let Some(nid) = node_id {
            let mut scope: HashSet<String> = self.doc.collect_descendants(nid).into_iter().collect();
            scope.insert(nid.to_string());
            let filtered: Vec<_> = report
                .issues
                .into_iter()
                .filter(|i| scope.contains(&i.node_id) || i.screen_id == nid)
                .collect();
            LintReport::from_issues(filtered)
        } else {
            report
        }
    }

    pub fn inspect_tree(
        &self,
        node_id: Option<&str>,
        depth: usize,
        include_computed_box: bool,
    ) -> Vec<TreeInspectNode> {
        let roots: Vec<String> = match node_id {
            Some(nid) if self.doc.nodes.contains_key(nid) => vec![nid.to_string()],
            _ => self.doc.root_screen_ids.clone(),
        };
        roots
            .iter()
            .filter_map(|rid| self.build_inspect_node(rid, depth, include_computed_box))
            .collect()
    }

    fn build_inspect_node(
        &self,
        node_id: &str,
        remaining_depth: usize,
        include_box: bool,
    ) -> Option<TreeInspectNode> {
        let node = self.doc.nodes.get(node_id)?;
        let (kind_type, component, variant, text_preview) = match &node.kind {
            NodeKind::Screen { .. } => ("Screen", None, None, None),
            NodeKind::Container { .. } => ("Container", None, None, None),
            NodeKind::ComponentInstance {
                component,
                variant,
                props,
                ..
            } => {
                let preview = props
                    .get("label")
                    .or_else(|| props.get("title"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                ("ComponentInstance", Some(component.clone()), Some(variant.clone()), preview)
            }
            NodeKind::Text { content, .. } => {
                let snip: String = content.chars().take(48).collect();
                ("Text", None, None, Some(snip))
            }
            NodeKind::Media { alt, .. } => ("Media", None, None, Some(alt.clone())),
            NodeKind::Vector { asset_key, .. } => ("Vector", None, None, Some(asset_key.clone())),
            NodeKind::BooleanGroup { op, .. } => ("BooleanGroup", None, None, Some(format!("{op:?}"))),
        };

        let computed_box = if include_box {
            self.layout.boxes.get(node_id).cloned()
        } else {
            None
        };

        let mut children = Vec::new();
        let mut slots = BTreeMap::new();
        let mut truncated_children = 0usize;

        if remaining_depth > 0 {
            match &node.kind {
                NodeKind::Screen { children: cids, .. } | NodeKind::Container { children: cids } => {
                    for cid in cids {
                        if let Some(cn) = self.build_inspect_node(cid, remaining_depth - 1, include_box) {
                            children.push(cn);
                        }
                    }
                }
                NodeKind::ComponentInstance { slots: s_map, .. } => {
                    for (sname, cids) in s_map {
                        let mut list = Vec::new();
                        for cid in cids {
                            if let Some(cn) = self.build_inspect_node(cid, remaining_depth - 1, include_box) {
                                list.push(cn);
                            }
                        }
                        if !list.is_empty() {
                            slots.insert(sname.clone(), list);
                        }
                    }
                }
                _ => {}
            }
        } else {
            truncated_children = node.child_ids().len();
        }

        Some(TreeInspectNode {
            id: node.id.clone(),
            name: node.name.clone(),
            kind_type: kind_type.to_string(),
            semantic_role: format!("{:?}", node.semantic_role),
            locked_by_human: node.locked_by_human,
            component,
            variant,
            text_preview,
            computed_box,
            children,
            slots,
            truncated_children,
        })
    }

    /// Executes the strict 6-step transactional Clone-on-Write patch pipeline:
    /// 1. Static ops count check (1..=20)
    /// 2. `baseRevision` optimistic lock check
    /// 3. `lockedByHuman` ancestor-chain check (with optional approval + auto-relock)
    /// 4. Clone-on-Write trial execution + dynamic Token/Component/Slot/Vector validation
    /// 5. Taffy layout + Linter scan + resting frame evaluation
    /// 6. Atomic commit (unless `dryRun: true`)
    pub fn apply_patch(&mut self, req: PatchRequest) -> Result<ApplyPatchResult, PatchError> {
        // Step 1: Op count guard (1..=20)
        if req.ops.is_empty() || req.ops.len() > 20 {
            return Err(PatchError::InvalidOpCount(req.ops.len()));
        }

        // Step 2: Optimistic locking on base_revision
        if req.base_revision != self.doc.revision {
            return Err(PatchError::RevisionConflict {
                expected: req.base_revision,
                actual: self.doc.revision,
            });
        }

        // Step 3: `lockedByHuman` ancestor-chain interception
        let approved: HashSet<&str> = req
            .approved_locked_node_ids
            .iter()
            .map(|s| s.as_str())
            .collect();
        let mut locked_hits: Vec<String> = Vec::new();

        for op in &req.ops {
            let check_ids: Vec<&str> = match op {
                PatchOp::SetLock { .. } => vec![], // explicit lock/unlock allowed directly
                PatchOp::AddNode { parent_id, .. } => vec![parent_id.as_str()],
                PatchOp::UpdateNode { node_id, .. } => vec![node_id.as_str()],
                PatchOp::RemoveNode { node_id } => vec![node_id.as_str()],
                PatchOp::MoveNode {
                    node_id,
                    new_parent_id,
                    ..
                } => vec![node_id.as_str(), new_parent_id.as_str()],
                PatchOp::SetSlot {
                    component_node_id, ..
                } => vec![component_node_id.as_str()],
                PatchOp::UpdateMotion {
                    vector_animations, ..
                } => {
                    if let Some(vas) = vector_animations {
                        vas.iter().map(|v| v.node_id.as_str()).collect()
                    } else {
                        vec![]
                    }
                }
                PatchOp::UpdateTheme { .. } | PatchOp::SetTokenOverrides { .. } => vec![],
            };

            for cid in check_ids {
                if let Some(locked_anc) = self.doc.locked_ancestor_of(cid) {
                    if !approved.contains(locked_anc.as_str()) && !locked_hits.contains(&locked_anc) {
                        locked_hits.push(locked_anc);
                    }
                }
            }
        }

        if !locked_hits.is_empty() {
            return Err(PatchError::LockedSubtree {
                locked_node_ids: locked_hits,
                attempted_ops: req.ops.len(),
            });
        }

        // Step 4: Clone-on-Write draft mutation
        let mut draft = self.doc.clone();
        let mut affected = Vec::new();
        for op in &req.ops {
            apply_single_op(&mut draft, op, &mut affected)?;
        }

        // Re-lock approved nodes if auto_relock is enabled
        let mut relocked = Vec::new();
        if req.auto_relock {
            for lid in &req.approved_locked_node_ids {
                if let Some(n) = draft.nodes.get_mut(lid) {
                    n.locked_by_human = true;
                    relocked.push(lid.clone());
                }
            }
        }

        // Step 5: Dynamic semantic validation (Tokens, Components, Slots, Vector Rigs)
        let semantic_issues = validate_document_semantics(&draft);
        if !semantic_issues.is_empty() {
            return Err(PatchError::SemanticValidation(semantic_issues));
        }

        // Step 6: Taffy Layout + Linter scan + resting frame check
        let next_layout = solve_layout(&draft);
        let next_lint = lint_document(&draft, &next_layout, None, LintSeverity::Info);
        let _resting = evaluate_at(&draft, &next_layout, InteractionState::Default, 1.0, false);

        draft.revision += 1;
        let next_rev = draft.revision;
        let summary_out = next_lint.summary();

        if !req.dry_run {
            self.doc = draft.clone();
            self.layout = next_layout;
            self.lint = next_lint;
            self.history.insert(
                next_rev,
                RevisionEntry {
                    revision: next_rev,
                    summary: req.summary.clone(),
                    ops: req.ops.clone(),
                    lint_summary: summary_out.clone(),
                    snapshot: Some(draft),
                },
            );
            // Keep up to 64 revision snapshots in memory
            while self.history.len() > 64 {
                if let Some(&oldest) = self.history.keys().next() {
                    if oldest != 1 {
                        self.history.remove(&oldest);
                    } else {
                        break;
                    }
                }
            }
        }

        Ok(ApplyPatchResult {
            revision: next_rev,
            dry_run: req.dry_run,
            summary: req.summary,
            lint_summary: summary_out,
            applied_ops: req.ops.len(),
            affected_node_ids: affected,
            relocked_node_ids: relocked,
        })
    }

    pub fn rollback_to(&mut self, target_revision: u64) -> Result<u64, PatchError> {
        let Some(entry) = self.history.get(&target_revision) else {
            return Err(PatchError::Execution(format!(
                "Revision {target_revision} not found in history"
            )));
        };
        let Some(mut restored) = entry.snapshot.clone() else {
            return Err(PatchError::Execution(format!(
                "Revision {target_revision} has no snapshot"
            )));
        };

        let next_rev = self.doc.revision + 1;
        restored.revision = next_rev;
        let next_layout = solve_layout(&restored);
        let next_lint = lint_document(&restored, &next_layout, None, LintSeverity::Info);
        let summary_out = next_lint.summary();

        self.doc = restored.clone();
        self.layout = next_layout;
        self.lint = next_lint;
        self.history.insert(
            next_rev,
            RevisionEntry {
                revision: next_rev,
                summary: format!("Rollback to revision #{target_revision}"),
                ops: vec![],
                lint_summary: summary_out,
                snapshot: Some(restored),
            },
        );
        Ok(next_rev)
    }
}

fn apply_single_op(
    doc: &mut DesignDocument,
    op: &PatchOp,
    affected: &mut Vec<String>,
) -> Result<(), PatchError> {
    match op {
        PatchOp::AddNode {
            parent_id,
            slot,
            index,
            node,
        } => {
            if doc.nodes.contains_key(&node.id) {
                return Err(PatchError::Execution(format!(
                    "Node ID '{}' already exists",
                    node.id
                )));
            }
            let new_id = node.id.clone();
            if parent_id == "__root__" && matches!(node.kind, NodeKind::Screen { .. }) {
                doc.nodes.insert(new_id.clone(), node.clone());
                let pos = index.unwrap_or(0).min(doc.root_screen_ids.len());
                doc.root_screen_ids.insert(pos, new_id.clone());
                affected.push(new_id);
            } else {
                if !doc.nodes.contains_key(parent_id) {
                    return Err(PatchError::Execution(format!(
                        "Parent ID '{parent_id}' not found"
                    )));
                }
                doc.nodes.insert(new_id.clone(), node.clone());
                attach_child(doc, parent_id, slot.as_deref(), *index, &new_id)?;
                affected.push(new_id);
            }
        }
        PatchOp::UpdateNode {
            node_id,
            name,
            semantic_role,
            shared_id,
            layout,
            surface,
            interaction,
            kind,
        } => {
            let Some(existing) = doc.nodes.get_mut(node_id) else {
                return Err(PatchError::Execution(format!(
                    "Node ID '{node_id}' not found"
                )));
            };
            if let Some(v) = name {
                existing.name = v.clone();
            }
            if let Some(v) = semantic_role {
                existing.semantic_role = *v;
            }
            if let Some(v) = shared_id {
                existing.shared_id = v.clone();
            }
            if let Some(v) = layout {
                existing.layout = v.clone();
            }
            if let Some(v) = surface {
                existing.surface = v.clone();
            }
            if let Some(v) = interaction {
                existing.interaction = v.clone();
            }
            if let Some(v) = kind {
                existing.kind = v.clone();
            }
            affected.push(node_id.clone());
        }
        PatchOp::RemoveNode { node_id } => {
            if doc.root_screen_ids.contains(node_id) {
                return Err(PatchError::Execution(format!(
                    "Cannot remove root screen '{node_id}'"
                )));
            }
            if !doc.nodes.contains_key(node_id) {
                return Err(PatchError::Execution(format!(
                    "Node ID '{node_id}' not found"
                )));
            }
            detach_child(doc, node_id);
            let descendants = doc.collect_descendants(node_id);
            doc.nodes.remove(node_id);
            for d in descendants {
                doc.nodes.remove(&d);
            }
            affected.push(node_id.clone());
        }
        PatchOp::MoveNode {
            node_id,
            new_parent_id,
            new_slot,
            index,
        } => {
            if !doc.nodes.contains_key(node_id) {
                return Err(PatchError::Execution(format!("Node '{node_id}' not found")));
            }
            if !doc.nodes.contains_key(new_parent_id) {
                return Err(PatchError::Execution(format!(
                    "New parent '{new_parent_id}' not found"
                )));
            }
            if node_id == new_parent_id || doc.collect_descendants(node_id).contains(new_parent_id) {
                return Err(PatchError::Execution(
                    "Cannot move node into itself or descendant".to_string(),
                ));
            }
            detach_child(doc, node_id);
            attach_child(doc, new_parent_id, new_slot.as_deref(), *index, node_id)?;
            affected.push(node_id.clone());
        }
        PatchOp::SetSlot {
            component_node_id,
            slot,
            child_ids,
        } => {
            let Some(node) = doc.nodes.get_mut(component_node_id) else {
                return Err(PatchError::Execution(format!(
                    "Component node '{component_node_id}' not found"
                )));
            };
            let NodeKind::ComponentInstance { slots, .. } = &mut node.kind else {
                return Err(PatchError::Execution(format!(
                    "Node '{component_node_id}' is not a ComponentInstance"
                )));
            };
            slots.insert(slot.clone(), child_ids.clone());
            affected.push(component_node_id.clone());
        }
        PatchOp::SetLock { node_id, locked } => {
            let Some(node) = doc.nodes.get_mut(node_id) else {
                return Err(PatchError::Execution(format!("Node '{node_id}' not found")));
            };
            node.locked_by_human = *locked;
            affected.push(node_id.clone());
        }
        PatchOp::UpdateMotion {
            choreography_tracks,
            vector_animations,
        } => {
            if let Some(tracks) = choreography_tracks {
                doc.motion.choreography_tracks = tracks.clone();
            }
            if let Some(vanims) = vector_animations {
                doc.motion.vector_animations = vanims.clone();
            }
            affected.push("motion".to_string());
        }
        PatchOp::UpdateTheme { theme } => {
            doc.theme = *theme;
            affected.push("theme".to_string());
        }
        PatchOp::SetTokenOverrides { overrides } => {
            for (k, v) in overrides {
                if !is_valid_color_token(k) {
                    return Err(PatchError::Execution(format!(
                        "Invalid override color token '{k}'"
                    )));
                }
                if RgbaColor::from_hex(v).is_none() {
                    return Err(PatchError::Execution(format!(
                        "Invalid hex color '{v}' for '{k}'"
                    )));
                }
                doc.token_overrides.insert(k.clone(), v.clone());
            }
            affected.push("tokenOverrides".to_string());
        }
    }
    Ok(())
}

fn attach_child(
    doc: &mut DesignDocument,
    parent_id: &str,
    slot: Option<&str>,
    index: Option<usize>,
    child_id: &str,
) -> Result<(), PatchError> {
    let Some(parent) = doc.nodes.get_mut(parent_id) else {
        return Err(PatchError::Execution(format!(
            "Parent node '{parent_id}' not found"
        )));
    };
    match &mut parent.kind {
        NodeKind::Screen { children, .. } | NodeKind::Container { children } => {
            let pos = index.unwrap_or(children.len()).min(children.len());
            children.insert(pos, child_id.to_string());
            Ok(())
        }
        NodeKind::ComponentInstance { slots, .. } => {
            let sname = slot.unwrap_or("body").to_string();
            let vec = slots.entry(sname).or_default();
            let pos = index.unwrap_or(vec.len()).min(vec.len());
            vec.insert(pos, child_id.to_string());
            Ok(())
        }
        _ => Err(PatchError::Execution(format!(
            "Node '{parent_id}' cannot contain children"
        ))),
    }
}

fn detach_child(doc: &mut DesignDocument, child_id: &str) {
    for node in doc.nodes.values_mut() {
        match &mut node.kind {
            NodeKind::Screen { children, .. } | NodeKind::Container { children } => {
                children.retain(|id| id != child_id);
            }
            NodeKind::ComponentInstance { slots, .. } => {
                for vec in slots.values_mut() {
                    vec.retain(|id| id != child_id);
                }
            }
            _ => {}
        }
    }
}

pub fn make_simple_node(id: &str, name: &str, kind: NodeKind) -> DesignNode {
    DesignNode {
        id: id.to_string(),
        name: name.to_string(),
        semantic_role: codesign_ir::SemanticRole::Generic,
        locked_by_human: false,
        shared_id: None,
        layout: codesign_ir::LayoutStyle::default(),
        surface: codesign_ir::SurfaceStyle::default(),
        interaction: None,
        kind,
    }
}
