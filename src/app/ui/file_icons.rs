// Signal. Open contours and a round terminal on a 24-unit grid for 16pt slots.
// The file and folder layers share the same single-ink rendering path.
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
            fn layer(self, open: bool) -> Svg {
                let color = match self {
                    Self::Brand(mark) => return mark.view(16.),
                    $(Self::$name => $color,)*
                };
                svg().path(self.asset()).size(px(16.))
                    .text_color(tone(if open { WARNING } else { color }))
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
        pub(in crate::app::ui) const PATHS: &[&str] = &[$(concat!($prefix,stringify!($name),".svg"),)*];
        #[cfg(test)]
        const GLYPHS: &[Glyph] = &[$(Glyph::$name,)*];
    }
}
pub(super) mod folders;
glyphs! {
    "file-types/", 1.9;
    Xml, CONFIG_ICON, "M6.3 6.7c-5.3 5.2-5.3 5.4 0 10.6m11.4-10.6c5.3 5.2 5.3 5.4 0 10.6M10 8l4 8m0-8-4 8";
    Patch, RUST, "M3 7h8m-4-4v8m5 6h9M4 20 20 4";
    Json, JSON, "M8.6 3C2.5 3 9.4 12 3 12c6.4 0-.5 9 5.6 9M15.4 3c6.1 0-.8 9 5.6 9-6.4 0 .5 9-5.6 9", 12,12,2.1;
    Script, SHELL_ICON, "M4 5.4c9.1 6.5 9.1 6.7 0 13.2m9 0 7-.1", 18.8,5.8,2.3;
    Settings, CONFIG_ICON, "M3 7h8m-8 10h9m6 0h3m-9 0a3 3 0 1 0 6 0 3 3 0 1 0-6 0", 17.5,7,3.1;
    Yaml, CONFIG_ICON, "M3.1 4c4.9 10.6 5.1 10.6 10 0M8.1 12v8m5-5 8-.1m-8 5h5", 19,5,2.2;
    Toml, CONFIG_ICON, "M7.6 3.2C3.2 3.2 3 4 3 12s.2 8.8 4.6 8.8m8.8-17.6C20.8 3.2 21 4 21 12s-.2 8.8-4.6 8.8M8 8q4-.3 8 0m-4 0v9";
    Lock, CONFIG_ICON, "M7.2 10V7.3C7.2.6 17 .6 17 7M4.6 14q0-4 4-4h6.8q4 0 4 4v3q0 4-4 4H8.6q-4 0-4-4Z", 12,15.5,2;
    Package, RUST, "M13.7 3q-1.6-.9-3.4 0L5 5.8Q3 6.8 3 9v6q0 2.2 2 3.2l5.2 2.7q1.7 1 3.6 0l5.3-2.7q2-1 2-3.2v-4M3.3 7.5l6.9 3.6q1.8 1 3.6 0L17 9.4M12 12v9.2M7.4 4.6 15 8.8", 19.5,6,2.45;
    Markdown, DOC_ICON, "M2 18q-.2-5.1 0-10.7.1-2.6 1.6-.1l2.5 4.2q.9 1.5 1.8 0l2.5-4.2q1.5-2.5 1.6.1.2 5.6 0 10.7m6.8-12v11.6m-3.4-3.5c3.3 4.6 3.5 4.6 6.8 0";
    Readme, DOC_ICON, "M12 7C8.7 4 2.5 3.1 2.2 6.3q-.4 5.4 0 11.5c.1 1.5.8 1.5 2.2 1.2q3.7-1 7.6 1.2 3.9-2.3 7.7-1.2 2.1.5 2.2-1.2.2-4 0-8M12 7q.2 6.8 0 13.2", 19.3,4.7,2.4;
    Text, DOC_ICON, "M4 5h10M4 10h16M4 15h16M4 20h8", 19.4,5,2.05;
    Database, SQLITE, "M4 6c0-4.6 16-4.6 16 0S4 10.6 4 6Zm0 0v12c0 3.1 6.9 4.3 11 3M20 6v7M4 12c.5 3.1 9.6 4.2 15.7 1", 19.7,18.9,2.45;
    Sql, SQLITE, "M3.2 6.1c-.2-4.9 16.3-5.1 16.4-.2.2 5-16.2 5.2-16.4.2Zm0 0q-.3 5.4 0 11 .2 3.1 6 3.6M19.6 6v4M3.1 12q.4 2.4 6.1 3M13 13c4.8 4 4.8 4.1 0 8m5 0h3.8";
    Table, WEB, "M14 4C3.7 3.8 2.4 4 2.4 12c0 7.4.9 8.2 9.6 8.2 8.9 0 9.8-.9 9.6-10.6M2.4 9.6q9.6-.3 19.2 0M9 10v10M2.5 14.8h19", 19.7,4.5,2.45;
    Image, MEDIA_ICON, "M13.8 4C3 3.8 2 4.1 2 12c0 7.3.8 8.3 10 8.3s10.2-.8 10-9.3M2.6 17c5.1-6.9 5.5-6.9 10.1-1.8 3.5-3.7 3.8-3.7 8.3 2", 19.3,5,2.7;
    Vector, MEDIA_ICON, "M3 5h18M3 16C3 1 21 1 21 16M2 16.5h3.4V20H2Zm16.6 0H22V20h-3.4Z", 12,5,2.75;
    Video, MEDIA_ICON, "M13.8 4C3 3.8 2 4.1 2 12c0 7.3.8 8.3 10 8.3s10.2-.8 10-9.3M9 9.5q0-2 1.8-.9l4.3 2.6q1.3.9 0 1.8l-4.3 2.6Q9 16.7 9 14.7Z", 19.5,5,2.6;
    Audio, JSON, "M3 10v4m4-8v12m5-15v18m5-11v7m4-6v2", 18.7,4.7,2.15;
    Font, DOC_ICON, "M4 8c0-4.5.6-4.6 10.5-4.2M12 4q.2 8 0 16m-4 0q4 .3 8 0", 19.5,4.2,2.15;
    Archive, CONFIG_ICON, "M14 4C3.6 3.8 3 3.6 3 7q0 2 2.1 2H21M5 9c-.2 10.6.2 11.8 7 11.8 6.9 0 7.2-1.1 7-11.8m-9 5h4", 19.7,4,2.25;
    Test, SHELL_ICON, "M8 3h8M10 3c0 6 0 6-4.8 13.1-3.1 4.5-2.6 5 6.8 5s9.9-.5 6.8-5C14 9 14 9 14 3M6.7 14q5.2-.3 10.6 0", 19.6,8.5,2;
    Document, MUTED, "M12 3C5 3 4.5 3.7 4.5 12c0 8.2.7 9 7.5 9 7.1 0 7.7-.7 7.5-10M9 12h6m-6 4h3", 18.2,5,2.7;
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
