//! Adapter for typesetting Typst content into Frames for egui rendering.
//!
//! # Pipeline
//!
//! ```text
//! typst source → typst ast → chow ast → kathy (layout with fonts) → egui
//! ```

mod convert;
mod to_chow;
mod typst_font;

pub use convert::frame_to_display_list;
pub use kathy::LayoutConfig;
pub use to_chow::typst_to_chow;
pub use typst_font::TypstMathFont;

/// Layout a math formula using the chow → kathy pipeline.
///
/// Pipeline: typst source → parse_math → chow ast → kathy layout → display list
pub fn layout_math_formula(
    formula: &str,
    font: &Font,
    config: &LayoutConfig,
) -> kathy::DisplayList {
    let node = typst_syntax::parse_math(formula);
    let expr = to_chow::typst_to_chow(&node);
    let math_font = TypstMathFont::new(font);
    kathy::layout(&expr, &math_font, config)
}

use ecow::eco_format;
use typst::diag::{FileError, FileResult, SourceResult};
use typst::foundations::{Bytes, Datetime, Smart};
use typst::layout::{Abs, Frame, PageElem, PagedDocument};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook, TextElem, TextSize};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};

/// Result of typesetting a math formula.
pub struct MathResult {
    pub frame: Frame,
}

/// Adapter that compiles Typst source and extracts frames.
pub struct TypstAdapter {
    fonts: Vec<Font>,
    book: LazyHash<FontBook>,
    library: LazyHash<Library>,
}

impl TypstAdapter {
    /// Create a new adapter with default fonts.
    pub fn new() -> Self {
        let fonts: Vec<Font> = typst_assets::fonts()
            .chain(typst_dev_assets::fonts())
            .flat_map(|data| Font::iter(Bytes::new(data)))
            .collect();

        let book = LazyHash::new(FontBook::from_fonts(&fonts));
        let library = LazyHash::new(Self::make_library());

        Self { fonts, book, library }
    }

    fn make_library() -> Library {
        let mut lib = Library::builder().build();
        // Auto page height for formulas
        lib.styles.set(PageElem::height, Smart::Auto);
        lib.styles.set(TextElem::size, TextSize(Abs::pt(12.0).into()));
        lib
    }

    /// Typeset a math formula (inline or display mode) into a frame.
    pub fn typeset_formula(&self, formula: &str, display: bool) -> SourceResult<MathResult> {
        let source = if display {
            eco_format!("$ {} $", formula)
        } else {
            eco_format!("${}$", formula)
        };

        let world = AdapterWorld::new(&self.fonts, &self.book, &self.library, &source);
        let doc: PagedDocument = typst::compile(&world).output?;

        // Extract the first page's frame
        let frame = doc
            .pages
            .first()
            .map(|page| page.frame.clone())
            .unwrap_or_default();


        Ok(MathResult { frame })
    }

    /// Compile arbitrary Typst source and return all page frames.
    pub fn compile(&self, source: &str) -> SourceResult<Vec<Frame>> {
        let world = AdapterWorld::new(&self.fonts, &self.book, &self.library, source);
        let doc: PagedDocument = typst::compile(&world).output?;

        Ok(doc.pages.iter().map(|p| p.frame.clone()).collect())
    }
}

impl Default for TypstAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// A minimal World implementation for in-memory compilation.
struct AdapterWorld<'a> {
    main: Source,
    fonts: &'a [Font],
    book: &'a LazyHash<FontBook>,
    library: &'a LazyHash<Library>,
}

impl<'a> AdapterWorld<'a> {
    fn new(
        fonts: &'a [Font],
        book: &'a LazyHash<FontBook>,
        library: &'a LazyHash<Library>,
        source: &str,
    ) -> Self {
        let id = RootedPath::new(VirtualRoot::Project, VirtualPath::new("main.typ").unwrap())
            .intern();
        let main = Source::new(id, source.into());
        Self { main, fonts, book, library }
    }
}

impl World for AdapterWorld<'_> {
    fn library(&self) -> &LazyHash<Library> {
        self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::NotFound(id.vpath().get_without_slash().into()))
        }
    }

    fn file(&self, _id: FileId) -> FileResult<Bytes> {
        Err(FileError::NotFound("not supported".into()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<i64>) -> Option<Datetime> {
        None
    }
}
