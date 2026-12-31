// This is free and unencumbered software released into the public domain.

//! Compiles Typst markup into a PDF, and queries it, with Typst, as a
//! library at a fixed version.
//!
//! It does what the `typst` program of the same version does with the same
//! options, and so gives the same PDFs, byte for byte: it finds the same
//! fonts, in the same order, resolves files from the same root, and writes
//! the PDF with the same settings.

use crate::{Error, assets::Assets};
use ::typst::{
    Library, LibraryExt, World,
    diag::{FileError, FileResult, PackageError, SourceDiagnostic, Warned},
    foundations::{Bytes, Datetime, Dict, Duration, IntoValue, Label, Selector, Smart},
    introspection::Introspector,
    syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot},
    text::{Font, FontBook, FontInfo},
    utils::{LazyHash, PicoStr},
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
};
use typst_kit::{
    datetime::Time,
    diagnostics::{self, DiagnosticWorld, termcolor::NoColor},
    files::{FileLoader, FileStore, FsRoot},
    fonts::{self, FontPath, FontStore},
};
use typst_pdf::{PdfOptions, PdfStandards};

pub(crate) use typst_layout::PagedDocument as Document;

/// The fonts of the system, found once: where each is, and what it is.
static SYSTEM_FONTS: LazyLock<Vec<(PathBuf, u32, FontInfo)>> = LazyLock::new(|| {
    fonts::system()
        .map(|(font, info)| (font.path, font.index, info))
        .collect()
});

/// The fonts that Typst embeds, which the `typst` program looks among.
static EMBEDDED_FONTS: LazyLock<Vec<(Font, FontInfo)>> =
    LazyLock::new(|| fonts::embedded().collect());

/// The name of markup that isn't read from a file, as the `typst` program
/// names what it reads from stdin. It's in the root, so a relative path in
/// it resolves from the root.
static STDIN: LazyLock<FileId> = LazyLock::new(|| {
    FileId::unique(RootedPath::new(
        VirtualRoot::Project,
        VirtualPath::new("<stdin>").expect("a valid path"),
    ))
});

/// Returns the fonts to look among: those of the system, unless `system` is
/// false, then those that Typst embeds, then the bundled ones, in this
/// order, as `typst` with `--font-path` (and `--ignore-system-fonts`) does.
pub(crate) fn fonts(assets: &Assets, system: bool) -> FontStore {
    let mut store = FontStore::new();
    if system {
        store.extend(system_fonts());
    }
    store.extend(EMBEDDED_FONTS.iter().cloned());
    store.extend(fonts::scan(&assets.fonts()));
    store
}

/// Returns the families of the fonts that Typst finds on the system, and of
/// those that it embeds, in order, as `typst fonts` lists them.
pub(crate) fn families() -> Vec<String> {
    let mut store = FontStore::new();
    store.extend(system_fonts());
    store.extend(EMBEDDED_FONTS.iter().cloned());
    store
        .book()
        .families()
        .map(|(family, _)| family.to_string())
        .collect()
}

/// Returns the fonts of the system, to add to a store.
fn system_fonts() -> impl Iterator<Item = (FontPath, FontInfo)> {
    SYSTEM_FONTS.iter().map(|(path, index, info)| {
        let font = FontPath {
            path: path.clone(),
            index: *index,
        };
        (font, info.clone())
    })
}

/// Compiles `markup` into the PDF file `output`, with the fonts `fonts`.
/// Returns the document, to query, and Typst's warnings, such as that it
/// can't find a font, as `typst` writes them to stderr.
pub(crate) fn compile(
    markup: &str,
    fonts: &FontStore,
    output: &Path,
) -> Result<(Document, Option<String>), Error> {
    // As `typst` does for stdin, resolve files from the current directory:
    let root = std::env::current_dir()
        .and_then(fs::canonicalize)
        .map_err(Error::Temporary)?;
    Sandbox::new(*STDIN, Some(markup), root, fonts, Dict::new()).compile(output)
}

/// Compiles the Typst file `file`, with the given inputs, into the PDF
/// file `output`, with the bundled fonts as well as those of the system.
pub(crate) fn compile_file(
    file: &Path,
    assets: &Assets,
    inputs: &[(&str, String)],
    output: &Path,
) -> Result<(), Error> {
    // As `typst` does, resolve files from the directory of the file:
    let file = fs::canonicalize(file).map_err(Error::Temporary)?;
    let root = file.parent().unwrap_or(Path::new("/")).to_path_buf();
    let main = VirtualPath::virtualize(&root, &file)
        .map(|path| RootedPath::new(VirtualRoot::Project, path).intern())
        .map_err(|error| failed(format!("{error:?}")))?;
    let inputs = inputs
        .iter()
        .map(|(key, value)| ((*key).into(), value.as_str().into_value()))
        .collect();
    let fonts = fonts(assets, true);
    Sandbox::new(main, None, root, &fonts, inputs).compile(output)?;
    Ok(())
}

/// Returns the values of the metadata labeled `label` in `document`, in
/// document order, as `typst eval` writes them for
/// `query(<label>).map(it => it.value)`.
pub(crate) fn query(document: &Document, label: &str) -> Result<serde_json::Value, Error> {
    let label = Label::new(PicoStr::intern(label)).ok_or_else(|| failed("an empty label"))?;
    let values: Vec<_> = document
        .introspector()
        .query(&Selector::Label(label))
        .iter()
        .map(|content| content.field_by_name("value"))
        .collect::<Result<_, _>>()
        .map_err(|error| failed(error.to_string()))?;
    // Through JSON text, as from `typst eval`, so that each number is read
    // back as it was then:
    let json = serde_json::to_string(&values).map_err(|error| failed(error.to_string()))?;
    serde_json::from_str(&json).map_err(|error| failed(error.to_string()))
}

/// Returns the error of a compilation that failed.
fn failed(log: impl Into<String>) -> Error {
    Error::Failed {
        program: "typst",
        log: log.into(),
    }
}

/// What Typst sees of the system, as the `typst` program shows it: the
/// files in a root directory, some fonts, and the time.
struct Sandbox<'a> {
    library: LazyHash<Library>,
    fonts: &'a FontStore,
    files: FileStore<Files>,
    now: Time,
}

/// The files in a root directory, and the markup to compile, if it isn't a
/// file. A package isn't found: engross doesn't download any.
struct Files {
    main: FileId,
    markup: Option<Bytes>,
    root: FsRoot,
}

impl FileLoader for Files {
    fn load(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main
            && let Some(markup) = &self.markup
        {
            return Ok(markup.clone());
        }
        match id.root() {
            VirtualRoot::Project => self.root.load(id.vpath()),
            VirtualRoot::Package(spec) => {
                Err(FileError::Package(PackageError::NotFound(spec.clone())))
            },
        }
    }
}

impl<'a> Sandbox<'a> {
    fn new(
        main: FileId,
        markup: Option<&str>,
        root: PathBuf,
        fonts: &'a FontStore,
        inputs: Dict,
    ) -> Self {
        let markup = markup.map(|markup| Bytes::from_string(markup.to_owned()));
        let root = FsRoot::new(root);
        Self {
            library: LazyHash::new(Library::builder().with_inputs(inputs).build()),
            fonts,
            files: FileStore::new(Files { main, markup, root }),
            now: Time::system(),
        }
    }

    /// Compiles the document into the PDF file `output`, with the settings
    /// of the `typst` program. Returns the document, and the warnings.
    fn compile(&self, output: &Path) -> Result<(Document, Option<String>), Error> {
        let Warned {
            output: result,
            warnings,
        } = ::typst::compile::<Document>(self);
        let document = result.map_err(|errors| failed(self.report(&errors, &warnings)))?;
        let options = PdfOptions {
            ident: Smart::Auto,
            creator: Smart::Auto,
            // A timestamp goes into a PDF only if its document's date is
            // `auto`, which the templates' isn't:
            timestamp: None,
            page_ranges: None,
            standards: PdfStandards::new(&[]).map_err(|error| failed(error.message()))?,
            tagged: true,
            pretty: false,
        };
        let pdf = typst_pdf::pdf(&document, &options)
            .map_err(|errors| failed(self.report(&errors, &warnings)))?;
        fs::write(output, pdf).map_err(Error::Temporary)?;
        let log = self.report(&[], &warnings);
        Ok((document, (!log.is_empty()).then_some(log)))
    }

    /// Writes errors and warnings as `typst` writes them to stderr when it
    /// isn't a terminal.
    fn report(&self, errors: &[SourceDiagnostic], warnings: &[SourceDiagnostic]) -> String {
        let mut out = NoColor::new(Vec::new());
        let format = diagnostics::DiagnosticFormat::Human;
        if let Err(error) = diagnostics::emit(&mut out, self, errors.iter().chain(warnings), format)
        {
            return error.to_string();
        }
        String::from_utf8_lossy(&out.into_inner())
            .trim_end()
            .to_string()
    }
}

impl World for Sandbox<'_> {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.files.loader().main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        self.files.source(id)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files.file(id)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        self.now.today(offset)
    }
}

impl DiagnosticWorld for Sandbox<'_> {
    /// Names a file by its path from the current directory, if it's in it,
    /// or else from the root of the file system.
    fn name(&self, id: FileId) -> String {
        let vpath = id.vpath();
        let root = self.files.loader().root.path();
        match id.root() {
            VirtualRoot::Project => vpath
                .realize(root)
                .ok()
                .map(|path| {
                    let workdir = std::env::current_dir().unwrap_or_default();
                    let path = path.strip_prefix(&workdir).unwrap_or(&path);
                    path.to_string_lossy().into_owned()
                })
                .unwrap_or_else(|| vpath.get_without_slash().into()),
            VirtualRoot::Package(package) => format!("{package}{}", vpath.get_with_slash()),
        }
    }
}
