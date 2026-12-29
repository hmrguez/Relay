use super::{manager, manifest};
use std::path::Path;

#[derive(Clone, Copy)]
pub enum TestPreset {
    YarnTest,
    Jest,
    CypressRun,
    CypressOpen,
}

impl TestPreset {
    pub const ALL: &[Self] = &[
        Self::YarnTest,
        Self::Jest,
        Self::CypressRun,
        Self::CypressOpen,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::YarnTest => "Yarn test",
            Self::Jest => "Jest",
            Self::CypressRun => "Cypress run",
            Self::CypressOpen => "Cypress open",
        }
    }

    pub fn command(self, root: &Path, directory: &str) -> String {
        let tool = match self {
            Self::YarnTest => return "yarn test".into(),
            Self::Jest => "jest",
            Self::CypressRun => "cypress run",
            Self::CypressOpen => "cypress open",
        };
        let cwd = root.join(directory);
        let cwd = cwd.canonicalize().unwrap_or(cwd);
        let root = root.canonicalize().unwrap_or_else(|_| root.to_owned());
        let prefix = cwd
            .ancestors()
            .take_while(|d| *d == cwd || d.starts_with(&root))
            .find_map(|dir| {
                let package = manifest(dir).unwrap_or_default();
                Some(match manager(dir, &package)? {
                    "yarn" => "yarn",
                    "pnpm" => "pnpm exec",
                    "bun" => "bun run",
                    _ => "npx --no-install",
                })
            })
            .unwrap_or("npx --no-install");
        format!("{prefix} {tool}")
    }
}

#[cfg(test)]
mod tests {
    use super::TestPreset::*;
    use std::fs;

    #[test]
    fn presets_use_local_tools_and_respect_workspace_overrides() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert_eq!(YarnTest.command(root, ""), "yarn test");
        assert_eq!(Jest.command(root, ""), "npx --no-install jest");
        assert_eq!(CypressRun.command(root, ""), "npx --no-install cypress run");
        fs::create_dir(root.join("web")).unwrap();
        fs::write(root.join("yarn.lock"), "").unwrap();
        assert_eq!(Jest.command(root, "web"), "yarn jest");
        assert_eq!(CypressOpen.command(root, "web"), "yarn cypress open");
        fs::write(
            root.join("web/package.json"),
            r#"{"packageManager":"pnpm@9"}"#,
        )
        .unwrap();
        assert_eq!(Jest.command(root, "web"), "pnpm exec jest");
    }
}
