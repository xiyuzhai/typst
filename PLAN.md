# typst-egui — Plan

## Scope
- Layout-accurate Typst rendering on a canvas.
- We only need to show a PDF-like view; MVP focuses on formulas only.

## Pipeline
- Source → Typst parse → typeset target node(s) → collect display list → paint in egui.
- Render directly from Typst’s layout artifacts.

## MVP (Formula Only)
- Input: .typ file or a formula string.
- Typeset a single math node (inline or block) into a frame.
- Render glyphs, paths, delimiters, and images at Typst-provided positions on a scrollable canvas.

## Core Tasks
- Add `crates/typst-egui` to the Typst fork workspace (path deps on Typst crates).
- Adapter: math node/string → Typst frame/display list (reuse Typst; no new parser or layout).
- Egui renderer: draw vector paths, images, and text using Typst fonts/glyph positions.
- Demo binary: list math nodes in a sample and render the selected formula.

## Next Steps (after MVP)
- Blocks and paragraphs rendering.
- Images and vector drawings within blocks.
- Optional continuous document view on a tall canvas.

## Deliverables
- Reusable `typst-egui` crate and an example app that displays layout-accurate formulas.
