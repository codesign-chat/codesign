use fontdue::{Font, FontSettings};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextLayoutMetrics {
    pub lines: Vec<String>,
    pub line_count: usize,
    pub natural_width: f32,
    pub natural_height: f32,
    pub width: f32,
    pub height: f32,
    pub clipped: bool,
}

pub struct TextMeasurer {
    regular: Option<Font>,
    bold: Option<Font>,
    cjk: Option<Font>,
}

impl TextMeasurer {
    pub fn global() -> &'static Self {
        static INSTANCE: OnceLock<TextMeasurer> = OnceLock::new();
        INSTANCE.get_or_init(Self::load_system_fonts)
    }

    fn load_font(paths: &[&str], collection_index: u32) -> Option<Font> {
        for p in paths {
            if let Ok(bytes) = std::fs::read(p) {
                let settings = FontSettings {
                    collection_index,
                    ..FontSettings::default()
                };
                if let Ok(font) = Font::from_bytes(bytes, settings) {
                    return Some(font);
                }
            }
        }
        None
    }

    fn load_system_fonts() -> Self {
        let regular = Self::load_font(
            &[
                "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/truetype/freefont/FreeSans.ttf",
            ],
            0,
        );
        let bold = Self::load_font(
            &[
                "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                "/usr/share/fonts/truetype/freefont/FreeSansBold.ttf",
            ],
            0,
        );
        let cjk = Self::load_font(
            &[
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/opentype/ipafont-gothic/ipagp.ttf",
            ],
            0,
        );
        Self { regular, bold, cjk }
    }

    pub fn char_advance(&self, ch: char, font_size: f32, bold: bool) -> f32 {
        if ch == '\n' || ch == '\r' {
            return 0.0;
        }
        let is_cjk = is_cjk_char(ch);
        let primary = if is_cjk {
            self.cjk.as_ref().or(self.regular.as_ref())
        } else if bold {
            self.bold.as_ref().or(self.regular.as_ref())
        } else {
            self.regular.as_ref()
        };

        if let Some(font) = primary {
            if font.lookup_glyph_index(ch) != 0 || ch == ' ' {
                let metrics = font.metrics(ch, font_size);
                if metrics.advance_width > 0.0 || ch == ' ' {
                    return metrics.advance_width;
                }
            }
        }
        if let Some(cjk) = &self.cjk {
            if cjk.lookup_glyph_index(ch) != 0 {
                return cjk.metrics(ch, font_size).advance_width;
            }
        }
        if let Some(reg) = &self.regular {
            if reg.lookup_glyph_index(ch) != 0 {
                return reg.metrics(ch, font_size).advance_width;
            }
        }
        // Fallback metric if glyph is absent from system fonts
        if is_cjk {
            font_size
        } else if ch == ' ' {
            font_size * 0.28
        } else {
            font_size * 0.56
        }
    }

    pub fn string_width(&self, s: &str, font_size: f32, bold: bool) -> f32 {
        s.chars().map(|c| self.char_advance(c, font_size, bold)).sum()
    }

    pub fn measure_text(
        &self,
        text: &str,
        font_size: f32,
        bold: bool,
        line_height: f32,
        max_width: Option<f32>,
        max_lines: Option<u32>,
    ) -> TextLayoutMetrics {
        let mut all_lines: Vec<String> = Vec::new();
        let paragraphs: Vec<&str> = if text.is_empty() {
            vec![""]
        } else {
            text.split('\n').collect()
        };

        for para in paragraphs {
            if para.is_empty() {
                all_lines.push(String::new());
                continue;
            }
            match max_width {
                None => all_lines.push(para.to_string()),
                Some(limit) if limit <= 1.0 => all_lines.push(para.to_string()),
                Some(limit) => {
                    let wrapped = self.wrap_paragraph(para, font_size, bold, limit);
                    all_lines.extend(wrapped);
                }
            }
        }

        if all_lines.is_empty() {
            all_lines.push(String::new());
        }

        let natural_line_count = all_lines.len();
        let natural_width = all_lines
            .iter()
            .map(|l| self.string_width(l, font_size, bold))
            .fold(0.0f32, f32::max);
        let natural_height = natural_line_count as f32 * line_height;

        let mut clipped = false;
        if let Some(ml) = max_lines {
            let ml_usize = ml.max(1) as usize;
            if all_lines.len() > ml_usize {
                all_lines.truncate(ml_usize);
                clipped = true;
            }
        }

        let final_width = match max_width {
            Some(mw) => natural_width.min(mw).max(1.0),
            None => natural_width.max(1.0),
        };
        let final_height = (all_lines.len() as f32 * line_height).max(line_height);

        TextLayoutMetrics {
            line_count: all_lines.len(),
            lines: all_lines,
            natural_width,
            natural_height,
            width: final_width,
            height: final_height,
            clipped,
        }
    }

    fn wrap_paragraph(&self, para: &str, font_size: f32, bold: bool, max_width: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut current = String::new();
        let mut current_w = 0.0f32;
        let space_w = self.char_advance(' ', font_size, bold);

        // Tokenize into whitespace-delimited words, breaking CJK runs or overlong words per-char
        for word in para.split(' ') {
            if word.is_empty() {
                if !current.is_empty() && current_w + space_w <= max_width + 0.5 {
                    current.push(' ');
                    current_w += space_w;
                }
                continue;
            }

            let word_w = self.string_width(word, font_size, bold);
            let need_space = !current.is_empty();
            let add_w = if need_space { space_w + word_w } else { word_w };

            if current_w + add_w <= max_width + 0.5 {
                if need_space {
                    current.push(' ');
                }
                current.push_str(word);
                current_w += add_w;
                continue;
            }

            // If word alone fits on a fresh line and has no CJK breaking needed
            if word_w <= max_width + 0.5 {
                if !current.is_empty() {
                    lines.push(current);
                }
                current = word.to_string();
                current_w = word_w;
                continue;
            }

            // Break long token (or CJK paragraph) character by character
            if need_space && current_w + space_w <= max_width + 0.5 {
                current.push(' ');
                current_w += space_w;
            } else if !current.is_empty() {
                lines.push(current);
                current = String::new();
                current_w = 0.0;
            }

            for ch in word.chars() {
                let cw = self.char_advance(ch, font_size, bold);
                if !current.is_empty() && current_w + cw > max_width + 0.5 {
                    lines.push(current);
                    current = String::new();
                    current_w = 0.0;
                }
                current.push(ch);
                current_w += cw;
            }
        }

        if !current.is_empty() || lines.is_empty() {
            lines.push(current);
        }
        lines
    }
}

fn is_cjk_char(ch: char) -> bool {
    let cp = ch as u32;
    (0x4E00..=0x9FFF).contains(&cp)
        || (0x3400..=0x4DBF).contains(&cp)
        || (0x3040..=0x30FF).contains(&cp)
        || (0xAC00..=0xD7AF).contains(&cp)
        || (0xFF00..=0xFFEF).contains(&cp)
}
