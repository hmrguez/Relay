// Signal. Open contours and a round terminal on a 24-unit grid for 16pt slots.
// Generic symbols follow the palette. Product marks use their own artwork.
use super::*;

macro_rules! glyphs {
    ($prefix:literal, $weight:literal;
        $($name:ident, $color:ident, $path:literal $(, $x:literal,$y:literal,$r:literal)?;)*) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        enum Glyph { Brand(Mark), $($name,)* }
        impl Glyph {
            fn asset(self) -> &'static str { match self {
                Self::Brand(mark) => mark.path(),
                $(Self::$name => concat!($prefix,stringify!($name),".svg"),)*
            }}
            fn layer(self, open: bool) -> AnyElement {
                let color = match self {
                    Self::Brand(mark) => return mark.view(16.),
                    $(Self::$name => $color,)*
                };
                svg().path(self.asset()).size(px(16.))
                    .text_color(tone(if open { WARNING } else { color })).into_any_element()
            }
        }
        pub(in crate::app::ui) fn asset(path: &str) -> Option<&'static [u8]> {
            match path {
                $(concat!($prefix,stringify!($name),".svg") => Some(concat!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="none" stroke="black" stroke-width=""#,stringify!($weight),r#"" stroke-linejoin="round" stroke-linecap="round" d=""#,
                    $path, r#""/>"#,
                    $(r#"<circle cx=""#,stringify!($x),r#"" cy=""#,stringify!($y),r#"" r=""#,stringify!($r),r#""/>"#,)?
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
    Xml, MARKUP, "M6.5 7.5 2 12l4.5 4.5m11-9L22 12l-4.5 4.5M14 4 10 20";
    Patch, RUST, "M3 7h8m-4-4v8m5 6h9M4 20 20 4";
    Json, JSON, "M8.6 3C2.5 3 9.4 12 3 12c6.4 0-.5 9 5.6 9M15.4 3c6.1 0-.8 9 5.6 9-6.4 0 .5 9-5.6 9", 12,12,2.1;
    Script, SHELL_ICON, "M4 5.4 11.3 12 4 18.6m9 0h7", 18.8,5.8,2.3;
    Settings, CONFIG_ICON, "M3 7h8m-8 10h9m6 0h3m-9 0a3 3 0 1 0 6 0 3 3 0 1 0-6 0", 17.5,7,3.1;
    Yaml, CONFIG_ICON, "M3 4l5 8 5-8M8 12v8m5-5h8m-8 5h5", 19,5,2.2;
    Toml, CONFIG_ICON, "M7 3H3v18h4M17 3h4v18h-4M8 8h8m-4 0v9";
    Lock, CONFIG_ICON, "M7.2 10V7.3C7.2.6 17 .6 17 7M4.6 14q0-4 4-4h6.8q4 0 4 4v3q0 4-4 4H8.6q-4 0-4-4Z", 12,15.5,2;
    Package, RUST, "M13.7 3 12 2 3 7v10l9 5 9-5v-6M3 7l9 5 5-2.8M12 12v10m-4.6-17L15 9.3", 19.5,6,2.45;
    Markdown, DOC_ICON, "M2 18V6l5 7 5-7v12m6.8-12v11.6m-3.3-3.3 3.3 3.7 3.3-3.7";
    Readme, DOC_ICON, "M12 7C8.2 4.5 5.2 4 2 5v14q5-1.5 10 1.5 5-3 10-1.5V10M12 7v13", 19.3,4.7,2.4;
    Text, DOC_ICON, "M4 5h10M4 10h16M4 15h16M4 20h8", 19.4,5,2.05;
    Database, SQLITE, "M4 6c0-4.6 16-4.6 16 0S4 10.6 4 6Zm0 0v12c0 3.1 6.9 4.3 11 3M20 6v7M4 12c.5 3.1 9.6 4.2 15.7 1", 19.7,18.9,2.45;
    Sql, SQLITE, "M3 6c0-4.6 16-4.6 16 0S3 10.6 3 6Zm0 0v11q0 3.2 6.2 3.4M3 12q1 2.6 6.2 2.9M14 12l4 4-4 4m5 0h3";
    Table, WEB, "M14 4H6Q3 4 3 7v10q0 3 3 3h12q3 0 3-3v-6M3 10h18M3 15h18M10 10v10", 19.7,4.5,2.45;
    Image, MEDIA_ICON, "M13.8 4H6Q2 4 2 8v8q0 4 4 4h12q4 0 4-4v-5M2 17l6-6 4.3 4.4 3.3-3.2 5.6 5.6", 19.3,5,2.7;
    Vector, MEDIA_ICON, "M3 5h18M3 16C3 1 21 1 21 16M2 16.5h3.4V20H2Zm16.6 0H22V20h-3.4Z", 12,5,2.75;
    Video, MEDIA_ICON, "M13.7 4H6Q2 4 2 8v8q0 4 4 4h12q4 0 4-4v-5M9.6 8.4l5.8 3.7-5.8 3.7Z", 19.5,5,2.6;
    Audio, JSON, "M3 10v4m4-8v12m5-15v18m5-11v7m4-6v2", 18.7,4.7,2.15;
    Font, DOC_ICON, "M4 8V4h10.5M12 4v16m-4 0h8", 19.5,4.2,2.15;
    Archive, CONFIG_ICON, "M14 4H3v5h18M5 9v8q0 4 4 4h6q4 0 4-4V9m-9 5h4", 19.7,4,2.25;
    Test, SHELL_ICON, "M8 3h8M10 3v6L3.8 19q-1 2 2 2h12.4q3 0 2-2L14 9V3M7 14h10", 19.6,8.5,2;
    Document, MUTED, "M12 3H8Q4.5 3 4.5 7v10q0 4 3.5 4h8q3.5 0 3.5-4v-6M9 12h6m-6 4h3", 18.2,5,2.7;
}
fn classify(path: &Path) -> Glyph {
    use Glyph::*;
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    match name.as_str() {
        "dockerfile" | ".dockerignore" | "docker-bake.hcl" | "containerfile" => {
            return Brand(Mark::Docker);
        }
        "cargo.toml" => return Brand(Mark::Cargo),
        ".gitlab-ci.yml" | ".gitlab-ci.yaml" => return Brand(Mark::GitLab),
        "turbo.json" | "turbo.jsonc" => return Brand(Mark::Turbo),
        ".yarnrc" | ".yarnrc.yml" => return Brand(Mark::Yarn),
        ".npmrc" => return Brand(Mark::Npm),
        "pnpm-workspace.yaml" => return Brand(Mark::Pnpm),
        "package.json" | "composer.json" | "pyproject.toml" | "go.mod" | "gemfile" => {
            return Package;
        }
        "package-lock.json" | "pnpm-lock.yaml" | "bun.lockb" | "npm-shrinkwrap.json" => {
            return Lock;
        }
        "makefile" | "justfile" | "procfile" | "rakefile" => return Script,
        "readme" | "readme.md" | "readme.markdown" | "readme.rst" => return Readme,
        ".git" | ".gitignore" | ".gitconfig" | ".gitattributes" | ".gitmodules" | ".gitkeep"
        | ".gitmessage" => return Brand(Mark::Git),
        "license" | "authors" | "notice" => return Text,
        "tsconfig.json" | "jsconfig.json" | ".editorconfig" | ".prettierrc.json" => {
            return Settings;
        }
        _ if name.starts_with(".env") || name.ends_with("rc") => return Settings,
        _ if name.starts_with("dockerfile.")
            || name.ends_with(".dockerfile")
            || name.ends_with(".dockerignore")
            || ((name.starts_with("docker-compose.") || name.starts_with("compose."))
                && (name.ends_with(".yml") || name.ends_with(".yaml"))) =>
        {
            return Brand(Mark::Docker);
        }
        _ if name.ends_with(".gradle.kts") => return Brand(Mark::Gradle),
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
        "ts" | "cts" | "mts" => Brand(Mark::TypeScript),
        "js" | "cjs" | "mjs" => Brand(Mark::JavaScript),
        "tsx" | "jsx" => Brand(Mark::React),
        "vue" => Brand(Mark::Vue),
        "astro" => Brand(Mark::Astro),
        "svelte" => Brand(Mark::Svelte),
        "html" | "htm" | "xhtml" => Brand(Mark::Html),
        "xml" => Xml,
        "css" => Brand(Mark::Css),
        "scss" | "sass" => Brand(Mark::Sass),
        "less" => Brand(Mark::Less),
        "json" | "jsonc" | "json5" | "jsonl" => Json,
        "rs" => Brand(Mark::Rust),
        "py" | "pyw" | "pyi" => Brand(Mark::Python),
        "ipynb" => Brand(Mark::Jupyter),
        "go" => Brand(Mark::Go),
        "swift" => Brand(Mark::Swift),
        "java" => Brand(Mark::Java),
        "gradle" => Brand(Mark::Gradle),
        "scala" => Brand(Mark::Scala),
        "kt" | "kts" => Brand(Mark::Kotlin),
        "rb" | "erb" => Brand(Mark::Ruby),
        "c" | "h" => Brand(Mark::C),
        "m" => Brand(Mark::ObjC),
        "mm" => Brand(Mark::ObjCpp),
        "hpp" | "cc" | "cpp" | "cxx" | "hh" | "hxx" => Brand(Mark::Cpp),
        "cs" => Brand(Mark::CSharp),
        "php" | "phtml" => Brand(Mark::Php),
        "sh" | "zsh" | "bash" | "fish" | "bat" | "ps1" | "command" => Script,
        "yaml" | "yml" => Yaml,
        "toml" => Toml,
        "ini" | "cfg" | "conf" | "properties" | "plist" => Settings,
        "lock" | "pem" | "key" => Lock,
        "diff" | "patch" => Patch,
        "rst" => Text,
        "txt" | "rtf" | "pdf" | "docx" | "log" => Text,
        "sql" => Sql,
        "sqlite" | "db" | "sqlite3" => Database,
        "csv" | "tsv" | "xlsx" | "parquet" => Table,
        "graphql" | "gql" => Brand(Mark::GraphQL),
        "fig" | "ai" => Vector,
        "mp4" | "webm" | "mov" | "mkv" => Video,
        "mp3" | "aac" | "wav" | "flac" | "ogg" => Audio,
        "ttf" | "otf" | "woff" | "woff2" => Font,
        "zip" | "tar" | "gz" | "tgz" | "7z" | "rar" | "xz" | "bz2" => Archive,
        _ => Document,
    }
}
pub(super) fn file_icon(path: &Path) -> Div {
    row()
        .justify_center()
        .flex_none()
        .size(px(16.))
        .child(classify(path).layer(false))
}

#[cfg(test)]
mod tests {
    use super::{GLYPHS, Glyph, Mark, asset, classify};
    use std::path::Path;
    #[test]
    fn names_before_extensions() {
        for (f, k) in [
            ("src/App.TSX", Glyph::Brand(Mark::React)),
            ("main.test.ts", Glyph::Test),
            ("Dockerfile.prod", Glyph::Brand(Mark::Docker)),
            ("compose.dev.yaml", Glyph::Brand(Mark::Docker)),
            (".dockerignore", Glyph::Brand(Mark::Docker)),
            ("web.Dockerfile", Glyph::Brand(Mark::Docker)),
            ("build.gradle.kts", Glyph::Brand(Mark::Gradle)),
            ("app.scala", Glyph::Brand(Mark::Scala)),
            ("main.java", Glyph::Brand(Mark::Java)),
            ("package.json", Glyph::Package),
            (".env.local", Glyph::Settings),
            ("README.md", Glyph::Readme),
            ("notes.md", Glyph::Markdown),
            ("Cargo.toml", Glyph::Brand(Mark::Cargo)),
            ("config.toml", Glyph::Toml),
            ("Cargo.lock", Glyph::Lock),
            (".github/workflows/test.yml", Glyph::Yaml),
            (".gitlab-ci.yml", Glyph::Brand(Mark::GitLab)),
            (".gitignore", Glyph::Brand(Mark::Git)),
            ("query.sql", Glyph::Sql),
            ("local.db", Glyph::Database),
            ("icon.svg", Glyph::Vector),
            ("PHOTO.HEIC", Glyph::Image),
            ("library.hpp", Glyph::Brand(Mark::Cpp)),
            ("Widget.svelte", Glyph::Brand(Mark::Svelte)),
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
