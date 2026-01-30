//! Math AST (Abstract Syntax Tree).
//!
//! This module defines a universal AST for math expressions.
//! Mirrors Typst's MathKind structure but is source-agnostic.
//!
//! # Pipeline
//!
//! ```text
//! typst source → typst ast → chow ast (font styles) → kathy (layout with fonts)
//! tex source   → tex ast   → chow ast (font styles) → kathy (layout with fonts)
//! ```
//!
//! # CRITICAL: chow does NOT do layout
//!
//! - chow = AST with font STYLES (mathbb, mathcal, etc.)
//! - kathy = display list with actual FONTS (does layout)
//!
//! Layout requires font metrics from OpenType MATH table.
//! Since chow has no font access, layout MUST happen in kathy.
//!
//! The `layout()` function in this file is BROKEN and should be removed.
//! It was a mistake to put layout here.

use smallvec::SmallVec;

/// A math expression item.
#[derive(Debug, Clone)]
pub enum MathExpr {
    /// A group of items laid out horizontally.
    Group(Vec<MathExpr>),

    /// A single glyph (character).
    Glyph(GlyphExpr),

    /// A base with scripts (super/subscripts) attached.
    /// Example: x^2, a_1, x_i^n
    Scripts(Box<ScriptsExpr>),

    /// A fraction: numerator over denominator.
    Frac(Box<FracExpr>),

    /// A radical (root).
    Radical(Box<RadicalExpr>),

    /// Delimited expression: (x), [x], {x}, etc.
    Fenced(Box<FencedExpr>),

    /// Explicit spacing.
    Space(SpaceKind),
}

/// A single glyph.
#[derive(Debug, Clone)]
pub struct GlyphExpr {
    /// The character(s). Usually 1, but can be 2+ for ligatures.
    pub chars: SmallVec<[char; 2]>,
    /// Math class (for spacing).
    pub class: MathClass,
}

/// Scripts (superscript/subscript) attached to a base.
#[derive(Debug, Clone)]
pub struct ScriptsExpr {
    /// The base item.
    pub base: MathExpr,
    /// Top attachment (superscript).
    pub sup: Option<MathExpr>,
    /// Bottom attachment (subscript).
    pub sub: Option<MathExpr>,
}

/// A fraction.
#[derive(Debug, Clone)]
pub struct FracExpr {
    pub numerator: MathExpr,
    pub denominator: MathExpr,
}

/// A radical (root).
#[derive(Debug, Clone)]
pub struct RadicalExpr {
    /// The index (None for square root).
    pub index: Option<MathExpr>,
    /// The radicand (what's under the root).
    pub radicand: MathExpr,
}

/// A fenced (delimited) expression.
#[derive(Debug, Clone)]
pub struct FencedExpr {
    pub open: Option<char>,
    pub close: Option<char>,
    pub content: MathExpr,
}

/// Math class for spacing (following Unicode math class).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MathClass {
    #[default]
    Normal,
    Alphabetic,
    Binary,      // +, -, *, etc.
    Relation,    // =, <, >, etc.
    Opening,     // (, [, {
    Closing,     // ), ], }
    Punctuation, // ,, ;
    Large,       // sum, integral
    Space,
}

/// Spacing kinds.
#[derive(Debug, Clone, Copy)]
pub enum SpaceKind {
    /// Thin space (1/6 em)
    Thin,
    /// Medium space (2/9 em)
    Medium,
    /// Thick space (5/18 em)
    Thick,
}

// ============================================================================
// Layout
// ============================================================================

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

/// Layout context during rendering.
struct LayoutCtx {
    config: LayoutConfig,
    /// Current font size (changes for scripts).
    size: f64,
    /// Current script depth (0 = normal, 1 = script, 2 = scriptscript).
    depth: u8,
}

impl LayoutCtx {
    fn new(config: LayoutConfig) -> Self {
        let size = config.font_size;
        Self { config, size, depth: 0 }
    }

    /// Enter script level (for super/subscripts).
    fn enter_script(&mut self) {
        if self.depth == 0 {
            self.size = self.config.font_size * self.config.script_ratio;
            self.depth = 1;
        } else if self.depth == 1 {
            self.size = self.config.font_size * self.config.script_script_ratio;
            self.depth = 2;
        }
        // depth 2+ doesn't change size further
    }

    /// Exit script level.
    fn exit_script(&mut self) {
        if self.depth == 1 {
            self.size = self.config.font_size;
            self.depth = 0;
        } else if self.depth == 2 {
            self.size = self.config.font_size * self.config.script_ratio;
            self.depth = 1;
        }
    }
}

/// Layout a math expression to a kathy DisplayList.
///
/// # TODO: FIX BROKEN LAYOUT
///
/// Current implementation uses MADE-UP VALUES for positioning.
/// This is WRONG. Must be rewritten to follow Typst's math layout exactly.
/// See `crates/typst-layout/src/math/attach.rs` for correct script positioning.
pub fn layout(expr: &MathExpr, config: &LayoutConfig) -> kathy::DisplayList {
    let mut ctx = LayoutCtx::new(config.clone());
    let items = layout_expr(expr, &mut ctx);

    // Compute bounds
    let (width, height) = compute_bounds(&items);

    kathy::DisplayList { width, height, items }
}

fn layout_expr(expr: &MathExpr, ctx: &mut LayoutCtx) -> Vec<kathy::Item> {
    match expr {
        MathExpr::Group(exprs) => {
            let mut items = Vec::new();
            let mut cursor_x = 0.0;

            for e in exprs {
                let sub_items = layout_expr(e, ctx);
                let sub_width = items_width(&sub_items);
                // Offset items by cursor_x
                for item in sub_items {
                    items.push(offset_item(item, cursor_x, 0.0));
                }
                cursor_x += sub_width;
            }
            items
        }

        MathExpr::Glyph(glyph) => {
            let advance = estimate_advance(&glyph.chars, ctx.size);
            vec![kathy::Item::Glyph {
                x: 0.0,
                y: 0.0,
                chars: glyph.chars.clone(),
                font_size: ctx.size,
                advance,
                color: kathy::Rgba::BLACK,
            }]
        }

        MathExpr::Scripts(scripts) => {
            // FIXME: This entire section uses MADE-UP VALUES!
            // Must be rewritten to follow typst-layout/src/math/attach.rs
            // The correct values come from OpenType MATH table parameters.

            // Layout base
            let base_items = layout_expr(&scripts.base, ctx);
            let base_width = items_width(&base_items);
            let base_height = items_height(&base_items);

            // Layout superscript
            let sup_items = if let Some(sup) = &scripts.sup {
                ctx.enter_script();
                let items = layout_expr(sup, ctx);
                ctx.exit_script();
                // FIXME: -base_height * 0.5 is WRONG! See attach.rs for correct calculation.
                let sup_shift = -base_height * 0.5;
                items.into_iter()
                    .map(|i| offset_item(i, base_width, sup_shift))
                    .collect()
            } else {
                vec![]
            };

            // Layout subscript
            let sub_items = if let Some(sub) = &scripts.sub {
                ctx.enter_script();
                let items = layout_expr(sub, ctx);
                ctx.exit_script();
                // FIXME: base_height * 0.2 is WRONG! See attach.rs for correct calculation.
                let sub_shift = base_height * 0.2;
                items.into_iter()
                    .map(|i| offset_item(i, base_width, sub_shift))
                    .collect()
            } else {
                vec![]
            };

            // Combine into a Box
            let mut all_items = base_items;
            all_items.extend(sup_items);
            all_items.extend(sub_items);

            let (w, h) = compute_bounds(&all_items);

            vec![kathy::Item::Box {
                x: 0.0,
                y: 0.0,
                width: w,
                height: h,
                items: all_items,
            }]
        }

        MathExpr::Frac(_) => {
            todo!("Fraction layout")
        }

        MathExpr::Radical(_) => {
            todo!("Radical layout")
        }

        MathExpr::Fenced(_) => {
            todo!("Fenced layout")
        }

        MathExpr::Space(_) => {
            // Return empty for now
            vec![]
        }
    }
}

fn estimate_advance(chars: &SmallVec<[char; 2]>, font_size: f64) -> f64 {
    // Rough estimate: 0.55 * font_size per character
    chars.len() as f64 * font_size * 0.55
}

fn offset_item(item: kathy::Item, dx: f64, dy: f64) -> kathy::Item {
    match item {
        kathy::Item::Box { x, y, width, height, items } => kathy::Item::Box {
            x: x + dx,
            y: y + dy,
            width,
            height,
            items,
        },
        kathy::Item::Glyph { x, y, chars, font_size, advance, color } => kathy::Item::Glyph {
            x: x + dx,
            y: y + dy,
            chars,
            font_size,
            advance,
            color,
        },
        kathy::Item::Rect { x, y, width, height, fill, stroke } => kathy::Item::Rect {
            x: x + dx,
            y: y + dy,
            width,
            height,
            fill,
            stroke,
        },
        kathy::Item::Line { x1, y1, x2, y2, stroke } => kathy::Item::Line {
            x1: x1 + dx,
            y1: y1 + dy,
            x2: x2 + dx,
            y2: y2 + dy,
            stroke,
        },
        kathy::Item::Circle { cx, cy, r, fill, stroke } => kathy::Item::Circle {
            cx: cx + dx,
            cy: cy + dy,
            r,
            fill,
            stroke,
        },
        kathy::Item::Path { commands, fill, stroke } => {
            let commands = commands.into_iter().map(|cmd| match cmd {
                kathy::PathCmd::MoveTo(x, y) => kathy::PathCmd::MoveTo(x + dx, y + dy),
                kathy::PathCmd::LineTo(x, y) => kathy::PathCmd::LineTo(x + dx, y + dy),
                kathy::PathCmd::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                    kathy::PathCmd::CubicTo(c1x + dx, c1y + dy, c2x + dx, c2y + dy, x + dx, y + dy)
                }
                kathy::PathCmd::QuadTo(cx, cy, x, y) => {
                    kathy::PathCmd::QuadTo(cx + dx, cy + dy, x + dx, y + dy)
                }
                kathy::PathCmd::Close => kathy::PathCmd::Close,
            }).collect();
            kathy::Item::Path { commands, fill, stroke }
        }
    }
}

fn items_width(items: &[kathy::Item]) -> f64 {
    items.iter().map(|item| match item {
        kathy::Item::Glyph { x, advance, .. } => x + advance,
        kathy::Item::Box { x, width, .. } => x + width,
        kathy::Item::Rect { x, width, .. } => x + width,
        kathy::Item::Line { x1, x2, .. } => x1.max(*x2),
        kathy::Item::Circle { cx, r, .. } => cx + r,
        kathy::Item::Path { .. } => 0.0,
    }).fold(0.0, f64::max)
}

fn items_height(items: &[kathy::Item]) -> f64 {
    items.iter().map(|item| match item {
        kathy::Item::Glyph { font_size, .. } => *font_size,
        kathy::Item::Box { height, .. } => *height,
        kathy::Item::Rect { height, .. } => *height,
        kathy::Item::Line { y1, y2, .. } => (y2 - y1).abs(),
        kathy::Item::Circle { r, .. } => r * 2.0,
        kathy::Item::Path { .. } => 0.0,
    }).fold(0.0, f64::max)
}

fn compute_bounds(items: &[kathy::Item]) -> (f64, f64) {
    (items_width(items), items_height(items))
}
