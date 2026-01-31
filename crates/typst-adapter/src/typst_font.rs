//! Wrapper for Typst fonts implementing kathy's MathFont trait.

use kathy::MathFont;
use ttf_parser::GlyphId;
use typst::text::Font;

/// Wrapper around Typst's Font that implements kathy::MathFont.
///
/// All returned values are in em units (relative to font size).
pub struct TypstMathFont<'a> {
    font: &'a Font,
}

impl<'a> TypstMathFont<'a> {
    pub fn new(font: &'a Font) -> Self {
        Self { font }
    }

    /// Convert font units to em units.
    fn to_em(&self, font_units: i16) -> f64 {
        font_units as f64 / self.font.units_per_em() as f64
    }
}

impl MathFont for TypstMathFont<'_> {
    fn font_ascender(&self) -> f64 {
        self.to_em(self.font.ttf().ascender())
    }

    fn font_descender(&self) -> f64 {
        // descender is negative in font, we return positive
        self.to_em(-self.font.ttf().descender())
    }

    fn glyph_advance(&self, glyph_id: u16) -> f64 {
        let advance = self.font
            .ttf()
            .glyph_hor_advance(GlyphId(glyph_id))
            .unwrap_or(0);
        self.to_em(advance as i16)
    }

    fn glyph_ascent(&self, glyph_id: u16) -> f64 {
        let ascent = if let Some(bbox) = self.font.ttf().glyph_bounding_box(GlyphId(glyph_id)) {
            bbox.y_max
        } else {
            self.font.ttf().ascender()
        };
        self.to_em(ascent)
    }

    fn glyph_descent(&self, glyph_id: u16) -> f64 {
        let descent = if let Some(bbox) = self.font.ttf().glyph_bounding_box(GlyphId(glyph_id)) {
            -bbox.y_min // Convert to positive value for below baseline
        } else {
            -self.font.ttf().descender()
        };
        self.to_em(descent)
    }

    fn glyph_id(&self, c: char) -> Option<u16> {
        self.font.ttf().glyph_index(c).map(|g| g.0)
    }

    // OpenType MATH table values (Typst already stores these as Em)

    fn superscript_shift_up(&self) -> f64 {
        self.font.math().superscript_shift_up.get()
    }

    fn superscript_shift_up_cramped(&self) -> f64 {
        self.font.math().superscript_shift_up_cramped.get()
    }

    fn superscript_bottom_min(&self) -> f64 {
        self.font.math().superscript_bottom_min.get()
    }

    fn superscript_baseline_drop_max(&self) -> f64 {
        self.font.math().superscript_baseline_drop_max.get()
    }

    fn superscript_bottom_max_with_subscript(&self) -> f64 {
        self.font.math().superscript_bottom_max_with_subscript.get()
    }

    fn subscript_shift_down(&self) -> f64 {
        self.font.math().subscript_shift_down.get()
    }

    fn subscript_top_max(&self) -> f64 {
        self.font.math().subscript_top_max.get()
    }

    fn subscript_baseline_drop_min(&self) -> f64 {
        self.font.math().subscript_baseline_drop_min.get()
    }

    fn sub_superscript_gap_min(&self) -> f64 {
        self.font.math().sub_superscript_gap_min.get()
    }

    fn space_after_script(&self) -> f64 {
        self.font.math().space_after_script.get()
    }
}
