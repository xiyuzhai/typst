//! Typst to egui rendering via kathy.

mod paint;

pub use paint::{paint_display_list, PaintConfig};
pub use typst_adapter::{frame_to_display_list, MathResult, TypstAdapter};
