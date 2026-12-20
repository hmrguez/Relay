use super::{browsing::Browsing, typescript::TypeScript};
use std::{path::Path, process::Command};

pub(super) struct ServerConfig {
    pub name: &'static str,
    pub command: fn(&Path) -> anyhow::Result<Command>,
    pub options: fn() -> serde_json::Value,
}

/// Multiple document languages can share one server process.
#[derive(Clone, Copy)]
pub(super) struct DocumentLanguage {
    pub server: &'static ServerConfig,
    pub id: &'static str,
    pub identifier: fn(char) -> bool,
    pub completion_trigger: fn(&str) -> bool,
}

pub struct Language {
    pub syntax: &'static str,
    pub(super) lsp: Option<DocumentLanguage>,
}

impl Language {
    pub fn server_name(&self) -> Option<&'static str> {
        self.lsp.map(|binding| binding.server.name)
    }

    pub(super) fn syntax_only(syntax: &'static str) -> Self {
        Self { syntax, lsp: None }
    }
}

pub(super) trait LanguageProvider: Sync {
    fn resolve(&self, extension: &str) -> Option<Language>;
    fn register_syntax(&self) {}
}

struct Builtins;

impl LanguageProvider for Builtins {
    fn resolve(&self, extension: &str) -> Option<Language> {
        let syntax = match extension {
            "json" | "jsonc" => "json",
            "css" | "scss" => "css",
            "html" => "html",
            "sql" => "sql",
            "go" => "go",
            "md" => "markdown",
            "toml" => "toml",
            "yml" | "yaml" => "yaml",
            "sh" => "bash",
            _ => return None,
        };
        Some(Language::syntax_only(syntax))
    }
}

const PROVIDERS: &[&dyn LanguageProvider] = &[&TypeScript, &Browsing, &Builtins];

pub fn for_path(path: &Path) -> Language {
    let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("");
    PROVIDERS
        .iter()
        .find_map(|p| p.resolve(ext))
        .unwrap_or_else(|| Language::syntax_only("text"))
}

pub fn register_syntax() {
    for provider in PROVIDERS {
        provider.register_syntax();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grammar_and_server_ids_are_independent() {
        for (file, syntax, id) in [
            ("x.tsx", "tsx", Some("typescriptreact")),
            ("x.jsx", "javascript", Some("javascriptreact")),
            ("x.mjs", "javascript", Some("javascript")),
            ("x.cts", "typescript", Some("typescript")),
            ("x.rs", "rust", Some("rust")),
            ("x.py", "python", Some("python")),
            ("x.pyi", "python", Some("python")),
            ("x.pyw", "python", Some("python")),
            ("X.java", "java", Some("java")),
            ("x.yml", "yaml", None),
            ("README", "text", None),
        ] {
            let language = for_path(Path::new(file));
            assert_eq!(language.syntax, syntax);
            assert_eq!(language.lsp.map(|binding| binding.id), id);
        }
    }
}
