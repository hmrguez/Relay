// Signal. Open contours and a round terminal on a 24-unit grid for 16pt slots.
// Keep paths free of color so the file palette works in all four themes.
use super::*;

macro_rules! glyphs {
    ($prefix:literal, $weight:literal;
        $($name:ident, $color:ident, $path:literal $(, $x:literal,$y:literal,$r:literal)? $(fill $ink:literal)?;)*) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        enum Glyph { $($name,)* }
        impl Glyph {
            fn asset(self) -> &'static str { match self {
                $(Self::$name => concat!($prefix,stringify!($name),".svg"),)*
            }}
            fn color(self) -> Token { match self { $(Self::$name => $color,)* }}
        }
        pub(in crate::app::ui) fn asset(path: &str) -> Option<&'static [u8]> {
            match path {
                $(concat!($prefix,stringify!($name),".svg") => Some(concat!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="none" stroke="black" stroke-width=""#,stringify!($weight),r#"" stroke-linejoin="round" stroke-linecap="round" d=""#,
                    $path, r#""/>"#,
                    $(r#"<circle cx=""#,stringify!($x),r#"" cy=""#,stringify!($y),r#"" r=""#,stringify!($r),r#""/>"#,)?
                    $(r#"<path fill-rule="evenodd" d=""#, $ink, r#""/>"#,)?
                    "</svg>"
                ).as_bytes()),)*
                _ => None
            }
        }
        #[cfg(test)]
        const GLYPHS: &[Glyph] = &[$(Glyph::$name,)*];
    }
}
pub(super) mod folders;
glyphs! {
    "file-types/", 1.9;
    TypeScript, TS, "M2 5.5h8m-4 0v13m14.8-12C14 3 10.1 9.5 16.9 12c6.6 2.4 4.1 9.2-3.8 5.8";
    JavaScript, JS, "M5 5.5h4.5v9.3c0 5.4-7.5 5.4-7.5-.1M20.8 6.5C14 3 10.1 9.5 16.9 12c6.6 2.4 4.1 9.2-3.8 5.8";
    Component, REACT, "M4 5c4.2-4.1 20.7 9 16.3 14.1S-.4 9.4 4 5Zm16.4-.2C16.2.6-.9 14.6 3.7 19.1S24.6 9 20.4 4.8Z", 12,12,2.1;
    Vue, WEB, "M21.5 5 13 19.5q-1 1.5-2 0L2.5 5H8l4 6.8 3.9-6.7";
    Svelte, MARKUP, "M6 13c-5.7-5.1 2.8-8.6 6.8-10.2 4.5-1.8 8.6 2.4 7 6.2M18 11c5.7 5.1-2.8 8.6-6.8 10.2-4.5 1.8-8.6-2.4-7-6.2M9 10.6l6-3M9 16.4l6-3";
    Astro, DOC_ICON, "M3 16 8.3 4q.6-1.5 3.7-1.5T15.7 4L21 16l-6.2-2.4L12 7l-2.8 6.6Z", 12,19,2.4;
    Html, MARKUP, "M6.5 7.5 2 12l4.5 4.5m11-9L22 12l-4.5 4.5M14 4 10 20";
    Style, CSS, "M10 3 6 21M16.5 9.1 14 21M4 9h17M3 15h17", 18,3.8,2.15;
    Json, JSON, "M8.6 3C2.5 3 9.4 12 3 12c6.4 0-.5 9 5.6 9M15.4 3c6.1 0-.8 9 5.6 9-6.4 0 .5 9-5.6 9", 12,12,2.1;
    Rust, RUST, "M13.9 3l-1-.5q-.9-.4-1.8 0L4.6 6.2Q3.5 6.9 3.5 8v8q0 1.2 1.1 1.8l6.5 3.7q.9.5 1.8 0l6.5-3.7q1.1-.6 1.1-1.8v-5M9 16.4V7.6h3.3c3.9 0 3.9 5.1 0 5.1H9m3.3 0 3 3.7", 19.3,5.7,2.45;
    Python, PYTHON, "M3.3 16Q1 8 6.5 8h5.1M7 8V5q0-2.5 5-2.5T17 5v4q0 3-3.8 3h-2.4Q7 12 7 15v4q0 2.5 5 2.5t5-2.5v-3m-4.6 0h5.1q5.5 0 3.2-8m-7.1 10.6h.1", 10.4,5.5,1.15;
    Go, GO_LANG, "M3.5 8h3m-5 4H5m-1.5 4h3m8-6.9C11 4 5 13.8 10.3 16.5c2.4 1.1 4.7-.7 4.5-4h-2.5m4.8-.5c0-6 5.6-6 5.6 0s-5.6 6-5.6 0";
    Swift, MARKUP, "m4 5 11.6 9L9 4m8 0c4.6 4.5 3.7 9.5 3.4 11.4l1.2 4.6-4.7-1.9C11 21.3 5.5 18.4 2 13.1c4.1 2.1 7.1 2.8 10.3 2.3";
    Java, RUST, "M4 10.5h13v3c0 7.4-13 7.4-13 0ZM17 11h2q4 0 1.7 4.1-1 1.3-4.1 1.2M4 21h14M9 7c-3.2-3.3 3.6-3.4 2-5.5", 14.8,5.6,1.6;
    Kotlin, JSON, "M4 4v16h16L12 12l8-8h-7L4 13m0 7 8-8";
    Ruby, MARKUP, "M3 9.5 8 4h7M21 10l-9 10.5L2 10h19M9.5 8 12 20l3-10", 19.5,5,2.2;
    C, TS, "M18 5.8a9 9 0 1 0 0 12.4", 19.7,12,2.2;
    Cpp, TS, "M13.5 5a8.6 8.6 0 1 0 0 14M10 12h4.5m-2.2-2.3v4.6m5.2-2.3H22m-2.3-2.3v4.6";
    CSharp, JSON, "M13 5a8.6 8.6 0 1 0 0 14m3-12-2 10m7-10-2 10m-7-7h10m-11 4h10";
    Php, JSON, "M1.5 18.5 3.4 9H6q2.2 0 1.5 3t-3.3 3H2.3M9 15l2.1-10m-1 4h2.7q2 0 1.4 2.4l-.7 3.6m2.5 3.5L17.9 9h2.5q2.3 0 1.6 3t-3.3 3h-2.1";
    Script, SHELL_ICON, "M4 5.4 11.3 12 4 18.6m9 0h7", 18.8,5.8,2.3;
    Settings, CONFIG_ICON, "M3 7h8m-8 10h9m6 0h3m-9 0a3 3 0 1 0 6 0 3 3 0 1 0-6 0", 17.5,7,3.1;
    Yaml, CONFIG_ICON, "M3 4l5 8 5-8M8 12v8m5-5h8m-8 5h5", 19,5,2.2;
    Toml, CONFIG_ICON, "M7 3H3v18h4M17 3h4v18h-4M8 8h8m-4 0v9";
    Lock, CONFIG_ICON, "M7.2 10V7.3C7.2.6 17 .6 17 7M4.6 14q0-4 4-4h6.8q4 0 4 4v3q0 4-4 4H8.6q-4 0-4-4Z", 12,15.5,2;
    Git, RUST, "M6 7 15 16m-4.7-4.7v6M13.8 3.2l-1-1q-.8-.8-1.7 0l-9 9q-.8.8 0 1.6l9.1 9q.8.8 1.6 0l9-9q.8-.8 0-1.6l-1-1", 17.8,6.1,2.45;
    Container, GO_LANG, "M2 12h16q2 0 4-2-2 10-11.5 10Q3 20 2 12ZM6 12V8h8v4m-4 0V4h4v4", 19.5,5.8,2;
    Package, RUST, "M13.7 3 12 2 3 7v10l9 5 9-5v-6M3 7l9 5 5-2.8M12 12v10m-4.6-17L15 9.3", 19.5,6,2.45;
    Markdown, DOC_ICON, "M2 18V6l5 7 5-7v12m6.8-12v11.6m-3.3-3.3 3.3 3.7 3.3-3.7";
    Readme, DOC_ICON, "M12 7C8.2 4.5 5.2 4 2 5v14q5-1.5 10 1.5 5-3 10-1.5V10M12 7v13", 19.3,4.7,2.4;
    Text, DOC_ICON, "M4 5h10M4 10h16M4 15h16M4 20h8", 19.4,5,2.05;
    Database, SQLITE, "M4 6c0-4.6 16-4.6 16 0S4 10.6 4 6Zm0 0v12c0 3.1 6.9 4.3 11 3M20 6v7M4 12c.5 3.1 9.6 4.2 15.7 1", 19.7,18.9,2.45;
    Sql, SQLITE, "M3 6c0-4.6 16-4.6 16 0S3 10.6 3 6Zm0 0v11q0 3.2 6.2 3.4M3 12q1 2.6 6.2 2.9M14 12l4 4-4 4m5 0h3";
    Table, WEB, "M14 4H6Q3 4 3 7v10q0 3 3 3h12q3 0 3-3v-6M3 10h18M3 15h18M10 10v10", 19.7,4.5,2.45;
    Graph, MEDIA_ICON, "M7.9 4.6 3 7v10l9 5 9-5V7l-4.9-2.4M12 4 3 17h18ZM3 7l9 5 9-5M12 12v10", 12,3,2.5;
    Image, MEDIA_ICON, "M13.8 4H6Q2 4 2 8v8q0 4 4 4h12q4 0 4-4v-5M2 17l6-6 4.3 4.4 3.3-3.2 5.6 5.6", 19.3,5,2.7;
    Vector, MEDIA_ICON, "M3 6h18M3 17Q4 6 12 6q8 0 9 11M2 17h3v3H2Zm17 0h3v3h-3Z", 12,6,3;
    Video, MEDIA_ICON, "M13.7 4H6Q2 4 2 8v8q0 4 4 4h12q4 0 4-4v-5M9.6 8.4l5.8 3.7-5.8 3.7Z", 19.5,5,2.6;
    Audio, JSON, "M3 10v4m4-8v12m5-15v18m5-11v7m4-6v2", 18.7,4.7,2.15;
    Font, DOC_ICON, "M4 8V4h11m-3 0v16m-4 0h8", 19.5,4.7,2.3;
    Archive, CONFIG_ICON, "M14 4H3v5h18M5 9v8q0 4 4 4h6q4 0 4-4V9m-9 5h4", 19.7,4,2.25;
    Test, SHELL_ICON, "M8 3h8M10 3v6L3.8 19q-1 2 2 2h12.4q3 0 2-2L14 9V3M7 14h10", 19.6,8.5,2;
    Document, MUTED, "M12 3H8Q4.5 3 4.5 7v10q0 4 3.5 4h8q3.5 0 3.5-4v-6M9 12h5m-5 4h3", 18.2,5,2.7;
}
fn classify(path: &Path) -> Glyph {
    use Glyph::*;
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    match name.as_str() {
        "dockerfile"
        | "containerfile"
        | "docker-compose.yml"
        | "docker-compose.yaml"
        | "compose.yml"
        | "compose.yaml" => return Container,
        "package.json" | "composer.json" | "cargo.toml" | "pyproject.toml" | "go.mod"
        | "gemfile" => return Package,
        "package-lock.json" | "pnpm-lock.yaml" | "bun.lockb" | "npm-shrinkwrap.json" => {
            return Lock;
        }
        "makefile" | "justfile" | "procfile" | "rakefile" => return Script,
        "readme" | "readme.md" | "readme.markdown" | "readme.rst" => return Readme,
        ".git" | ".gitignore" | ".gitconfig" | ".gitattributes" | ".gitmodules" | ".gitkeep"
        | ".gitmessage" => return Git,
        "license" | "authors" | "notice" => return Text,
        "tsconfig.json" | "jsconfig.json" | ".editorconfig" | ".prettierrc.json" => {
            return Settings;
        }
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
        "vue" => Vue,
        "astro" => Astro,
        "svelte" => Svelte,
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
        "c" | "h" | "m" => C,
        "hpp" | "cc" | "cpp" | "cxx" | "mm" | "hh" | "hxx" => Cpp,
        "cs" => CSharp,
        "php" | "phtml" => Php,
        "sh" | "zsh" | "bash" | "fish" | "bat" | "ps1" | "command" => Script,
        "yaml" | "yml" => Yaml,
        "toml" => Toml,
        "ini" | "cfg" | "conf" | "properties" | "plist" => Settings,
        "lock" | "pem" | "key" => Lock,
        "diff" | "patch" => Git,
        "rst" => Markdown,
        "txt" | "rtf" | "pdf" | "docx" | "log" => Text,
        "sql" => Sql,
        "sqlite" | "db" | "sqlite3" => Database,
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
            ("README.md", Glyph::Readme),
            ("notes.md", Glyph::Markdown),
            ("Cargo.toml", Glyph::Package),
            ("config.toml", Glyph::Toml),
            ("Cargo.lock", Glyph::Lock),
            (".github/workflows/test.yml", Glyph::Yaml),
            (".gitlab-ci.yml", Glyph::Yaml),
            (".gitignore", Glyph::Git),
            ("query.sql", Glyph::Sql),
            ("local.db", Glyph::Database),
            ("icon.svg", Glyph::Vector),
            ("PHOTO.HEIC", Glyph::Image),
            ("library.hpp", Glyph::Cpp),
            ("Widget.svelte", Glyph::Svelte),
            ("no-ext", Glyph::Document),
        ] {
            assert_eq!(classify(Path::new(f)), k);
        }
    }
    #[test]
    fn all_glyphs_render() {
        for glyph in GLYPHS {
            let svg = asset(glyph.asset()).unwrap();
            super::assets::check_mask(svg, glyph.asset(), 16);
        }
    }
}
