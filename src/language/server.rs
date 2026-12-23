mod outbox;
use super::{registry::ServerConfig, uri};
use anyhow::{Result, anyhow, bail, ensure};
use futures::channel::oneshot;
use lsp_types::PublishDiagnosticsParams;
use outbox::Outbox;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
};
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
    child: Mutex<Option<Child>>,
    tx: Arc<Outbox>,
    events: mpsc::Sender<Event>,
    pending: Pending,
    id: AtomicU64,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.tx.close();
        if let Some(mut child) = self.child.get_mut().unwrap().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
struct RequestGuard {
    pending: Pending,
    outbox: Arc<Outbox>,
    id: u64,
}
impl Drop for RequestGuard {
    fn drop(&mut self) {
        if self.pending.lock().unwrap().remove(&self.id).is_some() {
            self.outbox.cancel(self.id);
        }
    }
}
impl Server {
    fn fail(&self, message: String) {
        if self.tx.close() {
            self.pending.lock().unwrap().clear();
            if let Some(mut child) = self.child.lock().unwrap().take() {
                let _ = child.kill();
                thread::spawn(move || child.wait());
            }
            let _ = self.events.send(Event::Error(message));
        }
    }
    pub(super) fn spawn(
        root: &Path,
        events: mpsc::Sender<Event>,
        config: &'static ServerConfig,
    ) -> Result<Arc<Self>> {
        let name = config.name;
        let mut child = (config.command)(root)?
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut output = child.stdin.take().unwrap();
        let mut input = BufReader::new(child.stdout.take().unwrap());
        let tx = Arc::new(Outbox::default());
        let pending: Pending = Default::default();
        let server = Arc::new(Self {
            child: Mutex::new(Some(child)),
            events: events.clone(),
            tx: tx.clone(),
            pending: pending.clone(),
            id: AtomicU64::new(1),
        });
        let init = json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{
            "processId":std::process::id(),"rootUri":uri(root),
            "initializationOptions":(config.options)(),
            "capabilities":{"textDocument":{"hover":{"contentFormat":["markdown","plaintext"]},
            "completion":{"completionItem":{"snippetSupport":false}},"publishDiagnostics":{"versionSupport":true}}}
        }});
        let owner = Arc::downgrade(&server);
        let writer = tx.clone();
        thread::spawn(move || {
            if let Err(e) = writer.write(&mut output, init)
                && let Some(server) = owner.upgrade()
            {
                server.fail(format!("{name}: {e}"));
            }
        });
        let owner = Arc::downgrade(&server);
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
                        if tx
                            .send(json!({"jsonrpc":"2.0","id":msg["id"],"result":result}))
                            .is_err()
                        {
                            break;
                        }
                    }
                } else if let Some(id) = msg["id"].as_u64() {
                    if id == 0 {
                        if msg.get("error").is_some() {
                            break;
                        }
                        tx.ready();
                        let _ = events.send(Event::Ready);
                    } else {
                        let Some(reply) = pending.lock().unwrap().remove(&id) else {
                            continue;
                        };
                        let _ = reply.send(if let Some(e) = msg.get("error") {
                            Err(anyhow!("{}", e["message"]))
                        } else {
                            Ok(msg["result"].clone())
                        });
                    }
                }
            }
            if let Some(server) = owner.upgrade() {
                server.fail(format!("{name} server stopped"));
            }
        });
        Ok(server)
    }
    pub fn notify(&self, method: &str, params: Value) {
        let mut msg = json!({"jsonrpc":"2.0","method":method});
        msg["params"] = params;
        if let Err(e) = self.tx.send(msg) {
            // Losing document sync would invalidate all subsequent responses.
            self.fail(e.to_string());
        }
    }
    pub(super) fn request(
        &self,
        method: &str,
        params: Value,
    ) -> impl Future<Output = Result<Value>> + Send + use<> {
        use futures::future::{Either, select};
        let id = self.id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        let guard = RequestGuard {
            pending: self.pending.clone(),
            outbox: self.tx.clone(),
            id,
        };
        let mut pending = self.pending.lock().unwrap();
        if pending.len() >= 256 {
            let _ = tx.send(Err(anyhow!("Too many pending language server requests")));
        } else {
            pending.insert(id, tx);
            drop(pending);
            let mut msg = json!({"jsonrpc":"2.0","id":id,"method":method});
            msg["params"] = params;
            if let Err(e) = self.tx.send(msg)
                && let Some(reply) = self.pending.lock().unwrap().remove(&id)
            {
                let _ = reply.send(Err(e));
            }
        }
        let timeout = gpui::Timer::after(std::time::Duration::from_secs(30));
        async move {
            let _guard = guard;
            match select(rx, Box::pin(timeout)).await {
                Either::Left((reply, _)) => reply?,
                Either::Right(_) => Err(anyhow!("Language server request timed out")),
            }
        }
    }
}
