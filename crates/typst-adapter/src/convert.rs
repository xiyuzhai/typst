//! Convert Typst Frame to kathy DisplayList.

use kathy::{DisplayList, Item, PathCmd, Rgba, Stroke};
use typst::layout::{Frame, FrameItem, Point, Size, Transform};
use typst::visualize::{ColorSpace, CurveItem, Geometry, Paint};

/// Convert a Typst Frame to a kathy DisplayList.
pub fn frame_to_display_list(frame: &Frame) -> DisplayList {
    let size = frame.size();
    let items = convert_frame(frame);

    DisplayList {
        width: size.x.to_pt(),
        height: size.y.to_pt(),
        items,
    }
}

/// Convert a Typst Frame to a list of kathy Items.
/// Groups become nested Boxes, preserving the recursive structure.
fn convert_frame(frame: &Frame) -> Vec<Item> {
    let mut items = Vec::new();

    for (pos, item) in frame.items() {
        let x = pos.x.to_pt();
        let y = pos.y.to_pt();

        match item {
            FrameItem::Group(group) => {
                // Convert group to a nested Box
                let child_items = convert_frame(&group.frame);
                let size = group.frame.size();

                // Apply group's transform to position
                let transformed_pos = apply_transform(Point::zero(), &group.transform);

                items.push(Item::Box {
                    x: x + transformed_pos.x.to_pt(),
                    y: y + transformed_pos.y.to_pt(),
                    width: size.x.to_pt(),
                    height: size.y.to_pt(),
                    items: child_items,
                });
            }
            FrameItem::Text(text_item) => {
                let color = paint_to_rgba(&text_item.fill);
                let font_size = text_item.size.to_pt();
                // Typst positions text at baseline; convert to top position
                // Ascent is approximately 80% of font size for typical fonts
                let ascent = font_size * 0.8;

                // Emit each glyph separately with its exact position from Typst
                let mut cursor_x = 0.0;
                for glyph in &text_item.glyphs {
                    let chars: smallvec::SmallVec<[char; 2]> =
                        text_item.text[glyph.range()].chars().collect();
                    let x_offset = glyph.x_offset.at(text_item.size).to_pt();
                    let x_advance = glyph.x_advance.at(text_item.size).to_pt();

                    items.push(Item::Glyph {
                        x: x + cursor_x + x_offset,
                        y: y - ascent,
                        chars,
                        font_size,
                        advance: x_advance,
                        color,
                    });

                    cursor_x += x_advance;
                }
            }
            FrameItem::Shape(shape, _span) => match &shape.geometry {
                Geometry::Rect(size) => {
                    items.push(Item::Rect {
                        x,
                        y,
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
                    if let Some(s) = &shape.stroke {
                        items.push(Item::Line {
                            x1: x,
                            y1: y,
                            x2: x + end.x.to_pt(),
                            y2: y + end.y.to_pt(),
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
                                PathCmd::MoveTo(x + p.x.to_pt(), y + p.y.to_pt())
                            }
                            CurveItem::Line(p) => {
                                PathCmd::LineTo(x + p.x.to_pt(), y + p.y.to_pt())
                            }
                            CurveItem::Cubic(c1, c2, p) => PathCmd::CubicTo(
                                x + c1.x.to_pt(),
                                y + c1.y.to_pt(),
                                x + c2.x.to_pt(),
                                y + c2.y.to_pt(),
                                x + p.x.to_pt(),
                                y + p.y.to_pt(),
                            ),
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

    items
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
                    Glyph {
                        x: 294.33779527559057,
                        y: 66.55814173228347,
                        chars: [
                            '𝑥',
                        ],
                        font_size: 12.0,
                        advance: 6.6000000000000005,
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
                    Box {
                        x: 259.24405308809054,
                        y: 70.86614173228347,
                        width: 76.78748437499999,
                        height: 9.262406249999998,
                        items: [
                            Glyph {
                                x: 0.0,
                                y: -2.5335937500000014,
                                chars: [
                                    '𝑥',
                                ],
                                font_size: 12.0,
                                advance: 6.6000000000000005,
                                color: Rgba {
                                    r: 0,
                                    g: 0,
                                    b: 0,
                                    a: 255,
                                },
                            },
                            Glyph {
                                x: 6.6000000000000005,
                                y: -4.453593750000001,
                                chars: [
                                    '2',
                                ],
                                font_size: 8.4,
                                advance: 10.458984375,
                                color: Rgba {
                                    r: 0,
                                    g: 0,
                                    b: 0,
                                    a: 255,
                                },
                            },
                            Glyph {
                                x: 20.217651041666667,
                                y: -2.5335937500000014,
                                chars: [
                                    '+',
                                ],
                                font_size: 12.0,
                                advance: 6.80859375,
                                color: Rgba {
                                    r: 0,
                                    g: 0,
                                    b: 0,
                                    a: 255,
                                },
                            },
                            Glyph {
                                x: 29.69291145833333,
                                y: -2.5335937500000014,
                                chars: [
                                    '𝑦',
                                ],
                                font_size: 12.0,
                                advance: 5.952,
                                color: Rgba {
                                    r: 0,
                                    g: 0,
                                    b: 0,
                                    a: 255,
                                },
                            },
                            Glyph {
                                x: 35.64491145833333,
                                y: -4.453593750000001,
                                chars: [
                                    '2',
                                ],
                                font_size: 8.4,
                                advance: 10.458984375,
                                color: Rgba {
                                    r: 0,
                                    g: 0,
                                    b: 0,
                                    a: 255,
                                },
                            },
                            Glyph {
                                x: 49.929229166666666,
                                y: -2.5335937500000014,
                                chars: [
                                    '=',
                                ],
                                font_size: 12.0,
                                advance: 6.5859375,
                                color: Rgba {
                                    r: 0,
                                    g: 0,
                                    b: 0,
                                    a: 255,
                                },
                            },
                            Glyph {
                                x: 59.848499999999994,
                                y: -2.5335937500000014,
                                chars: [
                                    '𝑧',
                                ],
                                font_size: 12.0,
                                advance: 5.988,
                                color: Rgba {
                                    r: 0,
                                    g: 0,
                                    b: 0,
                                    a: 255,
                                },
                            },
                            Glyph {
                                x: 65.83649999999999,
                                y: -4.453593750000001,
                                chars: [
                                    '2',
                                ],
                                font_size: 8.4,
                                advance: 10.458984375,
                                color: Rgba {
                                    r: 0,
                                    g: 0,
                                    b: 0,
                                    a: 255,
                                },
                            },
                        ],
                    },
                ],
            }"#]]);
    }
}
