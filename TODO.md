# TODO - Math Rendering (typst-egui)

## Immediate Priorities

- [x] **Fractions** - Implement fraction layout in kathy
- [x] **Radicals** - Square roots and nth roots (basic line-based rendering)
- [x] **Fenced expressions** - Parentheses, brackets, braces (fixed-size, no stretching yet)

## Medium Priority

- [ ] **Subscript testing** - Verify subscript positioning works correctly
- [ ] **Combined sub/superscripts** - Test `x_i^2` with proper gap handling
- [ ] **Cramped mode** - Set `cramped` flag properly for nested contexts (e.g., superscripts in fractions)

## Lower Priority

- [ ] **Accents** - Hats, tildes, bars over symbols
- [ ] **Limits** - `\sum_{i=0}^n` style with limits above/below operators
- [ ] **Matrices** - Multi-row/column layouts

## Infrastructure

- [ ] **Tests** - Add unit tests for layout calculations
- [ ] **More demo formulas** - Test edge cases visually in the formula example
