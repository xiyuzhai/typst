//! Layout engine for math expressions.
//!
//! Takes chow AST + MathFont → DisplayList with correct positioning.
//! Script positioning follows Typst's typst-layout/src/math/scripts.rs exactly.

use crate::font::MathFont;
use crate::{DisplayList, Item, Rgba, Stroke};
use chow::math::{FencedExpr, FracExpr, MathExpr, RadicalExpr, ScriptsExpr};
use smallvec::SmallVec;

/// Layout configuration.
#[derive(Debug, Clone)]
pub struct LayoutConfig {
    /// Base font size in points.
    pub font_size: f64,
    /// Script size ratio (typically 0.7).
    pub script_ratio: f64,
    /// Script-script size ratio (typically 0.5).
    pub script_script_ratio: f64,
    /// Whether we're in display style (centered, larger fractions).
    pub display_style: bool,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            font_size: 12.0,
            script_ratio: 0.7,
            script_script_ratio: 0.5,
            display_style: true,
        }
    }
}

/// A laid out fragment with metrics.
/// Follows Typst's MathFragment structure.
struct Fragment {
    items: Vec<Item>,
    /// Width of the fragment.
    width: f64,
    /// Total ascent (distance from baseline to top, positive).
    ascent: f64,
    /// Total descent (distance from baseline to bottom, positive).
    descent: f64,
    /// Base ascent - ascent of just the base element, not including scripts.
    /// Used for script positioning.
    base_ascent: f64,
    /// Base descent - descent of just the base element, not including scripts.
    base_descent: f64,
    /// Whether this is a text-like fragment (single glyph or simple text).
    /// Text-like fragments use simpler script positioning.
    is_text_like: bool,
}

/// Layout context.
struct LayoutCtx<'a> {
    font: &'a dyn MathFont,
    config: LayoutConfig,
    /// Current font size (changes for scripts).
    size: f64,
    /// Current script depth (0 = normal, 1 = script, 2 = scriptscript).
    depth: u8,
    /// Whether we're in cramped mode (superscripts are lower).
    cramped: bool,
    /// Whether we're in display style (affects fractions, limits, etc.).
    display_style: bool,
}

impl<'a> LayoutCtx<'a> {
    fn new(font: &'a dyn MathFont, config: LayoutConfig) -> Self {
        let size = config.font_size;
        let display_style = config.display_style;
        Self { font, config, size, depth: 0, cramped: false, display_style }
    }

    fn enter_script(&mut self) {
        if self.depth == 0 {
            self.size = self.config.font_size * self.config.script_ratio;
            self.depth = 1;
        } else if self.depth == 1 {
            self.size = self.config.font_size * self.config.script_script_ratio;
            self.depth = 2;
        }
        // Scripts are always in non-display style
        self.display_style = false;
    }

    fn exit_script(&mut self) {
        if self.depth == 1 {
            self.size = self.config.font_size;
            self.depth = 0;
            self.display_style = self.config.display_style;
        } else if self.depth == 2 {
            self.size = self.config.font_size * self.config.script_ratio;
            self.depth = 1;
        }
    }

    /// Scale an em-relative value to points at current size.
    fn scale(&self, value_em: f64) -> f64 {
        value_em * self.size
    }

    /// Check if we're in display style.
    fn is_display(&self) -> bool {
        self.display_style
    }
}

/// Layout a math expression to a DisplayList.
pub fn layout(expr: &MathExpr, font: &dyn MathFont, config: &LayoutConfig) -> DisplayList {
    let mut ctx = LayoutCtx::new(font, config.clone());
    let frag = layout_expr(expr, &mut ctx);

    // Convert fragment to display list
    // Position items so baseline is at y = ascent (top-left origin)
    let ascent = frag.ascent;
    let items: Vec<Item> = frag.items.into_iter()
        .map(|item| offset_item(item, 0.0, ascent))
        .collect();

    // Compute actual bounds from items to ensure all items fit
    let (min_x, min_y, max_x, max_y) = compute_items_bounds(&items);

    // If items extend outside the fragment bounds, expand the display list
    let width = frag.width.max(max_x - min_x);
    let height = (frag.ascent + frag.descent).max(max_y - min_y);

    // If items have negative positions, we need to offset everything
    let offset_x = if min_x < 0.0 { -min_x } else { 0.0 };
    let offset_y = if min_y < 0.0 { -min_y } else { 0.0 };

    let items: Vec<Item> = if offset_x > 0.0 || offset_y > 0.0 {
        items.into_iter().map(|item| offset_item(item, offset_x, offset_y)).collect()
    } else {
        items
    };

    let width = width + offset_x;
    let height = height + offset_y;

    // Assert all items are within bounds
    for item in &items {
        let (x, y, w, h) = item_bounds(item);
        assert!(
            x >= -0.01 && y >= -0.01 && x + w <= width + 0.01 && y + h <= height + 0.01,
            "Item out of bounds: item at ({:.2}, {:.2}) size {:.2}x{:.2}, display list {:.2}x{:.2}",
            x, y, w, h, width, height
        );
    }

    DisplayList { width, height, items }
}

/// Compute bounding box of all items (min_x, min_y, max_x, max_y).
fn compute_items_bounds(items: &[Item]) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for item in items {
        let (x, y, w, h) = item_bounds(item);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + w);
        max_y = max_y.max(y + h);
    }

    if min_x == f64::INFINITY {
        (0.0, 0.0, 0.0, 0.0)
    } else {
        (min_x, min_y, max_x, max_y)
    }
}

/// Get bounding box of an item (x, y, width, height).
fn item_bounds(item: &Item) -> (f64, f64, f64, f64) {
    match item {
        Item::Glyph { x, y, font_size, advance, .. } => {
            // Glyph y is the TOP of the glyph (for egui LEFT_TOP alignment)
            (*x, *y, *advance, *font_size)
        }
        Item::Box { x, y, width, height, .. } => (*x, *y, *width, *height),
        Item::Rect { x, y, width, height, .. } => (*x, *y, *width, *height),
        Item::Circle { cx, cy, r, .. } => (*cx - r, *cy - r, r * 2.0, r * 2.0),
        Item::Line { x1, y1, x2, y2, .. } => {
            let min_x = x1.min(*x2);
            let min_y = y1.min(*y2);
            let max_x = x1.max(*x2);
            let max_y = y1.max(*y2);
            (min_x, min_y, max_x - min_x, max_y - min_y)
        }
        Item::Path { .. } => (0.0, 0.0, 0.0, 0.0), // TODO
    }
}

fn layout_expr(expr: &MathExpr, ctx: &mut LayoutCtx) -> Fragment {
    match expr {
        MathExpr::Group(exprs) => layout_group(exprs, ctx),
        MathExpr::Glyph(glyph) => layout_glyph(&glyph.chars, ctx),
        MathExpr::Scripts(scripts) => layout_scripts(scripts, ctx),
        MathExpr::Frac(frac) => layout_frac(frac, ctx),
        MathExpr::Radical(radical) => layout_radical(radical, ctx),
        MathExpr::Fenced(fenced) => layout_fenced(fenced, ctx),
        MathExpr::Space(kind) => {
            use chow::math::SpaceKind;
            // Space widths in em units
            let width_em = match kind {
                SpaceKind::Thin => 1.0 / 6.0,    // 1/6 em
                SpaceKind::Medium => 2.0 / 9.0,  // 2/9 em
                SpaceKind::Thick => 5.0 / 18.0,  // 5/18 em
            };
            Fragment {
                items: vec![],
                width: ctx.scale(width_em),
                ascent: 0.0,
                descent: 0.0,
                base_ascent: 0.0,
                base_descent: 0.0,
                is_text_like: true,
            }
        }
    }
}

fn layout_group(exprs: &[MathExpr], ctx: &mut LayoutCtx) -> Fragment {
    let mut items = Vec::new();
    let mut cursor_x: f64 = 0.0;
    let mut max_ascent: f64 = 0.0;
    let mut max_descent: f64 = 0.0;
    let mut max_base_ascent: f64 = 0.0;
    let mut max_base_descent: f64 = 0.0;
    let mut all_text_like = true;

    for e in exprs {
        let frag = layout_expr(e, ctx);
        max_ascent = max_ascent.max(frag.ascent);
        max_descent = max_descent.max(frag.descent);
        max_base_ascent = max_base_ascent.max(frag.base_ascent);
        max_base_descent = max_base_descent.max(frag.base_descent);
        all_text_like = all_text_like && frag.is_text_like;

        for item in frag.items {
            items.push(offset_item(item, cursor_x, 0.0));
        }
        cursor_x += frag.width;
    }

    Fragment {
        items,
        width: cursor_x,
        ascent: max_ascent,
        descent: max_descent,
        base_ascent: max_base_ascent,
        base_descent: max_base_descent,
        is_text_like: all_text_like,
    }
}

fn layout_glyph(chars: &SmallVec<[char; 2]>, ctx: &mut LayoutCtx) -> Fragment {
    // Get glyph metrics from font (in em units, then scale to points)
    let c = chars.first().copied().unwrap_or('?');
    let glyph_id = ctx.font.glyph_id(c);

    // Font-level ascender (for egui text box positioning)
    let font_ascender = ctx.scale(ctx.font.font_ascender());
    let font_descender = ctx.scale(ctx.font.font_descender());

    let (advance, glyph_ascent, glyph_descent) = if let Some(gid) = glyph_id {
        (
            ctx.scale(ctx.font.glyph_advance(gid)),
            ctx.scale(ctx.font.glyph_ascent(gid)),
            ctx.scale(ctx.font.glyph_descent(gid)),
        )
    } else {
        // Fallback for missing glyphs (typical proportions)
        (ctx.size * 0.55, ctx.size * 0.7, ctx.size * 0.2)
    };

    // Glyph y is where egui places the TEXT BOX top (font ascender line).
    // egui's LEFT_TOP alignment places the text box top at the given y.
    // So we set y = -font_ascender to put baseline at y=0 in fragment coords.
    // This ensures consistent positioning with egui's rendering model.
    Fragment {
        items: vec![Item::Glyph {
            x: 0.0,
            y: -font_ascender, // text box top relative to baseline
            chars: chars.clone(),
            font_size: ctx.size,
            advance,
            color: Rgba::BLACK,
        }],
        width: advance,
        ascent: font_ascender,    // Use font ascender for display list bounds
        descent: font_descender,  // Use font descender for display list bounds
        base_ascent: glyph_ascent,   // Use glyph ascent for script positioning
        base_descent: glyph_descent, // Use glyph descent for script positioning
        is_text_like: true, // Single glyph is text-like
    }
}

/// Layout scripts (superscript/subscript).
/// Follows Typst's typst-layout/src/math/scripts.rs exactly.
fn layout_scripts(scripts: &ScriptsExpr, ctx: &mut LayoutCtx) -> Fragment {
    // Layout base at current size
    let base = layout_expr(&scripts.base, ctx);

    // Layout superscript at script size
    let sup = scripts.sup.as_ref().map(|s| {
        ctx.enter_script();
        let frag = layout_expr(s, ctx);
        ctx.exit_script();
        frag
    });

    // Layout subscript at script size
    let sub = scripts.sub.as_ref().map(|s| {
        ctx.enter_script();
        let frag = layout_expr(s, ctx);
        ctx.exit_script();
        frag
    });

    // Compute script shifts using OpenType MATH table values
    let (shift_up, shift_down) = compute_script_shifts(ctx, &base, sup.as_ref(), sub.as_ref());

    // Calculate final metrics
    let sup_ascent = sup.as_ref().map(|s| shift_up + s.ascent).unwrap_or(0.0);
    let sub_descent = sub.as_ref().map(|s| shift_down + s.descent).unwrap_or(0.0);

    let ascent = base.ascent.max(sup_ascent);
    let descent = base.descent.max(sub_descent);

    // Get script widths before consuming fragments
    let sup_width = sup.as_ref().map(|s| s.width).unwrap_or(0.0);
    let sub_width = sub.as_ref().map(|s| s.width).unwrap_or(0.0);
    let script_width = sup_width.max(sub_width);

    // Position items
    let base_width = base.width;
    let base_ascent = base.base_ascent;
    let base_descent = base.base_descent;
    let mut items = base.items;

    // Position superscript: to the right of base, shifted up
    if let Some(sup_frag) = sup {
        let sup_y = -shift_up; // negative = up from baseline
        for item in sup_frag.items {
            items.push(offset_item(item, base_width, sup_y));
        }
    }

    // Position subscript: to the right of base, shifted down
    if let Some(sub_frag) = sub {
        let sub_y = shift_down; // positive = down from baseline
        for item in sub_frag.items {
            items.push(offset_item(item, base_width, sub_y));
        }
    }

    Fragment {
        items,
        width: base_width + script_width,
        ascent,
        descent,
        base_ascent, // Preserve the original base metrics
        base_descent,
        is_text_like: false, // Scripts are not text-like
    }
}

/// Compute script shifts using OpenType MATH table values.
/// Based on Typst's compute_script_shifts in scripts.rs:313-377
fn compute_script_shifts(
    ctx: &LayoutCtx,
    base: &Fragment,
    sup: Option<&Fragment>,
    sub: Option<&Fragment>,
) -> (f64, f64) {
    // Get font metrics scaled to current size
    let sup_shift_up = if ctx.cramped {
        ctx.scale(ctx.font.superscript_shift_up_cramped())
    } else {
        ctx.scale(ctx.font.superscript_shift_up())
    };
    let sup_bottom_min = ctx.scale(ctx.font.superscript_bottom_min());
    let sup_drop_max = ctx.scale(ctx.font.superscript_baseline_drop_max());
    let sup_bottom_max_with_sub = ctx.scale(ctx.font.superscript_bottom_max_with_subscript());
    let gap_min = ctx.scale(ctx.font.sub_superscript_gap_min());
    let sub_shift_down = ctx.scale(ctx.font.subscript_shift_down());
    let sub_top_max = ctx.scale(ctx.font.subscript_top_max());
    let sub_drop_min = ctx.scale(ctx.font.subscript_baseline_drop_min());

    let mut shift_up: f64 = 0.0;
    let mut shift_down: f64 = 0.0;
    let is_text_like = base.is_text_like;

    // Calculate superscript shift
    if let Some(sup_frag) = sup {
        let base_ascent = base.base_ascent;
        shift_up = shift_up
            .max(sup_shift_up)
            // For text-like bases, skip the ascent-based adjustment (Typst behavior)
            .max(if is_text_like { 0.0 } else { base_ascent - sup_drop_max })
            .max(sup_bottom_min + sup_frag.descent);
    }

    // Calculate subscript shift
    if let Some(sub_frag) = sub {
        let base_descent = base.base_descent;
        shift_down = shift_down
            .max(sub_shift_down)
            // For text-like bases, skip the descent-based adjustment (Typst behavior)
            .max(if is_text_like { 0.0 } else { base_descent + sub_drop_min })
            .max(sub_frag.ascent - sub_top_max);
    }

    // Adjust gap if both sup and sub are present
    if let (Some(sup_frag), Some(sub_frag)) = (sup, sub) {
        let sup_bottom = shift_up - sup_frag.descent;
        let sub_top = sub_frag.ascent - shift_down;
        let gap = sup_bottom - sub_top;

        if gap < gap_min {
            let increase = gap_min - gap;
            let sup_only = (sup_bottom_max_with_sub - sup_bottom).clamp(0.0, increase);
            let rest = (increase - sup_only) / 2.0;
            shift_up += sup_only + rest;
            shift_down += rest;
        }
    }

    (shift_up, shift_down)
}

fn offset_item(item: Item, dx: f64, dy: f64) -> Item {
    match item {
        Item::Box { x, y, width, height, items } => Item::Box {
            x: x + dx,
            y: y + dy,
            width,
            height,
            items,
        },
        Item::Glyph { x, y, chars, font_size, advance, color } => Item::Glyph {
            x: x + dx,
            y: y + dy,
            chars,
            font_size,
            advance,
            color,
        },
        Item::Rect { x, y, width, height, fill, stroke } => Item::Rect {
            x: x + dx,
            y: y + dy,
            width,
            height,
            fill,
            stroke,
        },
        Item::Line { x1, y1, x2, y2, stroke } => Item::Line {
            x1: x1 + dx,
            y1: y1 + dy,
            x2: x2 + dx,
            y2: y2 + dy,
            stroke,
        },
        Item::Circle { cx, cy, r, fill, stroke } => Item::Circle {
            cx: cx + dx,
            cy: cy + dy,
            r,
            fill,
            stroke,
        },
        Item::Path { commands, fill, stroke } => {
            let commands = commands.into_iter().map(|cmd| match cmd {
                crate::PathCmd::MoveTo(x, y) => crate::PathCmd::MoveTo(x + dx, y + dy),
                crate::PathCmd::LineTo(x, y) => crate::PathCmd::LineTo(x + dx, y + dy),
                crate::PathCmd::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                    crate::PathCmd::CubicTo(c1x + dx, c1y + dy, c2x + dx, c2y + dy, x + dx, y + dy)
                }
                crate::PathCmd::QuadTo(cx, cy, x, y) => {
                    crate::PathCmd::QuadTo(cx + dx, cy + dy, x + dx, y + dy)
                }
                crate::PathCmd::Close => crate::PathCmd::Close,
            }).collect();
            Item::Path { commands, fill, stroke }
        }
    }
}

/// Layout a fraction (numerator over denominator).
/// Follows Typst's typst-layout/src/math/fraction.rs
fn layout_frac(frac: &FracExpr, ctx: &mut LayoutCtx) -> Fragment {
    // Layout numerator and denominator
    // Fractions switch to non-display style for their contents
    let saved_display = ctx.display_style;
    ctx.display_style = false;

    let num = layout_expr(&frac.numerator, ctx);
    let denom = layout_expr(&frac.denominator, ctx);

    ctx.display_style = saved_display;

    // Get font metrics
    let axis = ctx.scale(ctx.font.axis_height());
    let thickness = ctx.scale(ctx.font.fraction_rule_thickness());

    let (shift_up, shift_down, num_min, denom_min) = if ctx.is_display() {
        (
            ctx.scale(ctx.font.fraction_numerator_display_style_shift_up()),
            ctx.scale(ctx.font.fraction_denominator_display_style_shift_down()),
            ctx.scale(ctx.font.fraction_num_display_style_gap_min()),
            ctx.scale(ctx.font.fraction_denom_display_style_gap_min()),
        )
    } else {
        (
            ctx.scale(ctx.font.fraction_numerator_shift_up()),
            ctx.scale(ctx.font.fraction_denominator_shift_down()),
            ctx.scale(ctx.font.fraction_numerator_gap_min()),
            ctx.scale(ctx.font.fraction_denominator_gap_min()),
        )
    };

    // Calculate gaps (ensuring minimums)
    // num_gap = distance from num bottom to fraction bar top
    // denom_gap = distance from fraction bar bottom to denom top
    let num_gap = (shift_up - (axis + thickness / 2.0) - num.descent).max(num_min);
    let denom_gap = (shift_down + (axis - thickness / 2.0) - denom.ascent).max(denom_min);

    // Calculate dimensions
    let line_width = num.width.max(denom.width);
    let width = line_width;
    let _height = num.ascent + num.descent + num_gap + thickness + denom_gap + denom.ascent + denom.descent;

    // Positions (in fragment coords where baseline is at y=0, positive y = down)
    // The fraction bar is centered on the math axis (above baseline = negative y)
    let bar_y = -axis; // center of bar relative to baseline
    let num_baseline_y = bar_y - thickness / 2.0 - num_gap - num.descent;
    let denom_baseline_y = bar_y + thickness / 2.0 + denom_gap + denom.ascent;

    // Ascent = distance from baseline to top
    let ascent = -num_baseline_y + num.ascent;
    let descent = denom_baseline_y + denom.descent;

    // Build items
    let mut items = Vec::new();

    // Numerator (centered)
    let num_x = (width - num.width) / 2.0;
    for item in num.items {
        items.push(offset_item(item, num_x, num_baseline_y));
    }

    // Fraction bar
    items.push(Item::Line {
        x1: 0.0,
        y1: -axis, // relative to baseline, y increases down
        x2: line_width,
        y2: -axis,
        stroke: Stroke::new(thickness, Rgba::BLACK),
    });

    // Denominator (centered)
    let denom_x = (width - denom.width) / 2.0;
    for item in denom.items {
        items.push(offset_item(item, denom_x, denom_baseline_y));
    }

    Fragment {
        items,
        width,
        ascent,
        descent,
        base_ascent: ascent,
        base_descent: descent,
        is_text_like: false,
    }
}

/// Layout a radical (square root or nth root).
/// Simplified version - draws a basic √ symbol without glyph stretching.
fn layout_radical(radical: &RadicalExpr, ctx: &mut LayoutCtx) -> Fragment {
    // Layout the radicand (content under the root)
    let radicand = layout_expr(&radical.radicand, ctx);

    // Get font metrics
    let thickness = ctx.scale(ctx.font.radical_rule_thickness());
    let gap = if ctx.is_display() {
        ctx.scale(ctx.font.radical_display_style_vertical_gap())
    } else {
        ctx.scale(ctx.font.radical_vertical_gap())
    };
    let extra_ascender = ctx.scale(ctx.font.radical_extra_ascender());

    // Calculate dimensions
    // The radical symbol width - simplified as a proportion of height
    let radical_height = radicand.ascent + radicand.descent + gap + thickness;
    let radical_width = radical_height * 0.6; // Approximate width of √ symbol

    let total_width = radical_width + radicand.width;
    let overbar_y = -(radicand.ascent + gap + thickness / 2.0);

    // Ascent includes the overbar and extra ascender
    let ascent = radicand.ascent + gap + thickness + extra_ascender;
    let descent = radicand.descent;

    let mut items = Vec::new();

    // Draw simplified radical symbol using lines
    // The radical consists of: a small hook, a descending line, and an ascending line
    let hook_x = 0.0;
    let hook_y = -radicand.ascent * 0.5; // Middle of radicand
    let valley_x = radical_width * 0.3;
    let valley_y = descent; // Bottom
    let peak_x = radical_width;
    let peak_y = overbar_y;

    // Hook (small horizontal part)
    items.push(Item::Line {
        x1: hook_x,
        y1: hook_y,
        x2: hook_x + radical_width * 0.1,
        y2: hook_y,
        stroke: Stroke::new(thickness * 0.7, Rgba::BLACK),
    });

    // Descending line (from hook to valley)
    items.push(Item::Line {
        x1: hook_x + radical_width * 0.1,
        y1: hook_y,
        x2: valley_x,
        y2: valley_y,
        stroke: Stroke::new(thickness * 0.7, Rgba::BLACK),
    });

    // Ascending line (from valley to peak) - thicker
    items.push(Item::Line {
        x1: valley_x,
        y1: valley_y,
        x2: peak_x,
        y2: peak_y,
        stroke: Stroke::new(thickness, Rgba::BLACK),
    });

    // Overbar (horizontal line over radicand)
    items.push(Item::Line {
        x1: peak_x,
        y1: overbar_y,
        x2: total_width,
        y2: overbar_y,
        stroke: Stroke::new(thickness, Rgba::BLACK),
    });

    // Radicand content
    for item in radicand.items {
        items.push(offset_item(item, radical_width, 0.0));
    }

    // Handle index (for nth roots) if present
    if let Some(ref index_expr) = radical.index {
        ctx.enter_script();
        let index = layout_expr(index_expr, ctx);
        ctx.exit_script();

        let kern_before = ctx.scale(ctx.font.radical_kern_before_degree());
        let kern_after = ctx.scale(ctx.font.radical_kern_after_degree());
        let raise_percent = ctx.font.radical_degree_bottom_raise_percent();

        // Position index above and to the left of the radical
        let index_x = kern_before;
        let shift_up = raise_percent * (ascent - descent) + index.descent;
        let index_y = -shift_up - index.ascent + index.descent;

        for item in index.items {
            items.push(offset_item(item, index_x, index_y));
        }

        // Adjust width to include index
        let new_width = (kern_before + index.width + kern_after).max(0.0) + total_width;

        // Shift all existing items to make room for index
        let shift_x = (kern_before + index.width + kern_after).max(0.0);
        let items: Vec<Item> = items
            .into_iter()
            .map(|item| offset_item(item, shift_x, 0.0))
            .collect();

        return Fragment {
            items,
            width: new_width,
            ascent: ascent.max(shift_up + index.ascent),
            descent,
            base_ascent: ascent,
            base_descent: descent,
            is_text_like: false,
        };
    }

    Fragment {
        items,
        width: total_width,
        ascent,
        descent,
        base_ascent: ascent,
        base_descent: descent,
        is_text_like: false,
    }
}

/// Layout a fenced expression (parentheses, brackets, etc.).
/// Simplified version - uses fixed-size delimiters without stretching.
fn layout_fenced(fenced: &FencedExpr, ctx: &mut LayoutCtx) -> Fragment {
    // Layout the content
    let content = layout_expr(&fenced.content, ctx);

    // Get delimiter glyphs
    let open_char = fenced.open.unwrap_or('(');
    let close_char = fenced.close.unwrap_or(')');

    // Layout delimiters as glyphs
    let mut open_chars: SmallVec<[char; 2]> = SmallVec::new();
    open_chars.push(open_char);
    let open = layout_glyph(&open_chars, ctx);

    let mut close_chars: SmallVec<[char; 2]> = SmallVec::new();
    close_chars.push(close_char);
    let close = layout_glyph(&close_chars, ctx);

    // For now, use fixed-size delimiters (no stretching)
    // TODO: Implement delimiter stretching for tall content

    // Calculate total width
    let width = open.width + content.width + close.width;

    // Use the maximum ascent/descent from content and delimiters
    let ascent = content.ascent.max(open.ascent).max(close.ascent);
    let descent = content.descent.max(open.descent).max(close.descent);

    // Build items
    let mut items = Vec::new();

    // Opening delimiter
    let mut cursor_x = 0.0;
    for item in open.items {
        items.push(offset_item(item, cursor_x, 0.0));
    }
    cursor_x += open.width;

    // Content
    for item in content.items {
        items.push(offset_item(item, cursor_x, 0.0));
    }
    cursor_x += content.width;

    // Closing delimiter
    for item in close.items {
        items.push(offset_item(item, cursor_x, 0.0));
    }

    Fragment {
        items,
        width,
        ascent,
        descent,
        base_ascent: content.base_ascent,
        base_descent: content.base_descent,
        is_text_like: false,
    }
}

/// Check if two rectangles overlap (with a small tolerance).
#[cfg(test)]
fn rects_overlap(r1: (f64, f64, f64, f64), r2: (f64, f64, f64, f64)) -> bool {
    let (x1, y1, w1, h1) = r1;
    let (x2, y2, w2, h2) = r2;
    let tolerance = 0.1; // Allow tiny overlap due to floating point

    // Check if r1 is completely to the left or right of r2
    let x_overlap = x1 + w1 > x2 + tolerance && x2 + w2 > x1 + tolerance;
    // Check if r1 is completely above or below r2
    let y_overlap = y1 + h1 > y2 + tolerance && y2 + h2 > y1 + tolerance;

    x_overlap && y_overlap
}

/// Validate that no glyphs in a display list overlap horizontally.
/// Returns a list of overlapping glyph pairs (for error reporting).
#[cfg(test)]
fn find_overlapping_glyphs(display_list: &crate::DisplayList) -> Vec<(usize, usize)> {
    let mut overlaps = Vec::new();
    let glyphs: Vec<_> = display_list
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| {
            if let Item::Glyph { x, y, font_size, advance, .. } = item {
                Some((i, (*x, *y, *advance, *font_size)))
            } else {
                None
            }
        })
        .collect();

    for i in 0..glyphs.len() {
        for j in (i + 1)..glyphs.len() {
            let (idx1, rect1) = glyphs[i];
            let (idx2, rect2) = glyphs[j];
            if rects_overlap(rect1, rect2) {
                overlaps.push((idx1, idx2));
            }
        }
    }

    overlaps
}

#[cfg(test)]
mod tests {
    use super::*;
    use chow::math::{MathExpr, GlyphExpr, MathClass, SpaceKind};
    use smallvec::smallvec;

    /// Mock font for testing.
    struct MockFont;

    impl MathFont for MockFont {
        fn font_ascender(&self) -> f64 { 0.8 }
        fn font_descender(&self) -> f64 { 0.2 }
        fn glyph_advance(&self, _glyph_id: u16) -> f64 { 0.5 }
        fn glyph_ascent(&self, _glyph_id: u16) -> f64 { 0.7 }
        fn glyph_descent(&self, _glyph_id: u16) -> f64 { 0.1 }
        fn glyph_id(&self, _c: char) -> Option<u16> { Some(1) }

        // Script constants
        fn superscript_shift_up(&self) -> f64 { 0.35 }
        fn superscript_shift_up_cramped(&self) -> f64 { 0.29 }
        fn superscript_bottom_min(&self) -> f64 { 0.13 }
        fn superscript_baseline_drop_max(&self) -> f64 { 0.39 }
        fn superscript_bottom_max_with_subscript(&self) -> f64 { 0.39 }
        fn subscript_shift_down(&self) -> f64 { 0.14 }
        fn subscript_top_max(&self) -> f64 { 0.39 }
        fn subscript_baseline_drop_min(&self) -> f64 { 0.05 }
        fn sub_superscript_gap_min(&self) -> f64 { 0.15 }
        fn space_after_script(&self) -> f64 { 0.05 }

        // Fraction constants
        fn axis_height(&self) -> f64 { 0.25 }
        fn fraction_rule_thickness(&self) -> f64 { 0.04 }
        fn fraction_numerator_display_style_shift_up(&self) -> f64 { 0.68 }
        fn fraction_numerator_shift_up(&self) -> f64 { 0.39 }
        fn fraction_denominator_display_style_shift_down(&self) -> f64 { 0.68 }
        fn fraction_denominator_shift_down(&self) -> f64 { 0.39 }
        fn fraction_num_display_style_gap_min(&self) -> f64 { 0.15 }
        fn fraction_numerator_gap_min(&self) -> f64 { 0.08 }
        fn fraction_denom_display_style_gap_min(&self) -> f64 { 0.15 }
        fn fraction_denominator_gap_min(&self) -> f64 { 0.08 }

        // Radical constants
        fn radical_rule_thickness(&self) -> f64 { 0.04 }
        fn radical_display_style_vertical_gap(&self) -> f64 { 0.15 }
        fn radical_vertical_gap(&self) -> f64 { 0.08 }
        fn radical_extra_ascender(&self) -> f64 { 0.04 }
        fn radical_kern_before_degree(&self) -> f64 { 0.28 }
        fn radical_kern_after_degree(&self) -> f64 { -0.36 }
        fn radical_degree_bottom_raise_percent(&self) -> f64 { 0.65 }
    }

    fn glyph(c: char) -> MathExpr {
        MathExpr::Glyph(GlyphExpr {
            chars: smallvec![c],
            class: MathClass::Normal,
        })
    }

    fn glyph_with_class(c: char, class: MathClass) -> MathExpr {
        MathExpr::Glyph(GlyphExpr {
            chars: smallvec![c],
            class,
        })
    }

    fn do_layout(expr: &MathExpr) -> crate::DisplayList {
        let config = LayoutConfig::default();
        layout(expr, &MockFont, &config)
    }

    #[test]
    fn test_no_overlap_single_glyph() {
        let expr = glyph('x');
        let dl = do_layout(&expr);
        let overlaps = find_overlapping_glyphs(&dl);
        assert!(overlaps.is_empty(), "Overlapping glyphs in single 'x': {:?}", overlaps);
    }

    #[test]
    fn test_no_overlap_two_glyphs() {
        // a b (group of two glyphs)
        let expr = MathExpr::Group(vec![glyph('a'), glyph('b')]);
        let dl = do_layout(&expr);
        let overlaps = find_overlapping_glyphs(&dl);
        assert!(overlaps.is_empty(), "Overlapping glyphs in 'ab': {:?}", overlaps);
    }

    #[test]
    fn test_no_overlap_with_space() {
        // a + b with space
        let expr = MathExpr::Group(vec![
            glyph('a'),
            MathExpr::Space(SpaceKind::Medium),
            glyph_with_class('+', MathClass::Binary),
            MathExpr::Space(SpaceKind::Medium),
            glyph('b'),
        ]);
        let dl = do_layout(&expr);
        let overlaps = find_overlapping_glyphs(&dl);
        assert!(overlaps.is_empty(), "Overlapping glyphs in 'a + b': {:?}", overlaps);
    }

    #[test]
    fn test_space_has_width() {
        let config = LayoutConfig::default();
        let ctx = LayoutCtx::new(&MockFont, config);

        // Thin space should have non-zero width
        let thin_width = ctx.scale(1.0 / 6.0);
        assert!(thin_width > 0.0, "Thin space should have positive width");

        // Medium space
        let medium_width = ctx.scale(2.0 / 9.0);
        assert!(medium_width > thin_width, "Medium space should be wider than thin");

        // Thick space
        let thick_width = ctx.scale(5.0 / 18.0);
        assert!(thick_width > medium_width, "Thick space should be wider than medium");
    }

    #[test]
    fn test_glyphs_positioned_sequentially() {
        // Verify that glyphs in a group are positioned one after another
        let expr = MathExpr::Group(vec![glyph('a'), glyph('b'), glyph('c')]);
        let dl = do_layout(&expr);

        let glyph_positions: Vec<f64> = dl.items.iter().filter_map(|item| {
            if let Item::Glyph { x, .. } = item { Some(*x) } else { None }
        }).collect();

        // Each glyph should be at a different x position
        assert_eq!(glyph_positions.len(), 3);
        assert!(glyph_positions[0] < glyph_positions[1], "Second glyph should be after first");
        assert!(glyph_positions[1] < glyph_positions[2], "Third glyph should be after second");
    }
}
