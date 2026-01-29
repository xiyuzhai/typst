//! Kathy - Immediate-mode display list for 2D rendering.
//!
//! A simple, flat, purely logical representation of things to be drawn.
//! Designed for easy rendering in immediate-mode UIs like egui.
//!
//! Similar to text galley but more general - supports text, shapes, paths, SVG, etc.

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

/// A single drawable item with absolute position.
#[derive(Debug, Clone)]
pub enum Item {
    /// Text at a position
    Text {
        x: f64,
        y: f64,
        text: String,
        font_size: f64,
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
