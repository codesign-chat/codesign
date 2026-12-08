use codesign_geometry::RectBox;
use codesign_ir::{DesignDocument, NodeKind, SemanticRole};
use codesign_layout::LayoutResult;
use codesign_linter::{LintReport, LintSeverity};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BadgeSlot {
    TopLeftOutside,
    TopRightOutside,
    BottomLeftOutside,
    TopLeftInside,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SomAnnotation {
    pub marker_id: String,
    pub mode: String,
    pub node_id: String,
    pub label: String,
    pub severity: Option<LintSeverity>,
    pub target_box: RectBox,
    pub badge_box: RectBox,
    pub slot_used: BadgeSlot,
}

#[derive(Debug, Clone, Default)]
pub struct SomOverlayOutput {
    pub svg_markup: String,
    pub annotations: Vec<SomAnnotation>,
}

/// Generates non-overlapping Set-of-Mark overlays (`#1/#2` issues and `S1..S18` landmarks)
/// using the 4-slot collision-avoidance algorithm:
/// `TopLeftOutside -> TopRightOutside -> BottomLeftOutside -> TopLeftInside`.
pub fn build_som_overlay(
    doc: &DesignDocument,
    layout: &LayoutResult,
    lint: &LintReport,
    screen_rect: RectBox,
    offset_x: f32,
    offset_y: f32,
    screen_id: &str,
    annotate_issues: bool,
    annotate_landmarks: bool,
) -> SomOverlayOutput {
    let mut annotations = Vec::new();
    let mut occupied_badges: Vec<RectBox> = Vec::new();
    let mut svg = String::new();

    if annotate_landmarks {
        let mut landmark_idx = 0usize;
        for (nid, node) in &doc.nodes {
            if landmark_idx >= 18 {
                break;
            }
            let Some(cbox) = layout.boxes.get(nid) else { continue };
            if cbox.screen_id != screen_id || cbox.width < 20.0 || cbox.height < 20.0 {
                continue;
            }
            let is_landmark = matches!(
                node.semantic_role,
                SemanticRole::Header
                    | SemanticRole::Nav
                    | SemanticRole::Main
                    | SemanticRole::Aside
                    | SemanticRole::Section
                    | SemanticRole::Footer
                    | SemanticRole::Card
                    | SemanticRole::Form
                    | SemanticRole::List
                    | SemanticRole::Dialog
            ) || matches!(
                &node.kind,
                NodeKind::ComponentInstance { component, .. }
                    if matches!(component.as_str(), "Navbar" | "Sidebar" | "Card" | "DataTable" | "AlertBanner" | "ModalDialog")
            );
            if !is_landmark {
                continue;
            }
            landmark_idx += 1;
            let marker_id = format!("S{landmark_idx}");
            let local_box = RectBox::new(
                cbox.x - offset_x,
                cbox.y - offset_y,
                cbox.width,
                cbox.height,
            );
            let badge_w = 28.0 + (marker_id.len().saturating_sub(2) as f32) * 6.0;
            let badge_h = 18.0;
            let (badge_box, slot_used) =
                place_badge_4slot(local_box, badge_w, badge_h, screen_rect, &occupied_badges);
            occupied_badges.push(badge_box);

            svg.push_str(&format!(
                r##"<g class="som-landmark" data-marker="{marker_id}">
  <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#64748B" fill-opacity="0.04" stroke="#475569" stroke-width="1" stroke-dasharray="4 3" rx="4"/>
  <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#475569" rx="4"/>
  <text x="{:.1}" y="{:.1}" fill="#FFFFFF" font-family="Liberation Sans, DejaVu Sans, sans-serif" font-size="10" font-weight="700" text-anchor="middle">{marker_id}</text>
</g>
"##,
                local_box.x,
                local_box.y,
                local_box.width,
                local_box.height,
                badge_box.x,
                badge_box.y,
                badge_box.width,
                badge_box.height,
                badge_box.x + badge_box.width * 0.5,
                badge_box.y + 12.5,
            ));

            annotations.push(SomAnnotation {
                marker_id,
                mode: "landmark".to_string(),
                node_id: nid.clone(),
                label: node.name.clone(),
                severity: None,
                target_box: local_box,
                badge_box,
                slot_used,
            });
        }
    }

    if annotate_issues {
        let mut issue_idx = 0usize;
        for issue in &lint.issues {
            if issue.severity == LintSeverity::Info {
                continue;
            }
            let Some(cbox) = layout.boxes.get(&issue.node_id) else {
                continue;
            };
            if cbox.screen_id != screen_id {
                continue;
            }
            issue_idx += 1;
            let marker_id = format!("#{issue_idx}");
            let local_box = RectBox::new(
                cbox.x - offset_x,
                cbox.y - offset_y,
                cbox.width.max(16.0),
                cbox.height.max(16.0),
            );
            let badge_w = 24.0 + (marker_id.len().saturating_sub(2) as f32) * 6.0;
            let badge_h = 18.0;
            let (badge_box, slot_used) =
                place_badge_4slot(local_box, badge_w, badge_h, screen_rect, &occupied_badges);
            occupied_badges.push(badge_box);

            let stroke = if issue.severity == LintSeverity::Error {
                "#DC2626"
            } else {
                "#D97706"
            };
            svg.push_str(&format!(
                r##"<g class="som-issue" data-marker="{marker_id}">
  <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{stroke}" fill-opacity="0.08" stroke="{stroke}" stroke-width="1.5" rx="4"/>
  <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{stroke}" rx="4"/>
  <text x="{:.1}" y="{:.1}" fill="#FFFFFF" font-family="Liberation Sans, DejaVu Sans, sans-serif" font-size="10" font-weight="700" text-anchor="middle">{marker_id}</text>
</g>
"##,
                local_box.x,
                local_box.y,
                local_box.width,
                local_box.height,
                badge_box.x,
                badge_box.y,
                badge_box.width,
                badge_box.height,
                badge_box.x + badge_box.width * 0.5,
                badge_box.y + 12.5,
            ));

            annotations.push(SomAnnotation {
                marker_id,
                mode: "issue".to_string(),
                node_id: issue.node_id.clone(),
                label: format!("{}: {}", issue.rule_id, issue.message),
                severity: Some(issue.severity),
                target_box: local_box,
                badge_box,
                slot_used,
            });
        }
    }

    SomOverlayOutput {
        svg_markup: svg,
        annotations,
    }
}

fn place_badge_4slot(
    target: RectBox,
    w: f32,
    h: f32,
    bounds: RectBox,
    occupied: &[RectBox],
) -> (RectBox, BadgeSlot) {
    let candidates = [
        (
            BadgeSlot::TopLeftOutside,
            RectBox::new(target.x, target.y - h - 2.0, w, h),
        ),
        (
            BadgeSlot::TopRightOutside,
            RectBox::new(target.right() - w, target.y - h - 2.0, w, h),
        ),
        (
            BadgeSlot::BottomLeftOutside,
            RectBox::new(target.x, target.bottom() + 2.0, w, h),
        ),
        (
            BadgeSlot::TopLeftInside,
            RectBox::new(target.x + 4.0, target.y + 4.0, w, h),
        ),
    ];

    for (slot, cand) in candidates {
        let in_bounds = cand.x >= bounds.x - 1.0
            && cand.y >= bounds.y - 1.0
            && cand.right() <= bounds.right() + 1.0
            && cand.bottom() <= bounds.bottom() + 1.0;
        let collides = occupied.iter().any(|o| o.intersects(&cand, 0.1));
        if in_bounds && !collides {
            return (cand, slot);
        }
    }

    // Clamped inside fallback
    let clamped = RectBox::new(
        (target.x + 4.0).clamp(bounds.x, (bounds.right() - w).max(bounds.x)),
        (target.y + 4.0).clamp(bounds.y, (bounds.bottom() - h).max(bounds.y)),
        w,
        h,
    );
    (clamped, BadgeSlot::TopLeftInside)
}
