use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

mod environment;
mod launch;
mod presets;
pub mod results;
pub use presets::TestPreset;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RunConfig {
    pub id: String,
    pub name: String,
    pub command: String,
    pub directory: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub env_file: String,
    #[serde(skip)]
    pub package_manager: Option<String>,
}

impl RunConfig {
    pub fn script(&self) -> bool {
        self.package_manager.is_some()
    }

    pub fn cwd(&self, root: &Path) -> Result<PathBuf, &'static str> {
        let path = root.join(&self.directory);
        path.is_dir()
            .then_some(path)
            .ok_or("Working directory doesn’t exist.")
    }

    pub fn validate(&self, root: &Path, saved: &[Self]) -> Result<(), &'static str> {
        if self.name.is_empty() {
            return Err("Enter a name.");
        }
        if self.command.is_empty() {
            return Err("Enter a shell command.");
        }
        if saved.iter().any(|c| c.id != self.id && c.name == self.name) {
            return Err("A configuration already has this name.");
        }
        self.environment(&self.cwd(root)?)?;
        Ok(())
    }
}

fn manager<'a>(root: &Path, package: &'a serde_json::Value) -> Option<&'a str> {
    if let Some(name @ ("npm" | "yarn" | "pnpm" | "bun")) = package["packageManager"]
        .as_str()
        .and_then(|s| s.split('@').next())
    {
        return Some(name);
    }
    for (lock, name) in [
        ("pnpm-lock.yaml", "pnpm"),
        ("yarn.lock", "yarn"),
        ("bun.lock", "bun"),
        ("bun.lockb", "bun"),
        ("package-lock.json", "npm"),
    ] {
        if root.join(lock).is_file() {
            return Some(name);
        }
    }
    None
}

fn manifest(root: &Path) -> Option<serde_json::Value> {
    let path = root.join("package.json");
    let metadata = path.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > 4 * 1024 * 1024 {
        return None;
    }
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

// Never evaluate a manifest or interpolate its script bodies into the shell.
// Only pass a single literal script name to a known package manager.
pub fn scripts(root: &Path) -> Vec<RunConfig> {
    let Some(package) = manifest(root) else {
        return vec![];
    };
    let Some(scripts) = package["scripts"].as_object() else {
        return vec![];
    };
    let manager = manager(root, &package).unwrap_or("npm");
    scripts
        .iter()
        .filter_map(|(name, body)| {
            if !body.is_string()
                || name.trim().is_empty()
                || name.starts_with('-')
                || name.chars().any(char::is_control)
            {
                return None;
            }
            let arg = if name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-.:/@".contains(c))
            {
                name.clone()
            } else {
                format!("'{}'", name.replace('\'', "'\\''"))
            };
            Some(RunConfig {
                id: format!("script:{name}"),
                name: name.clone(),
                command: format!("{manager} run {arg}"),
                package_manager: Some(manager.into()),
                ..Default::default()
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Settings;
    use tempfile::tempdir;

    #[test]
    fn settings_round_trip_and_old_settings_still_load() {
        let mut settings: Settings = serde_json::from_str(r#"{"sidebar":250}"#).unwrap();
        assert!(settings.runs.is_empty() && settings.selected_run.is_none());
        let config = RunConfig {
            id: "local".into(),
            name: "API".into(),
            command: "PORT=8080 ./server --watch".into(),
            directory: "api".into(),
            env_file: ".env.test".into(),
            package_manager: None,
        };
        settings.runs.push(config.clone());
        settings.selected_run = Some(config.id.clone());
        let saved = serde_json::to_string(&settings).unwrap();
        let loaded: Settings = serde_json::from_str(&saved).unwrap();
        assert_eq!(loaded.sidebar, 250.);
        assert_eq!(loaded.runs, vec![config]);
        assert_eq!(loaded.selected_run, settings.selected_run);
    }

    #[test]
    fn saved_commands_preserve_shell_syntax_and_resolve_working_directories() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        let mut c = RunConfig {
            id: "id".into(),
            ..Default::default()
        };
        assert!(c.validate(root, &[]).is_err());
        c.name = "Server".into();
        assert!(c.validate(root, &[]).is_err());
        c.command = "echo '$PORT' && ./run".into();
        assert_eq!(c.invocation(root, root).1, ["-lc", &c.command]);
        assert_eq!(c.cwd(root).unwrap(), root);
        c.directory = "sub dir".into();
        assert!(c.validate(root, &[]).is_err());
        fs::create_dir(root.join("sub dir")).unwrap();
        assert_eq!(c.cwd(root).unwrap(), root.join("sub dir"));
        let saved = [c.clone()];
        c.directory = root.display().to_string();
        c.validate(root, &saved).unwrap();
        c.id = "other".into();
        assert!(c.validate(root, &saved).is_err());
    }

    #[test]
    fn scripts_follow_manifest_and_lockfiles_without_running_or_evaluating_names() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        let path = root.join("package.json");
        assert!(scripts(root).is_empty());
        fs::write(&path, "invalid").unwrap();
        assert!(scripts(root).is_empty());
        fs::write(
            &path,
            r#"{"scripts":{"test:unit":"exit 1","bad":null,"-v":"ignored"}}"#,
        )
        .unwrap();
        let npm = scripts(root);
        assert_eq!(npm.len(), 1);
        assert_eq!(npm[0].command, "npm run test:unit");
        for (lock, name) in [
            ("bun.lock", "bun"),
            ("yarn.lock", "yarn"),
            ("pnpm-lock.yaml", "pnpm"),
        ] {
            fs::write(root.join(lock), "").unwrap();
            let config = &scripts(root)[0];
            assert_eq!(config.id, npm[0].id);
            assert_eq!(config.invocation(root, root).0, name);
        }
        fs::write(
            &path,
            r#"{"packageManager":"yarn@4","scripts":{"dev '$(echo x)":"echo 'hi'"}}"#,
        )
        .unwrap();
        let c = &scripts(root)[0];
        let (_, args) = c.invocation(root, root);
        assert!(args.ends_with(&["yarn".into(), "run".into(), "dev '$(echo x)".into()]));
        assert_eq!(c.command, r#"yarn run 'dev '\''$(echo x)'"#);
    }
}
