# typst-egui — Plan

## CRITICAL LESSONS LEARNED

### NEVER RUN THE DEMO YOURSELF

Leave running `cargo run --example formula -p typst-egui` to the user. Only build, don't run.

### NEVER MAKE UP LAYOUT VALUES

**FAILURE:** When implementing superscript positioning in chow, I made up arbitrary values like `-base_height * 0.5` without looking at Typst's actual implementation. This is WRONG.

**THE RULE:** Before writing ANY layout code, you MUST:
1. Find the corresponding Typst source code (e.g., `crates/typst-layout/src/math/`)
2. Read and understand exactly how Typst calculates positions
3. Copy the formulas/constants from Typst's code
4. Reference the OpenType MATH table parameters Typst uses

**WHY:** The design explicitly said "stick to typst engine implementations" but I ignored this and guessed values. Layout parameters are NOT arbitrary - they come from:
- OpenType MATH table (font metrics)
- TeX mathematical typesetting rules
- Typst's specific implementation choices

### LAYOUT REQUIRES FONTS

**FAILURE:** I tried to do layout in chow without font access. This is impossible.

**THE RULE:**
- chow = AST only (font styles like mathbb, mathcal, NOT actual fonts)
- kathy = display list WITH fonts (does actual layout)
- Layout happens in kathy, NOT in chow

**REFERENCE FILES:**
- `crates/typst-layout/src/math/` - Typst's math layout engine
  - `scripts.rs` - Script (superscript/subscript) positioning
  - `fraction.rs` - Fraction layout
  - `radical.rs` - Radical/root layout
  - `fenced.rs` - Delimiter/fence layout

---

## Architecture

```
typst source → typst parser → typst AST ─┐
                                         ├→ chow AST (font styles, NO fonts)
tex source   → tex parser   → tex AST  ──┘        ↓ + kathy fonts
                                              kathy display list (fonts at item level)
                                                  ↓
                                              egui paint
```

### Independence

- **chow**: INDEPENDENT of Typst. Pure AST with font styles (mathbb, mathcal, etc.)
- **kathy**: INDEPENDENT of Typst. Own font abstraction, does layout with real font metrics.
- **typst-adapter**: Converts Typst AST → chow (parsing only, no fonts)
- **typst-egui**: Paints kathy display list to egui

### kathy = chow + fonts

kathy is like rendered HTML:
- Each item carries its resolved font
- Font metrics available for layout (OpenType MATH table)
- Positions calculated using actual font data

---

## Scope
- Layout-accurate Typst rendering on a canvas.
- We only need to show a PDF-like view; MVP focuses on formulas only.

## MVP (Formula Only)
- Input: .typ file or a formula string.
- Typeset a single math node (inline or block) into a frame.
- Render glyphs, paths, delimiters, and images at correct positions on a scrollable canvas.

## Core Tasks
- Add `crates/typst-egui` to the Typst fork workspace.
- chow: Define math AST with font styles.
- kathy: Font abstraction + layout using OpenType MATH table.
- typst-adapter: Typst AST → chow conversion.
- typst-egui: Paint kathy display list to egui.
- Demo binary: render formula with correct positioning.

## Deliverables
- Reusable `typst-egui` crate and an example app that displays layout-accurate formulas.
