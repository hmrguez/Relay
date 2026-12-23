use super::*;
use std::{
    collections::VecDeque,
    sync::Condvar,
    time::{Duration, Instant},
};

const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_MESSAGES: usize = 1024;
const INIT_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Default)]
pub(super) struct Outbox {
    queue: Mutex<Queue>,
    wake: Condvar,
}
#[derive(Default)]
struct Queue {
    messages: VecDeque<(Value, usize)>,
    replies: VecDeque<(Value, usize)>,
    bytes: usize,
    ready: bool,
    closed: bool,
}

// Count string payloads without serializing full documents on the editor thread.
fn cost(v: &Value) -> usize {
    std::mem::size_of::<Value>()
        + match v {
            Value::String(s) => s.capacity(),
            Value::Array(values) => values.iter().map(cost).sum(),
            Value::Object(map) => map
                .iter()
                .map(|(key, value)| key.capacity() + cost(value))
                .sum(),
            _ => 0,
        }
}
fn change(v: &Value) -> Option<&str> {
    if v["method"] != "textDocument/didChange" {
        return None;
    }
    v["params"]["textDocument"]["uri"].as_str()
}

impl Outbox {
    pub(super) fn send(&self, msg: Value) -> Result<()> {
        let bytes = cost(&msg);
        let mut q = self.queue.lock().unwrap();
        ensure!(!q.closed, "Language server stopped");
        // Full-document updates supersede earlier updates only until the
        // next save, open, close or request that depends on their ordering.
        if let Some(uri) = change(&msg) {
            let replaced = q
                .messages
                .iter()
                .enumerate()
                .rev()
                .take_while(|(_, (v, _))| change(v).is_some())
                .find(|(_, (v, _))| change(v) == Some(uri))
                .map(|(i, _)| i);
            if let Some(index) = replaced {
                let (_, old) = q.messages.remove(index).unwrap();
                q.bytes -= old;
            }
        }
        ensure!(
            q.bytes + bytes <= MAX_BYTES && q.messages.len() + q.replies.len() < MAX_MESSAGES,
            "Language server fell behind. Reopen the workspace to restart it."
        );
        q.bytes += bytes;
        if msg.get("result").is_some() {
            // The server can require a client reply before it completes initialization.
            q.replies.push_back((msg, bytes));
        } else {
            q.messages.push_back((msg, bytes));
        }
        self.wake.notify_one();
        Ok(())
    }

    pub(super) fn cancel(&self, id: u64) {
        let mut q = self.queue.lock().unwrap();
        if let Some(index) = q.messages.iter().position(|(msg, _)| msg["id"] == id) {
            let (_, bytes) = q.messages.remove(index).unwrap();
            q.bytes -= bytes;
        }
    }

    pub(super) fn ready(&self) {
        let mut q = self.queue.lock().unwrap();
        q.ready = true;
        self.wake.notify_one();
    }

    pub(super) fn close(&self) -> bool {
        let mut q = self.queue.lock().unwrap();
        if q.closed {
            return false;
        }
        *q = Queue {
            closed: true,
            ..Default::default()
        };
        self.wake.notify_all();
        true
    }

    pub(super) fn write(&self, out: &mut impl Write, init: Value) -> Result<()> {
        write_message(out, &init)?;
        let deadline = Instant::now() + INIT_TIMEOUT;
        let mut initialized = false;
        loop {
            let mut q = self.queue.lock().unwrap();
            let msg = loop {
                if q.closed {
                    return Ok(());
                }
                if !q.ready && Instant::now() >= deadline {
                    bail!("Language server initialization timed out")
                }
                if q.ready && !initialized {
                    initialized = true;
                    break json!({"jsonrpc":"2.0","method":"initialized","params":{}});
                }
                if let Some((msg, bytes)) = q.replies.pop_front().or_else(|| {
                    if initialized {
                        q.messages.pop_front()
                    } else {
                        None
                    }
                }) {
                    q.bytes -= bytes;
                    break msg;
                }
                q = if initialized {
                    self.wake.wait(q).unwrap()
                } else {
                    self.wake
                        .wait_timeout(q, deadline.saturating_duration_since(Instant::now()))
                        .unwrap()
                        .0
                };
            };
            drop(q);
            write_message(out, &msg)?;
        }
    }
}
