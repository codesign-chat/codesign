use crate::som::SomAnnotation;
use crate::svg_builder::render_screen_to_svg;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use codesign_engine::{evaluate_at, EvaluatedFrame};
use codesign_ir::{DesignDocument, InteractionState};
use codesign_layout::LayoutResult;
use codesign_linter::LintReport;
use resvg::tiny_skia;
use resvg::usvg::{fontdb, Options, Tree};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotSlice {
    pub index: usize,
    pub offset_y: u32,
    pub width: u32,
    pub height: u32,
    pub png_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotResult {
    pub width: u32,
    pub height: u32,
    pub svg: String,
    pub png_base64: String,
    pub slices: Vec<SnapshotSlice>,
    pub annotations: Vec<SomAnnotation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilmstripFrameInfo {
    pub t: f32,
    pub offset_x: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilmstripResult {
    pub width: u32,
    pub height: u32,
    pub png_base64: String,
    pub frames: Vec<FilmstripFrameInfo>,
}

fn shared_fontdb() -> Arc<fontdb::Database> {
    static DB: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        for path in [
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        ] {
            if std::path::Path::new(path).exists() {
                let _ = db.load_font_file(path);
            }
        }
        db.set_sans_serif_family("Liberation Sans");
        Arc::new(db)
    })
    .clone()
}

fn rasterize_svg_to_pixmap(svg: &str, scale: f32) -> Result<tiny_skia::Pixmap, String> {
    let mut opt = Options::default();
    opt.fontdb = shared_fontdb();
    opt.font_family = "Liberation Sans".to_string();

    let tree = Tree::from_str(svg, &opt).map_err(|e| format!("usvg parse error: {e}"))?;
    let sz = tree.size();
    let w = ((sz.width() * scale).ceil() as u32).max(1);
    let h = ((sz.height() * scale).ceil() as u32).max(1);
    let mut pixmap =
        tiny_skia::Pixmap::new(w, h).ok_or_else(|| "Failed to allocate Pixmap".to_string())?;
    let tf = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, tf, &mut pixmap.as_mut());
    Ok(pixmap)
}

fn crop_slice_png(full: &tiny_skia::Pixmap, y_start: u32, slice_h: u32) -> Result<String, String> {
    let w = full.width();
    let h = slice_h.min(full.height().saturating_sub(y_start)).max(1);
    let mut sub = tiny_skia::Pixmap::new(w, h).ok_or_else(|| "Failed to allocate slice".to_string())?;
    let row_bytes = (w as usize) * 4;
    let src = full.data();
    let dst = sub.data_mut();
    for row in 0..(h as usize) {
        let src_off = ((y_start as usize) + row) * row_bytes;
        let dst_off = row * row_bytes;
        dst[dst_off..dst_off + row_bytes].copy_from_slice(&src[src_off..src_off + row_bytes]);
    }
    let bytes = sub.encode_png().map_err(|e| format!("PNG encode error: {e}"))?;
    Ok(B64.encode(bytes))
}

/// Renders a PNG snapshot (+ optional Set-of-Mark annotations) and slices tall pages (>1600px)
/// into 1440px tiles with 120px overlap band (`step = 1320px`).
pub fn render_snapshot(
    doc: &DesignDocument,
    layout: &LayoutResult,
    lint: &LintReport,
    frame: &EvaluatedFrame,
    node_id: Option<&str>,
    annotate_issues: bool,
    annotate_landmarks: bool,
) -> Result<SnapshotResult, String> {
    let svg_out = render_screen_to_svg(
        doc,
        layout,
        lint,
        frame,
        node_id,
        annotate_issues,
        annotate_landmarks,
    );
    let pixmap = rasterize_svg_to_pixmap(&svg_out.svg, 1.0)?;
    let width = pixmap.width();
    let height = pixmap.height();
    let png_bytes = pixmap
        .encode_png()
        .map_err(|e| format!("PNG encode error: {e}"))?;
    let png_base64 = B64.encode(&png_bytes);

    let mut slices = Vec::new();
    if height > 1600 {
        let tile_h = 1440u32;
        let overlap = 120u32;
        let step = tile_h - overlap;
        let mut y = 0u32;
        let mut idx = 0usize;
        while y < height {
            let actual_h = tile_h.min(height - y);
            let slice_b64 = crop_slice_png(&pixmap, y, actual_h)?;
            slices.push(SnapshotSlice {
                index: idx,
                offset_y: y,
                width,
                height: actual_h,
                png_base64: slice_b64,
            });
            if y + actual_h >= height {
                break;
            }
            y += step;
            idx += 1;
        }
    } else {
        slices.push(SnapshotSlice {
            index: 0,
            offset_y: 0,
            width,
            height,
            png_base64: png_base64.clone(),
        });
    }

    Ok(SnapshotResult {
        width,
        height,
        svg: svg_out.svg,
        png_base64,
        slices,
        annotations: svg_out.annotations,
    })
}

/// Evaluates `evaluateAt(t)` across all timestamps, renders each frame, and stitches them horizontally
/// into a single animation filmstrip PNG with timestamp header labels.
pub fn render_filmstrip(
    doc: &DesignDocument,
    layout: &LayoutResult,
    lint: &LintReport,
    node_id: Option<&str>,
    timestamps: &[f32],
    state: InteractionState,
    reduced_motion: bool,
) -> Result<FilmstripResult, String> {
    let ts: Vec<f32> = if timestamps.is_empty() {
        vec![0.0, 0.25, 0.5, 0.75, 1.0]
    } else {
        timestamps.iter().map(|t| t.clamp(0.0, 1.0)).collect()
    };

    let mut rendered_tiles: Vec<(f32, tiny_skia::Pixmap)> = Vec::with_capacity(ts.len());
    let mut tile_w = 0u32;
    let mut tile_h = 0u32;

    for &t in &ts {
        let frame = evaluate_at(doc, layout, state, t, reduced_motion);
        let svg_out = render_screen_to_svg(doc, layout, lint, &frame, node_id, false, false);
        let scale = (320.0 / svg_out.width.max(1.0)).min(1.0);
        let header_h = 28.0;
        let scaled_h = (svg_out.height * scale).ceil().max(40.0);
        let scaled_w = (svg_out.width * scale).ceil().max(80.0);
        let tile_svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{scaled_w:.0}" height="{:.0}" viewBox="0 0 {scaled_w:.1} {:.1}">
<rect x="0" y="0" width="{scaled_w:.1}" height="28" fill="#0F172A"/>
<text x="10" y="18" fill="#F8FAFC" font-family="DejaVu Sans Mono, Liberation Sans, sans-serif" font-size="11" font-weight="700">t = {t:.2}{}</text>
<g transform="translate(0 {header_h}) scale({scale:.4})">
{}
</g>
</svg>"##,
            scaled_h + header_h,
            scaled_h + header_h,
            if reduced_motion { " (reduced)" } else { "" },
            svg_out.svg
        );
        let pm = rasterize_svg_to_pixmap(&tile_svg, 1.0)?;
        tile_w = tile_w.max(pm.width());
        tile_h = tile_h.max(pm.height());
        rendered_tiles.push((t, pm));
    }

    let gap = 12u32;
    let pad = 12u32;
    let total_w = pad * 2 + (tile_w * rendered_tiles.len() as u32) + gap * (rendered_tiles.len().saturating_sub(1) as u32);
    let total_h = pad * 2 + tile_h;

    let mut canvas = tiny_skia::Pixmap::new(total_w.max(1), total_h.max(1))
        .ok_or_else(|| "Failed to allocate filmstrip Pixmap".to_string())?;
    canvas.fill(tiny_skia::Color::from_rgba8(15, 23, 42, 255));

    let mut frames = Vec::with_capacity(rendered_tiles.len());
    let mut cur_x = pad;
    let paint = tiny_skia::PixmapPaint::default();

    for (t, tile) in rendered_tiles {
        canvas.draw_pixmap(
            cur_x as i32,
            pad as i32,
            tile.as_ref(),
            &paint,
            tiny_skia::Transform::identity(),
            None,
        );
        frames.push(FilmstripFrameInfo {
            t,
            offset_x: cur_x,
            width: tile.width(),
            height: tile.height(),
        });
        cur_x += tile_w + gap;
    }

    let bytes = canvas
        .encode_png()
        .map_err(|e| format!("Filmstrip PNG encode error: {e}"))?;

    Ok(FilmstripResult {
        width: canvas.width(),
        height: canvas.height(),
        png_base64: B64.encode(bytes),
        frames,
    })
}
