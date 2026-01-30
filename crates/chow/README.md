# chow — Universal Math Layout Frontend

## Architecture

```
typst source → typst parser → typst AST ─┐
                                         ├→ chow AST (font-independent)
tex source   → tex parser   → tex AST  ──┘        ↓ + kathy fonts
                                              kathy display list
                                                  ↓
                                              egui paint
```

**chow is INDEPENDENT of Typst.** It only defines the AST and high-level font styles.

## Design

- **chow AST**: Source-agnostic math expression tree
- **Font styles**: High-level styles like `mathbb`, `mathcal`, `mathrm`, etc.
- **NO font resolution**: Fonts are resolved during chow → kathy conversion
- **NO layout values**: Layout happens in kathy with actual font metrics

## Font Styles (NOT fonts)

chow specifies high-level font styles, similar to CSS font-family:

```rust
enum MathFontStyle {
    Normal,      // default math italic
    Roman,       // mathrm - upright
    Bold,        // mathbf
    Italic,      // mathit
    BoldItalic,  // mathbf + mathit
    Blackboard,  // mathbb - double-struck
    Calligraphic,// mathcal
    Fraktur,     // mathfrak
    SansSerif,   // mathsf
    Monospace,   // mathtt
}
```

These are resolved to actual fonts in kathy, NOT in chow.

## CRITICAL: DO NOT INVENT LAYOUT VALUES

Layout calculations require font metrics from OpenType MATH table.
chow does NOT do layout - it only defines the AST structure.
All layout happens in kathy where fonts are available.

### Reference Files in Typst (for understanding the math)

| Feature | Typst Source |
|---------|--------------|
| Scripts (super/subscripts) | `typst-layout/src/math/scripts.rs` |
| Fractions | `typst-layout/src/math/fraction.rs` |
| Radicals | `typst-layout/src/math/radical.rs` |
| Delimiters | `typst-layout/src/math/fenced.rs` |

---

## Crates

- **chow** - Math AST with font styles (this crate, Typst-independent)
- **kathy** - Display list with fonts, does actual layout (Typst-independent)
- **typst-adapter** - Typst AST → chow conversion (parsing only)
- **typst-egui** - Paint kathy display list in egui
