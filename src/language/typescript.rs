use super::registry::{DocumentLanguage, Language, LanguageProvider, ServerConfig};
use std::{path::Path, process::Command};

pub(super) struct TypeScript;

fn command(_: &Path) -> anyhow::Result<Command> {
    let lib = "node_modules/typescript-language-server/lib/cli.mjs";
    let bundled = std::env::current_exe()?
        .parent()
        .unwrap()
        .join("../Resources")
        .join(lib);
    let script = if bundled.exists() {
        bundled
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(lib)
    };

    let mut command = Command::new("node");
    command.arg(script).arg("--stdio");
    Ok(command)
}

pub(super) static SERVER: ServerConfig = ServerConfig {
    name: "typescript-language-server",
    command,
    // The syntax-only server can return an import alias during project
    // startup. Route the first definition request to semantic analysis too.
    options: || serde_json::json!({"tsserver":{"useSyntaxServer":"never"}}),
};

impl LanguageProvider for TypeScript {
    fn resolve(&self, extension: &str) -> Option<Language> {
        let (syntax, id) = match extension {
            "ts" | "mts" | "cts" => ("typescript", "typescript"),
            "tsx" => ("tsx", "typescriptreact"),
            "js" | "mjs" | "cjs" => ("javascript", "javascript"),
            "jsx" => ("javascript", "javascriptreact"),
            _ => return None,
        };
        Some(Language {
            syntax,
            lsp: Some(DocumentLanguage {
                server: &SERVER,
                id,
                identifier: |c| c.is_alphanumeric() || matches!(c, '_' | '$'),
                completion_trigger: |s| {
                    s.len() == 1 && s.ends_with(|c: char| c.is_alphanumeric() || "._$".contains(c))
                },
            }),
        })
    }
    // The upstream TSX grammar ships TypeScript-only captures. Include the
    // JavaScript expressions and JSX tags as well as type-specific nodes.
    fn register_syntax(&self) {
        use gpui_component::highlighter::LanguageRegistry;
        let registry = LanguageRegistry::singleton();
        let mut tsx = registry.language("tsx").unwrap();
        let ts = registry.language("typescript").unwrap();
        tsx.highlights = format!(
            r#"{}
(import_specifier name: (identifier) @function)
(jsx_opening_element name: (identifier) @tag)
(jsx_closing_element name: (identifier) @tag)
(jsx_self_closing_element name: (identifier) @tag)
(jsx_attribute (property_identifier) @attribute)
"#,
            ts.highlights
        )
        .into();
        registry.register("tsx", &tsx);
    }
}
#[cfg(test)]
mod syntax_tests {
    use gpui_component::{
        highlighter::{HighlightTheme, SyntaxHighlighter},
        input::Rope,
    };
    #[test]
    fn tsx_import_and_component() {
        crate::language::register_syntax();
        let mut h = SyntaxHighlighter::new(
            crate::language::for_path(std::path::Path::new("view.tsx")).syntax,
        );
        let text = Rope::from("import { StrictMode } from 'react'\nconst app = <StrictMode />");
        h.update(None, &text);
        let theme = HighlightTheme::default_dark();
        let ranges = h.styles(&(0..text.len()), &theme);
        for at in [0, 27, 48] {
            assert!(
                ranges
                    .iter()
                    .any(|(r, s)| r.contains(&at) && s.color.is_some()),
                "missing highlight at {at}: {ranges:?}"
            );
        }
    }
}
