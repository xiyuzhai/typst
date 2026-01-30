# kathy — Display List with Font Support

## Architecture

```
chow AST (font styles like mathbb, mathcal)
    ↓ + kathy fonts (actual font files)
kathy display list (resolved fonts at item level)
    ↓
egui / other renderers
```

**kathy is INDEPENDENT of Typst.** It has its own font abstraction.

## Design

kathy is like **rendered HTML**:
- Each item carries its resolved font (like computed CSS styles)
- Font metrics are available for layout calculations
- Items are positioned using actual font data (OpenType MATH table)

## Font Abstraction

kathy defines its own font types (not Typst's):

```rust
/// A math font with OpenType MATH table support.
trait MathFont {
    // Glyph metrics
    fn glyph_advance(&self, glyph_id: GlyphId) -> f64;
    fn glyph_ascent(&self, glyph_id: GlyphId) -> f64;
    fn glyph_descent(&self, glyph_id: GlyphId) -> f64;

    // OpenType MATH constants (for layout)
    fn superscript_shift_up(&self) -> f64;
    fn superscript_bottom_min(&self) -> f64;
    fn subscript_shift_down(&self) -> f64;
    fn subscript_top_max(&self) -> f64;
    fn sub_superscript_gap_min(&self) -> f64;
    // ... etc
}
```

## Item-Level Font Tracking

Each `Item::Glyph` carries a font reference:

```rust
Item::Glyph {
    x: f64,
    y: f64,
    chars: SmallVec<[char; 2]>,
    font: FontRef,  // resolved font, not style
    font_size: f64,
    advance: f64,
    color: Rgba,
}
```

## Layout Responsibility

kathy does the actual layout using font metrics:
- Script positioning uses OpenType MATH table values
- Fraction bar thickness from font
- Radical glyph sizing from font
- All positions calculated with real font data

## Coordinate System

- Origin (0, 0) at **top-left**
- X increases to the **right**
- Y increases **downward**
- Units are **points** (1 point = 1/72 inch)
