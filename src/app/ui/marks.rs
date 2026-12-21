// One source per mark across the explorer, tabs, menus and session list.
// Cache layered grayscale artwork as images. Tint single-ink masks with the theme.
use super::*;

macro_rules! marks {
    ($($name:ident => $slug:literal;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum Mark { $($name,)* }

        impl Mark {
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

        #[cfg(test)]
        const MARKS: &[Mark] = &[$(Mark::$name,)*];
    }
}

marks! {
    Git => "git";
    GitHub => "github";
    Claude => "claude";
    Codex => "codex";
    Apple => "apple";
    Android => "android";
    Cursor => "cursor";
    VSCode => "vscode";
    Yarn => "yarn";
    Go => "go";
    TypeScript => "typescript";
    JavaScript => "javascript";
    React => "react";
    Astro => "astro";
    Vue => "vue";
    Svelte => "svelte";
    Swift => "swift";
    Rust => "rust";
    Python => "python";
    Java => "java";
    Php => "php";
    GraphQL => "graphql";
    Css => "css";
    Node => "node";
    Zed => "zed";
    Vite => "vite";
    Sass => "sass";
    Less => "less";
    Next => "next";
    Cloudflare => "cloudflare";
    Vercel => "vercel";
    Html => "html";
    C => "c";
    Cpp => "cpp";
    CSharp => "csharp";
    Kotlin => "kotlin";
    Gradle => "gradle";
    Scala => "scala";
    GitLab => "gitlab";
    Gitea => "gitea";
    Pnpm => "pnpm";
    Npm => "npm";
    Turbo => "turbo";
    Jupyter => "jupyter";
    Ruby => "ruby";
    Nuxt => "nuxt";
    Cargo => "cargo";
    ObjC => "objc";
    ObjCpp => "objcpp";
    Idea => "idea";
    Fleet => "fleet";
    Greptile => "greptile";
    Impeccable => "impeccable";
    Docker => "docker";
    Husky => "husky";
    AstroDark => "astro-dark";
    TurboDark => "turbo-dark";
    ViteDark => "vite-dark";
}

impl Mark {
    fn variant(self, dark: bool) -> Self {
        match (self, dark) {
            (Self::Astro, true) => Self::AstroDark,
            (Self::Turbo, true) => Self::TurboDark,
            (Self::Vite, true) => Self::ViteDark,
            _ => self,
        }
    }

    pub(super) fn view(self, size: f32) -> AnyElement {
        use Mark::*;
        let dark = Hsla::from(tone(BG)).l < 0.5;
        match self {
            Apple | Claude | Codex | Cursor | Git | GitHub | Gitea | Java | Go | Gradle
            | GraphQL | Greptile | Impeccable | Node | ObjC | ObjCpp | React | Rust | Sass
            | Vercel | Zed | Docker => svg()
                .path(self.path())
                .text_color(tone(ICON))
                .size(px(size))
                .flex_none()
                .into_any_element(),
            _ => img(self.variant(dark).path())
                .size(px(size))
                .flex_none()
                .into_any_element(),
        }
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
            let tree = usvg::Tree::from_data(&bytes, &Default::default()).unwrap();
            assert_eq!(tree.size().width(), tree.size().height(), "{path}");
            for size in [11, 16, 22, 32] {
                let mut pixels = tiny_skia::Pixmap::new(size, size).unwrap();
                let scale = size as f32 / tree.size().width();
                resvg::render(
                    &tree,
                    tiny_skia::Transform::from_scale(scale, scale),
                    &mut pixels.as_mut(),
                );
                for pixel in pixels.pixels() {
                    let [r, g, b] = [pixel.red(), pixel.green(), pixel.blue()];
                    assert!(
                        r.max(g).max(b) - r.min(g).min(b) <= 5,
                        "color cast in {path}"
                    );
                }
                let ink: u32 = pixels.pixels().iter().map(|p| u32::from(p.alpha())).sum();
                assert!(ink > 255 * size * size / 16, "{path} at {size}px");
            }
        }
    }
}
