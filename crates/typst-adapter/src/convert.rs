//! Convert Typst Frame to kathy DisplayList.

use kathy::{DisplayList, Item, PathCmd, Rgba, Stroke};
use typst::layout::{Frame, FrameItem, Point, Transform};
use typst::visualize::{ColorSpace, CurveItem, Geometry, Paint};

/// Convert a Typst Frame to a kathy DisplayList.
/// Coordinates are normalized to start at (0, 0) for the content bounding box.
pub fn frame_to_display_list(frame: &Frame) -> DisplayList {
    let mut items = Vec::new();
    convert_frame(frame, Transform::identity(), &mut items);

    if items.is_empty() {
        return DisplayList::default();
    }

    // Compute bounding box of all items
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for item in &items {
        let (x, y) = item_position(item);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + item_width(item));
        max_y = max_y.max(y + item_height(item));
    }

    // Offset all items to start at (0, 0)
    for item in &mut items {
        offset_item(item, -min_x, -min_y);
    }

    DisplayList {
        width: max_x - min_x,
        height: max_y - min_y,
        items,
    }
}

fn item_position(item: &Item) -> (f64, f64) {
    match item {
        Item::Text { x, y, .. } => (*x, *y),
        Item::Rect { x, y, .. } => (*x, *y),
        Item::Line { x1, y1, .. } => (*x1, *y1),
        Item::Path { commands, .. } => commands
            .first()
            .map(|c| match c {
                PathCmd::MoveTo(x, y) => (*x, *y),
                _ => (0.0, 0.0),
            })
            .unwrap_or((0.0, 0.0)),
        Item::Circle { cx, cy, r, .. } => (*cx - r, *cy - r),
    }
}

fn item_width(item: &Item) -> f64 {
    match item {
        Item::Text { font_size, text, .. } => *font_size * text.len() as f64 * 0.6, // rough estimate
        Item::Rect { width, .. } => *width,
        Item::Line { x1, x2, .. } => (x2 - x1).abs(),
        Item::Path { .. } => 0.0,
        Item::Circle { r, .. } => *r * 2.0,
    }
}

fn item_height(item: &Item) -> f64 {
    match item {
        Item::Text { font_size, .. } => *font_size,
        Item::Rect { height, .. } => *height,
        Item::Line { y1, y2, .. } => (y2 - y1).abs(),
        Item::Path { .. } => 0.0,
        Item::Circle { r, .. } => *r * 2.0,
    }
}

fn offset_item(item: &mut Item, dx: f64, dy: f64) {
    match item {
        Item::Text { x, y, .. } => {
            *x += dx;
            *y += dy;
        }
        Item::Rect { x, y, .. } => {
            *x += dx;
            *y += dy;
        }
        Item::Line { x1, y1, x2, y2, .. } => {
            *x1 += dx;
            *y1 += dy;
            *x2 += dx;
            *y2 += dy;
        }
        Item::Path { commands, .. } => {
            for cmd in commands {
                match cmd {
                    PathCmd::MoveTo(x, y) | PathCmd::LineTo(x, y) => {
                        *x += dx;
                        *y += dy;
                    }
                    PathCmd::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                        *c1x += dx;
                        *c1y += dy;
                        *c2x += dx;
                        *c2y += dy;
                        *x += dx;
                        *y += dy;
                    }
                    PathCmd::QuadTo(cx, cy, x, y) => {
                        *cx += dx;
                        *cy += dy;
                        *x += dx;
                        *y += dy;
                    }
                    PathCmd::Close => {}
                }
            }
        }
        Item::Circle { cx, cy, .. } => {
            *cx += dx;
            *cy += dy;
        }
    }
}

fn convert_frame(frame: &Frame, transform: Transform, items: &mut Vec<Item>) {
    for (pos, item) in frame.items() {
        let transform = transform.pre_concat(Transform::translate(pos.x, pos.y));

        match item {
            FrameItem::Group(group) => {
                let transform = transform.pre_concat(group.transform);
                convert_frame(&group.frame, transform, items);
            }
            FrameItem::Text(text) => {
                let pos = apply_transform(Point::zero(), &transform);
                let color = paint_to_rgba(&text.fill);
                let font_size = text.size.to_pt();
                // Typst positions text at baseline; convert to top position
                // Ascent is approximately 80% of font size for typical fonts
                let ascent = font_size * 0.8;

                items.push(Item::Text {
                    x: pos.x.to_pt(),
                    y: pos.y.to_pt() - ascent,
                    text: text.text.to_string(),
                    font_size,
                    color,
                });
            }
            FrameItem::Shape(shape, _span) => match &shape.geometry {
                Geometry::Rect(size) => {
                    let pos = apply_transform(Point::zero(), &transform);
                    items.push(Item::Rect {
                        x: pos.x.to_pt(),
                        y: pos.y.to_pt(),
                        width: size.x.to_pt(),
                        height: size.y.to_pt(),
                        fill: shape.fill.as_ref().map(paint_to_rgba),
                        stroke: shape.stroke.as_ref().map(|s| Stroke {
                            width: s.thickness.to_pt(),
                            color: paint_to_rgba(&s.paint),
                        }),
                    });
                }
                Geometry::Line(end) => {
                    let start = apply_transform(Point::zero(), &transform);
                    let end = apply_transform(*end, &transform);
                    if let Some(s) = &shape.stroke {
                        items.push(Item::Line {
                            x1: start.x.to_pt(),
                            y1: start.y.to_pt(),
                            x2: end.x.to_pt(),
                            y2: end.y.to_pt(),
                            stroke: Stroke {
                                width: s.thickness.to_pt(),
                                color: paint_to_rgba(&s.paint),
                            },
                        });
                    }
                }
                Geometry::Curve(curve) => {
                    let commands: Vec<PathCmd> = curve
                        .0
                        .iter()
                        .map(|cmd| match cmd {
                            CurveItem::Move(p) => {
                                let p = apply_transform(*p, &transform);
                                PathCmd::MoveTo(p.x.to_pt(), p.y.to_pt())
                            }
                            CurveItem::Line(p) => {
                                let p = apply_transform(*p, &transform);
                                PathCmd::LineTo(p.x.to_pt(), p.y.to_pt())
                            }
                            CurveItem::Cubic(c1, c2, p) => {
                                let c1 = apply_transform(*c1, &transform);
                                let c2 = apply_transform(*c2, &transform);
                                let p = apply_transform(*p, &transform);
                                PathCmd::CubicTo(
                                    c1.x.to_pt(),
                                    c1.y.to_pt(),
                                    c2.x.to_pt(),
                                    c2.y.to_pt(),
                                    p.x.to_pt(),
                                    p.y.to_pt(),
                                )
                            }
                            CurveItem::Close => PathCmd::Close,
                        })
                        .collect();

                    items.push(Item::Path {
                        commands,
                        fill: shape.fill.as_ref().map(paint_to_rgba),
                        stroke: shape.stroke.as_ref().map(|s| Stroke {
                            width: s.thickness.to_pt(),
                            color: paint_to_rgba(&s.paint),
                        }),
                    });
                }
            },
            FrameItem::Image(_, _, _) => {
                panic!("Image not supported");
            }
            FrameItem::Link(_, _) | FrameItem::Tag(_) => {}
        }
    }
}

fn apply_transform(p: Point, t: &Transform) -> Point {
    let x = t.sx.of(p.x) + t.kx.of(p.y) + t.tx;
    let y = t.ky.of(p.x) + t.sy.of(p.y) + t.ty;
    Point::new(x, y)
}

fn paint_to_rgba(paint: &Paint) -> Rgba {
    match paint {
        Paint::Solid(color) => {
            let [r, g, b, a] = color.to_space(ColorSpace::Srgb).to_vec4_u8();
            Rgba::new(r, g, b, a)
        }
        Paint::Gradient(g) => g
            .stops()
            .first()
            .map(|s| {
                let [r, g, b, a] = s.color.to_space(ColorSpace::Srgb).to_vec4_u8();
                Rgba::new(r, g, b, a)
            })
            .unwrap_or(Rgba::WHITE),
        Paint::Tiling(_) => Rgba::rgb(128, 128, 128),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TypstAdapter;
    use expect_test::{expect, Expect};

    fn check(formula: &str, expect: Expect) {
        let adapter = TypstAdapter::new();
        let result = adapter.typeset_formula(formula, true).expect("typeset failed");
        let display_list = frame_to_display_list(&result.frame);
        let actual = format!("{:#?}", display_list);
        expect.assert_eq(&actual);
    }

    #[test]
    fn test_simple_x() {
        check("x", expect![[r#"
            DisplayList {
                width: 28.80000000000001,
                height: 12.0,
                items: [
                    Text {
                        x: 0.0,
                        y: 0.0,
                        text: "𝑥",
                        font_size: 12.0,
                        color: Rgba {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 255,
                        },
                    },
                ],
            }"#]]);
    }

    #[test]
    fn test_equation() {
        check("x^2 + y^2 = z^2", expect![[r#"
            DisplayList {
                width: 88.64850000000001,
                height: 13.920000000000016,
                items: [
                    Text {
                        x: 0.0,
                        y: 1.920000000000016,
                        text: "𝑥",
                        font_size: 12.0,
                        color: Rgba {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 255,
                        },
                    },
                    Text {
                        x: 6.599999999999966,
                        y: 0.0,
                        text: "2",
                        font_size: 8.4,
                        color: Rgba {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 255,
                        },
                    },
                    Text {
                        x: 20.21765104166667,
                        y: 1.920000000000016,
                        text: "+",
                        font_size: 12.0,
                        color: Rgba {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 255,
                        },
                    },
                    Text {
                        x: 29.692911458333356,
                        y: 1.920000000000016,
                        text: "𝑦",
                        font_size: 12.0,
                        color: Rgba {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 255,
                        },
                    },
                    Text {
                        x: 35.6449114583333,
                        y: 0.0,
                        text: "2",
                        font_size: 8.4,
                        color: Rgba {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 255,
                        },
                    },
                    Text {
                        x: 49.92922916666663,
                        y: 1.920000000000016,
                        text: "=",
                        font_size: 12.0,
                        color: Rgba {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 255,
                        },
                    },
                    Text {
                        x: 59.8485,
                        y: 1.920000000000016,
                        text: "𝑧",
                        font_size: 12.0,
                        color: Rgba {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 255,
                        },
                    },
                    Text {
                        x: 65.83649999999994,
                        y: 0.0,
                        text: "2",
                        font_size: 8.4,
                        color: Rgba {
                            r: 0,
                            g: 0,
                            b: 0,
                            a: 255,
                        },
                    },
                ],
            }"#]]);
    }
}
