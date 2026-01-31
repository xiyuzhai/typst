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

    // ========== OpenType MATH constants for fractions (in em units) ==========

    /// Height of the math axis (center of operators like + and =) (in em).
    fn axis_height(&self) -> f64;

    /// Thickness of the fraction bar (in em).
    fn fraction_rule_thickness(&self) -> f64;

    /// Shift up for numerator in display style (in em).
    fn fraction_numerator_display_style_shift_up(&self) -> f64;

    /// Shift up for numerator in non-display style (in em).
    fn fraction_numerator_shift_up(&self) -> f64;

    /// Shift down for denominator in display style (in em).
    fn fraction_denominator_display_style_shift_down(&self) -> f64;

    /// Shift down for denominator in non-display style (in em).
    fn fraction_denominator_shift_down(&self) -> f64;

    /// Minimum gap between numerator and fraction bar in display style (in em).
    fn fraction_num_display_style_gap_min(&self) -> f64;

    /// Minimum gap between numerator and fraction bar in non-display style (in em).
    fn fraction_numerator_gap_min(&self) -> f64;

    /// Minimum gap between fraction bar and denominator in display style (in em).
    fn fraction_denom_display_style_gap_min(&self) -> f64;

    /// Minimum gap between fraction bar and denominator in non-display style (in em).
    fn fraction_denominator_gap_min(&self) -> f64;

    // ========== OpenType MATH constants for radicals (in em units) ==========

    /// Thickness of the radical rule (overbar) (in em).
    fn radical_rule_thickness(&self) -> f64;

    /// Vertical gap between radicand and radical rule in display style (in em).
    fn radical_display_style_vertical_gap(&self) -> f64;

    /// Vertical gap between radicand and radical rule in non-display style (in em).
    fn radical_vertical_gap(&self) -> f64;

    /// Extra ascender above the radical rule (in em).
    fn radical_extra_ascender(&self) -> f64;

    /// Kern before the degree (index) of a radical (in em).
    fn radical_kern_before_degree(&self) -> f64;

    /// Kern after the degree (index) of a radical (in em).
    fn radical_kern_after_degree(&self) -> f64;

    /// Percentage to raise the degree bottom (0.0 to 1.0).
    fn radical_degree_bottom_raise_percent(&self) -> f64;
}
