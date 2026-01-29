//! Typst to egui rendering.
//!
//! This crate provides utilities to render Typst frames in egui.

mod paint;

pub use paint::{paint_frame, PaintConfig};
pub use typst_adapter::{MathResult, TypstAdapter};
