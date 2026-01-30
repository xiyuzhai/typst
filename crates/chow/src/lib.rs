//! Chow - Universal layout frontend for math/document rendering.
//!
//! # Architecture
//!
//! ```text
//! typst source → typst ast → chow ast → kathy
//! tex source   → tex ast   → chow ast → kathy
//! ```
//!
//! Chow provides a universal layout AST that can be produced from different
//! input formats (Typst, TeX, etc.) and converted to kathy for rendering.
//!
//! # Design Principles
//!
//! - **Recursive structure**: Math expressions are nested (e.g., x^2 is a base with attachment)
//! - **Source-agnostic**: Same AST works for Typst, TeX, or other input formats
//! - **Layout-focused**: Contains semantic layout info, not rendering details

pub mod math;

pub use math::*;
