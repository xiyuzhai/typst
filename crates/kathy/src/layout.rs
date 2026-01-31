//! Layout engine for math expressions.
//!
//! Takes chow AST + MathFont → DisplayList with correct positioning.
//! Script positioning follows Typst's typst-layout/src/math/scripts.rs.

use crate::font::MathFont;
use crate::{DisplayList, Item, Rgba};
use chow::math::{MathExpr, ScriptsExpr};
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
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            font_size: 12.0,
            script_ratio: 0.7,
            script_script_ratio: 0.5,
        }
    }
}

/// A laid out fragment with metrics.
struct Fragment {
    items: Vec<Item>,
    /// Width of the fragment.
    width: f64,
    /// Ascent (distance from baseline to top, positive).
    ascent: f64,
    /// Descent (distance from baseline to bottom, positive).
    descent: f64,
}

impl Fragment {
    fn height(&self) -> f64 {
        self.ascent + self.descent
    }
}

/// Layout context.
struct LayoutCtx<'a> {
    font: &'a dyn MathFont,
    config: LayoutConfig,
    /// Current font size (changes for scripts).
    size: f64,
    /// Current script depth (0 = normal, 1 = script, 2 = scriptscript).
    depth: u8,
}

impl<'a> LayoutCtx<'a> {
    fn new(font: &'a dyn MathFont, config: LayoutConfig) -> Self {
        let size = config.font_size;
        Self { font, config, size, depth: 0 }
    }

    fn enter_script(&mut self) {
        if self.depth == 0 {
            self.size = self.config.font_size * self.config.script_ratio;
            self.depth = 1;
        } else if self.depth == 1 {
            self.size = self.config.font_size * self.config.script_script_ratio;
            self.depth = 2;
        }
    }

    fn exit_script(&mut self) {
        if self.depth == 1 {
            self.size = self.config.font_size;
            self.depth = 0;
        } else if self.depth == 2 {
            self.size = self.config.font_size * self.config.script_ratio;
            self.depth = 1;
        }
    }

    /// Scale an em-relative value to points at current size.
    fn scale(&self, value_em: f64) -> f64 {
        value_em * self.size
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
            // Glyph y is now the TOP of the glyph (for egui LEFT_TOP alignment)
            // Height is approximately font_size (ascent + descent)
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
        MathExpr::Frac(_) => todo!("Fraction layout"),
        MathExpr::Radical(_) => todo!("Radical layout"),
        MathExpr::Fenced(_) => todo!("Fenced layout"),
        MathExpr::Space(_) => Fragment {
            items: vec![],
            width: 0.0,
            ascent: 0.0,
            descent: 0.0,
        },
    }
}

fn layout_group(exprs: &[MathExpr], ctx: &mut LayoutCtx) -> Fragment {
    let mut items = Vec::new();
    let mut cursor_x: f64 = 0.0;
    let mut max_ascent: f64 = 0.0;
    let mut max_descent: f64 = 0.0;

    for e in exprs {
        let frag = layout_expr(e, ctx);
        max_ascent = max_ascent.max(frag.ascent);
        max_descent = max_descent.max(frag.descent);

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
    }
}

fn layout_glyph(chars: &SmallVec<[char; 2]>, ctx: &mut LayoutCtx) -> Fragment {
    // Get glyph metrics from font (in em units, then scale to points)
    let c = chars.first().copied().unwrap_or('?');
    let glyph_id = ctx.font.glyph_id(c);

    let (advance, ascent, descent) = if let Some(gid) = glyph_id {
        (
            ctx.scale(ctx.font.glyph_advance(gid)),
            ctx.scale(ctx.font.glyph_ascent(gid)),
            ctx.scale(ctx.font.glyph_descent(gid)),
        )
    } else {
        // Fallback for missing glyphs (typical proportions)
        (ctx.size * 0.55, ctx.size * 0.7, ctx.size * 0.2)
    };

    // Glyph y is the TOP of the glyph (for egui LEFT_TOP alignment)
    // Baseline is at y=0 in fragment coords, so top is at -ascent
    Fragment {
        items: vec![Item::Glyph {
            x: 0.0,
            y: -ascent, // top of glyph relative to baseline
            chars: chars.clone(),
            font_size: ctx.size,
            advance,
            color: Rgba::BLACK,
        }],
        width: advance,
        ascent,
        descent,
    }
}

/// Layout scripts (superscript/subscript).
/// Follows Typst's typst-layout/src/math/scripts.rs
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
    // Get font metrics (already scaled to current size)
    let sup_shift_up = ctx.scale(ctx.font.superscript_shift_up());
    let sup_bottom_min = ctx.scale(ctx.font.superscript_bottom_min());
    let sup_drop_max = ctx.scale(ctx.font.superscript_baseline_drop_max());
    let sup_bottom_max_with_sub = ctx.scale(ctx.font.superscript_bottom_max_with_subscript());
    let gap_min = ctx.scale(ctx.font.sub_superscript_gap_min());
    let sub_shift_down = ctx.scale(ctx.font.subscript_shift_down());
    let sub_top_max = ctx.scale(ctx.font.subscript_top_max());
    let sub_drop_min = ctx.scale(ctx.font.subscript_baseline_drop_min());

    let mut shift_up: f64 = 0.0;
    let mut shift_down: f64 = 0.0;

    // Calculate superscript shift
    if let Some(sup_frag) = sup {
        shift_up = shift_up
            .max(sup_shift_up)
            .max(base.ascent - sup_drop_max)
            .max(sup_bottom_min + sup_frag.descent);
    }

    // Calculate subscript shift
    if let Some(sub_frag) = sub {
        shift_down = shift_down
            .max(sub_shift_down)
            .max(base.descent + sub_drop_min)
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
