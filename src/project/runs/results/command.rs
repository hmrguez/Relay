use super::*;

impl RunConfig {
    // Only attach reporters to simple invocations. Arbitrary scripts and
    // interactive Cypress sessions keep their original terminal behavior.
    pub fn runner(&self, cwd: &Path) -> Option<Runner> {
        let command = self.command.trim();
        let words = simple(command)?;
        let script = match words.as_slice() {
            ["yarn" | "npm" | "pnpm" | "bun", "run", name, ..] => Some(*name),
            ["yarn" | "npm" | "pnpm" | "bun", "test", ..] => Some("test"),
            _ => None,
        };
        if let Some(name) = script
            && let Some(package) = manifest(cwd)
            && let Some(body) = package["scripts"][name].as_str()
        {
            return identify(&simple(body)?);
        }
        identify(&words)
    }
}

fn simple(command: &str) -> Option<Vec<&str>> {
    let words = command.split_whitespace().collect::<Vec<_>>();
    if command.contains([';', '&', '|', '>', '<', '`', '\n', '\r', '#', '$', '\\'])
        || words.iter().any(|s| {
            s.starts_with("--reporter")
                || matches!(*s, "--help" | "--version" | "--listTests" | "-h" | "--")
        })
    {
        return None;
    }
    Some(words)
}

fn identify(words: &[&str]) -> Option<Runner> {
    let args = match words {
        ["npx", "--no-install", rest @ ..]
        | ["pnpm", "exec", rest @ ..]
        | ["yarn" | "bun" | "pnpm", "run", rest @ ..] => rest,
        ["yarn" | "npx" | "pnpm" | "bunx", rest @ ..] => rest,
        _ => words,
    };
    match args {
        ["jest" | "./node_modules/.bin/jest", ..] => Some(Runner::Jest),
        ["cypress" | "./node_modules/.bin/cypress", "run", ..] => Some(Runner::Cypress),
        _ => None,
    }
}

impl Reporter {
    pub fn arguments(&self) -> Vec<String> {
        let path = self.dir.path().join("relay.cjs").display().to_string();
        match self.runner {
            Runner::Jest => vec![
                "--reporters=default".into(),
                format!("--reporters={path}"),
                "--testLocationInResults".into(),
            ],
            Runner::Cypress => vec!["--reporter".into(), path],
        }
    }
}

impl Runner {
    pub fn retry(self, cwd: &Path, suites: &[Suite]) -> Result<Vec<String>, &'static str> {
        let cwd = cwd
            .canonicalize()
            .map_err(|_| "Working directory unavailable.")?;
        let mut files = vec![];
        let mut names = vec![];
        let mut whole_suite = false;
        for suite in suites.iter().filter(|s| s.failed()) {
            let path = suite
                .file
                .strip_prefix(&cwd)
                .ok()
                .and_then(Path::to_str)
                .filter(|s| !s.starts_with('-') && suite.file.is_file())
                .ok_or("Failed test file unavailable. Run the full suite again.")?;
            if self == Self::Cypress && path.contains([',', '*', '?', '[', ']', '{', '}', '!']) {
                return Err("This spec path contains a Cypress pattern. Run the full suite again.");
            }
            files.push(path.to_string());
            for case in suite.cases.iter().filter(|c| c.status == Status::Failed) {
                whole_suite |= case.suite;
                let mut pattern = String::new();
                for c in case.name.chars() {
                    if r"\^$.*+?()[]{}|".contains(c) {
                        pattern.push('\\');
                    }
                    pattern.push(c);
                }
                names.push(pattern);
            }
        }
        if files.is_empty() {
            return Err("No failed tests to rerun.");
        }
        if self == Self::Cypress {
            return Ok(vec!["--spec".into(), files.join(",")]);
        }
        let mut args = Vec::new();
        if !whole_suite {
            args.push(format!("--testNamePattern=^(?:{})$", names.join("|")));
        }
        args.push("--runTestsByPath".into());
        args.extend(files);
        Ok(args)
    }
}
