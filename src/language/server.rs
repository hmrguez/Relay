use super::{registry::ServerConfig, uri};
use anyhow::{Result, anyhow, bail};
use futures::channel::oneshot;
use lsp_types::PublishDiagnosticsParams;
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
        let (tx, rx) = mpsc::channel::<Value>();
        let pending: Pending = Default::default();
        let server = Arc::new(Self {
            child,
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
            let _ = events.send(Event::Error(format!("{name} server stopped")));
        });
        Ok(server)
    }
    pub fn notify(&self, method: &str, params: Value) {
        let _ = self
            .tx
            .send(json!({"jsonrpc":"2.0","method":method,"params":params}));
    }
    pub(super) fn request(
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
