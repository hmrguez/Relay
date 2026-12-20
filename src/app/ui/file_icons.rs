// Original 24-unit glyphs, drawn with the same rounded nib at a 16pt optical size.
// Keep paths free of color so the file palette works in all four themes.
use super::*;

macro_rules! glyphs {
    ($($name:ident, $color:ident, $path:literal;)*) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        enum Glyph { $($name,)* }
        impl Glyph {
            fn asset(self) -> &'static str { match self {
                $(Self::$name => concat!("file-types/",stringify!($name),".svg"),)*
            }}
            fn color(self) -> Token { match self { $(Self::$name => $color,)* }}
        }
        pub(super) fn asset(path: &str) -> Option<&'static [u8]> {
            match path {
                $(concat!("file-types/",stringify!($name),".svg") => Some(concat!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="none" stroke="black" stroke-width="1.85" stroke-linejoin="round" stroke-linecap="round" d=""#,
                    $path, r#""/></svg>"#
                ).as_bytes()),)*
                _ => None
            }
        }
        #[cfg(test)]
        const GLYPHS: &[Glyph] = &[$(Glyph::$name,)*];
    }
}
glyphs! {
    TypeScript, TS, "M2 6.5h8m-4 0v11M21 7c-8-3-10 3-4 5s4 8-4 5";
    JavaScript, JS, "M5 6.5h4V14a3.5 3.5 0 0 1-7 0M21 7c-8-3-10 3-4 5s4 8-4 5";
    Component, REACT, "M12 2c5 0 6 20 0 20S7 2 12 2ZM3 7c3-5 21 5 18 10S0 12 3 7Zm0 10C0 12 18 2 21 7S6 22 3 17Z";
    Vue, WEB, "M2 5h5l5 8 5-8h5L12 21Z";
    Html, MARKUP, "m7 7-5 5 5 5m10-10 5 5-5 5M14 4l-4 16";
    Style, CSS, "M10 3 6 21M18 3l-4 18M4 9h17M3 15h17";
    Json, JSON, "M9 3C3 3 9 12 3 12c6 0 0 9 6 9M15 3c6 0 0 9 6 9-6 0 0 9-6 9M12 11.6v.8";
    Rust, RUST, "M9 17V7h4a3 3 0 0 1 0 6H9m4 0 3 4M6 4l6-2 6 2 4 8-4 8-6 2-6-2-4-8Z";
    Python, PYTHON, "M12 10H4a2 2 0 0 0-2 2v3a2 2 0 0 0 2 2M8 10V5q0-2 2-2h4q2 0 2 2v6q0 3-3 3h-2q-3 0-3 3v2q0 2 2 2h4q2 0 2-2v-2m0-3h4q2 0 2-2V9q0-2-2-2M11 6h.1m2 12h.1";
    Go, GO_LANG, "M3 8h5M1 12h4m-2 4h3m8-6a4 4 0 1 0 0 4v-2h-3m5 0a3 4 0 1 0 6 0 3 4 0 1 0-6 0";
    Swift, MARKUP, "M4 5l12 9L9 4m8 0c4 4 3 9 3 11l2 5-5-2c-6 3-11 0-15-5 4 2 8 3 11 2Z";
    Java, RUST, "M4 11h13v3a6 5 0 0 1-6 5h-1a6 5 0 0 1-6-5Zm13 1h2a2 2 0 0 1 0 4h-2M3 22h15M9 8c-3-4 5-3 3-7m1 7 3-3";
    Kotlin, JSON, "M4 4v16h16L12 12l8-8h-9L4 12m0 8 8-8";
    Ruby, MARKUP, "M2 10l6-6h8l6 6-10 11Zm0 0h20M12 4 8 10l4 11 4-11Z";
    C, TS, "M19 7a8.5 8.5 0 1 0 0 10M13 12h8m-4-4v8";
    Php, JSON, "M3 19 6 6h4a4 4 0 0 1 0 8H5m7 5 3-13h4a4 4 0 0 1 0 8h-6";
    Script, SHELL_ICON, "m4 6 6 6-6 6m8 0h8";
    Settings, CONFIG_ICON, "M3 7h3m6 0h9M3 17h9m6 0h3M6 7a3 3 0 1 0 6 0 3 3 0 1 0-6 0m6 10a3 3 0 1 0 6 0 3 3 0 1 0-6 0";
    Lock, CONFIG_ICON, "M7 10V7a5 5 0 0 1 10 0v3M5 10h14v11H5ZM12 14v3";
    Git, RUST, "M7 3 3 7q-2 2 0 4l10 10q2 2 4 0l4-4q2-2 0-4L11 3q-2-2-4 0ZM6 5l10 10m-5-5v5";
    Container, GO_LANG, "M2 12h17l3-3m-2 3q-2 8-10 8-7 0-8-8Zm2 0V8h12v4M8 12V4h4v8";
    Package, RUST, "M3 7l9-5 9 5v10l-9 5-9-5ZM3 7l9 5 9-5M12 12v10M8 4.5l9 5";
    Markdown, DOC_ICON, "M2 18V6l5 7 5-7v12m7-12v11m-3-3 3 4 3-4";
    Text, DOC_ICON, "M5 5h14M5 10h10M5 15h14M5 20h8";
    Database, SQLITE, "M4 6a8 3.5 0 1 0 16 0 8 3.5 0 1 0-16 0Zm0 0v12a8 3.5 0 0 0 16 0V6M4 12a8 3.5 0 0 0 16 0";
    Table, WEB, "M3 4h18v16H3Zm0 5h18M3 14h18M10 9v11";
    Graph, MEDIA_ICON, "M12 2 3 7v10l9 5 9-5V7ZM12 2 3 17h18ZM3 7l9 15 9-15Z";
    Image, MEDIA_ICON, "M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2ZM3 17l5-5 4 4 4-5 5 6M14 8h.2";
    Vector, MEDIA_ICON, "M5 6h14M3 17Q4 6 12 6q8 0 9 11M10 4h4v4h-4ZM2 17h3v3H2Zm17 0h3v3h-3Z";
    Video, MEDIA_ICON, "M4 4h16v16H4Zm6 4 6 4-6 4Z";
    Audio, JSON, "M3 10v4m4-8v12m5-15v18m5-13v8m4-6v4";
    Font, DOC_ICON, "M4 8V4h16v4m-8-4v16m-4 0h8";
    Archive, CONFIG_ICON, "M3 4h18v5H3Zm2 5v11h14V9m-9 4h4";
    Test, SHELL_ICON, "M8 3h8M10 3v7L4 19q-1 2 2 2h12q3 0 2-2l-6-9V3M8 14h8";
    Document, MUTED, "M5 3h9l5 5v13H5Zm9 0v6h5";
}
fn classify(path: &Path) -> Glyph {
    use Glyph::*;
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    match name.as_str() {
        "dockerfile" | "containerfile" | "docker-compose.yml" | "compose.yaml" => return Container,
        "package.json" | "composer.json" | "cargo.toml" | "pyproject.toml" | "go.mod"
        | "gemfile" => return Package,
        "package-lock.json" | "pnpm-lock.yaml" | "bun.lockb" => return Lock,
        "makefile" | "justfile" | "procfile" => return Script,
        _ if name.starts_with(".git") => return Git,
        _ if name.starts_with(".env") || name.ends_with("rc") => return Settings,
        _ if name.starts_with("dockerfile.") => return Container,
        _ if name.contains(".test.") || name.contains(".spec.") || name.ends_with("_test.go") => {
            return Test;
        }
        _ => {}
    }
    let ext = name.rsplit_once('.').map_or("", |(_, ext)| ext);
    match PreviewKind::for_extension(ext) {
        Some(PreviewKind::Image) => return Image,
        Some(PreviewKind::Markdown) => return Markdown,
        Some(PreviewKind::Svg) => return Vector,
        None => {}
    }
    match ext {
        "ts" | "cts" | "mts" => TypeScript,
        "js" | "cjs" | "mjs" => JavaScript,
        "tsx" | "jsx" => Component,
        "vue" | "svelte" | "astro" => Vue,
        "html" | "htm" | "xml" | "xhtml" => Html,
        "css" | "scss" | "sass" | "less" => Style,
        "json" | "jsonc" | "json5" | "jsonl" => Json,
        "rs" => Rust,
        "py" | "pyw" | "pyi" | "ipynb" => Python,
        "go" => Go,
        "swift" => Swift,
        "java" | "gradle" | "scala" => Java,
        "kt" | "kts" => Kotlin,
        "rb" | "erb" => Ruby,
        "c" | "h" | "hpp" | "cc" | "cpp" | "cxx" | "cs" | "m" | "mm" => C,
        "php" | "phtml" => Php,
        "sh" | "zsh" | "bash" | "fish" | "bat" | "ps1" | "command" => Script,
        "yaml" | "yml" | "toml" | "ini" | "cfg" | "conf" | "properties" | "plist" => Settings,
        "lock" | "pem" | "key" => Lock,
        "diff" | "patch" => Git,
        "rst" => Markdown,
        "txt" | "rtf" | "pdf" | "docx" | "log" => Text,
        "sql" | "sqlite" | "db" | "sqlite3" => Database,
        "csv" | "tsv" | "xlsx" | "parquet" => Table,
        "graphql" | "gql" => Graph,
        "fig" | "ai" => Vector,
        "mp4" | "webm" | "mov" | "mkv" => Video,
        "mp3" | "aac" | "wav" | "flac" | "ogg" => Audio,
        "ttf" | "otf" | "woff" | "woff2" => Font,
        "zip" | "tar" | "gz" | "tgz" | "7z" | "rar" | "xz" | "bz2" => Archive,
        _ => Document,
    }
}
pub(super) fn file_icon(path: &Path) -> Div {
    let glyph = classify(path);
    row().justify_center().flex_none().size(px(16.)).child(
        svg()
            .path(glyph.asset())
            .size(px(16.))
            .text_color(tone(glyph.color())),
    )
}

#[cfg(test)]
mod tests {
    use super::{GLYPHS, Glyph, asset, classify};
    use std::path::Path;
    #[test]
    fn names_before_extensions() {
        for (f, k) in [
            ("src/App.TSX", Glyph::Component),
            ("main.test.ts", Glyph::Test),
            ("Dockerfile.prod", Glyph::Container),
            ("package.json", Glyph::Package),
            (".env.local", Glyph::Settings),
            ("README.md", Glyph::Markdown),
            ("no-ext", Glyph::Document),
        ] {
            assert_eq!(classify(Path::new(f)), k);
        }
    }
    #[test]
    fn all_glyphs_render() {
        for glyph in GLYPHS {
            let svg = asset(glyph.asset()).unwrap();
            let tree = resvg::usvg::Tree::from_data(svg, &Default::default()).unwrap();
            assert!(!tree.root().children().is_empty(), "{glyph:?}");
        }
    }
}
