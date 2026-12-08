use codesign_ir::{
    get_bool_prop, get_str_array_prop, get_str_prop, resolve_space_token, resolve_typography_token,
    AlignItems, ChoreographyMode, DesignDocument, DesignNode, FlexDirection, JustifyContent,
    LayoutMode, NodeKind, SemanticRole, SizingConstraint, ThemeMode, COLOR_TOKENS, RADIUS_TOKENS,
    SPACE_TOKENS, TYPOGRAPHY_TOKENS,
};
use codesign_layout::LayoutResult;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedFile {
    pub path: String,
    pub language: String,
    pub content: String,
}

fn css_var_name(token: &str) -> String {
    format!(
        "--{}",
        token.trim_start_matches('$').replace('.', "-")
    )
}

fn token_to_tw_color(token: &str) -> String {
    format!("var({})", css_var_name(token))
}

fn space_to_tw_gap(token: &str) -> &'static str {
    let px = resolve_space_token(token).unwrap_or(0.0) as u32;
    match px {
        0 => "gap-0",
        4 => "gap-1",
        8 => "gap-2",
        12 => "gap-3",
        16 => "gap-4",
        20 => "gap-5",
        24 => "gap-6",
        32 => "gap-8",
        40 => "gap-10",
        48 => "gap-12",
        64 => "gap-16",
        _ => "gap-4",
    }
}

fn space_to_tw_pad(p: &codesign_ir::PaddingTokens) -> String {
    let map_px = |t: &str| -> &'static str {
        match resolve_space_token(t).unwrap_or(0.0) as u32 {
            0 => "0",
            4 => "1",
            8 => "2",
            12 => "3",
            16 => "4",
            20 => "5",
            24 => "6",
            32 => "8",
            40 => "10",
            48 => "12",
            64 => "16",
            _ => "4",
        }
    };
    let (pt, pr, pb, pl) = (map_px(&p.top), map_px(&p.right), map_px(&p.bottom), map_px(&p.left));
    if pt == pr && pr == pb && pb == pl {
        if pt == "0" {
            String::new()
        } else {
            format!("p-{pt}")
        }
    } else {
        format!("pt-{pt} pr-{pr} pb-{pb} pl-{pl}")
    }
}

fn radius_to_tw(token: Option<&str>) -> &'static str {
    match token {
        Some("$radius.sm") => "rounded-sm",
        Some("$radius.md") => "rounded-md",
        Some("$radius.lg") => "rounded-lg",
        Some("$radius.full") => "rounded-full",
        _ => "",
    }
}

fn shadow_to_tw(token: Option<&str>) -> &'static str {
    match token {
        Some("$shadow.sm") => "shadow-sm",
        Some("$shadow.md") => "shadow-md",
        Some("$shadow.lg") => "shadow-lg",
        _ => "",
    }
}

fn type_to_tw(token: &str) -> &'static str {
    match token {
        "$type.display.lg" => "text-4xl font-bold tracking-tight",
        "$type.heading.lg" => "text-[28px] leading-9 font-bold tracking-tight",
        "$type.heading.md" => "text-[22px] leading-7 font-semibold",
        "$type.heading.sm" => "text-[17px] leading-6 font-semibold",
        "$type.body.lg" => "text-base leading-6",
        "$type.body.md" => "text-sm leading-5",
        "$type.caption" => "text-xs leading-4 font-medium",
        _ => "text-sm",
    }
}

fn semantic_tag(role: SemanticRole, fallback: &str) -> &'static str {
    match role {
        SemanticRole::Header => "header",
        SemanticRole::Nav => "nav",
        SemanticRole::Main => "main",
        SemanticRole::Aside => "aside",
        SemanticRole::Section => "section",
        SemanticRole::Footer => "footer",
        SemanticRole::Form => "form",
        SemanticRole::H1 => "h1",
        SemanticRole::H2 => "h2",
        SemanticRole::H3 => "h3",
        SemanticRole::Paragraph => "p",
        SemanticRole::Caption => "span",
        _ => match fallback {
            "div" => "div",
            _ => "div",
        },
    }
}

pub fn compile_tokens_css() -> ExportedFile {
    let mut out = String::from("@import \"tailwindcss\";\n\n@theme {\n");
    for pair in COLOR_TOKENS {
        out.push_str(&format!("  {}: {};\n", css_var_name(pair.key), pair.light));
    }
    for (k, v) in SPACE_TOKENS {
        out.push_str(&format!("  {}: {}px;\n", css_var_name(k), *v as u32));
    }
    for (k, v) in RADIUS_TOKENS {
        out.push_str(&format!("  {}: {}px;\n", css_var_name(k), *v as u32));
    }
    for t in TYPOGRAPHY_TOKENS {
        out.push_str(&format!("  {}: {}px;\n", css_var_name(t.key), t.font_size as u32));
    }
    out.push_str("}\n\n:root {\n");
    for pair in COLOR_TOKENS {
        out.push_str(&format!("  {}: {};\n", css_var_name(pair.key), pair.light));
    }
    out.push_str("}\n\n[data-theme=\"dark\"] {\n");
    for pair in COLOR_TOKENS {
        out.push_str(&format!("  {}: {};\n", css_var_name(pair.key), pair.dark));
    }
    out.push_str("}\n");

    ExportedFile {
        path: "styles/tokens.css".to_string(),
        language: "css".to_string(),
        content: out,
    }
}

pub fn compile_design_system_spec(doc: &DesignDocument) -> ExportedFile {
    let mut md = format!(
        "# {} — Deterministic Design System Specification\n\n- **Active Theme**: `{:?}`\n- **Document Revision**: `r{}`\n- **Grid / Spacing Base**: `4px` (`$space.0` .. `$space.16`)\n- **Typography Scale**: `1.25` modular ratio (`$type.display.lg` 40px .. `$type.caption` 12px)\n\n## 1. Semantic Color Tokens (Light & Dark WCAG AA)\n\n| Token | Light | Dark | Role |\n| :--- | :--- | :--- | :--- |\n",
        doc.name, doc.theme, doc.revision
    );
    for pair in COLOR_TOKENS {
        md.push_str(&format!(
            "| `{}` | `{}` | `{}` | {} |\n",
            pair.key, pair.light, pair.dark, pair.role
        ));
    }

    md.push_str("\n## 2. Typography Scale\n\n| Token | Size | Line Height | Weight |\n| :--- | :--- | :--- | :--- |\n");
    for t in TYPOGRAPHY_TOKENS {
        md.push_str(&format!(
            "| `{}` | `{}px` | `{}px` | `{}` |\n",
            t.key, t.font_size as u32, t.line_height as u32, t.font_weight
        ));
    }

    md.push_str("\n## 3. Spacing & Radius Ladder\n\n- **Spacing**: ");
    let spaces: Vec<String> = SPACE_TOKENS
        .iter()
        .map(|(k, v)| format!("`{k}` ({}px)", *v as u32))
        .collect();
    md.push_str(&spaces.join(", "));
    md.push_str("\n- **Radius**: ");
    let radii: Vec<String> = RADIUS_TOKENS
        .iter()
        .map(|(k, v)| format!("`{k}` ({}px)", *v as u32))
        .collect();
    md.push_str(&radii.join(", "));

    let mut used_components: BTreeSet<String> = BTreeSet::new();
    for node in doc.nodes.values() {
        if let NodeKind::ComponentInstance { component, .. } = &node.kind {
            used_components.insert(component.clone());
        }
    }
    md.push_str("\n\n## 4. Active Components in Document\n\n");
    for c in &used_components {
        md.push_str(&format!("- `{c}`\n"));
    }

    ExportedFile {
        path: "DESIGN_SYSTEM.md".to_string(),
        language: "markdown".to_string(),
        content: md,
    }
}

pub fn compile_design_system_json(doc: &DesignDocument) -> ExportedFile {
    let ds = codesign_ir::get_design_system(None, None);
    let payload = serde_json::json!({
        "name": doc.name,
        "revision": doc.revision,
        "activeTheme": doc.theme,
        "designSystem": ds,
    });
    ExportedFile {
        path: "design-system.json".to_string(),
        language: "json".to_string(),
        content: serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string()),
    }
}

pub fn compile_react_tailwind(doc: &DesignDocument, layout: &LayoutResult) -> Vec<ExportedFile> {
    let mut files = vec![
        compile_tokens_css(),
        compile_design_system_spec(doc),
        compile_design_system_json(doc),
    ];
    let mut used_components: BTreeSet<String> = BTreeSet::new();
    for node in doc.nodes.values() {
        if let NodeKind::ComponentInstance { component, .. } = &node.kind {
            used_components.insert(component.clone());
        }
    }

    for comp in &used_components {
        files.push(compile_ui_component_file(comp));
    }

    // Group screens by responsive_group to synthesize ID-level responsive diff JSX when paired
    let mut by_group: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut ungrouped = Vec::new();
    for sid in &doc.root_screen_ids {
        if let Some(n) = doc.nodes.get(sid) {
            if let NodeKind::Screen {
                responsive_group: Some(grp),
                ..
            } = &n.kind
            {
                by_group.entry(grp.clone()).or_default().push(sid.clone());
                continue;
            }
        }
        ungrouped.push(sid.clone());
    }

    for sid in &ungrouped {
        files.push(compile_screen_page(doc, layout, sid, None));
    }
    for (grp, sids) in &by_group {
        // Emit individual screen pages + merged responsive page when 2+ breakpoints exist
        for sid in sids {
            files.push(compile_screen_page(doc, layout, sid, None));
        }
        if sids.len() >= 2 {
            files.push(compile_responsive_merged_page(doc, layout, grp, sids));
        }
    }

    let _ = (ThemeMode::Light, ChoreographyMode::Stagger, resolve_typography_token);
    files
}

fn pascal_case(s: &str) -> String {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|w| {
            let mut ch = w.chars();
            match ch.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + ch.as_str(),
            }
        })
        .collect()
}

fn compile_ui_component_file(component: &str) -> ExportedFile {
    let code = match component {
        "Card" => r#"import React from "react";

export interface CardProps {
  title?: string;
  subtitle?: string;
  variant?: "elevated" | "outlined" | "subtle";
  padding?: "sm" | "md" | "lg";
  headerAction?: React.ReactNode;
  footer?: React.ReactNode;
  children?: React.ReactNode;
  className?: string;
}

export const Card: React.FC<CardProps> = ({
  title,
  subtitle,
  variant = "elevated",
  padding = "md",
  headerAction,
  footer,
  children,
  className = "",
}) => {
  const padCls = padding === "sm" ? "p-3.5" : padding === "lg" ? "p-6" : "p-5";
  const varCls =
    variant === "outlined"
      ? "bg-[var(--color-surface-card)] border border-[var(--color-border-default)]"
      : variant === "subtle"
      ? "bg-[var(--color-surface-subtle)] border border-[var(--color-border-default)]"
      : "bg-[var(--color-surface-card)] border border-[var(--color-border-default)] shadow-md";
  return (
    <section className={`flex flex-col gap-3.5 rounded-lg ${padCls} ${varCls} ${className}`}>
      {(title || subtitle || headerAction) && (
        <div className="flex items-center justify-between gap-3">
          <div className="min-w-0 flex-1">
            {title && <h3 className="text-[17px] font-semibold text-[var(--color-text-primary)]">{title}</h3>}
            {subtitle && <p className="text-xs text-[var(--color-text-muted)]">{subtitle}</p>}
          </div>
          {headerAction}
        </div>
      )}
      <div className="flex flex-col gap-3 flex-1">{children}</div>
      {footer && <div className="flex items-center justify-end gap-2 pt-2">{footer}</div>}
    </section>
  );
};
"#.to_string(),
        "Button" => r#"import React from "react";

export interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  label: string;
  variant?: "primary" | "secondary" | "ghost" | "danger";
  size?: "sm" | "md" | "lg";
  icon?: string;
}

export const Button: React.FC<ButtonProps> = ({
  label,
  variant = "primary",
  size = "md",
  className = "",
  ...rest
}) => {
  const sz = size === "sm" ? "px-3 h-8 text-[13px]" : size === "lg" ? "px-5 h-12 text-[15px]" : "px-4 h-10 text-sm";
  const vr =
    variant === "primary"
      ? "bg-[var(--color-brand-primary)] text-[var(--color-text-onBrand)] hover:bg-[var(--color-brand-hover)]"
      : variant === "danger"
      ? "bg-[var(--color-status-danger)] text-[var(--color-text-onBrand)]"
      : variant === "secondary"
      ? "bg-[var(--color-surface-subtle)] text-[var(--color-text-primary)] border border-[var(--color-border-default)]"
      : "text-[var(--color-text-secondary)] hover:bg-[var(--color-surface-subtle)]";
  return (
    <button
      className={`inline-flex items-center justify-center rounded-md font-semibold whitespace-nowrap transition-transform ${sz} ${vr} ${className}`}
      {...rest}
    >
      {label}
    </button>
  );
};
"#.to_string(),
        "StatCard" => r#"import React from "react";

export interface StatCardProps {
  label: string;
  value: string;
  delta?: string;
  deltaTrend?: "up" | "down" | "flat";
  variant?: "default" | "highlighted";
  className?: string;
}

export const StatCard: React.FC<StatCardProps> = ({
  label,
  value,
  delta,
  deltaTrend = "flat",
  variant = "default",
  className = "",
}) => {
  const bg = variant === "highlighted" ? "bg-[var(--color-brand-soft)]" : "bg-[var(--color-surface-card)]";
  const deltaCls =
    deltaTrend === "up"
      ? "text-[var(--color-status-successText)]"
      : deltaTrend === "down"
      ? "text-[var(--color-status-dangerText)]"
      : "text-[var(--color-text-muted)]";
  return (
    <div className={`flex flex-col gap-2 p-4 rounded-lg border border-[var(--color-border-default)] ${bg} ${className}`}>
      <span className="text-[13px] font-medium text-[var(--color-text-muted)]">{label}</span>
      <span className="text-[28px] leading-9 font-bold text-[var(--color-text-primary)] tabular-nums">{value}</span>
      {delta && <span className={`text-xs font-semibold ${deltaCls}`}>{delta}</span>}
    </div>
  );
};
"#.to_string(),
        _ => format!(
            r#"import React from "react";

export interface {component}Props {{
  variant?: string;
  [key: string]: unknown;
  children?: React.ReactNode;
}}

export const {component}: React.FC<{component}Props> = ({{ children, className = "", ...props }}) => (
  <div data-component="{component}" className={{`rounded-md ${{String(className)}}`}}>
    {{props.title ? <div className="font-semibold text-[var(--color-text-primary)]">{{String(props.title)}}</div> : null}}
    {{props.label ? <span className="text-sm text-[var(--color-text-primary)]">{{String(props.label)}}</span> : null}}
    {{children}}
  </div>
);
"#
        ),
    };

    ExportedFile {
        path: format!("components/ui/{component}.tsx"),
        language: "tsx".to_string(),
        content: code,
    }
}

fn compile_screen_page(
    doc: &DesignDocument,
    layout: &LayoutResult,
    screen_id: &str,
    extra_note: Option<&str>,
) -> ExportedFile {
    let comp_name = pascal_case(screen_id);
    let mut used = BTreeSet::new();
    collect_used_components(doc, screen_id, &mut used);

    let mut code = String::from("import React from \"react\";\n");
    for c in &used {
        code.push_str(&format!("import {{ {c} }} from \"../components/ui/{c}\";\n"));
    }
    if let Some(note) = extra_note {
        code.push_str(&format!("\n// {note}\n"));
    }
    code.push_str(&format!("\nexport const {comp_name}: React.FC = () => (\n"));
    code.push_str(&emit_node_jsx(doc, layout, screen_id, None, 2));
    code.push_str("\n);\n");

    ExportedFile {
        path: format!("pages/{comp_name}.tsx"),
        language: "tsx".to_string(),
        content: code,
    }
}

fn compile_responsive_merged_page(
    doc: &DesignDocument,
    layout: &LayoutResult,
    group_name: &str,
    screen_ids: &[String],
) -> ExportedFile {
    // Identify mobile + desktop screens in the group
    let desktop_id = screen_ids
        .iter()
        .find(|id| {
            matches!(
                doc.nodes.get(*id).map(|n| &n.kind),
                Some(NodeKind::Screen {
                    viewport: codesign_ir::ViewportPreset::Desktop,
                    ..
                })
            )
        })
        .unwrap_or(&screen_ids[0]);
    let mobile_id = screen_ids
        .iter()
        .find(|id| {
            matches!(
                doc.nodes.get(*id).map(|n| &n.kind),
                Some(NodeKind::Screen {
                    viewport: codesign_ir::ViewportPreset::Mobile,
                    ..
                })
            )
        })
        .unwrap_or(&screen_ids[0]);

    // Map shared_id -> mobile node for ID-level responsive diffing
    let mut mobile_shared: BTreeMap<String, &DesignNode> = BTreeMap::new();
    for nid in doc.collect_descendants(mobile_id) {
        if let Some(n) = doc.nodes.get(&nid) {
            if let Some(sid) = &n.shared_id {
                mobile_shared.insert(sid.clone(), n);
            }
        }
    }

    let mut used = BTreeSet::new();
    collect_used_components(doc, desktop_id, &mut used);
    let comp_name = format!("{}ResponsivePage", pascal_case(group_name));

    let mut code = String::from("import React from \"react\";\n");
    for c in &used {
        code.push_str(&format!("import {{ {c} }} from \"../components/ui/{c}\";\n"));
    }
    code.push_str(&format!(
        "\n// Deterministic ID-level responsive diff merged from [{mobile_id}, {desktop_id}]\n"
    ));
    code.push_str(&format!("export const {comp_name}: React.FC = () => (\n"));
    code.push_str(&emit_node_jsx_responsive(doc, layout, desktop_id, None, &mobile_shared, 2));
    code.push_str("\n);\n");

    ExportedFile {
        path: format!("pages/{comp_name}.tsx"),
        language: "tsx".to_string(),
        content: code,
    }
}

fn collect_used_components(doc: &DesignDocument, node_id: &str, out: &mut BTreeSet<String>) {
    let Some(node) = doc.nodes.get(node_id) else {
        return;
    };
    if let NodeKind::ComponentInstance { component, .. } = &node.kind {
        out.insert(component.clone());
    }
    for cid in node.child_ids() {
        collect_used_components(doc, cid, out);
    }
}

fn node_tailwind_classes(
    node: &DesignNode,
    parent: Option<&DesignNode>,
    mobile_peer: Option<&DesignNode>,
) -> String {
    let mut cls = Vec::new();
    match &node.kind {
        NodeKind::Screen { .. } | NodeKind::Container { .. } => {
            if node.layout.mode == LayoutMode::Grid {
                let cols = node.layout.grid_columns.unwrap_or(2);
                if mobile_peer.is_some() || cols > 1 {
                    cls.push(format!("grid grid-cols-1 lg:grid-cols-{cols}"));
                } else {
                    cls.push(format!("grid grid-cols-{cols}"));
                }
            } else {
                cls.push("flex".to_string());
                match node.layout.direction {
                    FlexDirection::Row => {
                        if matches!(node.semantic_role, SemanticRole::Section) && mobile_peer.is_some() {
                            cls.push("flex-col lg:flex-row".to_string());
                        } else {
                            cls.push("flex-row".to_string());
                        }
                    }
                    FlexDirection::Column => cls.push("flex-col".to_string()),
                }
                if node.layout.wrap {
                    cls.push("flex-wrap".to_string());
                }
            }
            let gap = space_to_tw_gap(&node.layout.gap_token);
            if gap != "gap-0" {
                cls.push(gap.to_string());
            }
            let pad = space_to_tw_pad(&node.layout.padding);
            if !pad.is_empty() {
                cls.push(pad);
            }
            match node.layout.align_items {
                AlignItems::Center => cls.push("items-center".to_string()),
                AlignItems::End => cls.push("items-end".to_string()),
                AlignItems::Start => cls.push("items-start".to_string()),
                AlignItems::Stretch => {}
            }
            match node.layout.justify_content {
                JustifyContent::Center => cls.push("justify-center".to_string()),
                JustifyContent::End => cls.push("justify-end".to_string()),
                JustifyContent::SpaceBetween => cls.push("justify-between".to_string()),
                JustifyContent::Start => {}
            }
        }
        NodeKind::Text {
            typography_token,
            color_token,
            ..
        } => {
            if let Some(m) = mobile_peer {
                if let NodeKind::Text {
                    typography_token: mob_type,
                    ..
                } = &m.kind
                {
                    if mob_type != typography_token {
                        cls.push(format!("{} lg:{}", type_to_tw(mob_type), type_to_tw(typography_token)));
                    } else {
                        cls.push(type_to_tw(typography_token).to_string());
                    }
                }
            } else {
                cls.push(type_to_tw(typography_token).to_string());
            }
            cls.push(format!("text-[{}]", token_to_tw_color(color_token)));
        }
        _ => {}
    }

    // Main-axis Fill rule from Section 8: `flex-1 min-w-0`
    if let Some(p) = parent {
        if p.layout.mode == LayoutMode::Flex {
            match p.layout.direction {
                FlexDirection::Row if matches!(node.layout.width, SizingConstraint::Fill) => {
                    cls.push("flex-1 min-w-0".to_string());
                }
                FlexDirection::Column if matches!(node.layout.height, SizingConstraint::Fill) => {
                    cls.push("flex-1 min-h-0".to_string());
                }
                _ => {}
            }
        }
    }
    if matches!(node.layout.width, SizingConstraint::Fill)
        && !cls.iter().any(|c| c.contains("flex-1"))
        && !matches!(node.kind, NodeKind::Screen { .. })
    {
        cls.push("w-full".to_string());
    }

    if let Some(bg) = &node.surface.background_token {
        cls.push(format!("bg-[{}]", token_to_tw_color(bg)));
    }
    if let Some(bd) = &node.surface.border_token {
        cls.push(format!("border border-[{}]", token_to_tw_color(bd)));
    }
    let rad = radius_to_tw(node.surface.radius_token.as_deref());
    if !rad.is_empty() {
        cls.push(rad.to_string());
    }
    let sh = shadow_to_tw(node.surface.shadow_token.as_deref());
    if !sh.is_empty() {
        cls.push(sh.to_string());
    }

    cls.join(" ")
}

fn emit_node_jsx(
    doc: &DesignDocument,
    layout: &LayoutResult,
    node_id: &str,
    parent: Option<&DesignNode>,
    indent: usize,
) -> String {
    let empty_map = BTreeMap::new();
    emit_node_jsx_responsive(doc, layout, node_id, parent, &empty_map, indent)
}

fn emit_node_jsx_responsive(
    doc: &DesignDocument,
    layout: &LayoutResult,
    node_id: &str,
    parent: Option<&DesignNode>,
    mobile_shared: &BTreeMap<String, &DesignNode>,
    indent: usize,
) -> String {
    let Some(node) = doc.nodes.get(node_id) else {
        return String::new();
    };
    let pad = " ".repeat(indent);
    let mobile_peer = node
        .shared_id
        .as_ref()
        .and_then(|sid| mobile_shared.get(sid).copied());
    let cls = node_tailwind_classes(node, parent, mobile_peer);

    match &node.kind {
        NodeKind::Screen { children, .. } => {
            let mut out = format!(
                "{pad}<div data-screen=\"{}\" className=\"min-h-screen {cls}\">\n",
                node.id
            );
            for cid in children {
                out.push_str(&emit_node_jsx_responsive(
                    doc,
                    layout,
                    cid,
                    Some(node),
                    mobile_shared,
                    indent + 2,
                ));
                out.push('\n');
            }
            out.push_str(&format!("{pad}</div>"));
            out
        }
        NodeKind::Container { children } => {
            let tag = semantic_tag(node.semantic_role, "div");
            let mut out = format!("{pad}<{tag} className=\"{cls}\">\n");
            for cid in children {
                out.push_str(&emit_node_jsx_responsive(
                    doc,
                    layout,
                    cid,
                    Some(node),
                    mobile_shared,
                    indent + 2,
                ));
                out.push('\n');
            }
            out.push_str(&format!("{pad}</{tag}>"));
            out
        }
        NodeKind::Text { content, .. } => {
            let tag = semantic_tag(node.semantic_role, "p");
            format!("{pad}<{tag} className=\"{cls}\">{content}</{tag}>")
        }
        NodeKind::BooleanGroup {
            fill_token,
            width,
            height,
            ..
        } => {
            let d = layout
                .baked_booleans
                .get(node_id)
                .map(|b| b.svg_path.as_str())
                .unwrap_or("");
            let w = (*width).max(32.0) as u32;
            let h = (*height).max(32.0) as u32;
            format!(
                "{pad}<svg width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" aria-label=\"{}\">\n{pad}  <path d=\"{d}\" fill=\"{}\" fillRule=\"evenodd\" />\n{pad}</svg>",
                node.name,
                token_to_tw_color(fill_token)
            )
        }
        NodeKind::Vector {
            asset_key, size, ..
        } => {
            format!(
                "{pad}<span data-vector=\"{asset_key}\" className=\"inline-flex items-center justify-center\" style={{{{ width: {size}, height: {size} }}}} />"
            )
        }
        NodeKind::Media { alt, .. } => {
            format!("{pad}<div role=\"img\" aria-label=\"{alt}\" className=\"rounded-md bg-[var(--color-brand-soft)]\" />")
        }
        NodeKind::ComponentInstance {
            component,
            variant,
            props,
            slots,
        } => {
            let mut attrs = vec![format!("variant=\"{variant}\"")];
            if !cls.is_empty() {
                attrs.push(format!("className=\"{cls}\""));
            }
            for (pk, pv) in props {
                if let Some(s) = pv.as_str() {
                    attrs.push(format!("{pk}=\"{s}\""));
                } else if let Some(b) = pv.as_bool() {
                    attrs.push(format!("{pk}={{{b}}}"));
                } else {
                    attrs.push(format!("{pk}={{{}}}", pv));
                }
            }

            let primary_slot = match component.as_str() {
                "Card" | "ModalDialog" => Some("body"),
                _ => None,
            };

            let mut named_slot_props = Vec::new();
            for (sname, cids) in slots {
                if Some(sname.as_str()) == primary_slot || cids.is_empty() {
                    continue;
                }
                let mut inner = String::new();
                for cid in cids {
                    inner.push_str(&emit_node_jsx_responsive(
                        doc,
                        layout,
                        cid,
                        Some(node),
                        mobile_shared,
                        indent + 4,
                    ));
                    inner.push('\n');
                }
                named_slot_props.push(format!("{sname}={{\n{pad}    <>\n{inner}{pad}    </>\n{pad}  }}"));
            }

            let all_attrs = [attrs, named_slot_props].concat().join(" ");
            let body_cids = primary_slot.and_then(|ps| slots.get(ps));
            if let Some(cids) = body_cids {
                if !cids.is_empty() {
                    let mut out = format!("{pad}<{component} {all_attrs}>\n");
                    for cid in cids {
                        out.push_str(&emit_node_jsx_responsive(
                            doc,
                            layout,
                            cid,
                            Some(node),
                            mobile_shared,
                            indent + 2,
                        ));
                        out.push('\n');
                    }
                    out.push_str(&format!("{pad}</{component}>"));
                    return out;
                }
            }
            let _ = (get_bool_prop, get_str_array_prop, get_str_prop);
            format!("{pad}<{component} {all_attrs} />")
        }
    }
}
