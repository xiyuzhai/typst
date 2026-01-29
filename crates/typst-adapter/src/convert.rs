//! Convert Typst Frame to kathy DisplayList.

use kathy::{DisplayList, Item, PathCmd, Rgba, Stroke};
use typst::layout::{Frame, FrameItem, Point, Transform};
use typst::visualize::{ColorSpace, CurveItem, Geometry, Paint};

/// Convert a Typst Frame to a kathy DisplayList.
pub fn frame_to_display_list(frame: &Frame) -> DisplayList {
    let size = frame.size();
    let mut items = Vec::new();

    convert_frame(frame, Transform::identity(), &mut items);

    DisplayList {
        width: size.x.to_pt(),
        height: size.y.to_pt(),
        items,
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

                items.push(Item::Text {
                    x: pos.x.to_pt(),
                    y: pos.y.to_pt(),
                    text: text.text.to_string(),
                    font_size: text.size.to_pt(),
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
                width: 595.2755905511812,
                height: 147.1322834645669,
                items: [
                    Text {
                        x: 294.33779527559057,
                        y: 76.15814173228347,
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
                width: 595.2755905511812,
                height: 150.99468971456693,
                items: [
                    Text {
                        x: 259.24405308809054,
                        y: 77.93254798228347,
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
                        x: 265.8440530880905,
                        y: 73.13254798228346,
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
                        x: 279.4617041297572,
                        y: 77.93254798228347,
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
                        x: 288.9369645464239,
                        y: 77.93254798228347,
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
                        x: 294.88896454642384,
                        y: 73.13254798228346,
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
                        x: 309.17328225475717,
                        y: 77.93254798228347,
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
                        x: 319.09255308809054,
                        y: 77.93254798228347,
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
                        x: 325.0805530880905,
                        y: 73.13254798228346,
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
