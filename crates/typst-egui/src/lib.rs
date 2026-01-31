//! Typst to egui rendering via kathy.
//!
//! # Pipelines
//!
//! Old (via Typst layout engine):
//!   typst source → Typst compile → Frame → kathy → egui
//!
//! New (via chow → kathy with fonts):
//!   typst source → parse_math → chow ast → kathy layout (with font) → egui

mod paint;

pub use paint::{paint_display_list, PaintConfig};
pub use typst_adapter::{
    frame_to_display_list, layout_math_formula, LayoutConfig, MathResult, TypstAdapter,
    TypstMathFont,
};
