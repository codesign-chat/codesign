use crate::som::{build_som_overlay, SomAnnotation};
use codesign_engine::{EvaluatedFrame, NodeFrameTransform};
use codesign_geometry::{measure_svg_path_length, trim_svg_path, RectBox};
use codesign_ir::{
    get_bool_prop, get_str_array_prop, get_str_prop, resolve_blur_token, resolve_color_token,
    resolve_icon, resolve_radius_token, resolve_shadow_token, resolve_typography_token,
    resolve_vector_rig, DesignDocument, NodeKind, OverflowBehavior, ThemeMode,
};
use codesign_layout::{LayoutResult, TextMeasurer};
use codesign_linter::LintReport;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct SvgRenderOutput {
    pub svg: String,
    pub width: f32,
    pub height: f32,
    pub annotations: Vec<SomAnnotation>,
}

fn esc_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn color_css(doc: &DesignDocument, token: &str, fallback: &str) -> String {
    doc.resolve_color(token)
        .map(|c| c.to_css_rgba())
        .unwrap_or_else(|| fallback.to_string())
}

fn resolve_local_image_data_uri(src: &str) -> Option<String> {
    use base64::Engine;
    let rel = src.strip_prefix("/assets/images/").unwrap_or(src);
    let candidates = [
        std::path::PathBuf::from("/home/antigravity/.gemini/jetski/brain/v1/default/jetski_remote_agents_3p_devbox/220da5d2-534f-4fdd-ba81-91aac8148e8f/scratch/aigocy_assets/assets/images").join(rel),
        std::path::PathBuf::from("/home/antigravity/.gemini/jetski/brain/v1/default/jetski_remote_agents_3p_devbox/220da5d2-534f-4fdd-ba81-91aac8148e8f/scratch/aigocy_images").join(rel),
        std::path::PathBuf::from(src),
    ];
    for p in candidates {
        if let Ok(bytes) = std::fs::read(&p) {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            let mime = match ext.as_str() {
                "jpg" | "jpeg" => "image/jpeg",
                "png" => "image/png",
                "svg" => "image/svg+xml",
                "webp" => "image/webp",
                _ => "application/octet-stream",
            };
            let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
            return Some(format!("data:{mime};base64,{b64}"));
        }
    }
    None
}

pub fn render_screen_to_svg(
    doc: &DesignDocument,
    layout: &LayoutResult,
    lint: &LintReport,
    frame: &EvaluatedFrame,
    target_node_id: Option<&str>,
    annotate_issues: bool,
    annotate_landmarks: bool,
) -> SvgRenderOutput {
    let screen_id = target_node_id
        .and_then(|nid| doc.screen_of(nid))
        .or_else(|| doc.root_screen_ids.first().cloned())
        .unwrap_or_default();

    let focus_id = target_node_id
        .filter(|nid| layout.boxes.contains_key(*nid))
        .unwrap_or(screen_id.as_str());

    let focus_box = layout
        .boxes
        .get(focus_id)
        .map(|b| b.as_rect())
        .unwrap_or_else(|| RectBox::new(0.0, 0.0, 1440.0, 900.0));

    let origin_x = focus_box.x;
    let origin_y = focus_box.y;
    let width = focus_box.width.max(1.0);
    let height = focus_box.height.max(1.0);

    let defs = build_svg_defs(doc.theme);
    let bg = color_css(doc, "$color.bg.canvas", "#F8FAFC");

    let mut body = String::new();
    let mut visited = HashSet::new();
    render_node_svg(
        doc,
        layout,
        frame,
        focus_id,
        origin_x,
        origin_y,
        &mut visited,
        &mut body,
    );

    let local_bounds = RectBox::new(0.0, 0.0, width, height);
    let som = build_som_overlay(
        doc,
        layout,
        lint,
        local_bounds,
        origin_x,
        origin_y,
        &screen_id,
        annotate_issues,
        annotate_landmarks,
    );

    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width:.0}" height="{height:.0}" viewBox="0 0 {width:.1} {height:.1}">
{defs}
<rect x="0" y="0" width="{width:.1}" height="{height:.1}" fill="{bg}"/>
{body}
{}
</svg>"##,
        som.svg_markup
    );

    SvgRenderOutput {
        svg,
        width,
        height,
        annotations: som.annotations,
    }
}

fn build_svg_defs(theme: ThemeMode) -> String {
    let mut defs = String::from("<defs>\n");
    for sh_key in ["$shadow.sm", "$shadow.md", "$shadow.lg"] {
        if let Some(spec) = resolve_shadow_token(sh_key) {
            let fid = sh_key.trim_start_matches('$').replace('.', "_");
            defs.push_str(&format!(
                r#"<filter id="{fid}" x="-35%" y="-35%" width="170%" height="170%">"#
            ));
            for layer in &spec.layers {
                let alpha = match theme {
                    ThemeMode::Light => layer.alpha_light,
                    ThemeMode::Dark => layer.alpha_dark,
                };
                defs.push_str(&format!(
                    r##"<feDropShadow dx="{:.1}" dy="{:.1}" stdDeviation="{:.2}" flood-color="#020617" flood-opacity="{:.2}"/>"##,
                    layer.dx,
                    layer.dy,
                    (layer.blur * 0.5).max(0.5),
                    alpha
                ));
            }
            defs.push_str("</filter>\n");
        }
    }
    for bl_key in ["$blur.glass.sm", "$blur.glass.md", "$blur.glass.lg"] {
        if let Some(rad) = resolve_blur_token(bl_key) {
            let fid = bl_key.trim_start_matches('$').replace('.', "_");
            defs.push_str(&format!(
                r#"<filter id="{fid}" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="{:.1}"/></filter>"#,
                rad * 0.4
            ));
        }
    }
    defs.push_str("</defs>");
    defs
}

fn surface_filter_attr(surface_shadow: Option<&str>, override_shadow: Option<&str>) -> String {
    let key = override_shadow.or(surface_shadow);
    match key {
        Some(k) if k != "$shadow.none" => {
            let fid = k.trim_start_matches('$').replace('.', "_");
            format!(r#" filter="url(#{fid})""#)
        }
        _ => String::new(),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_node_svg(
    doc: &DesignDocument,
    layout: &LayoutResult,
    frame: &EvaluatedFrame,
    node_id: &str,
    origin_x: f32,
    origin_y: f32,
    visited: &mut HashSet<String>,
    out: &mut String,
) {
    if !visited.insert(node_id.to_string()) {
        return;
    }
    let Some(node) = doc.nodes.get(node_id) else {
        return;
    };
    let Some(cbox) = layout.boxes.get(node_id) else {
        return;
    };
    let x = cbox.x - origin_x;
    let y = cbox.y - origin_y;
    let w = cbox.width;
    let h = cbox.height;

    let tf = frame
        .node_transforms
        .get(node_id)
        .cloned()
        .unwrap_or_default();

    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let has_tf = tf.translate_x.abs() > 0.01
        || tf.translate_y.abs() > 0.01
        || (tf.scale - 1.0).abs() > 0.001
        || tf.rotate_deg.abs() > 0.01;
    let opacity = (node.surface.opacity.unwrap_or(1.0) * tf.opacity).clamp(0.0, 1.0);

    out.push_str("<g");
    if opacity < 0.999 {
        out.push_str(&format!(r#" opacity="{opacity:.3}""#));
    }
    if has_tf {
        out.push_str(&format!(
            r#" transform="translate({:.2} {:.2}) translate({cx:.2} {cy:.2}) rotate({:.2}) scale({:.3}) translate({:.2} {:.2})""#,
            tf.translate_x, tf.translate_y, tf.rotate_deg, tf.scale, -cx, -cy
        ));
    }
    out.push_str(">\n");

    let radius = node
        .surface
        .radius_token
        .as_deref()
        .and_then(resolve_radius_token)
        .unwrap_or(0.0)
        .min(w.min(h) * 0.5);
    let filter_attr = surface_filter_attr(
        node.surface.shadow_token.as_deref(),
        tf.override_shadow_token.as_deref(),
    );

    let bg_tok = tf
        .override_background_token
        .as_deref()
        .or(node.surface.background_token.as_deref());
    let border_tok = tf
        .override_border_token
        .as_deref()
        .or(node.surface.border_token.as_deref());

    let clip_id = if node.layout.overflow == OverflowBehavior::Clip
        || node.layout.overflow == OverflowBehavior::Scroll
        || node.surface.background_image.is_some()
    {
        let cid = format!("clip_{}", node.id.replace(['-', '.'], "_"));
        out.push_str(&format!(
            r#"<clipPath id="{cid}"><rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{radius:.1}"/></clipPath>"#
        ));
        Some(cid)
    } else {
        None
    };

    if bg_tok.is_some() || border_tok.is_some() {
        let fill = bg_tok
            .map(|k| color_css(doc, k, "none"))
            .unwrap_or_else(|| "none".to_string());
        let stroke = border_tok
            .map(|k| color_css(doc, k, "none"))
            .unwrap_or_else(|| "none".to_string());
        let sw = node.surface.border_width.unwrap_or(1.0);
        out.push_str(&format!(
            r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{radius:.1}" fill="{fill}" stroke="{stroke}" stroke-width="{sw:.1}"{filter_attr}/>"#
        ));
    }

    if let Some(cid) = &clip_id {
        out.push_str(&format!(r#"<g clip-path="url(#{cid})">"#));
    }

    if let Some(bg_img) = &node.surface.background_image {
        if let Some(uri) = resolve_local_image_data_uri(bg_img) {
            out.push_str(&format!(
                r#"<image href="{uri}" x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" preserveAspectRatio="xMidYMid slice"/>"#
            ));
        }
    }

    match &node.kind {
        NodeKind::Screen { children, .. } | NodeKind::Container { children } => {
            for cid in children {
                render_node_svg(doc, layout, frame, cid, origin_x, origin_y, visited, out);
            }
        }
        NodeKind::Text {
            content,
            typography_token,
            color_token,
            align,
            ..
        } => {
            let spec = resolve_typography_token(typography_token);
            let font_sz = spec.map(|s| s.font_size).unwrap_or(14.0);
            let line_h = spec.map(|s| s.line_height).unwrap_or(20.0);
            let weight = spec.map(|s| s.font_weight).unwrap_or(400);
            let col_tok = tf
                .override_text_color_token
                .as_deref()
                .unwrap_or(color_token.as_str());
            let fill = color_css(doc, col_tok, "#0F172A");

            let lines: Vec<String> = layout
                .text_metrics
                .get(node_id)
                .map(|m| m.lines.clone())
                .unwrap_or_else(|| vec![content.clone()]);
            let (tx, anchor) = match align.as_deref() {
                Some("center") => (x + w * 0.5, "middle"),
                Some("right") => (x + w, "end"),
                _ => (x, "start"),
            };
            for (idx, line) in lines.iter().enumerate() {
                let ly = y + font_sz * 0.85 + (idx as f32) * line_h;
                out.push_str(&format!(
                    r#"<text x="{tx:.1}" y="{ly:.1}" fill="{fill}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="{font_sz:.1}" font-weight="{weight}" text-anchor="{anchor}">{}</text>"#,
                    esc_xml(line)
                ));
            }
        }
        NodeKind::Media {
            media_kind,
            alt,
            src,
            initials,
            accent_token,
            radius_token,
            ..
        } => {
            let rad = match media_kind {
                codesign_ir::MediaKind::Avatar => w.min(h) * 0.5,
                codesign_ir::MediaKind::Image => radius_token
                    .as_deref()
                    .and_then(resolve_radius_token)
                    .unwrap_or(10.0),
            };
            if let Some(uri) = src.as_deref().and_then(resolve_local_image_data_uri) {
                let mcid = format!("mclip_{}", node.id.replace(['-', '.'], "_"));
                out.push_str(&format!(
                    r#"<clipPath id="{mcid}"><rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{rad:.1}"/></clipPath><image href="{uri}" x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" preserveAspectRatio="xMidYMid slice" clip-path="url(#{mcid})"/>"#
                ));
            } else {
                let bg_m = color_css(doc, accent_token.as_deref().unwrap_or("$color.brand.soft"), "#DBEAFE");
                let fg_m = color_css(doc, "$color.brand.text", "#1E40AF");
                out.push_str(&format!(
                    r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{rad:.1}" fill="{bg_m}"/>"#
                ));
                let label = initials
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| if alt.is_empty() { "IMG" } else { alt.as_str() });
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{fg_m}" font-family="Liberation Sans, DejaVu Sans, sans-serif" font-size="13" font-weight="600" text-anchor="middle">{}</text>"#,
                    x + w * 0.5,
                    y + h * 0.5 + 4.5,
                    esc_xml(label)
                ));
            }
        }
        NodeKind::Vector {
            asset_key,
            size,
            color_token,
        } => {
            let col = color_css(doc, color_token.as_deref().unwrap_or("$color.text.primary"), "#0F172A",);
            let scale_v = (w.min(h) / 24.0).max(0.5);
            let tx = x + (w - 24.0 * scale_v) * 0.5;
            let ty = y + (h - 24.0 * scale_v) * 0.5;

            if let Some(icon) = resolve_icon(asset_key) {
                out.push_str(&format!(
                    r#"<g transform="translate({tx:.2} {ty:.2}) scale({scale_v:.3})" fill="none" stroke="{col}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#
                ));
                for p in icon.paths {
                    out.push_str(&format!(r#"<path d="{p}"/>"#));
                }
                out.push_str("</g>");
            } else if let Some(rig) = resolve_vector_rig(asset_key) {
                let parts_frame = frame.vector_parts.get(node_id);
                out.push_str(&format!(
                    r#"<g transform="translate({tx:.2} {ty:.2}) scale({scale_v:.3})">"#
                ));
                for part in rig.parts {
                    let pf = parts_frame.and_then(|vec| vec.iter().find(|p| p.part_id == part.part_id));
                    let pcol = color_css(doc, color_token.as_deref().unwrap_or(part.default_color_token), &col,);
                    let mut d = pf.map(|p| p.path_d.as_str()).unwrap_or(part.path_d).to_string();
                    let pop = pf.map(|p| p.opacity).unwrap_or(1.0);
                    let prot = pf.map(|p| p.rotate_deg).unwrap_or(0.0);
                    let psc = pf.map(|p| p.scale).unwrap_or(1.0);
                    let ptx = pf.map(|p| p.translate_x).unwrap_or(0.0);
                    let pty = pf.map(|p| p.translate_y).unwrap_or(0.0);
                    let t0 = pf.map(|p| p.trim_start).unwrap_or(0.0);
                    let t1 = pf.map(|p| p.trim_end).unwrap_or(1.0);
                    if part.supports_trim && (t0 > 0.001 || t1 < 0.999) {
                        d = trim_svg_path(&d, t0, t1);
                    }
                    if d.is_empty() || pop <= 0.001 {
                        continue;
                    }
                    let px = part.pivot[0] * 24.0;
                    let py = part.pivot[1] * 24.0;
                    let fill_attr = if part.filled { pcol.as_str() } else { "none" };
                    let stroke_attr = if part.filled && part.stroke_width <= 0.1 {
                        "none"
                    } else {
                        pcol.as_str()
                    };
                    let len_hint = measure_svg_path_length(&d);
                    let _ = (size, len_hint);
                    out.push_str(&format!(
                        r#"<path d="{d}" opacity="{pop:.3}" fill="{fill_attr}" stroke="{stroke_attr}" stroke-width="{:.1}" stroke-linecap="round" stroke-linejoin="round" transform="translate({ptx:.2} {pty:.2}) translate({px:.2} {py:.2}) rotate({prot:.2}) scale({psc:.3}) translate({:.2} {:.2})"/>"#,
                        part.stroke_width, -px, -py
                    ));
                }
                out.push_str("</g>");
            }
        }
        NodeKind::BooleanGroup {
            fill_token,
            stroke_token,
            ..
        } => {
            if let Some(baked) = layout.baked_booleans.get(node_id) {
                if !baked.is_empty {
                    let fill = color_css(doc, fill_token, "#1D4ED8");
                    let stroke = stroke_token
                        .as_deref()
                        .map(|t| color_css(doc, t, "none"))
                        .unwrap_or_else(|| "none".to_string());
                    out.push_str(&format!(
                        r#"<g transform="translate({x:.2} {y:.2})"><path d="{}" fill="{fill}" stroke="{stroke}" stroke-width="1.5" fill-rule="evenodd"/></g>"#,
                        baked.svg_path
                    ));
                }
            }
        }
        NodeKind::ComponentInstance {
            component,
            variant,
            props,
            slots,
        } => {
            render_component_svg(
                doc,
                layout,
                frame,
                node_id,
                component,
                variant,
                props,
                slots,
                x,
                y,
                w,
                h,
                &tf,
                origin_x,
                origin_y,
                visited,
                out,
            );
        }
    }

    if clip_id.is_some() {
        out.push_str("</g>");
    }
    out.push_str("</g>\n");
}

#[allow(clippy::too_many_arguments)]
fn render_component_svg(
    doc: &DesignDocument,
    layout: &LayoutResult,
    frame: &EvaluatedFrame,
    node_id: &str,
    component: &str,
    variant: &str,
    props: &std::collections::BTreeMap<String, serde_json::Value>,
    slots: &std::collections::BTreeMap<String, Vec<String>>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    tf: &NodeFrameTransform,
    origin_x: f32,
    origin_y: f32,
    visited: &mut HashSet<String>,
    out: &mut String,
) {
    let text_pri = color_css(doc, "$color.text.primary", "#0F172A");
    let text_sec = color_css(doc, "$color.text.secondary", "#334155");
    let text_mut = color_css(doc, "$color.text.muted", "#475569");
    let border_def = color_css(doc, "$color.border.default", "#E2E8F0");
    let surface_card = color_css(doc, "$color.surface.card", "#FFFFFF");
    let surface_sub = color_css(doc, "$color.surface.subtle", "#F1F5F9");
    let brand_pri = color_css(doc, tf.override_background_token.as_deref().unwrap_or("$color.brand.primary"), "#1D4ED8",);

    match component {
        "Navbar" | "Sidebar" => {
            let brand = get_str_prop(props, "brandTitle").unwrap_or("Studio");
            let bx = if component == "Navbar" { x + 24.0 } else { x + 16.0 };
            let by = if component == "Navbar" { y + h * 0.5 + 5.5 } else { y + 36.0 };
            out.push_str(&format!(
                r#"<text x="{bx:.1}" y="{by:.1}" fill="{text_pri}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="16" font-weight="700">{}</text>"#,
                esc_xml(brand)
            ));
        }
        "Tabs" => {
            let items = get_str_array_prop(props, "items");
            let active = get_str_prop(props, "activeKey").unwrap_or("");
            let mut cur_x = x + 4.0;
            let measurer = TextMeasurer::global();
            out.push_str(&format!(
                r#"<line x1="{x:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{border_def}" stroke-width="1"/>"#,
                y + h,
                x + w,
                y + h
            ));
            for item in items {
                let tw = measurer.string_width(&item, 14.0, true);
                let tab_w = tw + 24.0;
                let is_active = item == active;
                if is_active {
                    if variant == "pill" {
                        let soft = color_css(doc, "$color.brand.soft", "#DBEAFE");
                        out.push_str(&format!(
                            r#"<rect x="{cur_x:.1}" y="{:.1}" width="{tab_w:.1}" height="{:.1}" rx="8" fill="{soft}"/>"#,
                            y + 4.0,
                            h - 8.0
                        ));
                    } else {
                        out.push_str(&format!(
                            r#"<rect x="{cur_x:.1}" y="{:.1}" width="{tab_w:.1}" height="2.5" fill="{brand_pri}"/>"#,
                            y + h - 2.5
                        ));
                    }
                }
                let tcol = if is_active {
                    color_css(doc, "$color.brand.text", &brand_pri)
                } else {
                    text_sec.clone()
                };
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{tcol}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="14" font-weight="{}" text-anchor="middle">{}</text>"#,
                    cur_x + tab_w * 0.5,
                    y + h * 0.5 + 4.5,
                    if is_active { 600 } else { 500 },
                    esc_xml(&item)
                ));
                cur_x += tab_w + 4.0;
            }
        }
        "Button" => {
            let btn_node = doc.nodes.get(node_id);
            let is_tactile = btn_node.and_then(|n| n.surface.shadow_token.as_deref()) == Some("$shadow.tactile");
            let is_dark_override = btn_node.and_then(|n| n.surface.background_token.as_deref()) == Some("$color.surface.inverse");
            let btn_rx = if get_str_prop(props, "size") == Some("lg") { h * 0.5 } else { 8.0 };
            let (bg, fg, stroke, lip_col) = if is_dark_override {
                ("#272727".to_string(), "#FFFFFF".to_string(), "none".to_string(), "#080808".to_string())
            } else {
                match variant {
                    "primary" => (brand_pri.clone(), color_css(doc, "$color.text.onBrand", "#FFFFFF"), "none".to_string(), "#991B1B".to_string()),
                    "danger" => (color_css(doc, "$color.status.danger", "#B91C1C"), color_css(doc, "$color.text.onBrand", "#FFFFFF"), "none".to_string(), "#7F1D1D".to_string()),
                    "secondary" => (
                        if is_tactile { "#F5F5F5".to_string() } else { surface_sub.clone() },
                        text_pri.clone(),
                        if is_tactile { "#E4E4E7".to_string() } else { border_def.clone() },
                        "#D4D4D8".to_string(),
                    ),
                    _ => ("none".to_string(), text_sec.clone(), "none".to_string(), "none".to_string()),
                }
            };
            if is_tactile && bg != "none" {
                let gid = format!("tac_{}", node_id.replace(['-', '.'], "_"));
                let hi_op = if variant == "secondary" && !is_dark_override { "0.80" } else { "0.26" };
                out.push_str(&format!(
                    r##"<defs><radialGradient id="{gid}_sheen" cx="30%" cy="0%" r="70%"><stop offset="0%" stop-color="#FFFFFF" stop-opacity="{hi_op}"/><stop offset="100%" stop-color="#FFFFFF" stop-opacity="0"/></radialGradient></defs>"##
                ));
                // 3px 3D bottom lip + drop shadow
                out.push_str(&format!(
                    r#"<rect x="{x:.1}" y="{:.1}" width="{w:.1}" height="{h:.1}" rx="{btn_rx:.1}" fill="{lip_col}" filter="url(#shadow_md)"/>"#,
                    y + 3.0
                ));
                // Main tactile cap
                out.push_str(&format!(
                    r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{btn_rx:.1}" fill="{bg}" stroke="{stroke}" stroke-width="1"/>"#
                ));
                // Top radial specular sheen
                out.push_str(&format!(
                    r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{btn_rx:.1}" fill="url(#{gid}_sheen)"/>"#
                ));
                // 1px bright top inner rim
                out.push_str(&format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="none" stroke="rgba(255,255,255,{hi_op})" stroke-width="1"/>"#,
                    x + 0.5, y + 0.5, (w - 1.0).max(1.0), (h - 1.0).max(1.0), (btn_rx - 0.5).max(0.0)
                ));
            } else {
                out.push_str(&format!(
                    r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{btn_rx:.1}" fill="{bg}" stroke="{stroke}" stroke-width="1"/>"#
                ));
            }
            let label = get_str_prop(props, "label").unwrap_or("Button");
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" fill="{fg}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="14" font-weight="600" text-anchor="middle">{}</text>"#,
                x + w * 0.5,
                y + h * 0.5 + 4.5,
                esc_xml(label)
            ));
        }
        "IconButton" => {
            let (bg, fg, stroke) = match variant {
                "primary" => (brand_pri.clone(), color_css(doc, "$color.text.onBrand", "#FFFFFF"), "none".to_string()),
                "danger" => (color_css(doc, "$color.status.danger", "#B91C1C"), color_css(doc, "$color.text.onBrand", "#FFFFFF"), "none".to_string()),
                "secondary" => (surface_sub.clone(), text_pri.clone(), border_def.clone()),
                _ => ("none".to_string(), text_pri.clone(), border_def.clone()),
            };
            out.push_str(&format!(
                r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="8" fill="{bg}" stroke="{stroke}" stroke-width="1"/>"#
            ));
            if let Some(icon_key) = get_str_prop(props, "icon") {
                if let Some(icon) = resolve_icon(icon_key) {
                    let ix = x + (w - 18.0) * 0.5;
                    let iy = y + (h - 18.0) * 0.5;
                    out.push_str(&format!(
                        r#"<g transform="translate({ix:.1} {iy:.1}) scale(0.75)" fill="none" stroke="{fg}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#
                    ));
                    for p in icon.paths {
                        out.push_str(&format!(r#"<path d="{p}"/>"#));
                    }
                    out.push_str("</g>");
                }
            }
        }
        "InputField" | "SelectField" => {
            let label = get_str_prop(props, "label").unwrap_or("Field");
            let val = get_str_prop(props, "value")
                .or_else(|| get_str_prop(props, "placeholder"))
                .unwrap_or("");
            let helper = get_str_prop(props, "helperText").unwrap_or("");
            let stroke = if variant == "error" {
                color_css(doc, "$color.status.danger", "#B91C1C")
            } else {
                border_def.clone()
            };
            out.push_str(&format!(
                r#"<text x="{x:.1}" y="{:.1}" fill="{text_pri}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="13" font-weight="600">{}</text>"#,
                y + 13.0,
                esc_xml(label)
            ));
            let box_y = y + 24.0;
            out.push_str(&format!(
                r#"<rect x="{x:.1}" y="{box_y:.1}" width="{w:.1}" height="40" rx="8" fill="{surface_card}" stroke="{stroke}" stroke-width="1.2"/>"#
            ));
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" fill="{text_sec}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="13">{}</text>"#,
                x + 12.0,
                box_y + 24.0,
                esc_xml(val)
            ));
            if !helper.is_empty() {
                out.push_str(&format!(
                    r#"<text x="{x:.1}" y="{:.1}" fill="{text_mut}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="12">{}</text>"#,
                    box_y + 56.0,
                    esc_xml(helper)
                ));
            }
        }
        "ToggleControl" => {
            let checked = get_bool_prop(props, "checked").unwrap_or(false);
            let label = get_str_prop(props, "label").unwrap_or("Option");
            let desc = get_str_prop(props, "description").unwrap_or("");
            let track_col = if checked { brand_pri.clone() } else { border_def.clone() };
            out.push_str(&format!(
                r#"<rect x="{x:.1}" y="{:.1}" width="40" height="22" rx="11" fill="{track_col}"/>"#,
                y + 2.0
            ));
            let knob_x = if checked { x + 21.0 } else { x + 3.0 };
            out.push_str(&format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="8" fill="#FFFFFF"/>"##,
                knob_x + 8.0,
                y + 13.0
            ));
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" fill="{text_pri}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="14" font-weight="600">{}</text>"#,
                x + 52.0,
                y + 17.0,
                esc_xml(label)
            ));
            if !desc.is_empty() {
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{text_mut}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="12">{}</text>"#,
                    x + 52.0,
                    y + 35.0,
                    esc_xml(desc)
                ));
            }
        }
        "Card" => {
            let title = get_str_prop(props, "title");
            let subtitle = get_str_prop(props, "subtitle");
            if let Some(t) = title {
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{text_pri}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="17" font-weight="700">{}</text>"#,
                    x + 20.0,
                    y + 36.0,
                    esc_xml(t)
                ));
            }
            if let Some(sub) = subtitle {
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{text_mut}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="13">{}</text>"#,
                    x + 20.0,
                    y + 56.0,
                    esc_xml(sub)
                ));
            }
        }
        "StatCard" => {
            let label = get_str_prop(props, "label").unwrap_or("Metric");
            let val = get_str_prop(props, "value").unwrap_or("0");
            let delta = get_str_prop(props, "delta").unwrap_or("");
            let trend = get_str_prop(props, "deltaTrend").unwrap_or("flat");
            let delta_col = match trend {
                "up" => color_css(doc, "$color.status.successText", "#065F46"),
                "down" => color_css(doc, "$color.status.dangerText", "#991B1B"),
                _ => text_mut.clone(),
            };
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" fill="{text_mut}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="13" font-weight="500">{}</text>"#,
                x + 16.0,
                y + 30.0,
                esc_xml(label)
            ));
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" fill="{text_pri}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="26" font-weight="700">{}</text>"#,
                x + 16.0,
                y + 68.0,
                esc_xml(val)
            ));
            if !delta.is_empty() {
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{delta_col}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="12" font-weight="600">{}</text>"#,
                    x + 16.0,
                    y + 92.0,
                    esc_xml(delta)
                ));
            }
        }
        "DataTable" => {
            let cols = get_str_array_prop(props, "columns");
            let rows: Vec<Vec<String>> = props
                .get("rows")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .map(|r| {
                            r.as_array()
                                .map(|c| c.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())
                                .unwrap_or_default()
                        })
                        .collect()
                })
                .unwrap_or_default();
            let toolbar_offset = if slots.get("toolbar").map(|v| !v.is_empty()).unwrap_or(false) {
                52.0
            } else {
                16.0
            };
            let table_x = x + 16.0;
            let table_w = (w - 32.0).max(60.0);
            let col_count = cols.len().max(1);
            let col_w = table_w / col_count as f32;
            let header_y = y + toolbar_offset;
            out.push_str(&format!(
                r#"<rect x="{table_x:.1}" y="{header_y:.1}" width="{table_w:.1}" height="38" rx="6" fill="{surface_sub}"/>"#
            ));
            for (ci, col) in cols.iter().enumerate() {
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{text_sec}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="12" font-weight="700">{}</text>"#,
                    table_x + 12.0 + (ci as f32) * col_w,
                    header_y + 23.0,
                    esc_xml(col)
                ));
            }
            for (ri, row) in rows.iter().enumerate() {
                let ry = header_y + 38.0 + (ri as f32) * 42.0;
                out.push_str(&format!(
                    r#"<line x1="{table_x:.1}" y1="{ry:.1}" x2="{:.1}" y2="{ry:.1}" stroke="{border_def}" stroke-width="1"/>"#,
                    table_x + table_w
                ));
                for (ci, cell) in row.iter().enumerate() {
                    out.push_str(&format!(
                        r#"<text x="{:.1}" y="{:.1}" fill="{text_pri}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="13">{}</text>"#,
                        table_x + 12.0 + (ci as f32) * col_w,
                        ry + 25.0,
                        esc_xml(cell)
                    ));
                }
            }
        }
        "ListItem" => {
            let title = get_str_prop(props, "title").unwrap_or("Item");
            let subtitle = get_str_prop(props, "subtitle").unwrap_or("");
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" fill="{text_pri}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="14" font-weight="600">{}</text>"#,
                x + 16.0,
                y + 24.0,
                esc_xml(title)
            ));
            if !subtitle.is_empty() {
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{text_mut}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="12">{}</text>"#,
                    x + 16.0,
                    y + 42.0,
                    esc_xml(subtitle)
                ));
            }
        }
        "Badge" => {
            let label = get_str_prop(props, "label").unwrap_or("Badge");
            let dot = get_bool_prop(props, "dot").unwrap_or(false);
            let (bg, fg) = match variant {
                "success" => (color_css(doc, "$color.status.successSoft", "#D1FAE5"), color_css(doc, "$color.status.successText", "#065F46")),
                "warning" => (color_css(doc, "$color.status.warningSoft", "#FEF3C7"), color_css(doc, "$color.status.warningText", "#92400E")),
                "danger" => (color_css(doc, "$color.status.dangerSoft", "#FEE2E2"), color_css(doc, "$color.status.dangerText", "#991B1B")),
                "info" => (color_css(doc, "$color.status.infoSoft", "#E0F2FE"), color_css(doc, "$color.status.infoText", "#075985")),
                _ => (surface_sub.clone(), text_sec.clone()),
            };
            out.push_str(&format!(
                r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{:.1}" fill="{bg}"/>"#,
                h * 0.5
            ));
            let text_x = if dot {
                out.push_str(&format!(
                    r#"<circle cx="{:.1}" cy="{:.1}" r="3.5" fill="{fg}"/>"#,
                    x + 10.0,
                    y + h * 0.5
                ));
                x + 18.0
            } else {
                x + 10.0
            };
            out.push_str(&format!(
                r#"<text x="{text_x:.1}" y="{:.1}" fill="{fg}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="12" font-weight="600">{}</text>"#,
                y + h * 0.5 + 4.0,
                esc_xml(label)
            ));
        }
        "AlertBanner" => {
            let title = get_str_prop(props, "title").unwrap_or("Alert");
            let desc = get_str_prop(props, "description").unwrap_or("");
            let (bg, stroke, fg) = match variant {
                "success" => (color_css(doc, "$color.status.successSoft", "#D1FAE5"), color_css(doc, "$color.status.success", "#047857"), color_css(doc, "$color.status.successText", "#065F46")),
                "warning" => (color_css(doc, "$color.status.warningSoft", "#FEF3C7"), color_css(doc, "$color.status.warning", "#B45309"), color_css(doc, "$color.status.warningText", "#92400E")),
                "danger" => (color_css(doc, "$color.status.dangerSoft", "#FEE2E2"), color_css(doc, "$color.status.danger", "#B91C1C"), color_css(doc, "$color.status.dangerText", "#991B1B")),
                _ => (color_css(doc, "$color.status.infoSoft", "#E0F2FE"), color_css(doc, "$color.status.info", "#0369A1"), color_css(doc, "$color.status.infoText", "#075985")),
            };
            out.push_str(&format!(
                r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="10" fill="{bg}" stroke="{stroke}" stroke-width="1"/>"#
            ));
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" fill="{fg}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="14" font-weight="700">{}</text>"#,
                x + 16.0,
                y + 26.0,
                esc_xml(title)
            ));
            if !desc.is_empty() {
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{fg}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="13">{}</text>"#,
                    x + 16.0,
                    y + 45.0,
                    esc_xml(desc)
                ));
            }
        }
        "ModalDialog" => {
            let title = get_str_prop(props, "title").unwrap_or("Dialog");
            let desc = get_str_prop(props, "description").unwrap_or("");
            out.push_str(&format!(
                r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="14" fill="{surface_card}" stroke="{border_def}" stroke-width="1" filter="url(#shadow_lg)"/>"#
            ));
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" fill="{text_pri}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="18" font-weight="700">{}</text>"#,
                x + 24.0,
                y + 38.0,
                esc_xml(title)
            ));
            if !desc.is_empty() {
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" fill="{text_mut}" font-family="Liberation Sans, Noto Sans CJK SC, DejaVu Sans, sans-serif" font-size="13">{}</text>"#,
                    x + 24.0,
                    y + 60.0,
                    esc_xml(desc)
                ));
            }
        }
        _ => {
            if let (Some(plugin), Some(node)) = (
                codesign_ir::get_component_plugin(component),
                doc.nodes.get(node_id),
            ) {
                let expanded = plugin.expand_to_primitives(node, doc);
                let mut exp_doc = doc.clone();
                exp_doc.nodes.extend(expanded.nodes);
                render_node_svg(&exp_doc, layout, frame, &expanded.root_id, origin_x, origin_y, visited, out);
                return;
            }
        }
    }

    // Render all slot children in order
    for slot_children in slots.values() {
        for cid in slot_children {
            render_node_svg(doc, layout, frame, cid, origin_x, origin_y, visited, out);
        }
    }
}
