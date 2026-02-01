//! Convert Typst parsed AST to chow AST.
//!
//! Pipeline: typst source → typst ast → chow ast → kathy

use chow::{GlyphExpr, MathClass, MathExpr, ScriptsExpr};
use codex::styling::{MathStyle, to_style};
use smallvec::SmallVec;
use typst_syntax::ast::{self, AstNode};
use typst_syntax::{SyntaxKind, SyntaxNode};

/// Convert a Typst math syntax node to a chow MathExpr.
pub fn typst_to_chow(node: &SyntaxNode) -> MathExpr {
    convert_node(node)
}

fn convert_node(node: &SyntaxNode) -> MathExpr {
    // Try to cast to typed AST node
    if let Some(expr) = node.cast::<ast::Expr>() {
        return convert_expr(expr);
    }

    // Handle Math container
    if node.kind() == SyntaxKind::Math {
        let children: Vec<MathExpr> = node
            .children()
            .filter_map(|child| {
                if child.kind().is_trivia() {
                    None
                } else {
                    Some(convert_node(child))
                }
            })
            .collect();

        return if children.len() == 1 {
            children.into_iter().next().unwrap()
        } else {
            MathExpr::Group(children)
        };
    }

    // Fallback: try to extract text
    let text = node.text();
    if !text.is_empty() {
        let chars: SmallVec<[char; 2]> = text.chars().collect();
        return MathExpr::Glyph(GlyphExpr {
            chars,
            class: classify_text(&text),
        });
    }

    // Empty group as fallback
    MathExpr::Group(vec![])
}

fn convert_expr(expr: ast::Expr) -> MathExpr {
    match expr {
        ast::Expr::MathText(text) => {
            let (s, is_number) = match text.get() {
                ast::MathTextKind::Grapheme(s) => (s.as_str(), false),
                ast::MathTextKind::Number(s) => (s.as_str(), true),
            };
            // Numbers stay upright, letters get italic styling
            let chars: SmallVec<[char; 2]> = if is_number {
                s.chars().collect()
            } else {
                s.chars()
                    .flat_map(|c| {
                        if c.is_alphabetic() {
                            to_style(c, MathStyle::Italic)
                        } else {
                            to_style(c, MathStyle::Plain)
                        }
                    })
                    .collect()
            };
            MathExpr::Glyph(GlyphExpr {
                chars,
                class: classify_text(s),
            })
        }

        ast::Expr::MathIdent(ident) => {
            let s = ident.get();
            // Convert Greek letter names to Unicode
            if let Some(greek) = greek_letter(s.as_str()) {
                // Apply math styling to Greek letters (italic by default)
                let styled: SmallVec<[char; 2]> = to_style(greek, MathStyle::Italic).collect();
                MathExpr::Glyph(GlyphExpr {
                    chars: styled,
                    class: MathClass::Alphabetic,
                })
            } else {
                // Apply math styling to regular letters (italic for single letters)
                let styled: SmallVec<[char; 2]> = s
                    .chars()
                    .flat_map(|c| to_style(c, MathStyle::Italic))
                    .collect();
                MathExpr::Glyph(GlyphExpr {
                    chars: styled,
                    class: MathClass::Alphabetic,
                })
            }
        }

        ast::Expr::MathAttach(attach) => {
            let base = convert_expr(attach.base());
            let sup = attach.top().map(|e| convert_expr(e));
            let sub = attach.bottom().map(|e| convert_expr(e));

            MathExpr::Scripts(Box::new(ScriptsExpr { base, sup, sub }))
        }

        ast::Expr::MathFrac(frac) => {
            let numerator = convert_expr(frac.num());
            let denominator = convert_expr(frac.denom());

            MathExpr::Frac(Box::new(chow::FracExpr {
                numerator,
                denominator,
            }))
        }

        ast::Expr::MathDelimited(delim) => {
            let open = delim.open().to_untyped().text().chars().next();
            let close = delim.close().to_untyped().text().chars().next();

            // Convert body
            let body_node = delim.body().to_untyped();
            let content = convert_node(body_node);

            MathExpr::Fenced(Box::new(chow::FencedExpr {
                open,
                close,
                content,
            }))
        }

        ast::Expr::MathRoot(root) => {
            // index() returns Option<u8> (None for sqrt, Some(3) for cbrt, etc.)
            let index = root.index().map(|i| {
                let chars: SmallVec<[char; 2]> = i.to_string().chars().collect();
                MathExpr::Glyph(GlyphExpr {
                    chars,
                    class: MathClass::Normal,
                })
            });
            let radicand = convert_expr(root.radicand());

            MathExpr::Radical(Box::new(chow::RadicalExpr { index, radicand }))
        }

        ast::Expr::Math(math) => {
            let children: Vec<MathExpr> = math
                .exprs()
                .map(|e| convert_expr(e))
                .collect();

            if children.len() == 1 {
                children.into_iter().next().unwrap()
            } else {
                MathExpr::Group(children)
            }
        }

        ast::Expr::MathShorthand(sh) => {
            let c = sh.get();
            let chars: SmallVec<[char; 2]> = smallvec::smallvec![c];
            MathExpr::Glyph(GlyphExpr {
                chars,
                class: classify_char(c),
            })
        }

        // For other expression types, try to get text representation
        _ => {
            let text = expr.to_untyped().text();
            if !text.is_empty() {
                let chars: SmallVec<[char; 2]> = text.chars().collect();
                MathExpr::Glyph(GlyphExpr {
                    chars,
                    class: classify_text(&text),
                })
            } else {
                MathExpr::Group(vec![])
            }
        }
    }
}

/// Classify text into math class.
fn classify_text(text: &str) -> MathClass {
    if text.len() == 1 {
        let c = text.chars().next().unwrap();
        classify_char(c)
    } else {
        MathClass::Normal
    }
}

/// Classify a character into math class.
fn classify_char(c: char) -> MathClass {
    match c {
        '+' | '-' | '*' | '×' | '÷' | '±' | '∓' => MathClass::Binary,
        '=' | '<' | '>' | '≤' | '≥' | '≠' | '≈' | '∼' | '∝' => MathClass::Relation,
        '(' | '[' | '{' => MathClass::Opening,
        ')' | ']' | '}' => MathClass::Closing,
        ',' | ';' | ':' => MathClass::Punctuation,
        '∑' | '∏' | '∫' | '∮' => MathClass::Large,
        ' ' => MathClass::Space,
        _ if c.is_alphabetic() => MathClass::Alphabetic,
        _ if c.is_numeric() => MathClass::Normal,
        _ => MathClass::Normal,
    }
}

/// Convert Greek letter names to Unicode characters.
fn greek_letter(name: &str) -> Option<char> {
    match name {
        // Lowercase Greek
        "alpha" => Some('α'),
        "beta" => Some('β'),
        "gamma" => Some('γ'),
        "delta" => Some('δ'),
        "epsilon" => Some('ε'),
        "zeta" => Some('ζ'),
        "eta" => Some('η'),
        "theta" => Some('θ'),
        "iota" => Some('ι'),
        "kappa" => Some('κ'),
        "lambda" => Some('λ'),
        "mu" => Some('μ'),
        "nu" => Some('ν'),
        "xi" => Some('ξ'),
        "omicron" => Some('ο'),
        "pi" => Some('π'),
        "rho" => Some('ρ'),
        "sigma" => Some('σ'),
        "tau" => Some('τ'),
        "upsilon" => Some('υ'),
        "phi" => Some('φ'),
        "chi" => Some('χ'),
        "psi" => Some('ψ'),
        "omega" => Some('ω'),
        // Uppercase Greek
        "Alpha" => Some('Α'),
        "Beta" => Some('Β'),
        "Gamma" => Some('Γ'),
        "Delta" => Some('Δ'),
        "Epsilon" => Some('Ε'),
        "Zeta" => Some('Ζ'),
        "Eta" => Some('Η'),
        "Theta" => Some('Θ'),
        "Iota" => Some('Ι'),
        "Kappa" => Some('Κ'),
        "Lambda" => Some('Λ'),
        "Mu" => Some('Μ'),
        "Nu" => Some('Ν'),
        "Xi" => Some('Ξ'),
        "Omicron" => Some('Ο'),
        "Pi" => Some('Π'),
        "Rho" => Some('Ρ'),
        "Sigma" => Some('Σ'),
        "Tau" => Some('Τ'),
        "Upsilon" => Some('Υ'),
        "Phi" => Some('Φ'),
        "Chi" => Some('Χ'),
        "Psi" => Some('Ψ'),
        "Omega" => Some('Ω'),
        // Variants
        "varepsilon" => Some('ε'),
        "vartheta" => Some('ϑ'),
        "varphi" => Some('φ'),
        "varsigma" => Some('ς'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use typst_syntax::parse_math;

    #[test]
    fn test_simple_x() {
        let node = parse_math("x");
        let expr = typst_to_chow(&node);
        println!("chow: {:#?}", expr);

        let kathy = chow::layout(&expr, &chow::LayoutConfig::default());
        println!("kathy: {:#?}", kathy);
    }

    #[test]
    fn test_x_squared() {
        let node = parse_math("x^2");
        let expr = typst_to_chow(&node);
        println!("chow: {:#?}", expr);

        let kathy = chow::layout(&expr, &chow::LayoutConfig::default());
        println!("kathy: {:#?}", kathy);
    }

    #[test]
    fn test_equation() {
        let node = parse_math("x^2 + y^2 = z^2");
        let expr = typst_to_chow(&node);
        println!("chow: {:#?}", expr);

        let kathy = chow::layout(&expr, &chow::LayoutConfig::default());
        println!("kathy: {:#?}", kathy);
    }
}
