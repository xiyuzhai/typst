//! Kathy - Immediate-mode display list for 2D rendering with font support.
//!
//! A simple, flat, purely logical representation of things to be drawn.
//! Designed for easy rendering in immediate-mode UIs like egui.
//!
//! Similar to text galley but more general - supports text, shapes, paths, SVG, etc.
//!
//! # Architecture
//!
//! kathy = chow AST + fonts → positioned display list
//!
//! - **chow**: Math AST with font styles (mathbb, mathcal, etc.)
//! - **kathy**: Display list with actual fonts, does layout using OpenType MATH table
//!
//! # Coordinate System
//!
//! - Origin (0, 0) is at **top-left**
//! - X increases to the **right**
//! - Y increases **downward**
//! - Units are **points** (1 point = 1/72 inch)
//!
//! # Rendering at Different Proportions
//!
//! The `width` and `height` fields define the logical bounding box. When rendering:
//! - Use uniform scaling (same scale for X and Y) to preserve proportions
//! - If you scale X and Y differently, the content will be distorted
//! - The `PaintConfig::scale` in typst-egui applies uniform scaling

mod font;
mod layout;

pub use font::MathFont;
pub use layout::{layout, LayoutConfig};

/// A display list - a flat sequence of items to draw.
#[derive(Debug, Clone, Default)]
pub struct DisplayList {
    /// Bounding box width in points
    pub width: f64,
    /// Bounding box height in points
    pub height: f64,
    /// Items to draw, in order
    pub items: Vec<Item>,
}

/// A single drawable item with position relative to parent.
#[derive(Debug, Clone)]
pub enum Item {
    /// A nested box containing child items.
    /// Positions of children are relative to this box's origin.
    Box {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        items: Vec<Item>,
    },
    /// A single glyph at a position.
    ///
    /// A glyph is one visual unit from the font. Usually one char, but can be
    /// multiple chars for ligatures (e.g., "fi" → one glyph) or multi-byte UTF-8.
    Glyph {
        x: f64,
        y: f64,
        /// The character(s) this glyph represents. Usually 1 char, but can be
        /// 2+ for ligatures.
        chars: smallvec::SmallVec<[char; 2]>,
        font_size: f64,
        /// Actual glyph advance from Typst's font metrics (cursor movement)
        advance: f64,
        color: Rgba,
    },
    /// Filled/stroked rectangle
    Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        fill: Option<Rgba>,
        stroke: Option<Stroke>,
    },
    /// Line segment
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        stroke: Stroke,
    },
    /// SVG-style path
    Path {
        commands: Vec<PathCmd>,
        fill: Option<Rgba>,
        stroke: Option<Stroke>,
    },
    /// Circle
    Circle {
        cx: f64,
        cy: f64,
        r: f64,
        fill: Option<Rgba>,
        stroke: Option<Stroke>,
    },
}

/// SVG-style path commands.
#[derive(Debug, Clone, Copy)]
pub enum PathCmd {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    CubicTo(f64, f64, f64, f64, f64, f64), // c1x, c1y, c2x, c2y, x, y
    QuadTo(f64, f64, f64, f64),             // cx, cy, x, y
    Close,
}

/// RGBA color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0, a: 255 };
    pub const WHITE: Self = Self { r: 255, g: 255, b: 255, a: 255 };
    pub const RED: Self = Self { r: 255, g: 0, b: 0, a: 255 };
    pub const GREEN: Self = Self { r: 0, g: 255, b: 0, a: 255 };
    pub const BLUE: Self = Self { r: 0, g: 0, b: 255, a: 255 };
    pub const TRANSPARENT: Self = Self { r: 0, g: 0, b: 0, a: 0 };

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
}

/// Stroke style.
#[derive(Debug, Clone, Copy)]
pub struct Stroke {
    pub width: f64,
    pub color: Rgba,
}

impl Stroke {
    pub const fn new(width: f64, color: Rgba) -> Self {
        Self { width, color }
    }
}
