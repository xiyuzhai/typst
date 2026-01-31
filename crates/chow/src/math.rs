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
