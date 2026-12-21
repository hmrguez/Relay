use super::super::*;

// Leave more clearance for full-color badges, especially square IDE marks.
glyphs! {
    "folders/", 2;
    Plain, ICON, "M2 7.5q0-4 4-4h2.1c2.8 0 2.6 3 5.6 3H18q4 0 4 4V16q0 4-4 4H6q-4 0-4-4Z";
    Shell, ICON, "M7.5 20H6q-4 0-4-4V7.5q0-4 4-4h2.1c2.8 0 2.6 3 5.6 3H18q3.4 0 3.9 2.2";
    MarkShell, ICON, "M5 20q-3 0-3-4V7q0-4 4-4h2.1c2.8 0 2.6 2 5.6 2H21";
    Agents, PYTHON, "M11 16q0-4.5 5.2-4.5t5.2 4.5q0 4-5.2 4L13 22v-2.6q-2-.9-2-3.4Zm3.2-.3v.6m4-.6v.6";
    Hidden, CONFIG_ICON, "M11 16.8h.8m4.1 0h.8m4.1 0h.8";
    Cache, CONFIG_ICON, "M11.5 15a5 5 0 1 1 .8 4.4m-.9-7.7V15h3.1M16.5 14.4v2.5l1.8 1.1";
    Cloud, GO_LANG, "M13 20.2a2.9 2.9 0 0 1-.2-5.8c.5-4.6 7.4-4.5 7.1.6a2.6 2.6 0 0 1-.4 5.2Z";
    Environment, SHELL_ICON, "M12.5 12q-3 4.3 0 9M20.2 12q3 4.3 0 9", 16.3,16.5,1.8;
    Source, TS, "M14 13l-3.5 3.7 3.5 3.7m4-7.4 3.5 3.7-3.5 3.7";
    Apps, JSON, "M11.5 12h2.6v2.6h-2.6ZM11.5 18h2.6v2.6h-2.6Zm6.6 0h2.6v2.6h-2.6Z", 19.3,13.3,2.1;
    Packages, JS, "M11 14.5 16 12l5 2.5-5 2.6Zm0 4.1 5 2.6 5-2.6";
    Modules, WEB, "M11.5 13.6 16 11l4.7 2.6v5.5L16 21.7l-4.5-2.6Z", 16,16.3,1.55;
    Library, CONFIG_ICON, "M11 12v9m4-9v9m3.3-8.6 3.1 8";
    Tests, SHELL_ICON, "M14 11h4m-3 0v4l-4 6h10l-4-6v-4m-3.5 7h5";
    Fixtures, WEB, "M13 11h6m-5 0v8a2.2 2.2 0 0 0 4.4 0v-8M14 16h4";
    Docs, DOC_ICON, "M11.3 12.3q2.1-.8 4.9 1 2.6-1.8 5-1v8.3q-2.4-.8-5 1-2.8-1.8-4.9-1Zm4.9 1v8.3";
    Assets, MEDIA_ICON, "M11 20.5l4.1-6.2 3.3 4 1.4-1.5 2.2 3.7Z", 19.9,12.5,1.85;
    Public, GO_LANG, "M11.2 16.5a5.1 5.1 0 1 0 10.2 0 5.1 5.1 0 1 0-10.2 0Zm0 0h10.2M16 11.4q3.4 5.1 0 10.2";
    Styles, CSS, "M15 11.5 13 21m6-9.5L17 21m-5-6.6h9.6M11 18.5h9.6";
    Components, REACT, "M16 10.9q.3-.3.6 0l4.8 5.2q.4.4 0 .8l-4.8 5q-.3.3-.6 0l-4.9-5q-.4-.4 0-.8Z", 16.3,16.5,1.55;
    Config, CONFIG_ICON, "M10.9 13.4h4.2m-4.2 6.1h1.7m5.4 0h3.3m-8.7 0a2.2 2.2 0 1 0 4.4 0 2.2 2.2 0 1 0-4.4 0", 19.3,13.4,2.25;
    Scripts, SHELL_ICON, "m11.4 12.5 4 3.7-4 3.8m5 .2h5";
    Build, JS, "M16.8 10.8 11 17h4l-.2 5 6.2-7h-4.5Z";
    Output, GO_LANG, "M11 17.5v3.2h10v-3.2m-5-6v6m-3-3 3 3.1 3-3.1";
    Bin, SHELL_ICON, "M12 12.3q0-1.6 1.5-.8l7 4.2q1.3.8 0 1.6l-7 4.2Q12 22.3 12 20.7Z";
    Data, SQLITE, "M11.3 13.8c0-3.2 9.7-3.2 9.7 0s-9.7 3.2-9.7 0Zm0 0v5.1c0 3.2 9.7 3.2 9.7 0v-5.1";
    Migrations, SQLITE, "M11 14h10l-3.2-3M21 19H11l3.2 3";
    Api, TS, "M13.5 11.4v3m5-3v3M11 14.5h10M12 15q0 5 4 5t4-5m-4 5v2";
    Server, WEB, "M11.3 11.5H21V16h-9.7Zm0 6H21V22h-9.7Zm2.6-3.8h.2m-.2 6h.2";
    Pages, DOC_ICON, "M11 17v-6h7M14.4 14.7h7v7h-7Z";
    Routes, GO_LANG, "M11 21v-4q0-3 4-3h6m-3-3 3 3-3 3";
    Hooks, JSON, "M11.2 15.9v1.4c0 6.2 8.3 6.1 8.3.2v-3M11.2 15.9l2.2 2.3M17.7 12.5a1.8 1.8 0 1 0 3.6 0 1.8 1.8 0 1 0-3.6 0Z";
    Tools, CONFIG_ICON, "M11.3 21.3 18 14.5m-4-1.6 2.2-2.1q1.6-.4 3.4 1.5l2.2 2.3-2.6 2.6-2.6-2.7";
    Types, TS, "M11.5 14v-2h9v2M16 12v9m-2.4 0h4.8";
    Fonts, DOC_ICON, "m11 21 4.9-10 5 10m-8.4-3h6.9";
    Locales, GO_LANG, "M11 12h7m-3.5-1v1m2.8 0q-.7 4.4-6 7.4m1-5.3 3 3.4m1.3 4 2.7-6 2.6 6";
    State, JSON, "M14.4 12.9h3.8c5 0 5 7.3 0 7.3h-3.8c-5 0-5-7.3 0-7.3Z", 18.2,16.55,1.55;
    Security, WEB, "M16 10.9 21 13q.2 6.4-5 9-5.3-2.6-5-9Z", 16,15.9,1.6;
    Coverage, SHELL_ICON, "M11.3 20.6v-4m4.8 4v-9m4.8 9v-6";
    Workflows, GO_LANG, "M11.8 15.6V19q0 1.2 1.2 1.2h4M10 13a2 2 0 1 0 4 0 2 2 0 1 0-4 0Zm7.3 5.8a2.1 2.1 0 1 0 4.2 0 2.1 2.1 0 1 0-4.2 0Z";
    Logs, DOC_ICON, "M11.5 12.5H21M11.5 16.6H21M11.5 20.7h5";
    Deploy, JSON, "M11 18v3h10v-3m-5 .3V11m-3.5 3.7L16 11l3.5 3.7";
    Audio, MEDIA_ICON, "M11 15v4m3.5-7.5v10M18 13v7m3.5-5v3";
    Video, MEDIA_ICON, "M11 13h6.6v7H11Zm6.6 3 4-2v5l-4-2";
    Icons, JS, "M16 11l1.5 3.5 3.9.4-3 2.6.9 4-3.3-2.2-3.3 2.2.7-4-2.7-2.6 3.8-.4Z";
}

fn classify(path: &Path) -> Glyph {
    use Glyph::*;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    match name.to_ascii_lowercase().as_str() {
        ".git" => Brand(Mark::Git),
        ".gitlab" => Brand(Mark::GitLab),
        ".gitea" => Brand(Mark::Gitea),
        ".github" => Brand(Mark::GitHub),
        ".cargo" | "crates" => Brand(Mark::Cargo),
        ".greptile" => Brand(Mark::Greptile),
        ".impeccable" => Brand(Mark::Impeccable),
        ".claude" => Brand(Mark::Claude),
        ".codex" => Brand(Mark::Codex),
        ".agents" | "agents" => Agents,
        ".husky" => Brand(Mark::Husky),
        ".idea" => Brand(Mark::Idea),
        ".fleet" => Brand(Mark::Fleet),
        ".vscode" => Brand(Mark::VSCode),
        ".cursor" => Brand(Mark::Cursor),
        ".zed" => Brand(Mark::Zed),
        ".yarn" => Brand(Mark::Yarn),
        ".turbo" => Brand(Mark::Turbo),
        ".cache" | "__pycache__" | ".parcel-cache" | ".pytest_cache" => Cache,
        ".aws" => Cloud,
        ".gradle" => Brand(Mark::Gradle),
        ".cloudflare" | ".wrangler" => Brand(Mark::Cloudflare),
        ".docker" | "docker" => Brand(Mark::Docker),
        ".npm" => Brand(Mark::Npm),
        ".pnpm" | ".pnpm-store" => Brand(Mark::Pnpm),
        "node_modules" => Brand(Mark::Node),
        ".next" => Brand(Mark::Next),
        ".nuxt" => Brand(Mark::Nuxt),
        ".svelte-kit" => Brand(Mark::Svelte),
        ".vite" => Brand(Mark::Vite),
        ".vercel" => Brand(Mark::Vercel),
        ".env" | ".venv" | "env" | "venv" | "environments" => Environment,
        "src" | "source" | "sources" => Source,
        "app" | "apps" | "applications" => Apps,
        "packages" | "vendor" | "dependencies" | "deps" | "pods" => Packages,
        "modules" => Modules,
        "lib" | "libs" | "libraries" => Library,
        "test" | "tests" | "__tests__" | "spec" | "specs" | "e2e" | "cypress" => Tests,
        "fixtures" | "__fixtures__" | "mocks" | "__mocks__" | "examples" => Fixtures,
        "docs" | "doc" | "documentation" | "guides" => Docs,
        "assets" | "img" | "images" | "media" | "pictures" | "resources" | "screenshots" => Assets,
        "public" | "static" | "www" | "web" => Public,
        "styles" | "style" | "css" | "scss" | "themes" => Styles,
        "components" | "ui" | "widgets" | "views" => Components,
        "config" | "configs" | ".config" | "settings" | "preferences" => Config,
        "scripts" | "script" => Scripts,
        "build" | ".build" | "target" => Build,
        "dist" | "out" | "output" | "release" | "generated" | ".output" => Output,
        "bin" | ".bin" => Bin,
        "data" | "database" | "databases" | "db" | "sql" | "prisma" => Data,
        "migrations" | "migration" => Migrations,
        "api" | "apis" | "graphql" => Api,
        "server" | "servers" | "services" | "backend" => Server,
        "pages" | "screens" | "templates" => Pages,
        "routes" | "router" | "routing" => Routes,
        "hooks" | "composables" => Hooks,
        "utils" | "utilities" | "tools" | "helpers" | "tooling" => Tools,
        "types" | "typings" | "@types" | "interfaces" => Types,
        "fonts" | "font" => Fonts,
        "i18n" | "l10n" | "locales" | "translations" => Locales,
        "store" | "stores" | "state" | "redux" => State,
        "auth" | "security" | ".ssh" | "certs" | "secrets" => Security,
        "coverage" | ".coverage" | "reports" | "bench" | "benches" => Coverage,
        "workflows" | "actions" | "ci" | ".circleci" => Workflows,
        "logs" | "log" => Logs,
        ".netlify" | "deploy" | "infra" | "infrastructure" => Deploy,
        "audio" | "sounds" | "music" => Audio,
        "video" | "videos" | "movies" => Video,
        "icons" | "icon" | "symbols" => Icons,
        "android" => Brand(Mark::Android),
        "ios" | "macos" | "apple" => Brand(Mark::Apple),
        _ if name.starts_with('.') => Hidden,
        _ => Plain,
    }
}

pub(in crate::app::ui) fn folder_icon(path: &Path) -> Div {
    folder_state(path, false)
}

pub(in crate::app::ui) fn folder_state(path: &Path, open: bool) -> Div {
    let glyph = classify(path);
    let slot = row().size(px(16.)).flex_none().relative();
    match glyph {
        Glyph::Plain if open => {
            slot.child(icon("folder-open").size(px(16.)).text_color(tone(WARNING)))
        }
        Glyph::Plain => slot.child(glyph.layer(false)),
        Glyph::Brand(mark) => slot.child(Glyph::MarkShell.layer(open)).child(
            div()
                .absolute()
                .bottom_0()
                .right_0()
                .size(px(11.))
                .child(mark.view(11.)),
        ),
        _ => slot
            .child(Glyph::Shell.layer(open))
            .child(div().absolute().inset_0().child(glyph.layer(false))),
    }
}

#[cfg(test)]
mod tests {
    use super::{GLYPHS, Glyph, asset, classify};
    use std::{collections::HashSet, path::Path};

    #[test]
    fn named_folders_have_distinct_badges_before_the_hidden_fallback() {
        let folders = [
            ".git",
            ".gitlab",
            ".gitea",
            ".idea",
            ".fleet",
            ".zed",
            ".vscode",
            ".cursor",
            ".agents",
            ".codex",
            ".docker",
            ".github",
            ".cargo",
            ".greptile",
            ".impeccable",
            ".claude",
            ".husky",
            ".yarn",
            ".turbo",
            "src",
            "apps",
            "tests",
            "node_modules",
            "assets",
            ".other",
            "other",
        ];
        let kinds = folders.map(|s| classify(Path::new(s)).asset());
        assert_eq!(
            kinds.into_iter().collect::<HashSet<_>>().len(),
            folders.len()
        );
        assert_eq!(classify(Path::new(".github/workflows")), Glyph::Workflows);
        assert_eq!(classify(Path::new("web/SRC/")), Glyph::Source);
        assert_eq!(classify(Path::new(".unknown")), Glyph::Hidden);
        assert_eq!(classify(Path::new("docs.rs")), Glyph::Plain);
    }

    #[test]
    fn all_badges_render() {
        for &g in GLYPHS {
            super::assets::check_mask(asset(g.asset()).unwrap(), g.asset(), 16);
        }
    }
}
