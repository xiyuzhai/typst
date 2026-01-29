//! Frame painting utilities for egui.

use egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};
use epaint::Shape;
use typst_library::layout::{Abs, Frame, FrameItem, Point, Size, Transform};
use typst_library::visualize::{
    Color, ColorSpace, CurveItem, Geometry, Paint, Shape as TypstShape,
};

/// Configuration for painting Typst frames.
#[derive(Debug, Clone, Copy)]
pub struct PaintConfig {
    /// Scale factor from Typst points to egui pixels.
    pub scale: f32,
}

impl Default for PaintConfig {
    fn default() -> Self {
        Self { scale: 1.0 }
    }
}

/// Rendering state that tracks cumulative transforms.
#[derive(Debug, Clone, Copy)]
struct State {
    /// Cumulative transform from Typst coordinates to screen.
    transform: Transform,
    /// Scale factor.
    scale: f32,
}

impl State {
    fn new(scale: f32) -> Self {
        Self {
            transform: Transform::identity(),
            scale,
        }
    }

    /// Apply a translation to the current state.
    fn pre_translate(self, pos: Point) -> Self {
        Self {
            transform: self.transform.pre_concat(Transform::translate(pos.x, pos.y)),
            ..self
        }
    }

    /// Apply a transform to the current state.
    fn pre_concat(self, transform: Transform) -> Self {
        Self {
            transform: self.transform.pre_concat(transform),
            ..self
        }
    }

    /// Apply the transform to a point.
    /// Transform matrix: [sx kx tx]
    ///                   [ky sy ty]
    /// x' = sx*x + kx*y + tx
    /// y' = ky*x + sy*y + ty
    fn transform_point(&self, p: Point) -> Point {
        let t = &self.transform;
        let x = t.sx.of(p.x) + t.kx.of(p.y) + t.tx;
        let y = t.ky.of(p.x) + t.sy.of(p.y) + t.ty;
        Point::new(x, y)
    }

    /// Convert a Typst point to screen coordinates.
    fn to_screen(&self, p: Point, origin: Pos2) -> Pos2 {
        let transformed = self.transform_point(p);
        let x = (transformed.x.to_pt() as f32) * self.scale;
        let y = (transformed.y.to_pt() as f32) * self.scale;
        origin + Vec2::new(x, y)
    }

    /// Convert a Typst size to screen size (ignoring rotation/skew).
    fn size_to_screen(&self, s: Size) -> Vec2 {
        // For MVP, we just apply scale, ignoring rotation/skew in the transform
        let sx = self.transform.sx.get().abs() as f32;
        let sy = self.transform.sy.get().abs() as f32;
        Vec2::new(
            (s.x.to_pt() as f32) * sx * self.scale,
            (s.y.to_pt() as f32) * sy * self.scale,
        )
    }
}

/// Paint a Typst Frame onto an egui Painter.
///
/// # Arguments
/// * `painter` - The egui painter to draw to
/// * `origin` - The top-left position in screen coordinates
/// * `frame` - The Typst frame to render
/// * `config` - Rendering configuration
pub fn paint_frame(painter: &Painter, origin: Pos2, frame: &Frame, config: PaintConfig) {
    assert!(frame.items().len() > 0, "Frame has no items to render");
    let state = State::new(config.scale);
    paint_frame_inner(painter, origin, frame, state);
}

fn paint_frame_inner(painter: &Painter, origin: Pos2, frame: &Frame, state: State) {
    for (pos, item) in frame.items() {
        let state = state.pre_translate(*pos);

        match item {
            FrameItem::Group(group) => {
                eprintln!("paint: Group with {} items", group.frame.items().len());
                let state = state.pre_concat(group.transform);
                paint_frame_inner(painter, origin, &group.frame, state);
            }
            FrameItem::Text(text) => {
                eprintln!("paint: Text '{}' at {:?}", text.text, pos);
                paint_text(painter, origin, text, state);
            }
            FrameItem::Shape(shape, _span) => {
                eprintln!("paint: Shape {:?}", shape.geometry);
                paint_shape(painter, origin, shape, state);
            }
            FrameItem::Image(_image, _size, _span) => {
                panic!("Image rendering not implemented");
            }
            FrameItem::Link(_dest, _size) => {}
            FrameItem::Tag(_tag) => {}
        }
    }
}

/// Paint a TextItem using egui's built-in text rendering.
///
/// Note: This is an approximation. For pixel-perfect rendering,
/// we would need to render glyph outlines directly.
fn paint_text(
    painter: &Painter,
    origin: Pos2,
    text: &typst_library::text::TextItem,
    state: State,
) {
    let color = paint_to_color32(&text.fill);
    eprintln!("paint_text: color={:?}, fill={:?}", color, text.fill);
    // Force red for debugging
    let color = Color32::RED;
    let font_size = (text.size.to_pt() as f32) * state.scale;

    // Position glyphs individually for better accuracy
    let mut x = Abs::zero();
    for glyph in &text.glyphs {
        let x_offset = glyph.x_offset.at(text.size);
        let y_offset = glyph.y_offset.at(text.size);

        // Get the character(s) for this glyph
        let range = glyph.range();
        let glyph_text = &text.text[range.clone()];

        if !glyph_text.is_empty() {
            let pos = Point::new(x + x_offset, -y_offset);
            let screen_pos = state.to_screen(pos, origin);

            painter.text(
                screen_pos,
                egui::Align2::LEFT_BOTTOM,
                glyph_text,
                egui::FontId::proportional(font_size),
                color,
            );
        }

        x += glyph.x_advance.at(text.size);
    }
}

/// Paint a Typst Shape.
fn paint_shape(painter: &Painter, origin: Pos2, shape: &TypstShape, state: State) {
    match &shape.geometry {
        Geometry::Rect(size) => {
            let pos = state.to_screen(Point::zero(), origin);
            let size = state.size_to_screen(*size);
            let rect = Rect::from_min_size(pos, size);

            // Fill
            if let Some(fill) = &shape.fill {
                let color = paint_to_color32(fill);
                painter.rect_filled(rect, 0.0, color);
            }

            // Stroke
            if let Some(stroke) = &shape.stroke {
                let width = (stroke.thickness.to_pt() as f32) * state.scale;
                let color = paint_to_color32(&stroke.paint);
                painter.rect_stroke(rect, 0.0, Stroke::new(width, color), egui::StrokeKind::Outside);
            }
        }
        Geometry::Line(end) => {
            let start = state.to_screen(Point::zero(), origin);
            let end = state.to_screen(*end, origin);

            if let Some(stroke) = &shape.stroke {
                let width = (stroke.thickness.to_pt() as f32) * state.scale;
                let color = paint_to_color32(&stroke.paint);
                painter.add(Shape::line_segment([start, end], Stroke::new(width, color)));
            }
        }
        Geometry::Curve(curve) => {
            // Collect points from curve items
            let points: Vec<Pos2> = curve
                .0
                .iter()
                .filter_map(|elem| {
                    match elem {
                        CurveItem::Move(p) | CurveItem::Line(p) => {
                            Some(state.to_screen(*p, origin))
                        }
                        CurveItem::Cubic(_, _, p) => {
                            // For cubic curves, just use the endpoint for MVP
                            Some(state.to_screen(*p, origin))
                        }
                        CurveItem::Close => None,
                    }
                })
                .collect();

            // Draw fill if present
            if let Some(fill) = &shape.fill {
                let color = paint_to_color32(fill);
                if points.len() >= 3 {
                    painter.add(Shape::convex_polygon(points.clone(), color, Stroke::NONE));
                }
            }

            // Draw stroke if present
            if let Some(stroke) = &shape.stroke {
                let width = (stroke.thickness.to_pt() as f32) * state.scale;
                let color = paint_to_color32(&stroke.paint);
                if points.len() >= 2 {
                    painter.add(Shape::line(points, Stroke::new(width, color)));
                }
            }
        }
    }
}

/// Convert a Typst Paint to egui Color32.
fn paint_to_color32(paint: &Paint) -> Color32 {
    match paint {
        Paint::Solid(color) => color_to_color32(*color),
        Paint::Gradient(gradient) => {
            // Use the first stop color as an approximation
            gradient
                .stops()
                .first()
                .map(|stop| color_to_color32(stop.color))
                .unwrap_or(Color32::WHITE)
        }
        Paint::Tiling(_) => {
            // Tiling patterns are not supported in MVP
            Color32::GRAY
        }
    }
}

/// Convert a Typst Color to egui Color32.
fn color_to_color32(color: Color) -> Color32 {
    let [r, g, b, a] = color.to_space(ColorSpace::Srgb).to_vec4_u8();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}
