use super::{RunConfig, manifest};
use std::path::Path;

fn corepack_manager(dir: &Path) -> Option<String> {
    let package = manifest(dir)?;
    let (manager, version) = package["packageManager"].as_str()?.split_once('@')?;
    (!version.is_empty()).then(|| manager.to_owned())
}

impl RunConfig {
    pub fn test_invocation(
        &self,
        root: &Path,
        cwd: &Path,
        extra: &[String],
    ) -> (String, Vec<String>) {
        if extra.is_empty() {
            return self.invocation(root, cwd);
        }
        let separator = self.command.split_whitespace().next() == Some("npm");
        if self.script() {
            let (program, mut args) = self.invocation(root, cwd);
            if separator {
                args.push("--".into());
            }
            args.extend_from_slice(extra);
            return (program, args);
        }
        let mut config = self.clone();
        if separator {
            config.command.push_str(" --");
        }
        // Test names and file paths come from the runner. Pass them as
        // positional arguments, never interpolate them into shell source.
        config.command.push_str(" \"$@\"");
        let (program, mut args) = config.invocation(root, cwd);
        args.push("relay".into());
        args.extend_from_slice(extra);
        (program, args)
    }

    pub fn invocation(&self, root: &Path, cwd: &Path) -> (String, Vec<String>) {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
        self.launch(root, cwd, shell)
    }

    fn launch(&self, root: &Path, cwd: &Path, shell: String) -> (String, Vec<String>) {
        // A workspace can inherit either setting independently. An external
        // working directory only opts in through its own files.
        let root = root.canonicalize().unwrap_or_else(|_| root.to_owned());
        let cwd = cwd.canonicalize().unwrap_or_else(|_| cwd.to_owned());
        let mut dirs = cwd
            .ancestors()
            .take_while(|d| *d == cwd || d.starts_with(&root));
        let nvm = dirs.clone().any(|d| d.join(".nvmrc").is_file());
        let pinned = dirs.find_map(corepack_manager);
        let corepack = pinned
            .as_deref()
            .filter(|m| matches!(*m, "npm" | "yarn" | "pnpm"));
        let mut setup = if nvm {
            include_str!("nvm.sh").to_owned()
        } else {
            String::new()
        };

        if let Some(manager) = &self.package_manager {
            let args = vec!["run".into(), self.name.clone()];
            if corepack == Some(manager.as_str()) {
                setup.push_str(
                    "if command -v corepack >/dev/null 2>&1; then exec corepack \"$@\"; fi\n",
                );
            }
            if setup.is_empty() {
                return (manager.clone(), args);
            }
            // Keep manifest data out of the shell source, including $0.
            setup.push_str("exec \"$@\"");
            let mut argv = vec!["-c".into(), setup, "relay".into(), manager.clone()];
            argv.extend(args);
            return ("/bin/bash".into(), argv);
        }

        // Saved commands retain their login shell and shell syntax. Only
        // define the pinned manager for this run, without global shims.
        if let Some(manager) = corepack {
            setup.push_str(&format!(
                "if command -v corepack >/dev/null 2>&1; then {manager}() {{ command corepack {manager} \"$@\"; }}; fi\n"
            ));
        }
        let name = Path::new(&shell).file_name().and_then(|s| s.to_str());
        if !matches!(name, Some("zsh" | "bash" | "sh" | "ksh" | "dash")) {
            setup.clear();
        }
        setup.push_str(&self.command);
        (shell, vec!["-lc".into(), setup])
    }
}

#[cfg(test)]
mod tests;
