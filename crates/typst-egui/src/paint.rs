//! Render kathy DisplayList to egui.

use egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};
use epaint::Shape;
use kathy::{DisplayList, Item, PathCmd, Rgba};

/// Configuration for painting.
#[derive(Debug, Clone, Copy)]
pub struct PaintConfig {
    /// Scale factor from points to pixels.
    pub scale: f32,
}

impl Default for PaintConfig {
    fn default() -> Self {
        Self { scale: 1.0 }
    }
}

/// Paint a kathy DisplayList onto an egui Painter.
pub fn paint_display_list(
    painter: &Painter,
    origin: Pos2,
    list: &DisplayList,
    config: PaintConfig,
) {
    let scale = config.scale;
    let bg_color = painter.ctx().style().visuals.panel_fill;

    paint_items(painter, origin, &list.items, scale, bg_color);
}

/// Recursively paint items.
fn paint_items(
    painter: &Painter,
    origin: Pos2,
    items: &[Item],
    scale: f32,
    bg_color: Color32,
) {
    for item in items {
        match item {
            Item::Box { x, y, items: children, .. } => {
                // Recursively paint children with offset origin
                let box_origin = origin + Vec2::new(*x as f32 * scale, *y as f32 * scale);
                paint_items(painter, box_origin, children, scale, bg_color);
            }
            Item::Glyph { x, y, chars, font_size, color, .. } => {
                let pos = origin + Vec2::new(*x as f32 * scale, *y as f32 * scale);
                let fg_color = rgba_to_color32(*color);
                let text: String = chars.iter().collect();

                // Assert text is visible against background
                assert!(
                    fg_color != bg_color,
                    "Text color {:?} same as background {:?}! Text '{}' would be invisible.",
                    fg_color, bg_color, text
                );

                painter.text(
                    pos,
                    egui::Align2::LEFT_TOP,
                    &text,
                    egui::FontId::proportional(*font_size as f32 * scale),
                    fg_color,
                );
            }
            Item::Rect { x, y, width, height, fill, stroke } => {
                let rect = Rect::from_min_size(
                    origin + Vec2::new(*x as f32 * scale, *y as f32 * scale),
                    Vec2::new(*width as f32 * scale, *height as f32 * scale),
                );
                if let Some(fill) = fill {
                    painter.rect_filled(rect, 0.0, rgba_to_color32(*fill));
                }
                if let Some(s) = stroke {
                    painter.rect_stroke(
                        rect,
                        0.0,
                        Stroke::new(s.width as f32 * scale, rgba_to_color32(s.color)),
                        egui::StrokeKind::Outside,
                    );
                }
            }
            Item::Line { x1, y1, x2, y2, stroke } => {
                let p1 = origin + Vec2::new(*x1 as f32 * scale, *y1 as f32 * scale);
                let p2 = origin + Vec2::new(*x2 as f32 * scale, *y2 as f32 * scale);
                painter.add(Shape::line_segment(
                    [p1, p2],
                    Stroke::new(stroke.width as f32 * scale, rgba_to_color32(stroke.color)),
                ));
            }
            Item::Path { commands, fill, stroke } => {
                let points: Vec<Pos2> = commands
                    .iter()
                    .filter_map(|cmd| match cmd {
                        PathCmd::MoveTo(x, y) | PathCmd::LineTo(x, y) => {
                            Some(origin + Vec2::new(*x as f32 * scale, *y as f32 * scale))
                        }
                        PathCmd::CubicTo(_, _, _, _, x, y) | PathCmd::QuadTo(_, _, x, y) => {
                            Some(origin + Vec2::new(*x as f32 * scale, *y as f32 * scale))
                        }
                        PathCmd::Close => None,
                    })
                    .collect();

                if let Some(fill) = fill {
                    if points.len() >= 3 {
                        painter.add(Shape::convex_polygon(
                            points.clone(),
                            rgba_to_color32(*fill),
                            Stroke::NONE,
                        ));
                    }
                }
                if let Some(s) = stroke {
                    if points.len() >= 2 {
                        painter.add(Shape::line(
                            points,
                            Stroke::new(s.width as f32 * scale, rgba_to_color32(s.color)),
                        ));
                    }
                }
            }
            Item::Circle { cx, cy, r, fill, stroke } => {
                let center = origin + Vec2::new(*cx as f32 * scale, *cy as f32 * scale);
                let radius = *r as f32 * scale;
                if let Some(fill) = fill {
                    painter.circle_filled(center, radius, rgba_to_color32(*fill));
                }
                if let Some(s) = stroke {
                    painter.circle_stroke(
                        center,
                        radius,
                        Stroke::new(s.width as f32 * scale, rgba_to_color32(s.color)),
                    );
                }
            }
        }
    }
}

fn rgba_to_color32(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}
