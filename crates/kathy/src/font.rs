//! Font abstraction for math layout.
//!
//! Provides access to OpenType MATH table values needed for proper math typesetting.
//! This trait is implemented by font backends (e.g., typst-fonts).

/// A font with OpenType MATH table support for math typesetting.
///
/// All metrics are in **em units** (relative to font size).
/// To get actual point size: `value_em * font_size_pt`.
pub trait MathFont {
    // ========== Font-level metrics (in em units) ==========

    /// Font ascender - maximum ascent for any glyph (in em).
    /// Used for consistent text box positioning.
    fn font_ascender(&self) -> f64;

    /// Font descender - maximum descent for any glyph (in em, positive value).
    fn font_descender(&self) -> f64;

    // ========== Glyph metrics (in em units) ==========

    /// Horizontal advance width for a glyph (in em).
    fn glyph_advance(&self, glyph_id: u16) -> f64;

    /// Glyph ascent (distance from baseline to top, positive, in em).
    fn glyph_ascent(&self, glyph_id: u16) -> f64;

    /// Glyph descent (distance from baseline to bottom, positive for below baseline, in em).
    fn glyph_descent(&self, glyph_id: u16) -> f64;

    /// Map a character to a glyph ID. Returns None if not in font.
    fn glyph_id(&self, c: char) -> Option<u16>;

    // ========== OpenType MATH constants for scripts (in em units) ==========
    // See: https://learn.microsoft.com/en-us/typography/opentype/spec/math

    /// Distance to shift superscript baseline up from base baseline (in em).
    fn superscript_shift_up(&self) -> f64;

    /// Distance to shift superscript baseline up in cramped mode (in em).
    fn superscript_shift_up_cramped(&self) -> f64;

    /// Minimum distance from superscript bottom to base baseline (in em).
    fn superscript_bottom_min(&self) -> f64;

    /// Maximum drop of superscript baseline below top of base (in em).
    fn superscript_baseline_drop_max(&self) -> f64;

    /// Maximum allowed height of superscript bottom when subscript present (in em).
    fn superscript_bottom_max_with_subscript(&self) -> f64;

    /// Distance to shift subscript baseline down from base baseline (in em).
    fn subscript_shift_down(&self) -> f64;

    /// Maximum allowed height of subscript top above base baseline (in em).
    fn subscript_top_max(&self) -> f64;

    /// Minimum drop of subscript baseline below bottom of base (in em).
    fn subscript_baseline_drop_min(&self) -> f64;

    /// Minimum gap between superscript bottom and subscript top (in em).
    fn sub_superscript_gap_min(&self) -> f64;

    /// Extra space after scripts (before pre-scripts, after post-scripts) (in em).
    fn space_after_script(&self) -> f64;
}
