//! Chow - Math AST (Abstract Syntax Tree).
//!
//! # Architecture
//!
//! ```text
//! typst source → typst ast → chow ast (font styles) → kathy (layout with fonts)
//! tex source   → tex ast   → chow ast (font styles) → kathy (layout with fonts)
//! ```
//!
//! Chow provides a universal math AST that can be produced from different
//! input formats (Typst, TeX, etc.) and converted to kathy for layout and rendering.
//!
//! **IMPORTANT:** chow does NOT do layout. Layout requires font metrics (OpenType MATH table).
//! Layout happens in kathy, which has font access.
//!
//! # Design Principles
//!
//! - **AST only**: No layout, no font access, just expression structure
//! - **Font styles**: High-level styles (mathbb, mathcal), not actual fonts
//! - **Source-agnostic**: Same AST works for Typst, TeX, or other input formats

pub mod math;

pub use math::*;
