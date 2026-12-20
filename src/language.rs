use anyhow::{Result, anyhow, bail};
use futures::channel::oneshot;
use gpui::{Context, Task, Window};
use gpui_component::input::{CompletionProvider, InputState, Rope, RopeExt};
use lsp_types::{CompletionContext, CompletionResponse, Hover, Position, PublishDiagnosticsParams};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
};
use url::Url;

pub fn language(path: &Path) -> (&'static str, Option<&'static str>) {
    match path.extension().and_then(|v| v.to_str()).unwrap_or("") {
        "ts" | "mts" | "cts" => ("typescript", Some("typescript")),
        "tsx" => ("tsx", Some("typescriptreact")),
        "js" | "mjs" | "cjs" => ("javascript", Some("javascript")),
        "jsx" => ("javascript", Some("javascriptreact")),
        "rs" => ("rust", None),
        "json" | "jsonc" => ("json", None),
        "css" | "scss" => ("css", None),
        "html" => ("html", None),
        "sql" => ("sql", None),
        "py" => ("python", None),
        "go" => ("go", None),
        "md" => ("markdown", None),
        "toml" => ("toml", None),
        "yml" | "yaml" => ("yaml", None),
        "sh" => ("bash", None),
        _ => ("text", None),
    }
}
pub fn uri(path: &Path) -> String {
    Url::from_file_path(path).unwrap().to_string()
}
pub fn file(uri: &str) -> Option<PathBuf> {
    Url::parse(uri).ok()?.to_file_path().ok()
}

fn read_message(input: &mut impl BufRead) -> Result<Value> {
    let mut len = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            bail!("Language server stopped")
        }
        if line.trim().is_empty() {
            break;
        }
        if let Some((key, value)) = line.split_once(':')
            && key.eq_ignore_ascii_case("Content-Length")
        {
            len = Some(value.trim().parse::<usize>()?)
        }
    }
    let mut bytes = vec![
        0;
        len.filter(|n| *n <= 64 * 1024 * 1024)
            .ok_or_else(|| anyhow!("Invalid LSP length"))?
    ];
    input.read_exact(&mut bytes)?;
    Ok(serde_json::from_slice(&bytes)?)
}
fn write_message(out: &mut impl Write, msg: &Value) -> Result<()> {
    let bytes = serde_json::to_vec(msg)?;
    write!(out, "Content-Length: {}\r\n\r\n", bytes.len())?;
    out.write_all(&bytes)?;
    out.flush()?;
    Ok(())
}

pub enum Event {
    Ready,
    Error(String),
    Diagnostics(PublishDiagnosticsParams),
}
type Reply = oneshot::Sender<Result<Value>>;
type Pending = Arc<Mutex<HashMap<u64, Reply>>>;
pub struct Server {
    child: Child,
    tx: mpsc::Sender<Value>,
    pending: Pending,
    id: AtomicU64,
}
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Server {
    pub fn spawn(root: &Path, events: mpsc::Sender<Event>) -> Result<Arc<Self>> {
        let lib = "node_modules/typescript-language-server/lib/cli.mjs";
        let bundled = std::env::current_exe()?
            .parent()
            .unwrap()
            .join("../Resources")
            .join(lib);
        let script = if bundled.exists() {
            bundled
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR")).join(lib)
        };
        let mut child = Command::new("node")
            .arg(script)
            .arg("--stdio")
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut output = child.stdin.take().unwrap();
        let mut input = BufReader::new(child.stdout.take().unwrap());
        let (tx, rx) = mpsc::channel::<Value>();
        let pending: Pending = Default::default();
        let server = Arc::new(Self {
            child,
            tx: tx.clone(),
            pending: pending.clone(),
            id: AtomicU64::new(1),
        });
        // The syntax-only server can return an import alias during project
        // startup. Route the first definition request to semantic analysis too.
        let init = json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{
            "processId":std::process::id(),"rootUri":uri(root),
            "initializationOptions":{"tsserver":{"useSyntaxServer":"never"}},
            "capabilities":{"textDocument":{"hover":{"contentFormat":["markdown","plaintext"]},
            "completion":{"completionItem":{"snippetSupport":false}},"publishDiagnostics":{"versionSupport":true}}}
        }});
        let (ready, wait) = mpsc::channel();
        thread::spawn(move || {
            if write_message(&mut output, &init).is_err() || wait.recv().is_err() {
                return;
            }
            if write_message(
                &mut output,
                &json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            )
            .is_err()
            {
                return;
            }
            for msg in rx {
                if write_message(&mut output, &msg).is_err() {
                    break;
                }
            }
        });
        thread::spawn(move || {
            while let Ok(msg) = read_message(&mut input) {
                if let Some(method) = msg["method"].as_str() {
                    if method == "textDocument/publishDiagnostics" {
                        if let Ok(d) = serde_json::from_value(msg["params"].clone()) {
                            let _ = events.send(Event::Diagnostics(d));
                        }
                    } else if msg.get("id").is_some() {
                        let result = if method == "workspace/configuration" {
                            json!([{}])
                        } else {
                            Value::Null
                        };
                        let _ = tx.send(json!({"jsonrpc":"2.0","id":msg["id"],"result":result}));
                    }
                } else if let Some(id) = msg["id"].as_u64() {
                    if id == 0 {
                        if msg.get("error").is_some() {
                            break;
                        }
                        let _ = ready.send(());
                        let _ = events.send(Event::Ready);
                    } else if let Some(reply) = pending.lock().unwrap().remove(&id) {
                        let _ = reply.send(if let Some(e) = msg.get("error") {
                            Err(anyhow!("{}", e["message"]))
                        } else {
                            Ok(msg["result"].clone())
                        });
                    }
                }
            }
            pending.lock().unwrap().clear();
            let _ = events.send(Event::Error("TypeScript server stopped".into()));
        });
        Ok(server)
    }
    pub fn notify(&self, method: &str, params: Value) {
        let _ = self
            .tx
            .send(json!({"jsonrpc":"2.0","method":method,"params":params}));
    }
    fn request(
        &self,
        method: &str,
        params: Value,
    ) -> impl Future<Output = Result<Value>> + Send + use<> {
        let id = self.id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, tx);
        if self
            .tx
            .send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))
            .is_err()
        {
            self.pending.lock().unwrap().remove(&id);
        }
        async move { rx.await? }
    }
}
pub struct Document {
    pub server: Arc<Server>,
    pub uri: String,
    text: Mutex<(i32, String)>,
}
impl Document {
    pub fn new(server: Arc<Server>, path: &Path, lang: &str, text: String) -> Self {
        let uri = uri(path);
        server.notify(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":uri,"languageId":lang,"version":1,"text":text}}),
        );
        Self {
            server,
            uri,
            text: Mutex::new((1, text)),
        }
    }
    pub fn update(&self, text: String) {
        let mut current = self.text.lock().unwrap();
        if current.1 == text {
            return;
        }
        current.0 += 1;
        self.server.notify("textDocument/didChange",json!({"textDocument":{"uri":self.uri,"version":current.0},"contentChanges":[{"text":text}]}));
        current.1 = text;
    }
    pub fn saved(&self) {
        self.server.notify(
            "textDocument/didSave",
            json!({"textDocument":{"uri":self.uri}}),
        )
    }
    fn params(&self, text: &Rope, offset: usize) -> Value {
        let mut pos = text.offset_to_position(offset);
        pos.character = text
            .slice_line(pos.line as usize)
            .chars()
            .take(pos.character as usize)
            .map(|c| c.len_utf16() as u32)
            .sum();
        json!({"textDocument":{"uri":self.uri},"position":pos})
    }
    pub fn usages(
        &self,
        text: &Rope,
        offset: usize,
    ) -> impl Future<Output = Result<Vec<(PathBuf, Position)>>> + Send + use<> {
        self.update(text.to_string());
        let mut params = self.params(text, offset);
        params["context"] = json!({"includeDeclaration":true});
        let f = self.server.request("textDocument/references", params);
        async move {
            let value = f.await?;
            let locations: Option<Vec<lsp_types::Location>> = serde_json::from_value(value)?;
            Ok(locations
                .unwrap_or_default()
                .into_iter()
                .filter_map(|loc| Some((file(loc.uri.as_str())?, loc.range.start)))
                .collect())
        }
    }
    pub fn definition(
        &self,
        text: &Rope,
        offset: usize,
    ) -> impl Future<Output = Result<(PathBuf, Position)>> + Send + use<> {
        self.update(text.to_string());
        let f = self
            .server
            .request("textDocument/definition", self.params(text, offset));
        async move {
            let value = f.await?;
            let first = value.get(0).unwrap_or(&value);
            let path = first["uri"]
                .as_str()
                .and_then(file)
                .ok_or_else(|| anyhow!("No definition found"))?;
            Ok((
                path,
                serde_json::from_value(first["range"]["start"].clone())?,
            ))
        }
    }
}
impl Drop for Document {
    fn drop(&mut self) {
        self.server.notify(
            "textDocument/didClose",
            json!({"textDocument":{"uri":self.uri}}),
        )
    }
}
// InputState paints the symbol and supplies the pointing-hand hitbox. It also
// moves the local caret on mouse-down even for external files. Anchor that
// move at the source token, then let Relay follow the link on mouse-up so
// cross-file navigation and Back share the same history path as Command-B.
impl gpui_component::input::DefinitionProvider for Document {
    fn definitions(
        &self,
        text: &Rope,
        offset: usize,
        w: &mut Window,
        cx: &mut gpui::App,
    ) -> Task<Result<Vec<lsp_types::LocationLink>>> {
        let Some(range) = source_symbol(text, offset) else {
            return Task::ready(Ok(vec![]));
        };
        let cursor = text.offset_to_position(range.start);
        let origin = lsp_types::Range::new(
            text.offset_to_position(range.start),
            text.offset_to_position(range.end),
        );
        let anchor = lsp_types::Range::new(cursor, cursor);
        let source = self.uri.clone();
        let server = self.server.clone();
        let params = self.params(text, range.start);
        w.spawn(cx, async move |_| {
            gpui::Timer::after(std::time::Duration::from_millis(28)).await;
            let response = server.request("textDocument/definition", params).await;
            if !response.is_ok_and(|r| {
                r.get(0).unwrap_or(&r)["uri"]
                    .as_str()
                    .and_then(file)
                    .is_some()
            }) {
                return Ok(vec![]);
            }
            Ok(vec![lsp_types::LocationLink {
                origin_selection_range: Some(origin),
                target_uri: source.parse()?,
                target_range: anchor,
                target_selection_range: anchor,
            }])
        })
    }
}
fn source_symbol(text: &Rope, offset: usize) -> Option<std::ops::Range<usize>> {
    if offset > text.len() {
        return None;
    }
    let ident = |c: &char| c.is_alphanumeric() || matches!(c, '_' | '$');
    let left: usize = text
        .chars_at(offset)
        .reversed()
        .take_while(ident)
        .map(char::len_utf8)
        .sum();
    let right: usize = text
        .chars_at(offset)
        .take_while(ident)
        .map(char::len_utf8)
        .sum();
    (left + right > 0).then_some(offset - left..offset + right)
}
#[test]
fn command_hover_finds_the_whole_token() {
    let text = Rope::from("a.$café(  )");
    assert_eq!(source_symbol(&text, 4), Some(2..8));
    assert_eq!(source_symbol(&text, 9), None);
    assert_eq!(source_symbol(&text, 8), Some(2..8));
}
impl CompletionProvider for Document {
    fn completions(
        &self,
        text: &Rope,
        offset: usize,
        trigger: CompletionContext,
        _: &mut Window,
        cx: &mut Context<InputState>,
    ) -> Task<Result<CompletionResponse>> {
        self.update(text.to_string());
        let mut p = self.params(text, offset);
        p["context"] = json!(trigger);
        let f = self.server.request("textDocument/completion", p);
        cx.background_executor().spawn(async move {
            let v = f.await?;
            if v.is_null() {
                return Ok(CompletionResponse::Array(vec![]));
            }
            Ok(serde_json::from_value(v)?)
        })
    }
    fn is_completion_trigger(&self, _: usize, s: &str, _: &mut Context<InputState>) -> bool {
        s.len() == 1 && s.ends_with(|c: char| c.is_alphanumeric() || "._$".contains(c))
    }
}
impl Document {
    pub fn hover_params(&self, text: &Rope, offset: usize) -> Value {
        self.params(text, offset)
    }
    pub fn documentation(
        &self,
        params: Value,
    ) -> impl Future<Output = Result<Option<Hover>>> + Send + use<> {
        let f = self.server.request("textDocument/hover", params);
        async move { Ok(serde_json::from_value(f.await?)?) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn javascript_cross_file_definition_after_edit() {
        let root = std::env::temp_dir().join(format!("relay test {}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let entry = root.join("entry.js");
        let lib = root.join("math.js");
        let text = "import { square } from './math.js';";
        std::fs::write(&entry, text).unwrap();
        std::fs::write(&lib, "export function square(x) { return x * x }").unwrap();
        let (tx, rx) = mpsc::channel();
        let server = Server::spawn(&root, tx).unwrap();
        let doc = Document::new(server, &entry, "javascript", text.to_owned());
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
        let (tx, rx) = mpsc::channel();
        let server = Server::spawn(&root, tx).unwrap();
        let doc = Document::new(server.clone(), &path, "typescript", text.to_string());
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
}

// The upstream TSX grammar ships TypeScript-only captures. Include the
// JavaScript expressions and JSX tags as well as type-specific nodes.
pub fn register_syntax() {
    use gpui_component::highlighter::LanguageRegistry;
    let registry = LanguageRegistry::singleton();
    let mut tsx = registry.language("tsx").unwrap();
    let ts = registry.language("typescript").unwrap();
    tsx.highlights = format!(
        r#"{}
(import_specifier name: (identifier) @function)
(jsx_opening_element name: (identifier) @tag)
(jsx_closing_element name: (identifier) @tag)
(jsx_self_closing_element name: (identifier) @tag)
(jsx_attribute (property_identifier) @attribute)
"#,
        ts.highlights
    )
    .into();
    registry.register("tsx", &tsx);
}

#[cfg(test)]
mod syntax_tests {
    use gpui_component::{
        highlighter::{HighlightTheme, SyntaxHighlighter},
        input::Rope,
    };
    #[test]
    fn tsx_import_and_component() {
        super::register_syntax();
        let mut h = SyntaxHighlighter::new("tsx");
        let text = Rope::from("import { StrictMode } from 'react'\nconst app = <StrictMode />");
        h.update(None, &text);
        let theme = HighlightTheme::default_dark();
        let ranges = h.styles(&(0..text.len()), &theme);
        for at in [0, 27, 48] {
            assert!(
                ranges
                    .iter()
                    .any(|(r, s)| r.contains(&at) && s.color.is_some()),
                "missing highlight at {at}: {ranges:?}"
            );
        }
    }
}
