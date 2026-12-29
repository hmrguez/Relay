use super::*;
use std::io::Write;
use tempfile::tempdir;

#[test]
fn only_instrument_known_commands_and_jest_backed_scripts() {
    let dir = tempdir().unwrap();
    let cwd = dir.path();
    let detect = |cmd: &str| {
        RunConfig {
            command: cmd.into(),
            ..Default::default()
        }
        .runner(cwd)
    };
    for command in [
        "jest --watch",
        "yarn jest",
        "pnpm exec jest",
        "npx --no-install jest",
        "bun run jest",
    ] {
        assert_eq!(detect(command), Some(Runner::Jest));
    }
    for command in [
        "yarn cypress run",
        "npx --no-install cypress run --browser chrome",
    ] {
        assert_eq!(detect(command), Some(Runner::Cypress));
    }
    for command in [
        "yarn cypress open",
        "yarn test",
        "jest --reporters custom",
        "jest && echo ok",
        "echo jest",
        "npm run dev",
    ] {
        assert_eq!(detect(command), None);
    }
    fs::write(
        cwd.join("package.json"),
        r#"{"scripts":{"test":"jest --runInBand","e2e":"cypress run","dev":"vite"}} "#,
    )
    .unwrap();
    assert_eq!(detect("yarn test"), Some(Runner::Jest));
    assert_eq!(detect("npm run e2e"), Some(Runner::Cypress));
    assert_eq!(detect("npm run dev"), None);
    let config = crate::project::scripts(cwd)
        .into_iter()
        .find(|c| c.name == "test")
        .unwrap();
    assert_eq!(config.runner(cwd), Some(Runner::Jest));
    assert_eq!(
        config
            .test_invocation(cwd, cwd, &["--reporters=default".into()])
            .1,
        ["run", "test", "--", "--reporters=default"]
    );
}

#[test]
fn partial_lines_watch_resets_and_location_parsing() {
    let dir = tempdir().unwrap();
    let mut reporter = Reporter::new(Runner::Cypress, dir.path()).unwrap();
    let mut stream = fs::File::create(reporter.dir.path().join("results.jsonl")).unwrap();
    write!(stream, "{{\"reset\":true}}\n{{\"file\":\"a.cy.js\",").unwrap();
    assert!(reporter.read()[0].reset);
    assert!(reporter.read().is_empty());
    let data = r#""cases":[{"name":"works","status":"passed"},{"name":"later","status":"pending"},{"name":"bad","status":"failed","error":"\u001b[31mMismatch\u001b[0m\n at (webpack://my/./a.cy.js:7:2)"}]}"#;
    writeln!(stream, "{data}").unwrap();
    let batch = reporter.read();
    assert_eq!(batch[0].cases[1].status, Status::Skipped);
    let failure = &batch[0].cases[2];
    assert_eq!(failure.line, Some(7));
    assert!(failure.error.starts_with("Mismatch\n"));
    assert!(reporter.read().is_empty());
}

#[test]
fn reruns_restrict_files_and_pass_literal_names_outside_shell_source() {
    let dir = tempdir().unwrap();
    let cwd = dir.path().canonicalize().unwrap();
    fs::write(cwd.join("cart test.js"), "").unwrap();
    let mut suite: Suite = serde_json::from_str(
        r#"{"cases":[{"name":"cart $1 [a] '$(touch bad)'","status":"failed"}]}"#,
    )
    .unwrap();
    suite.file = cwd.join("cart test.js");
    let suites = [suite, Suite::default()];
    let retry = Runner::Jest.retry(&cwd, &suites).unwrap();
    assert_eq!(
        retry,
        [
            r"--testNamePattern=^(?:cart \$1 \[a\] '\$\(touch bad\)')$",
            "--runTestsByPath",
            "cart test.js"
        ]
    );
    assert_eq!(
        Runner::Cypress.retry(&cwd, &suites).unwrap(),
        ["--spec", "cart test.js"]
    );
    let config = RunConfig {
        command: "yarn jest".into(),
        ..Default::default()
    };
    let (_, args) = config.test_invocation(&cwd, &cwd, &retry);
    assert!(!args[1].contains("touch"));
    assert!(args.ends_with(&retry));
}
