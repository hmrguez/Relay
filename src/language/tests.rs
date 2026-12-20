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
    let mut workspace = Workspace::new();
    let doc = workspace
        .open(&root, &entry, text, for_path(&entry))
        .unwrap()
        .unwrap();
    let rx = &workspace.events;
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
    let mut workspace = Workspace::new();
    let doc = workspace
        .open(&root, &path, text, for_path(&path))
        .unwrap()
        .unwrap();
    let rx = &workspace.events;
    let server = &workspace.servers["TypeScript"];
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
fn syntax_only_files_get_colors_without_starting_a_server() {
    use gpui_component::highlighter::{HighlightTheme, SyntaxHighlighter};
    let mut workspace = Workspace::new();
    for (file, source) in [
        ("main.rs", "fn main() {}"),
        ("main.py", "def f(): pass"),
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
