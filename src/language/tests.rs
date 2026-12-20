use super::*;
use gpui_component::input::Rope;
#[test]
fn javascript_cross_file_definition_after_edit() {
    let root = std::env::temp_dir().join(format!("relay test {}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    let entry = root.join("entry.js");
    let lib = root.join("math.js");
    let text = "import { square } from './math.js';";
    std::fs::write(&entry, text).unwrap();
    std::fs::write(&lib, "export function square(x) { return x * x }").unwrap();
    let mut workspace = Workspace::default();
    let doc = workspace
        .open(&root, &entry, text, for_path(&entry))
        .unwrap()
        .unwrap();
    let rx = &workspace.servers[typescript::SERVER.name].events;
    assert!(matches!(
        rx.recv_timeout(std::time::Duration::from_secs(15)),
        Ok(Event::Ready)
    ));
    let changed = format!("{text}\nconst result = ['🚲', square(4)];");
    let offset = changed.rfind("square").unwrap() + 1;
    let rope = Rope::from(changed.as_str());
    let (target, pos) = futures::executor::block_on(doc.definition(&rope, offset)).unwrap();
    let correct = target.canonicalize().unwrap() == lib.canonicalize().unwrap();
    std::fs::remove_file(entry).unwrap();
    std::fs::remove_file(lib).unwrap();
    std::fs::remove_dir(root).unwrap();
    assert!(correct, "Definition resolved to {}", target.display());
    assert_eq!(pos.line, 0);
}
#[test]
fn typescript_round_trip() {
    let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&root).unwrap();
    let path = root.join("main.ts");
    let text = "const item = { total: 3 };\nitem.total;\nconst bad: string = 42;";
    std::fs::write(&path, text).unwrap();
    let mut workspace = Workspace::default();
    let doc = workspace
        .open(&root, &path, text, for_path(&path))
        .unwrap()
        .unwrap();
    let rx = &workspace.servers[typescript::SERVER.name].events;
    let server = &workspace.servers[typescript::SERVER.name].server;
    let timeout = std::time::Duration::from_secs(15);
    assert!(matches!(rx.recv_timeout(timeout), Ok(Event::Ready)));
    let rope = Rope::from(text);
    let pos = text.find("item.total").unwrap();
    let run = futures::executor::block_on;
    let (target, start) = run(doc.definition(&rope, pos + 2)).unwrap();
    assert_eq!(target, path);
    assert_eq!(start.line, 0);
    let references = futures::executor::block_on(doc.usages(&rope, pos + 2)).unwrap();
    assert_eq!(references.len(), 2);
    let params = doc.params(&rope, pos + 5);
    let result =
        futures::executor::block_on(server.request("textDocument/completion", params)).unwrap();
    assert!(result.to_string().contains("total"));
    let hover = futures::executor::block_on(
        server.request("textDocument/hover", doc.params(&rope, pos + 2)),
    )
    .unwrap();
    assert!(hover.to_string().contains("number"));
    loop {
        if let Event::Diagnostics(d) = rx.recv_timeout(timeout).unwrap()
            && d.diagnostics
                .iter()
                .any(|e| e.message.contains("not assignable"))
        {
            break;
        }
    }
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn highlighting_works_before_starting_any_server() {
    use gpui_component::highlighter::{HighlightTheme, SyntaxHighlighter};
    let mut workspace = Workspace::default();
    for (file, source) in [
        ("main.rs", "fn main() {}"),
        ("main.py", "def f(): pass"),
        ("App.java", "public class App {}"),
        ("main.go", "package main"),
        ("main.sql", "SELECT 42;"),
        ("sample.json", r#"{"key": 42}"#),
    ] {
        let path = Path::new(file);
        let language = for_path(path);
        let mut highlighter = SyntaxHighlighter::new(language.syntax);
        let text = Rope::from(source);
        highlighter.update(None, &text);
        let styles = highlighter.styles(&(0..text.len()), &HighlightTheme::default_dark());
        assert!(
            styles.iter().any(|(_, style)| style.color.is_some()),
            "no styles in {file}"
        );
        if language.lsp.is_some() {
            continue;
        }
        assert!(
            workspace
                .open(Path::new("."), path, source, language)
                .unwrap()
                .is_none()
        );
    }
    assert!(workspace.servers.is_empty());
}

#[test]
fn server_columns_count_utf16_units() {
    let text = Rope::from("a🚲b");
    assert_eq!(to_editor(&text, Position::new(0, 3)), Position::new(0, 2));
    assert_eq!(to_editor(&text, Position::new(0, 2)), Position::new(0, 1));
}

// Exercise the actual servers when installed. They can finish indexing after
// the initialize response, so wait for the other file to become resolvable.
fn browse(files: &[(&str, &str)], symbol: &str) {
    use std::time::{Duration, Instant};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    for (name, contents) in files {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }
    let path = root.join(files[0].0);
    let target = root.join(files[1].0);
    let source = files[0].1;
    let offset = source.rfind(symbol).unwrap() + 1;
    let text = Rope::from(source);
    let mut workspace = Workspace::default();
    let doc = workspace
        .open(&root, &path, source, for_path(&path))
        .unwrap()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let definition = futures::executor::block_on(doc.definition(&text, offset));
        while let Some(event) = workspace.next_event() {
            if let Event::Error(error) = event {
                panic!("{error}");
            }
        }
        if definition.as_ref().is_ok_and(|(file, _)| file == &target) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Expected {target:?}, got {definition:?}"
        );
        std::thread::sleep(Duration::from_millis(300));
    }
    let hover = futures::executor::block_on(doc.documentation(doc.params(&text, offset)))
        .unwrap()
        .unwrap();
    assert!(
        serde_json::to_string(&hover)
            .unwrap()
            .contains("Doubles a number"),
        "{hover:?}"
    );
    let usages = futures::executor::block_on(doc.usages(&text, offset)).unwrap();
    assert!(usages.iter().any(|(file, _)| file == &path), "{usages:?}");
}

#[test]
#[ignore = "requires rust-analyzer"]
fn browse_rust() {
    browse(
        &[
            ("src/main.rs", "mod math;\nfn main() { math::twice(2); }"),
            (
                "src/math.rs",
                "/// Doubles a number\npub fn twice(n: i32) -> i32 { n * 2 }",
            ),
            (
                "Cargo.toml",
                "[package]\nname = 'sample'\nversion = '0.1.0'\nedition = '2021'",
            ),
        ],
        "twice",
    );
}

#[test]
#[ignore = "requires pyright-langserver"]
fn browse_python() {
    browse(
        &[
            ("main.py", "from calc import twice\ntwice(2)"),
            (
                "calc.py",
                "def twice(n):\n    \"\"\"Doubles a number\"\"\"\n    return n * 2",
            ),
        ],
        "twice",
    );
}

#[test]
#[ignore = "requires jdtls"]
fn browse_java() {
    browse(
        &[
            ("Main.java", "class Main { int x = Calc.twice(2); }"),
            (
                "Calc.java",
                "class Calc {\n/** Doubles a number */\nstatic int twice(int n) { return n * 2; }\n}",
            ),
        ],
        "twice",
    );
}
