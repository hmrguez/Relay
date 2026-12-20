use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewKind {
    Markdown,
    Svg,
    Image,
}

impl PreviewKind {
    pub fn for_path(path: &Path) -> Option<Self> {
        Self::for_extension(&path.extension()?.to_str()?.to_ascii_lowercase())
    }

    pub fn for_extension(ext: &str) -> Option<Self> {
        match ext {
            "md" | "markdown" | "mdx" | "mdown" | "mkd" | "mkdn" => Some(Self::Markdown),
            "svg" => Some(Self::Svg),
            "jpg" | "jpeg" | "jpe" | "jfif" | "png" | "apng" | "gif" | "webp" | "avif" | "heic"
            | "heif" | "ico" | "icns" | "tiff" | "tif" | "bmp" => Some(Self::Image),
            _ => None,
        }
    }

    pub fn editable(self) -> bool {
        self != Self::Image
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previews_are_case_insensitive_and_only_text_has_raw_mode() {
        for file in ["logo.SvG", "Guide.MARKDOWN", "readme.md", "doc.mdx"] {
            assert!(PreviewKind::for_path(Path::new(file)).unwrap().editable());
        }
        for file in [
            "a.PNG", "a.jpeg", "a.HEIC", "a.webp", "a.gif", "a.tif", "a.bmp",
        ] {
            assert!(!PreviewKind::for_path(Path::new(file)).unwrap().editable());
        }
        for file in ["code.rs", "notes.md.txt", "README", "file.rst"] {
            assert_eq!(PreviewKind::for_path(Path::new(file)), None);
        }
    }
}
