use super::registry::{DocumentLanguage, Language, LanguageProvider, ServerConfig};
use serde_json::json;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    process::Command,
};

pub(super) struct Browsing;

pub(super) static RUST: ServerConfig = ServerConfig {
    name: "rust-analyzer",
    command: |_| Ok(Command::new("rust-analyzer")),
    // Browsing a project shouldn't run cargo check or compile build scripts.
    options: || {
        json!({
            "checkOnSave": false,
            "cargo": {"buildScripts": {"enable": false}},
            "procMacro": {"enable": false}
        })
    },
};

pub(super) static PYTHON: ServerConfig = ServerConfig {
    name: "pyright-langserver",
    command: |_| {
        let mut cmd = Command::new("pyright-langserver");
        cmd.arg("--stdio");
        Ok(cmd)
    },
    options: || json!({}),
};

pub(super) static JAVA: ServerConfig = ServerConfig {
    name: "jdtls",
    command: |root| {
        // Eclipse needs a separate writable workspace per project.
        let mut hash = DefaultHasher::new();
        root.hash(&mut hash);
        let data = crate::utils::home()
            .join("Library/Caches/Relay/jdtls")
            .join(format!("{:016x}", hash.finish()));
        let mut cmd = Command::new("jdtls");
        // Let the launcher choose its own JDK, independent of the project's.
        cmd.env_remove("JAVA_HOME")
            .arg("-configuration")
            .arg(data.join("config"))
            .arg("-data")
            .arg(data)
            .arg("--jvm-arg=-Xms64m")
            .arg("--jvm-arg=-Djava.import.generatesMetadataFilesAtProjectRoot=false");
        Ok(cmd)
    },
    options: || json!({"settings":{"java":{"autobuild":{"enabled":false}}}}),
};

impl LanguageProvider for Browsing {
    fn resolve(&self, extension: &str) -> Option<Language> {
        let (id, server) = match extension {
            "rs" => ("rust", &RUST),
            "py" | "pyi" | "pyw" => ("python", &PYTHON),
            "java" => ("java", &JAVA),
            _ => return None,
        };
        Some(Language {
            syntax: id,
            lsp: Some(DocumentLanguage {
                server,
                id,
                identifier: if id == "java" {
                    |c| c.is_alphanumeric() || matches!(c, '_' | '$')
                } else {
                    |c| c.is_alphanumeric() || c == '_'
                },
                completion_trigger: |_| false,
            }),
        })
    }
}
