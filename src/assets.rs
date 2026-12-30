// This is free and unencumbered software released into the public domain.

//! The filter, the templates, and the fonts that engross hands to the
//! programs that it runs, built into the binary from `assets/`.

use std::{
    fs, io,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

/// The files to write, by their paths in the temporary directory.
const FILES: &[(&str, &[u8])] = &[
    ("filter.lua", include_bytes!("../assets/filter.lua")),
    ("document.typ", include_bytes!("../assets/document.typ")),
    ("signature.typ", include_bytes!("../assets/signature.typ")),
    (
        "fonts/LaBelleAurore.ttf",
        include_bytes!("../assets/fonts/LaBelleAurore.ttf"),
    ),
    (
        "fonts/LiberationSerif-Bold.ttf",
        include_bytes!("../assets/fonts/LiberationSerif-Bold.ttf"),
    ),
    (
        "fonts/LiberationSerif-BoldItalic.ttf",
        include_bytes!("../assets/fonts/LiberationSerif-BoldItalic.ttf"),
    ),
    (
        "fonts/LiberationSerif-Italic.ttf",
        include_bytes!("../assets/fonts/LiberationSerif-Italic.ttf"),
    ),
    (
        "fonts/LiberationSerif-Regular.ttf",
        include_bytes!("../assets/fonts/LiberationSerif-Regular.ttf"),
    ),
];

/// The font that is bundled in `assets/fonts`.
pub(crate) const BUNDLED_FONT: &str = "Liberation Serif";

/// A temporary directory with the assets written out in it, which is
/// deleted when this is dropped. It's also where the intermediate files of
/// a conversion go.
#[derive(Debug)]
pub(crate) struct Assets {
    dir: TempDir,
}

impl Assets {
    /// Writes the assets out to a new temporary directory.
    pub(crate) fn write() -> io::Result<Self> {
        let dir = tempfile::Builder::new().prefix("engross-").tempdir()?;
        for (name, bytes) in FILES {
            let path = dir.path().join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, bytes)?;
        }
        Ok(Self { dir })
    }

    /// The temporary directory.
    pub(crate) fn dir(&self) -> &Path {
        self.dir.path()
    }

    /// The Pandoc Lua filter.
    pub(crate) fn filter(&self) -> PathBuf {
        self.dir().join("filter.lua")
    }

    /// The Pandoc template for Typst.
    pub(crate) fn template(&self) -> PathBuf {
        self.dir().join("document.typ")
    }

    /// The Typst file that draws a signature.
    pub(crate) fn signature(&self) -> PathBuf {
        self.dir().join("signature.typ")
    }

    /// The directory of the bundled fonts.
    pub(crate) fn fonts(&self) -> PathBuf {
        self.dir().join("fonts")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_every_asset() {
        let assets = Assets::write().unwrap();
        for (name, bytes) in FILES {
            assert_eq!(fs::read(assets.dir().join(name)).unwrap(), *bytes);
        }
        assert!(assets.filter().is_file());
        assert!(assets.template().is_file());
        assert!(assets.fonts().is_dir());
    }
}
