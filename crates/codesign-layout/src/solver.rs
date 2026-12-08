use crate::text_measure::{TextLayoutMetrics, TextMeasurer};
use codesign_geometry::{bake_boolean_group, expand_paint_bounds, BakedBooleanPath, RectBox};
use codesign_ir::{
    get_str_array_prop, get_str_prop, resolve_space_token, resolve_typography_token, AlignItems,
    DesignDocument, DesignNode, FlexDirection, JustifyContent, LayoutMode, LayoutStyle, MediaKind,
    NodeKind, OverflowBehavior, OverlayAnchor, SizingConstraint,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use taffy::prelude::*;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComputedBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub paint_bounds: RectBox,
    pub screen_id: String,
    pub parent_id: Option<String>,
    pub depth: usize,
}

impl ComputedBox {
    pub fn as_rect(&self) -> RectBox {
        RectBox::new(self.x, self.y, self.width, self.height)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentLayoutDetail {
    pub component: String,
    pub variant: String,
    pub primary_text_metrics: Option<TextLayoutMetrics>,
    pub interactive: bool,
    pub header_height: f32,
    pub footer_height: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutResult {
    pub boxes: BTreeMap<String, ComputedBox>,
    pub text_metrics: BTreeMap<String, TextLayoutMetrics>,
    pub component_details: BTreeMap<String, ComponentLayoutDetail>,
    pub baked_booleans: BTreeMap<String, BakedBooleanPath>,
    pub screen_bounds: BTreeMap<String, RectBox>,
}

#[derive(Debug, Clone)]
enum MeasureKind {
    Text {
        content: String,
        font_size: f32,
        bold: bool,
        line_height: f32,
        max_lines: Option<u32>,
        pad_x: f32,
    },
    ComponentLeaf {
        _node_id: String,
        component: String,
        variant: String,
        props: BTreeMap<String, serde_json::Value>,
        fixed_width: Option<f32>,
        fixed_height: Option<f32>,
    },
    ComponentHeader {
        title: String,
        subtitle: Option<String>,
        min_height: f32,
        pad_x: f32,
        pad_y: f32,
    },
    DataTableBody {
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
        compact: bool,
    },
    Media {
        default_w: f32,
        ratio: f32,
    },
    FixedLeaf {
        w: f32,
        h: f32,
    },
}

#[derive(Debug, Clone)]
struct NodeBuildRecord {
    taffy_id: NodeId,
    ir_node_id: Option<String>,
    parent_ir_id: Option<String>,
    depth: usize,
    _is_overlay: bool,
    children: Vec<NodeBuildRecord>,
}

pub fn solve_layout(doc: &DesignDocument) -> LayoutResult {
    let mut result = LayoutResult::default();
    let measurer = TextMeasurer::global();

    // Bake all BooleanGroup nodes upfront
    for (id, node) in &doc.nodes {
        if let NodeKind::BooleanGroup { op, shapes, .. } = &node.kind {
            let baked = bake_boolean_group(*op, shapes);
            result.baked_booleans.insert(id.clone(), baked);
        }
    }

    let mut screen_y_offset = 0.0f32;
    for screen_id in &doc.root_screen_ids {
        let Some(screen_node) = doc.nodes.get(screen_id) else {
            continue;
        };
        let NodeKind::Screen {
            width: screen_width,
            min_height,
            ..
        } = screen_node.kind
        else {
            continue;
        };

        let mut tree: TaffyTree<MeasureKind> = TaffyTree::new();
        let mut ir_to_taffy: HashMap<String, NodeId> = HashMap::new();
        let mut comp_details: HashMap<String, ComponentLayoutDetail> = HashMap::new();

        let root_rec = build_taffy_node(
            doc,
            screen_id,
            None,
            0,
            &mut tree,
            &result.baked_booleans,
            &mut ir_to_taffy,
            &mut comp_details,
        );

        let Some(root_rec) = root_rec else {
            continue;
        };

        let avail = Size {
            width: AvailableSpace::Definite(screen_width),
            height: AvailableSpace::MaxContent,
        };

        let _ = tree.compute_layout_with_measure(
            root_rec.taffy_id,
            avail,
            |known, available, _nid, ctx, _style| {
                measure_taffy_leaf(measurer, known, available, ctx)
            },
        );

        // Extract absolute coordinates via recursive traversal
        collect_boxes(
            doc,
            &tree,
            &root_rec,
            0.0,
            screen_y_offset,
            screen_id,
            &mut result,
        );

        // Post-pass overlay anchor positioning relative to parent ComputedBox
        reposition_overlays(doc, screen_id, &mut result);

        // Post-pass exact text & component metrics at resolved box sizes
        finalize_metrics(doc, measurer, screen_id, &comp_details, &mut result);

        if let Some(sb) = result.boxes.get(screen_id) {
            let final_h = sb.height.max(min_height);
            let mut sb_clone = sb.clone();
            sb_clone.height = final_h;
            sb_clone.paint_bounds = expand_paint_bounds(sb_clone.as_rect(), &screen_node.surface, doc.theme);
            result.screen_bounds.insert(screen_id.clone(), sb_clone.as_rect());
            result.boxes.insert(screen_id.clone(), sb_clone);
            screen_y_offset += final_h + 120.0;
        }
    }

    result
}

fn measure_taffy_leaf(
    measurer: &TextMeasurer,
    known: Size<Option<f32>>,
    available: Size<AvailableSpace>,
    ctx: Option<&mut MeasureKind>,
) -> Size<f32> {
    let Some(ctx) = ctx else {
        return Size {
            width: known.width.unwrap_or(0.0),
            height: known.height.unwrap_or(0.0),
        };
    };

    let avail_w = known.width.or(match available.width {
        AvailableSpace::Definite(w) => Some(w),
        AvailableSpace::MinContent => Some(1.0),
        AvailableSpace::MaxContent => None,
    });

    match ctx {
        MeasureKind::Text {
            content,
            font_size,
            bold,
            line_height,
            max_lines,
            pad_x,
        } => {
            let text_w = known.width.map(|w| (w - *pad_x).max(8.0)).or(avail_w);
            let m = measurer.measure_text(content, *font_size, *bold, *line_height, text_w, *max_lines);
            Size {
                width: known.width.unwrap_or(m.width),
                height: known.height.unwrap_or(m.height),
            }
        }
        MeasureKind::ComponentLeaf {
            component,
            variant,
            props,
            fixed_width,
            fixed_height,
            ..
        } => {
            let sz = measure_component_leaf(measurer, component, variant, props, *fixed_width, *fixed_height, avail_w);
            Size {
                width: known.width.unwrap_or(sz.width),
                height: known.height.unwrap_or(sz.height),
            }
        }
        MeasureKind::ComponentHeader {
            title,
            subtitle,
            min_height,
            pad_x,
            pad_y,
        } => {
            let inner_w = avail_w.map(|w| (w - *pad_x * 2.0).max(40.0));
            let t_m = measurer.measure_text(title, 17.0, true, 24.0, inner_w, None);
            let mut h = t_m.height + *pad_y * 2.0;
            let mut w = t_m.width + *pad_x * 2.0;
            if let Some(sub) = subtitle {
                if !sub.is_empty() {
                    let s_m = measurer.measure_text(sub, 14.0, false, 20.0, inner_w, None);
                    h += s_m.height + 4.0;
                    w = w.max(s_m.width + *pad_x * 2.0);
                }
            }
            Size {
                width: known.width.unwrap_or(w.max(120.0)),
                height: known.height.unwrap_or(h.max(*min_height)),
            }
        }
        MeasureKind::DataTableBody {
            columns,
            rows,
            compact,
        } => {
            let col_count = columns.len().max(1);
            let row_h = if *compact { 36.0 } else { 44.0 };
            let header_h = if *compact { 38.0 } else { 44.0 };
            let natural_w = (col_count as f32) * 140.0;
            let h = header_h + (rows.len().max(1) as f32) * row_h;
            Size {
                width: known.width.unwrap_or(avail_w.unwrap_or(natural_w).max(280.0)),
                height: known.height.unwrap_or(h),
            }
        }
        MeasureKind::Media { default_w, ratio } => {
            let w = known.width.unwrap_or_else(|| avail_w.map(|a| a.min(*default_w)).unwrap_or(*default_w));
            let h = known.height.unwrap_or((w / (*ratio).max(0.1)).max(24.0));
            Size { width: w, height: h }
        }
        MeasureKind::FixedLeaf { w, h } => Size {
            width: known.width.unwrap_or(*w),
            height: known.height.unwrap_or(*h),
        },
    }
}

fn measure_component_leaf(
    measurer: &TextMeasurer,
    component: &str,
    _variant: &str,
    props: &BTreeMap<String, serde_json::Value>,
    fixed_width: Option<f32>,
    fixed_height: Option<f32>,
    avail_w: Option<f32>,
) -> Size<f32> {
    let effective_w = fixed_width.or(avail_w);
    match component {
        "Button" => {
            let size = get_str_prop(props, "size").unwrap_or("md");
            let (pad_x, min_h, font_sz, lh) = match size {
                "sm" => (12.0, 32.0, 13.0, 18.0),
                "lg" => (20.0, 46.0, 15.0, 22.0),
                _ => (16.0, 40.0, 14.0, 20.0),
            };
            let has_icon = get_str_prop(props, "icon").map(|s| !s.is_empty()).unwrap_or(false);
            let icon_extra = if has_icon { 24.0 } else { 0.0 };
            let label = get_str_prop(props, "label").unwrap_or("Button");
            let text_max = effective_w.map(|w| (w - pad_x * 2.0 - icon_extra).max(16.0));
            let tm = measurer.measure_text(label, font_sz, true, lh, text_max, None);
            let w = fixed_width.unwrap_or_else(|| (tm.natural_width + pad_x * 2.0 + icon_extra).max(64.0));
            let h = fixed_height.unwrap_or_else(|| (tm.height + 16.0).max(min_h));
            Size { width: w, height: h }
        }
        "IconButton" => {
            let size = get_str_prop(props, "size").unwrap_or("md");
            let dim = match size {
                "sm" => 32.0,
                "lg" => 48.0,
                _ => 40.0,
            };
            Size {
                width: fixed_width.unwrap_or(dim),
                height: fixed_height.unwrap_or(dim),
            }
        }
        "Badge" => {
            let label = get_str_prop(props, "label").unwrap_or("Badge");
            let dot = props.get("dot").and_then(|v| v.as_bool()).unwrap_or(false);
            let dot_w = if dot { 12.0 } else { 0.0 };
            let text_max = effective_w.map(|w| (w - 16.0 - dot_w).max(16.0));
            let tm = measurer.measure_text(label, 12.0, true, 16.0, text_max, None);
            Size {
                width: fixed_width.unwrap_or((tm.natural_width + 18.0 + dot_w).max(40.0)),
                height: fixed_height.unwrap_or((tm.height + 6.0).max(24.0)),
            }
        }
        "Tabs" => {
            let items = get_str_array_prop(props, "items");
            let size = get_str_prop(props, "size").unwrap_or("md");
            let h = if size == "sm" { 36.0 } else { 42.0 };
            let mut total_w = 8.0f32;
            for item in &items {
                total_w += measurer.string_width(item, 14.0, true) + 28.0;
            }
            Size {
                width: fixed_width.unwrap_or(total_w.max(160.0)),
                height: fixed_height.unwrap_or(h),
            }
        }
        "InputField" | "SelectField" => {
            let label = get_str_prop(props, "label").unwrap_or("Label");
            let helper = get_str_prop(props, "helperText").unwrap_or("");
            let w = fixed_width.unwrap_or_else(|| avail_w.unwrap_or(280.0).max(180.0));
            let label_m = measurer.measure_text(label, 13.0, true, 18.0, Some(w), None);
            let mut h = label_m.height + 6.0 + 40.0;
            if !helper.is_empty() {
                let hm = measurer.measure_text(helper, 12.0, false, 16.0, Some(w), None);
                h += 4.0 + hm.height;
            }
            Size {
                width: w,
                height: fixed_height.unwrap_or(h),
            }
        }
        "ToggleControl" => {
            let label = get_str_prop(props, "label").unwrap_or("Toggle");
            let desc = get_str_prop(props, "description").unwrap_or("");
            let w = fixed_width.unwrap_or_else(|| avail_w.unwrap_or(280.0).max(160.0));
            let text_w = (w - 52.0).max(60.0);
            let lm = measurer.measure_text(label, 14.0, true, 20.0, Some(text_w), None);
            let mut h = lm.height.max(24.0);
            if !desc.is_empty() {
                let dm = measurer.measure_text(desc, 12.0, false, 16.0, Some(text_w), None);
                h += 2.0 + dm.height;
            }
            Size {
                width: w,
                height: fixed_height.unwrap_or(h.max(28.0) + 4.0),
            }
        }
        "StatCard" => {
            let label = get_str_prop(props, "label").unwrap_or("Metric");
            let value = get_str_prop(props, "value").unwrap_or("0");
            let w = fixed_width.unwrap_or_else(|| avail_w.unwrap_or(240.0).max(160.0));
            let inner = (w - 32.0).max(60.0);
            let lm = measurer.measure_text(label, 13.0, false, 18.0, Some(inner), None);
            let vm = measurer.measure_text(value, 28.0, true, 36.0, Some(inner), None);
            let h = 16.0 + lm.height + 8.0 + vm.height + 8.0 + 20.0 + 16.0;
            Size {
                width: w,
                height: fixed_height.unwrap_or(h.max(108.0)),
            }
        }
        _ => Size {
            width: fixed_width.unwrap_or(200.0),
            height: fixed_height.unwrap_or(44.0),
        },
    }
}

fn pad_px(tok: &str) -> f32 {
    resolve_space_token(tok).unwrap_or(0.0)
}

fn layout_to_taffy_style(layout: &LayoutStyle, is_screen: bool, screen_width: f32) -> Style {
    let mut style = Style::default();

    if is_screen {
        style.display = Display::Flex;
        style.flex_direction = match layout.direction {
            FlexDirection::Row => taffy::FlexDirection::Row,
            FlexDirection::Column => taffy::FlexDirection::Column,
        };
        style.size.width = Dimension::Length(screen_width);
        style.size.height = match layout.height {
            SizingConstraint::Fixed(h) => Dimension::Length(h),
            _ => Dimension::Auto,
        };
    } else {
        match layout.mode {
            LayoutMode::Flex => {
                style.display = Display::Flex;
                style.flex_direction = match layout.direction {
                    FlexDirection::Row => taffy::FlexDirection::Row,
                    FlexDirection::Column => taffy::FlexDirection::Column,
                };
                style.flex_wrap = if layout.wrap {
                    FlexWrap::Wrap
                } else {
                    FlexWrap::NoWrap
                };
            }
            LayoutMode::Grid => {
                style.display = Display::Grid;
                let cols = layout.grid_columns.unwrap_or(2).max(1) as u16;
                style.grid_template_columns = evenly_sized_tracks(cols);
            }
        }
        style.size.width = match layout.width {
            SizingConstraint::Fixed(w) => Dimension::Length(w),
            SizingConstraint::Fill => Dimension::Percent(1.0),
            SizingConstraint::Hug => Dimension::Auto,
        };
        style.size.height = match layout.height {
            SizingConstraint::Fixed(h) => Dimension::Length(h),
            SizingConstraint::Fill => Dimension::Percent(1.0),
            SizingConstraint::Hug => Dimension::Auto,
        };
    }

    if let Some(mw) = layout.min_width {
        style.min_size.width = Dimension::Length(mw);
    }
    if let Some(mw) = layout.max_width {
        style.max_size.width = Dimension::Length(mw);
    }
    if let Some(mh) = layout.min_height {
        style.min_size.height = Dimension::Length(mh);
    }
    if let Some(mh) = layout.max_height {
        style.max_size.height = Dimension::Length(mh);
    }

    let gap = pad_px(&layout.gap_token);
    style.gap = Size {
        width: LengthPercentage::Length(gap),
        height: LengthPercentage::Length(gap),
    };
    style.padding = Rect {
        top: LengthPercentage::Length(pad_px(&layout.padding.top)),
        right: LengthPercentage::Length(pad_px(&layout.padding.right)),
        bottom: LengthPercentage::Length(pad_px(&layout.padding.bottom)),
        left: LengthPercentage::Length(pad_px(&layout.padding.left)),
    };

    style.align_items = Some(match layout.align_items {
        AlignItems::Start => taffy::AlignItems::FlexStart,
        AlignItems::Center => taffy::AlignItems::Center,
        AlignItems::End => taffy::AlignItems::FlexEnd,
        AlignItems::Stretch => taffy::AlignItems::Stretch,
    });
    style.justify_content = Some(match layout.justify_content {
        JustifyContent::Start => taffy::JustifyContent::FlexStart,
        JustifyContent::Center => taffy::JustifyContent::Center,
        JustifyContent::End => taffy::JustifyContent::FlexEnd,
        JustifyContent::SpaceBetween => taffy::JustifyContent::SpaceBetween,
    });

    if layout.overflow == OverflowBehavior::Clip || layout.overflow == OverflowBehavior::Scroll {
        style.overflow = taffy::Point {
            x: taffy::Overflow::Hidden,
            y: taffy::Overflow::Hidden,
        };
    }
    if layout.overlay.is_some() {
        style.position = Position::Absolute;
    }

    style
}

fn apply_flex_fill_hint(style: &mut Style, child: &DesignNode, parent_layout: Option<&LayoutStyle>) {
    if let Some(pl) = parent_layout {
        if pl.mode == LayoutMode::Flex {
            match pl.direction {
                FlexDirection::Row => {
                    if matches!(child.layout.width, SizingConstraint::Fill) {
                        style.flex_grow = 1.0;
                        style.flex_shrink = 1.0;
                        style.size.width = Dimension::Auto;
                        if style.min_size.width == Dimension::Auto {
                            style.min_size.width = Dimension::Length(0.0);
                        }
                    }
                }
                FlexDirection::Column => {
                    if matches!(child.layout.height, SizingConstraint::Fill) {
                        style.flex_grow = 1.0;
                        style.flex_shrink = 1.0;
                        style.size.height = Dimension::Auto;
                    }
                    if matches!(child.layout.width, SizingConstraint::Fill) {
                        style.align_self = Some(AlignSelf::Stretch);
                        style.size.width = Dimension::Percent(1.0);
                    }
                }
            }
        }
    }
}

fn build_taffy_node(
    doc: &DesignDocument,
    node_id: &str,
    parent_layout: Option<&LayoutStyle>,
    depth: usize,
    tree: &mut TaffyTree<MeasureKind>,
    baked_booleans: &BTreeMap<String, BakedBooleanPath>,
    ir_to_taffy: &mut HashMap<String, NodeId>,
    comp_details: &mut HashMap<String, ComponentLayoutDetail>,
) -> Option<NodeBuildRecord> {
    build_taffy_node_inner(
        doc,
        node_id,
        None,
        parent_layout,
        depth,
        tree,
        baked_booleans,
        ir_to_taffy,
        comp_details,
    )
}

fn build_taffy_node_inner(
    doc: &DesignDocument,
    node_id: &str,
    parent_ir_id: Option<String>,
    parent_layout: Option<&LayoutStyle>,
    depth: usize,
    tree: &mut TaffyTree<MeasureKind>,
    baked_booleans: &BTreeMap<String, BakedBooleanPath>,
    ir_to_taffy: &mut HashMap<String, NodeId>,
    comp_details: &mut HashMap<String, ComponentLayoutDetail>,
) -> Option<NodeBuildRecord> {
    let node = doc.nodes.get(node_id)?;
    let _is_overlay = node.layout.overlay.is_some();

    match &node.kind {
        NodeKind::Screen { width, children, .. } => {
            let style = layout_to_taffy_style(&node.layout, true, *width);
            let mut child_recs = Vec::new();
            let mut child_ids = Vec::new();
            for cid in children {
                if let Some(crec) = build_taffy_node_inner(
                    doc,
                    cid,
                    Some(node.id.clone()),
                    Some(&node.layout),
                    depth + 1,
                    tree,
                    baked_booleans,
                    ir_to_taffy,
                    comp_details,
                ) {
                    child_ids.push(crec.taffy_id);
                    child_recs.push(crec);
                }
            }
            let tid = tree.new_with_children(style, &child_ids).ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay,
                children: child_recs,
            })
        }
        NodeKind::Container { children } => {
            let mut style = layout_to_taffy_style(&node.layout, false, 0.0);
            apply_flex_fill_hint(&mut style, node, parent_layout);
            let mut child_recs = Vec::new();
            let mut child_ids = Vec::new();
            for cid in children {
                if let Some(crec) = build_taffy_node_inner(
                    doc,
                    cid,
                    Some(node.id.clone()),
                    Some(&node.layout),
                    depth + 1,
                    tree,
                    baked_booleans,
                    ir_to_taffy,
                    comp_details,
                ) {
                    child_ids.push(crec.taffy_id);
                    child_recs.push(crec);
                }
            }
            let tid = tree.new_with_children(style, &child_ids).ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay,
                children: child_recs,
            })
        }
        NodeKind::Text {
            content,
            typography_token,
            max_lines,
            ..
        } => {
            let mut style = layout_to_taffy_style(&node.layout, false, 0.0);
            apply_flex_fill_hint(&mut style, node, parent_layout);
            let spec = resolve_typography_token(typography_token);
            let font_size = spec.map(|s| s.font_size).unwrap_or(14.0);
            let line_height = spec.map(|s| s.line_height).unwrap_or(20.0);
            let bold = spec.map(|s| s.font_weight >= 600).unwrap_or(false);
            let pad_x = pad_px(&node.layout.padding.left) + pad_px(&node.layout.padding.right);
            let tid = tree
                .new_leaf_with_context(
                    style,
                    MeasureKind::Text {
                        content: content.clone(),
                        font_size,
                        bold,
                        line_height,
                        max_lines: *max_lines,
                        pad_x,
                    },
                )
                .ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay,
                children: vec![],
            })
        }
        NodeKind::Media {
            media_kind,
            aspect_ratio,
            ..
        } => {
            let mut style = layout_to_taffy_style(&node.layout, false, 0.0);
            apply_flex_fill_hint(&mut style, node, parent_layout);
            let ratio = aspect_ratio.ratio();
            style.aspect_ratio = Some(ratio);
            let default_w = match media_kind {
                MediaKind::Avatar => 40.0,
                MediaKind::Image => 240.0,
            };
            let tid = tree
                .new_leaf_with_context(style, MeasureKind::Media { default_w, ratio })
                .ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay,
                children: vec![],
            })
        }
        NodeKind::Vector { size, .. } => {
            let mut style = layout_to_taffy_style(&node.layout, false, 0.0);
            let s = match node.layout.width {
                SizingConstraint::Fixed(w) => w,
                _ => *size,
            };
            style.size = Size {
                width: Dimension::Length(s),
                height: Dimension::Length(s),
            };
            style.flex_shrink = 0.0;
            let tid = tree
                .new_leaf_with_context(style, MeasureKind::FixedLeaf { w: s, h: s })
                .ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay,
                children: vec![],
            })
        }
        NodeKind::BooleanGroup { width, height, .. } => {
            let mut style = layout_to_taffy_style(&node.layout, false, 0.0);
            let baked = baked_booleans.get(&node.id);
            let bw = baked.map(|b| b.bounds.right().max(32.0)).unwrap_or(48.0);
            let bh = baked.map(|b| b.bounds.bottom().max(32.0)).unwrap_or(48.0);
            let w = if *width > 1.0 {
                *width
            } else if let SizingConstraint::Fixed(fw) = node.layout.width {
                fw
            } else {
                bw
            };
            let h = if *height > 1.0 {
                *height
            } else if let SizingConstraint::Fixed(fh) = node.layout.height {
                fh
            } else {
                bh
            };
            style.size = Size {
                width: Dimension::Length(w),
                height: Dimension::Length(h),
            };
            style.flex_shrink = 0.0;
            let tid = tree
                .new_leaf_with_context(style, MeasureKind::FixedLeaf { w, h })
                .ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay,
                children: vec![],
            })
        }
        NodeKind::ComponentInstance {
            component,
            variant,
            props,
            slots,
        } => {
            build_component_taffy(
                doc,
                node,
                parent_ir_id,
                parent_layout,
                depth,
                component,
                variant,
                props,
                slots,
                tree,
                baked_booleans,
                ir_to_taffy,
                comp_details,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_slot_children(
    doc: &DesignDocument,
    node_id: &str,
    slots: &BTreeMap<String, Vec<String>>,
    slot_name: &str,
    slot_layout: &LayoutStyle,
    depth: usize,
    tree: &mut TaffyTree<MeasureKind>,
    baked_booleans: &BTreeMap<String, BakedBooleanPath>,
    ir_to_taffy: &mut HashMap<String, NodeId>,
    comp_details: &mut HashMap<String, ComponentLayoutDetail>,
) -> (Vec<NodeId>, Vec<NodeBuildRecord>) {
    let mut tids = Vec::new();
    let mut recs = Vec::new();
    if let Some(children) = slots.get(slot_name) {
        for cid in children {
            if let Some(rec) = build_taffy_node_inner(
                doc,
                cid,
                Some(node_id.to_string()),
                Some(slot_layout),
                depth + 1,
                tree,
                baked_booleans,
                ir_to_taffy,
                comp_details,
            ) {
                tids.push(rec.taffy_id);
                recs.push(rec);
            }
        }
    }
    (tids, recs)
}

#[allow(clippy::too_many_arguments)]
fn build_component_taffy(
    doc: &DesignDocument,
    node: &DesignNode,
    parent_ir_id: Option<String>,
    parent_layout: Option<&LayoutStyle>,
    depth: usize,
    component: &str,
    variant: &str,
    props: &BTreeMap<String, serde_json::Value>,
    slots: &BTreeMap<String, Vec<String>>,
    tree: &mut TaffyTree<MeasureKind>,
    baked_booleans: &BTreeMap<String, BakedBooleanPath>,
    ir_to_taffy: &mut HashMap<String, NodeId>,
    comp_details: &mut HashMap<String, ComponentLayoutDetail>,
) -> Option<NodeBuildRecord> {
    let interactive = codesign_ir::component_is_interactive(component, variant);
    comp_details.insert(
        node.id.clone(),
        ComponentLayoutDetail {
            component: component.to_string(),
            variant: variant.to_string(),
            primary_text_metrics: None,
            interactive,
            header_height: 0.0,
            footer_height: 0.0,
        },
    );

    let mut style = layout_to_taffy_style(&node.layout, false, 0.0);
    apply_flex_fill_hint(&mut style, node, parent_layout);

    let fixed_w = match node.layout.width {
        SizingConstraint::Fixed(w) => Some(w),
        _ => None,
    };
    let fixed_h = match node.layout.height {
        SizingConstraint::Fixed(h) => Some(h),
        _ => None,
    };

    macro_rules! build_slot {
        ($slot_name:expr, $slot_layout:expr) => {
            build_slot_children(
                doc,
                &node.id,
                slots,
                $slot_name,
                $slot_layout,
                depth,
                tree,
                baked_booleans,
                ir_to_taffy,
                comp_details,
            )
        };
    }

    match component {
        "Navbar" => {
            style.display = Display::Flex;
            style.flex_direction = taffy::FlexDirection::Row;
            style.align_items = Some(taffy::AlignItems::Center);
            style.justify_content = Some(taffy::JustifyContent::SpaceBetween);
            style.size.width = fixed_w.map(Dimension::Length).unwrap_or(Dimension::Percent(1.0));
            style.min_size.height = Dimension::Length(64.0);
            style.padding = Rect {
                top: LengthPercentage::Length(12.0),
                right: LengthPercentage::Length(24.0),
                bottom: LengthPercentage::Length(12.0),
                left: LengthPercentage::Length(24.0),
            };
            style.gap = Size {
                width: LengthPercentage::Length(16.0),
                height: LengthPercentage::Length(12.0),
            };

            let brand = get_str_prop(props, "brandTitle").unwrap_or("Brand").to_string();
            let brand_leaf = tree
                .new_leaf_with_context(
                    Style {
                        flex_shrink: 0.0,
                        ..Default::default()
                    },
                    MeasureKind::Text {
                        content: brand,
                        font_size: 17.0,
                        bold: true,
                        line_height: 24.0,
                        max_lines: Some(1),
                        pad_x: 0.0,
                    },
                )
                .ok()?;

            let nav_layout = LayoutStyle {
                direction: FlexDirection::Row,
                gap_token: "$space.2".to_string(),
                align_items: AlignItems::Center,
                ..Default::default()
            };
            let (nav_tids, mut recs) = build_slot!("navItems", &nav_layout);
            let nav_group = tree
                .new_with_children(
                    Style {
                        display: Display::Flex,
                        flex_direction: taffy::FlexDirection::Row,
                        align_items: Some(taffy::AlignItems::Center),
                        gap: Size {
                            width: LengthPercentage::Length(8.0),
                            height: LengthPercentage::Length(8.0),
                        },
                        flex_wrap: FlexWrap::Wrap,
                        ..Default::default()
                    },
                    &nav_tids,
                )
                .ok()?;

            let (act_tids, act_recs) = build_slot!("actions", &nav_layout);
            recs.extend(act_recs);
            let act_group = tree
                .new_with_children(
                    Style {
                        display: Display::Flex,
                        flex_direction: taffy::FlexDirection::Row,
                        align_items: Some(taffy::AlignItems::Center),
                        gap: Size {
                            width: LengthPercentage::Length(8.0),
                            height: LengthPercentage::Length(8.0),
                        },
                        ..Default::default()
                    },
                    &act_tids,
                )
                .ok()?;

            let tid = tree
                .new_with_children(style, &[brand_leaf, nav_group, act_group])
                .ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            let nav_rec = NodeBuildRecord {
                taffy_id: nav_group,
                ir_node_id: None,
                parent_ir_id: Some(node.id.clone()),
                depth,
                _is_overlay: false,
                children: recs.drain(..nav_tids.len()).collect(),
            };
            let act_rec = NodeBuildRecord {
                taffy_id: act_group,
                ir_node_id: None,
                parent_ir_id: Some(node.id.clone()),
                depth,
                _is_overlay: false,
                children: recs,
            };
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay: node.layout.overlay.is_some(),
                children: vec![nav_rec, act_rec],
            })
        }
        "Sidebar" => {
            let compact = variant == "compact";
            let w = fixed_w.unwrap_or(if compact { 200.0 } else { 256.0 });
            style.display = Display::Flex;
            style.flex_direction = taffy::FlexDirection::Column;
            style.justify_content = Some(taffy::JustifyContent::SpaceBetween);
            style.size.width = Dimension::Length(w);
            style.flex_shrink = 0.0;
            style.padding = Rect {
                top: LengthPercentage::Length(20.0),
                right: LengthPercentage::Length(16.0),
                bottom: LengthPercentage::Length(20.0),
                left: LengthPercentage::Length(16.0),
            };
            style.gap = Size {
                width: LengthPercentage::Length(12.0),
                height: LengthPercentage::Length(16.0),
            };

            let brand = get_str_prop(props, "brandTitle").unwrap_or("Workspace").to_string();
            let brand_leaf = tree
                .new_leaf_with_context(
                    Style::default(),
                    MeasureKind::Text {
                        content: brand,
                        font_size: 16.0,
                        bold: true,
                        line_height: 24.0,
                        max_lines: Some(1),
                        pad_x: 0.0,
                    },
                )
                .ok()?;

            let col_layout = LayoutStyle {
                direction: FlexDirection::Column,
                gap_token: "$space.2".to_string(),
                ..Default::default()
            };
            let (grp_tids, grp_recs) = build_slot!("groups", &col_layout);
            let grp_box = tree
                .new_with_children(
                    Style {
                        display: Display::Flex,
                        flex_direction: taffy::FlexDirection::Column,
                        flex_grow: 1.0,
                        gap: Size {
                            width: LengthPercentage::Length(8.0),
                            height: LengthPercentage::Length(8.0),
                        },
                        ..Default::default()
                    },
                    &grp_tids,
                )
                .ok()?;
            let (ftr_tids, ftr_recs) = build_slot!("footer", &col_layout);
            let ftr_box = tree
                .new_with_children(
                    Style {
                        display: Display::Flex,
                        flex_direction: taffy::FlexDirection::Column,
                        gap: Size {
                            width: LengthPercentage::Length(8.0),
                            height: LengthPercentage::Length(8.0),
                        },
                        ..Default::default()
                    },
                    &ftr_tids,
                )
                .ok()?;

            let tid = tree
                .new_with_children(style, &[brand_leaf, grp_box, ftr_box])
                .ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay: node.layout.overlay.is_some(),
                children: vec![
                    NodeBuildRecord {
                        taffy_id: grp_box,
                        ir_node_id: None,
                        parent_ir_id: Some(node.id.clone()),
                        depth,
                        _is_overlay: false,
                        children: grp_recs,
                    },
                    NodeBuildRecord {
                        taffy_id: ftr_box,
                        ir_node_id: None,
                        parent_ir_id: Some(node.id.clone()),
                        depth,
                        _is_overlay: false,
                        children: ftr_recs,
                    },
                ],
            })
        }
        "Card" => {
            let pad = match get_str_prop(props, "padding").unwrap_or("md") {
                "sm" => 14.0,
                "lg" => 24.0,
                _ => 20.0,
            };
            style.display = Display::Flex;
            style.flex_direction = taffy::FlexDirection::Column;
            style.padding = Rect {
                top: LengthPercentage::Length(pad),
                right: LengthPercentage::Length(pad),
                bottom: LengthPercentage::Length(pad),
                left: LengthPercentage::Length(pad),
            };
            style.gap = Size {
                width: LengthPercentage::Length(12.0),
                height: LengthPercentage::Length(14.0),
            };

            let mut card_children = Vec::new();
            let mut card_recs = Vec::new();

            let title = get_str_prop(props, "title");
            let subtitle = get_str_prop(props, "subtitle");
            let has_header_action = slots.get("headerAction").map(|v| !v.is_empty()).unwrap_or(false);
            if title.is_some() || subtitle.is_some() || has_header_action {
                let row_layout = LayoutStyle {
                    direction: FlexDirection::Row,
                    gap_token: "$space.2".to_string(),
                    ..Default::default()
                };
                let (act_tids, act_recs) = build_slot!("headerAction", &row_layout);
                let title_leaf = tree
                    .new_leaf_with_context(
                        Style {
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            min_size: Size {
                                width: Dimension::Length(0.0),
                                height: Dimension::Auto,
                            },
                            ..Default::default()
                        },
                        MeasureKind::ComponentHeader {
                            title: title.unwrap_or("").to_string(),
                            subtitle: subtitle.map(|s| s.to_string()),
                            min_height: 24.0,
                            pad_x: 0.0,
                            pad_y: 0.0,
                        },
                    )
                    .ok()?;
                let mut hdr_children = vec![title_leaf];
                hdr_children.extend(act_tids);
                let hdr_row = tree
                    .new_with_children(
                        Style {
                            display: Display::Flex,
                            flex_direction: taffy::FlexDirection::Row,
                            align_items: Some(taffy::AlignItems::Center),
                            justify_content: Some(taffy::JustifyContent::SpaceBetween),
                            gap: Size {
                                width: LengthPercentage::Length(12.0),
                                height: LengthPercentage::Length(8.0),
                            },
                            ..Default::default()
                        },
                        &hdr_children,
                    )
                    .ok()?;
                card_children.push(hdr_row);
                card_recs.push(NodeBuildRecord {
                    taffy_id: hdr_row,
                    ir_node_id: None,
                    parent_ir_id: Some(node.id.clone()),
                    depth,
                    _is_overlay: false,
                    children: act_recs,
                });
            }

            let body_layout = LayoutStyle {
                direction: FlexDirection::Column,
                gap_token: "$space.3".to_string(),
                ..Default::default()
            };
            let (body_tids, body_recs) = build_slot!("body", &body_layout);
            if !body_tids.is_empty() {
                let body_box = tree
                    .new_with_children(
                        Style {
                            display: Display::Flex,
                            flex_direction: taffy::FlexDirection::Column,
                            gap: Size {
                                width: LengthPercentage::Length(12.0),
                                height: LengthPercentage::Length(12.0),
                            },
                            flex_grow: 1.0,
                            ..Default::default()
                        },
                        &body_tids,
                    )
                    .ok()?;
                card_children.push(body_box);
                card_recs.push(NodeBuildRecord {
                    taffy_id: body_box,
                    ir_node_id: None,
                    parent_ir_id: Some(node.id.clone()),
                    depth,
                    _is_overlay: false,
                    children: body_recs,
                });
            }

            let ftr_layout = LayoutStyle {
                direction: FlexDirection::Row,
                gap_token: "$space.2".to_string(),
                ..Default::default()
            };
            let (ftr_tids, ftr_recs) = build_slot!("footer", &ftr_layout);
            if !ftr_tids.is_empty() {
                let ftr_box = tree
                    .new_with_children(
                        Style {
                            display: Display::Flex,
                            flex_direction: taffy::FlexDirection::Row,
                            justify_content: Some(taffy::JustifyContent::FlexEnd),
                            align_items: Some(taffy::AlignItems::Center),
                            gap: Size {
                                width: LengthPercentage::Length(8.0),
                                height: LengthPercentage::Length(8.0),
                            },
                            ..Default::default()
                        },
                        &ftr_tids,
                    )
                    .ok()?;
                card_children.push(ftr_box);
                card_recs.push(NodeBuildRecord {
                    taffy_id: ftr_box,
                    ir_node_id: None,
                    parent_ir_id: Some(node.id.clone()),
                    depth,
                    _is_overlay: false,
                    children: ftr_recs,
                });
            }

            let tid = tree.new_with_children(style, &card_children).ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay: node.layout.overlay.is_some(),
                children: card_recs,
            })
        }
        "DataTable" => {
            style.display = Display::Flex;
            style.flex_direction = taffy::FlexDirection::Column;
            style.gap = Size {
                width: LengthPercentage::Length(12.0),
                height: LengthPercentage::Length(12.0),
            };
            style.padding = Rect {
                top: LengthPercentage::Length(16.0),
                right: LengthPercentage::Length(16.0),
                bottom: LengthPercentage::Length(16.0),
                left: LengthPercentage::Length(16.0),
            };

            let mut dt_children = Vec::new();
            let mut dt_recs = Vec::new();
            let tb_layout = LayoutStyle {
                direction: FlexDirection::Row,
                gap_token: "$space.2".to_string(),
                ..Default::default()
            };
            let (tb_tids, tb_recs) = build_slot!("toolbar", &tb_layout);
            if !tb_tids.is_empty() {
                let tb_box = tree
                    .new_with_children(
                        Style {
                            display: Display::Flex,
                            flex_direction: taffy::FlexDirection::Row,
                            align_items: Some(taffy::AlignItems::Center),
                            justify_content: Some(taffy::JustifyContent::SpaceBetween),
                            gap: Size {
                                width: LengthPercentage::Length(8.0),
                                height: LengthPercentage::Length(8.0),
                            },
                            ..Default::default()
                        },
                        &tb_tids,
                    )
                    .ok()?;
                dt_children.push(tb_box);
                dt_recs.push(NodeBuildRecord {
                    taffy_id: tb_box,
                    ir_node_id: None,
                    parent_ir_id: Some(node.id.clone()),
                    depth,
                    _is_overlay: false,
                    children: tb_recs,
                });
            }

            let columns = get_str_array_prop(props, "columns");
            let rows: Vec<Vec<String>> = props
                .get("rows")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .map(|row| {
                            row.as_array()
                                .map(|cells| {
                                    cells
                                        .iter()
                                        .map(|c| c.as_str().unwrap_or("").to_string())
                                        .collect()
                                })
                                .unwrap_or_default()
                        })
                        .collect()
                })
                .unwrap_or_default();

            let body_leaf = tree
                .new_leaf_with_context(
                    Style::default(),
                    MeasureKind::DataTableBody {
                        columns,
                        rows,
                        compact: variant == "compact",
                    },
                )
                .ok()?;
            dt_children.push(body_leaf);

            let tid = tree.new_with_children(style, &dt_children).ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay: node.layout.overlay.is_some(),
                children: dt_recs,
            })
        }
        "ListItem" => {
            style.display = Display::Flex;
            style.flex_direction = taffy::FlexDirection::Row;
            style.align_items = Some(taffy::AlignItems::Center);
            style.justify_content = Some(taffy::JustifyContent::SpaceBetween);
            style.padding = Rect {
                top: LengthPercentage::Length(12.0),
                right: LengthPercentage::Length(16.0),
                bottom: LengthPercentage::Length(12.0),
                left: LengthPercentage::Length(16.0),
            };
            style.gap = Size {
                width: LengthPercentage::Length(12.0),
                height: LengthPercentage::Length(8.0),
            };
            style.min_size.height = Dimension::Length(56.0);

            let title = get_str_prop(props, "title").unwrap_or("Item").to_string();
            let subtitle = get_str_prop(props, "subtitle").map(|s| s.to_string());
            let text_leaf = tree
                .new_leaf_with_context(
                    Style {
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        min_size: Size {
                            width: Dimension::Length(0.0),
                            height: Dimension::Auto,
                        },
                        ..Default::default()
                    },
                    MeasureKind::ComponentHeader {
                        title,
                        subtitle,
                        min_height: 36.0,
                        pad_x: 0.0,
                        pad_y: 0.0,
                    },
                )
                .ok()?;

            let row_layout = LayoutStyle {
                direction: FlexDirection::Row,
                gap_token: "$space.2".to_string(),
                ..Default::default()
            };
            let (tr_tids, tr_recs) = build_slot!("trailing", &row_layout);
            let mut ch = vec![text_leaf];
            ch.extend(tr_tids);
            let tid = tree.new_with_children(style, &ch).ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay: node.layout.overlay.is_some(),
                children: tr_recs,
            })
        }
        "AlertBanner" => {
            style.display = Display::Flex;
            style.flex_direction = taffy::FlexDirection::Row;
            style.align_items = Some(taffy::AlignItems::Center);
            style.justify_content = Some(taffy::JustifyContent::SpaceBetween);
            style.padding = Rect {
                top: LengthPercentage::Length(14.0),
                right: LengthPercentage::Length(16.0),
                bottom: LengthPercentage::Length(14.0),
                left: LengthPercentage::Length(16.0),
            };
            style.gap = Size {
                width: LengthPercentage::Length(12.0),
                height: LengthPercentage::Length(8.0),
            };
            let title = get_str_prop(props, "title").unwrap_or("Notice").to_string();
            let description = get_str_prop(props, "description").map(|s| s.to_string());
            let text_leaf = tree
                .new_leaf_with_context(
                    Style {
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        min_size: Size {
                            width: Dimension::Length(0.0),
                            height: Dimension::Auto,
                        },
                        ..Default::default()
                    },
                    MeasureKind::ComponentHeader {
                        title,
                        subtitle: description,
                        min_height: 28.0,
                        pad_x: 0.0,
                        pad_y: 0.0,
                    },
                )
                .ok()?;
            let row_layout = LayoutStyle {
                direction: FlexDirection::Row,
                gap_token: "$space.2".to_string(),
                ..Default::default()
            };
            let (act_tids, act_recs) = build_slot!("action", &row_layout);
            let mut ch = vec![text_leaf];
            ch.extend(act_tids);
            let tid = tree.new_with_children(style, &ch).ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay: node.layout.overlay.is_some(),
                children: act_recs,
            })
        }
        "ModalDialog" => {
            let w = props
                .get("width")
                .and_then(|v| v.as_f64())
                .map(|n| n as f32)
                .or(fixed_w)
                .unwrap_or(480.0);
            style.display = Display::Flex;
            style.flex_direction = taffy::FlexDirection::Column;
            style.size.width = Dimension::Length(w);
            style.padding = Rect {
                top: LengthPercentage::Length(24.0),
                right: LengthPercentage::Length(24.0),
                bottom: LengthPercentage::Length(24.0),
                left: LengthPercentage::Length(24.0),
            };
            style.gap = Size {
                width: LengthPercentage::Length(16.0),
                height: LengthPercentage::Length(16.0),
            };

            let title = get_str_prop(props, "title").unwrap_or("Dialog").to_string();
            let description = get_str_prop(props, "description").map(|s| s.to_string());
            let hdr = tree
                .new_leaf_with_context(
                    Style::default(),
                    MeasureKind::ComponentHeader {
                        title,
                        subtitle: description,
                        min_height: 32.0,
                        pad_x: 0.0,
                        pad_y: 0.0,
                    },
                )
                .ok()?;

            let body_layout = LayoutStyle {
                direction: FlexDirection::Column,
                gap_token: "$space.3".to_string(),
                ..Default::default()
            };
            let (body_tids, body_recs) = build_slot!("body", &body_layout);
            let body_box = tree
                .new_with_children(
                    Style {
                        display: Display::Flex,
                        flex_direction: taffy::FlexDirection::Column,
                        gap: Size {
                            width: LengthPercentage::Length(12.0),
                            height: LengthPercentage::Length(12.0),
                        },
                        ..Default::default()
                    },
                    &body_tids,
                )
                .ok()?;

            let ftr_layout = LayoutStyle {
                direction: FlexDirection::Row,
                gap_token: "$space.2".to_string(),
                ..Default::default()
            };
            let (ftr_tids, ftr_recs) = build_slot!("footerActions", &ftr_layout);
            let ftr_box = tree
                .new_with_children(
                    Style {
                        display: Display::Flex,
                        flex_direction: taffy::FlexDirection::Row,
                        justify_content: Some(taffy::JustifyContent::FlexEnd),
                        gap: Size {
                            width: LengthPercentage::Length(8.0),
                            height: LengthPercentage::Length(8.0),
                        },
                        ..Default::default()
                    },
                    &ftr_tids,
                )
                .ok()?;

            let tid = tree.new_with_children(style, &[hdr, body_box, ftr_box]).ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay: node.layout.overlay.is_some(),
                children: vec![
                    NodeBuildRecord {
                        taffy_id: body_box,
                        ir_node_id: None,
                        parent_ir_id: Some(node.id.clone()),
                        depth,
                        _is_overlay: false,
                        children: body_recs,
                    },
                    NodeBuildRecord {
                        taffy_id: ftr_box,
                        ir_node_id: None,
                        parent_ir_id: Some(node.id.clone()),
                        depth,
                        _is_overlay: false,
                        children: ftr_recs,
                    },
                ],
            })
        }
        _ => {
            if !matches!(
                component,
                "Button"
                    | "IconButton"
                    | "Tabs"
                    | "InputField"
                    | "SelectField"
                    | "ToggleControl"
                    | "StatCard"
                    | "Badge"
            ) {
                if let Some(plugin) = codesign_ir::get_component_plugin(component) {
                    let expanded = plugin.expand_to_primitives(node, doc);
                    let mut exp_doc = doc.clone();
                    exp_doc.nodes.extend(expanded.nodes);
                    if let Some(mut rec) = build_taffy_node_inner(
                        &exp_doc,
                        &expanded.root_id,
                        parent_ir_id.clone(),
                        parent_layout,
                        depth,
                        tree,
                        baked_booleans,
                        ir_to_taffy,
                        comp_details,
                    ) {
                        rec.ir_node_id = Some(node.id.clone());
                        ir_to_taffy.insert(node.id.clone(), rec.taffy_id);
                        return Some(rec);
                    }
                }
            }
            // Leaf components: Button, IconButton, Tabs, InputField, SelectField, ToggleControl, StatCard, Badge
            if matches!(component, "Button" | "IconButton" | "Badge")
                && matches!(node.layout.width, SizingConstraint::Hug)
            {
                style.flex_shrink = 0.0;
            }
            let tid = tree
                .new_leaf_with_context(
                    style,
                    MeasureKind::ComponentLeaf {
                        _node_id: node.id.clone(),
                        component: component.to_string(),
                        variant: variant.to_string(),
                        props: props.clone(),
                        fixed_width: fixed_w,
                        fixed_height: fixed_h,
                    },
                )
                .ok()?;
            ir_to_taffy.insert(node.id.clone(), tid);
            Some(NodeBuildRecord {
                taffy_id: tid,
                ir_node_id: Some(node.id.clone()),
                parent_ir_id,
                depth,
                _is_overlay: node.layout.overlay.is_some(),
                children: vec![],
            })
        }
    }
}

fn collect_boxes(
    doc: &DesignDocument,
    tree: &TaffyTree<MeasureKind>,
    rec: &NodeBuildRecord,
    origin_x: f32,
    origin_y: f32,
    screen_id: &str,
    result: &mut LayoutResult,
) {
    let Ok(layout) = tree.layout(rec.taffy_id) else {
        return;
    };
    let abs_x = origin_x + layout.location.x;
    let abs_y = origin_y + layout.location.y;

    if let Some(ir_id) = &rec.ir_node_id {
        if let Some(node) = doc.nodes.get(ir_id) {
            let rect = RectBox::new(abs_x, abs_y, layout.size.width, layout.size.height);
            let paint_bounds = expand_paint_bounds(rect, &node.surface, doc.theme);
            result.boxes.insert(
                ir_id.clone(),
                ComputedBox {
                    x: rect.x,
                    y: rect.y,
                    width: rect.width,
                    height: rect.height,
                    paint_bounds,
                    screen_id: screen_id.to_string(),
                    parent_id: rec.parent_ir_id.clone(),
                    depth: rec.depth,
                },
            );
        }
    }

    for child in &rec.children {
        collect_boxes(doc, tree, child, abs_x, abs_y, screen_id, result);
    }
}

fn reposition_overlays(doc: &DesignDocument, screen_id: &str, result: &mut LayoutResult) {
    let overlay_ids: Vec<String> = result
        .boxes
        .iter()
        .filter(|(id, b)| {
            b.screen_id == screen_id
                && doc
                    .nodes
                    .get(*id)
                    .map(|n| n.layout.overlay.is_some())
                    .unwrap_or(false)
        })
        .map(|(id, _)| id.clone())
        .collect();

    for oid in overlay_ids {
        let Some(node) = doc.nodes.get(&oid) else { continue };
        let Some(ov) = &node.layout.overlay else { continue };
        let Some(parent_id) = result.boxes.get(&oid).and_then(|b| b.parent_id.clone()) else {
            continue;
        };
        let Some(parent_box) = result.boxes.get(&parent_id).cloned() else {
            continue;
        };
        let Some(mut cur_box) = result.boxes.get(&oid).cloned() else {
            continue;
        };

        let ox = resolve_space_token(&ov.offset_x_token).unwrap_or(8.0);
        let oy = resolve_space_token(&ov.offset_y_token).unwrap_or(8.0);

        let (nx, ny) = match ov.anchor {
            OverlayAnchor::TopRight => (parent_box.x + parent_box.width - cur_box.width - ox, parent_box.y + oy),
            OverlayAnchor::TopLeft => (parent_box.x + ox, parent_box.y + oy),
            OverlayAnchor::BottomRight => (
                parent_box.x + parent_box.width - cur_box.width - ox,
                parent_box.y + parent_box.height - cur_box.height - oy,
            ),
            OverlayAnchor::BottomLeft => (parent_box.x + ox, parent_box.y + parent_box.height - cur_box.height - oy),
            OverlayAnchor::Center => (
                parent_box.x + (parent_box.width - cur_box.width) * 0.5,
                parent_box.y + (parent_box.height - cur_box.height) * 0.5,
            ),
        };
        let dx = nx - cur_box.x;
        let dy = ny - cur_box.y;
        cur_box.x = nx;
        cur_box.y = ny;
        cur_box.paint_bounds = expand_paint_bounds(cur_box.as_rect(), &node.surface, doc.theme);
        result.boxes.insert(oid.clone(), cur_box);

        // Shift descendants of overlay by (dx, dy)
        if dx.abs() > 0.01 || dy.abs() > 0.01 {
            for desc_id in doc.collect_descendants(&oid) {
                if let Some(db) = result.boxes.get_mut(&desc_id) {
                    db.x += dx;
                    db.y += dy;
                    db.paint_bounds.x += dx;
                    db.paint_bounds.y += dy;
                }
            }
        }
    }
}

fn finalize_metrics(
    doc: &DesignDocument,
    measurer: &TextMeasurer,
    screen_id: &str,
    comp_details: &HashMap<String, ComponentLayoutDetail>,
    result: &mut LayoutResult,
) {
    let ids_in_screen: Vec<String> = result
        .boxes
        .iter()
        .filter(|(_, b)| b.screen_id == screen_id)
        .map(|(id, _)| id.clone())
        .collect();

    for id in ids_in_screen {
        let Some(node) = doc.nodes.get(&id) else { continue };
        let Some(cbox) = result.boxes.get(&id) else { continue };

        match &node.kind {
            NodeKind::Text {
                content,
                typography_token,
                max_lines,
                ..
            } => {
                let spec = resolve_typography_token(typography_token);
                let font_size = spec.map(|s| s.font_size).unwrap_or(14.0);
                let line_height = spec.map(|s| s.line_height).unwrap_or(20.0);
                let bold = spec.map(|s| s.font_weight >= 600).unwrap_or(false);
                let pad_x = pad_px(&node.layout.padding.left) + pad_px(&node.layout.padding.right);
                let pad_y = pad_px(&node.layout.padding.top) + pad_px(&node.layout.padding.bottom);
                let inner_w = (cbox.width - pad_x).max(8.0);
                let mut m = measurer.measure_text(
                    content,
                    font_size,
                    bold,
                    line_height,
                    Some(inner_w),
                    *max_lines,
                );
                if m.natural_height > (cbox.height - pad_y) + 0.5 {
                    m.clipped = true;
                }
                result.text_metrics.insert(id.clone(), m);
            }
            NodeKind::ComponentInstance {
                component,
                variant,
                props,
                ..
            } => {
                let mut detail = comp_details
                    .get(&id)
                    .cloned()
                    .unwrap_or(ComponentLayoutDetail {
                        component: component.clone(),
                        variant: variant.clone(),
                        primary_text_metrics: None,
                        interactive: codesign_ir::component_is_interactive(component, variant),
                        header_height: 0.0,
                        footer_height: 0.0,
                    });

                match component.as_str() {
                    "Button" => {
                        let size = get_str_prop(props, "size").unwrap_or("md");
                        let (pad_x, font_sz, lh) = match size {
                            "sm" => (12.0, 13.0, 18.0),
                            "lg" => (20.0, 15.0, 22.0),
                            _ => (16.0, 14.0, 20.0),
                        };
                        let has_icon = get_str_prop(props, "icon").map(|s| !s.is_empty()).unwrap_or(false);
                        let icon_extra = if has_icon { 24.0 } else { 0.0 };
                        let label = get_str_prop(props, "label").unwrap_or("Button");
                        let inner_w = (cbox.width - pad_x * 2.0 - icon_extra).max(12.0);
                        let mut m = measurer.measure_text(label, font_sz, true, lh, Some(inner_w), None);
                        if m.natural_height > cbox.height + 0.5 {
                            m.clipped = true;
                        }
                        result.text_metrics.insert(id.clone(), m.clone());
                        detail.primary_text_metrics = Some(m);
                    }
                    "Badge" => {
                        let label = get_str_prop(props, "label").unwrap_or("Badge");
                        let dot = props.get("dot").and_then(|v| v.as_bool()).unwrap_or(false);
                        let dot_w = if dot { 12.0 } else { 0.0 };
                        let inner_w = (cbox.width - 16.0 - dot_w).max(12.0);
                        let m = measurer.measure_text(label, 12.0, true, 16.0, Some(inner_w), None);
                        result.text_metrics.insert(id.clone(), m.clone());
                        detail.primary_text_metrics = Some(m);
                    }
                    "StatCard" => {
                        let value = get_str_prop(props, "value").unwrap_or("0");
                        let inner_w = (cbox.width - 32.0).max(20.0);
                        let m = measurer.measure_text(value, 28.0, true, 36.0, Some(inner_w), None);
                        result.text_metrics.insert(id.clone(), m.clone());
                        detail.primary_text_metrics = Some(m);
                    }
                    "Card" | "ModalDialog" | "AlertBanner" | "ListItem" => {
                        let text = get_str_prop(props, "title").unwrap_or("");
                        if !text.is_empty() {
                            let inner_w = (cbox.width - 40.0).max(20.0);
                            let m = measurer.measure_text(text, 17.0, true, 24.0, Some(inner_w), None);
                            detail.primary_text_metrics = Some(m);
                        }
                    }
                    _ => {}
                }
                result.component_details.insert(id.clone(), detail);
            }
            _ => {}
        }
    }
}
