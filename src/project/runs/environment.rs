use super::RunConfig;
use std::{fs, path::Path};

type Variables = Vec<(String, String)>;

impl RunConfig {
    // Read on every launch. Never store the values on the configuration or
    // splice them into shell source, command arguments, or error messages.
    pub fn environment(&self, cwd: &Path) -> Result<Variables, &'static str> {
        if self.env_file.is_empty() {
            return Ok(Vec::new());
        }
        let path = cwd.join(&self.env_file);
        let info = path.metadata().map_err(|_| "Can’t access the env file.")?;
        if !info.is_file() || info.len() > 1024 * 1024 {
            return Err("Choose an env file up to 1 MB.");
        }
        let text = fs::read_to_string(&path).map_err(|_| "Can’t read the env file as UTF-8.")?;
        let text = text.trim_start_matches('\u{feff}');
        if path.extension().is_some_and(|ext| ext == "json") {
            return cypress_json(text).ok_or("Expected a Cypress JSON object with valid keys.");
        }
        text.lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .map(|s| assignment(s).ok_or("Expected KEY=value on each line of the env file."))
            .collect()
    }
}

fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && !key.as_bytes()[0].is_ascii_digit()
        && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

// Deliberately literal. Dollar signs, command substitutions and backslashes
// in credentials must not be interpreted by a shell.
fn assignment(line: &str) -> Option<(String, String)> {
    let line = line.strip_prefix("export ").unwrap_or(line);
    let (key, value) = line.split_once('=')?;
    let key = key.trim();
    let value = value.trim();
    let value = match value.chars().next() {
        Some(quote @ ('\'' | '"')) => {
            let (inner, rest) = value[1..].split_once(quote)?;
            if !rest.trim().is_empty() && !rest.trim_start().starts_with('#') {
                return None;
            }
            inner
        }
        _ => value.split('#').next()?.trim_end(),
    };
    (valid_key(key) && !value.contains('\0')).then(|| (key.into(), value.into()))
}

fn cypress_json(text: &str) -> Option<Variables> {
    let object: serde_json::Map<String, serde_json::Value> = serde_json::from_str(text).ok()?;
    object
        .into_iter()
        .map(|(key, value)| {
            let value = match value {
                serde_json::Value::String(s) => s,
                other => other.to_string(),
            };
            (valid_key(&key) && !value.contains('\0')).then(|| (format!("CYPRESS_{key}"), value))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn relative_env_is_literal_fresh_and_excluded_from_saved_commands() {
        let root = tempdir().unwrap();
        let cwd = root.path().join("test app");
        fs::create_dir(&cwd).unwrap();
        let path = cwd.join(".env test");
        let run = RunConfig {
            directory: "test app".into(),
            command: "yarn cypress run".into(),
            name: "Cypress".into(),
            env_file: ".env test".into(),
            ..Default::default()
        };
        assert!(run.validate(root.path(), &[]).is_err());
        fs::write(&path, "# a comment\r\nexport CYPRESS_token = 'private #=$()' # end\nEMPTY=\nA=\"one two\"\nB=3 # note").unwrap();
        run.validate(root.path(), &[]).unwrap();
        assert_eq!(
            run.environment(&cwd).unwrap(),
            [
                ("CYPRESS_token".into(), "private #=$()".into()),
                ("EMPTY".into(), "".into()),
                ("A".into(), "one two".into()),
                ("B".into(), "3".into()),
            ]
        );
        assert!(!serde_json::to_string(&run).unwrap().contains("private"));
        assert!(
            !run.invocation(root.path(), &cwd)
                .1
                .join(" ")
                .contains("private")
        );
        fs::write(&path, "TOKEN=updated").unwrap();
        assert_eq!(run.environment(&cwd).unwrap()[0].1, "updated");
        for bad in ["private", "broken-key=private", "A='private", "A=private\0"] {
            fs::write(&path, bad).unwrap();
            assert!(!run.environment(&cwd).unwrap_err().contains("private"));
        }
    }

    #[test]
    fn absolute_cypress_json_and_legacy_settings() {
        let dir = tempdir().unwrap();
        let mut run: RunConfig = serde_json::from_str(
            r#"{"id":"run","name":"API","command":"yarn test","directory":""}"#,
        )
        .unwrap();
        assert!(run.environment(dir.path()).unwrap().is_empty());
        let file = dir.path().join("staging.json");
        run.env_file = file.display().to_string();
        fs::write(&file, r#"{"token":"abc","retry":2}"#).unwrap();
        let vars = run.environment(Path::new("/")).unwrap();
        assert!(vars.contains(&("CYPRESS_token".into(), "abc".into())));
        assert!(vars.contains(&("CYPRESS_retry".into(), "2".into())));
        for invalid in ["[]", "oops", r#"{"A=B":"bad"}"#] {
            fs::write(&file, invalid).unwrap();
            assert!(run.environment(dir.path()).is_err());
        }
    }
}
