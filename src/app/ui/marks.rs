// Single-ink silhouettes shared by files, folder badges and session controls.
// GPUI uses the SVG alpha channel. Theme colors belong to the palette.
use super::*;

macro_rules! marks {
    ($($name:ident => $slug:literal, $color:ident;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum Mark { $($name,)* }

        impl Mark {
            pub(super) fn ink(self) -> Rgba {
                tone(match self { $(Self::$name => $color,)* })
            }

            pub(super) fn path(self) -> &'static str {
                match self { $(Self::$name => concat!("marks/", $slug, ".svg"),)* }
            }
        }

        pub(super) fn asset(path: &str) -> Option<&'static [u8]> {
            match path {
                $(concat!("marks/", $slug, ".svg") => Some(include_bytes!(
                    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/marks/", $slug, ".svg")
                )),)*
                _ => None,
            }
        }

        pub(super) const PATHS: &[&str] = &[$(concat!("marks/", $slug, ".svg"),)*];
        #[cfg(test)]
        const MARKS: &[Mark] = &[$(Mark::$name,)*];
    }
}

marks! {
    Git => "git", CORAL_ICON;
    GitHub => "github", JSON;
    Claude => "claude", MARKUP;
    Codex => "codex", CSS;
    Apple => "apple", DOC_ICON;
    Android => "android", SHELL_ICON;
    Cursor => "cursor", DOC_ICON;
    VSCode => "vscode", TS;
    Yarn => "yarn", GO_LANG;
    Go => "go", GO_LANG;
    TypeScript => "typescript", TS;
    JavaScript => "javascript", JS;
    React => "react", REACT;
    Astro => "astro", DOC_ICON;
    Vue => "vue", WEB;
    Svelte => "svelte", MARKUP;
    Swift => "swift", MARKUP;
    Rust => "rust", RUST;
    Python => "python", PYTHON;
    Java => "java", MARKUP;
    Php => "php", CSS;
    GraphQL => "graphql", MEDIA_ICON;
    Css => "css", CSS;
    Node => "node", SHELL_ICON;
    Zed => "zed", TS;
    Vite => "vite", JSON;
    Sass => "sass", MEDIA_ICON;
    Less => "less", PYTHON;
    Next => "next", DOC_ICON;
    Cloudflare => "cloudflare", MARKUP;
    Vercel => "vercel", DOC_ICON;
    Html => "html", MARKUP;
    C => "c", TS;
    Cpp => "cpp", TS;
    CSharp => "csharp", JSON;
    Kotlin => "kotlin", JSON;
    Gradle => "gradle", GO_LANG;
    Scala => "scala", CORAL_ICON;
    GitLab => "gitlab", CORAL_ICON;
    Gitea => "gitea", SHELL_ICON;
    Pnpm => "pnpm", JS;
    Npm => "npm", CORAL_ICON;
    Turbo => "turbo", MEDIA_ICON;
    Jupyter => "jupyter", MARKUP;
    Ruby => "ruby", CORAL_ICON;
    Nuxt => "nuxt", WEB;
    Cargo => "cargo", RUST;
    ObjC => "objc", PYTHON;
    ObjCpp => "objcpp", PYTHON;
    Idea => "idea", MEDIA_ICON;
    Fleet => "fleet", WEB;
    Greptile => "greptile", WEB;
    Impeccable => "impeccable", JS;
    Docker => "docker", CSS;
    Husky => "husky", PYTHON;
}

impl Mark {
    pub(super) fn view(self, size: f32) -> Svg {
        svg()
            .path(self.path())
            .text_color(self.ink())
            .size(px(size))
            .flex_none()
    }
}

#[cfg(test)]
mod tests {
    use super::{Assets, MARKS};
    use gpui::AssetSource;
    use resvg::{tiny_skia, usvg};

    #[test]
    fn embedded_marks_render_at_badge_and_file_sizes() {
        for &mark in MARKS {
            let path = mark.path();
            let bytes = Assets.load(path).unwrap().unwrap();
            let source = std::str::from_utf8(&bytes).unwrap();
            assert!(source.contains("currentColor"), "{path} must use theme ink");
            assert!(
                !source.contains("Gradient") && !source.contains("url("),
                "{path}"
            );
            let tree = usvg::Tree::from_data(&bytes, &Default::default()).unwrap();
            assert_eq!(tree.size().width(), tree.size().height(), "{path}");
            for size in [10, 16, 20, 32] {
                let mut pixels = tiny_skia::Pixmap::new(size, size).unwrap();
                let scale = size as f32 / tree.size().width();
                resvg::render(
                    &tree,
                    tiny_skia::Transform::from_scale(scale, scale),
                    &mut pixels.as_mut(),
                );
                // A background tile or opaque circle would overwhelm the symbol.
                let ink: u32 = pixels.pixels().iter().map(|p| u32::from(p.alpha())).sum();
                let area = 255 * size * size;
                assert!(
                    (area / 20..area * 3 / 4).contains(&ink),
                    "{path} at {size}px"
                );
            }
        }
    }
}
