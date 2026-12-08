use codesign_ir::{resolve_blur_token, resolve_shadow_token, SurfaceStyle, ThemeMode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RectBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RectBox {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn contains_rect(&self, other: &RectBox, epsilon: f32) -> bool {
        other.x >= self.x - epsilon
            && other.y >= self.y - epsilon
            && other.right() <= self.right() + epsilon
            && other.bottom() <= self.bottom() + epsilon
    }

    pub fn intersects(&self, other: &RectBox, epsilon: f32) -> bool {
        let x_overlap = (self.right().min(other.right()) - self.x.max(other.x)) > epsilon;
        let y_overlap = (self.bottom().min(other.bottom()) - self.y.max(other.y)) > epsilon;
        x_overlap && y_overlap
    }

    pub fn expand_uniform(&self, margin: f32) -> RectBox {
        RectBox {
            x: self.x - margin,
            y: self.y - margin,
            width: self.width + margin * 2.0,
            height: self.height + margin * 2.0,
        }
    }

    pub fn union(&self, other: &RectBox) -> RectBox {
        let x1 = self.x.min(other.x);
        let y1 = self.y.min(other.y);
        let x2 = self.right().max(other.right());
        let y2 = self.bottom().max(other.bottom());
        RectBox::new(x1, y1, (x2 - x1).max(0.0), (y2 - y1).max(0.0))
    }
}

/// Computes optical PaintBounds using Section 7.1 formula:
/// `expand = max(|dx|, |dy|) + 2.5 * blur + max(0.0, spread)`.
pub fn expand_paint_bounds(layout_box: RectBox, surface: &SurfaceStyle, _theme: ThemeMode) -> RectBox {
    let mut left_exp = 0.0f32;
    let mut top_exp = 0.0f32;
    let mut right_exp = 0.0f32;
    let mut bottom_exp = 0.0f32;

    if let Some(sh_key) = &surface.shadow_token {
        if let Some(spec) = resolve_shadow_token(sh_key) {
            for layer in spec.layers {
                let expand = layer.dx.abs().max(layer.dy.abs()) + 2.5 * layer.blur + layer.spread.max(0.0);
                left_exp = left_exp.max((expand - layer.dx).max(0.0));
                right_exp = right_exp.max((expand + layer.dx).max(0.0));
                top_exp = top_exp.max((expand - layer.dy).max(0.0));
                bottom_exp = bottom_exp.max((expand + layer.dy).max(0.0));
            }
        }
    }

    if let Some(blur_key) = &surface.blur_token {
        if let Some(blur_px) = resolve_blur_token(blur_key) {
            let expand = 2.5 * blur_px;
            left_exp = left_exp.max(expand);
            right_exp = right_exp.max(expand);
            top_exp = top_exp.max(expand);
            bottom_exp = bottom_exp.max(expand);
        }
    }

    RectBox {
        x: layout_box.x - left_exp,
        y: layout_box.y - top_exp,
        width: layout_box.width + left_exp + right_exp,
        height: layout_box.height + top_exp + bottom_exp,
    }
}
