use super::scan::{client_module, scan};
use crate::{
    language::{Server, file},
    utils::stamp,
};
use gpui_component::input::Rope;
use serde_json::json;
use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::Weak,
    time::{Duration, Instant, SystemTime},
};

pub struct Resolver {
    pub(in crate::language) server: Weak<Server>,
    pub(in crate::language) uri: String,
}

impl Resolver {
    // Don't call Document::definition here: that also sends didChange, which
    // could overwrite a newer edit with an older background snapshot.
    async fn lookup(&self, text: &Rope, offset: usize) -> Option<PathBuf> {
        let pos = crate::language::document::server_position(text, offset);
        let params = json!({"textDocument":{"uri":self.uri},"position":pos});
        let reply = self
            .server
            .upgrade()?
            .request("textDocument/definition", params);
        let result = reply.await.ok()?;
        file(result.get(0).unwrap_or(&result)["uri"].as_str()?)
    }
}

#[derive(Default)]
pub struct Cache {
    // Include the export and module in the key: changing the import without
    // renaming the local JSX tag must invalidate the old definition.
    targets: HashMap<(String, String), Option<PathBuf>>,
    files: HashMap<PathBuf, (Option<SystemTime>, bool)>,
    local: BTreeSet<String>,
    pub syntax: &'static str,
    retry: Option<Instant>,
    #[cfg(test)]
    pub(super) requests: usize,
}

fn read_directive(path: &Path) -> bool {
    use std::io::Read;
    let Ok(file) = std::fs::File::open(path) else {
        return false;
    };
    let mut prefix = vec![];
    if file.take(16384).read_to_end(&mut prefix).is_err() {
        return false;
    }
    client_module(&String::from_utf8_lossy(&prefix))
}

impl Cache {
    pub fn needs_scan(&self) -> bool {
        self.retry.is_some_and(|t| Instant::now() >= t)
    }
    pub fn watching(&self) -> bool {
        !self.files.is_empty() || self.retry.is_some()
    }
    pub async fn refresh(
        &mut self,
        syntax: &'static str,
        source: Option<Rope>,
        resolver: Resolver,
    ) -> BTreeSet<String> {
        if let Some(text) = source {
            let source = text.to_string();
            self.syntax = super::editor_syntax(syntax, &source);
            let scan = scan(&source, syntax);
            self.local = scan.local;
            let mut next = HashMap::new();
            let retry = self.needs_scan();
            let mut deadline = if retry { None } else { self.retry };
            for (name, (binding, offset)) in scan.tags {
                let key = (name, binding);
                // Keep the previous bindings intact until the whole batch
                // finishes. Typing can cancel this future at any await.
                let target = match self.targets.get(&key).cloned() {
                    Some(cached) if cached.is_some() || !retry => cached,
                    _ => {
                        #[cfg(test)]
                        {
                            self.requests += 1;
                        }
                        resolver.lookup(&text, offset).await
                    }
                };
                if target.is_none() {
                    deadline.get_or_insert_with(|| Instant::now() + Duration::from_secs(30));
                }
                next.insert(key, target);
            }
            self.retry = if next.values().all(Option::is_some) {
                None
            } else {
                deadline
            };
            self.targets = next;
        }
        let mut clients = self.local.clone();
        let mut files = HashMap::new();
        for ((name, _), target) in &self.targets {
            let Some(path) = target else { continue };
            let (_, client) = files.entry(path.clone()).or_insert_with(|| {
                let modified = stamp(path);
                if let Some(cached) = self.files.get(path).filter(|(time, _)| time == &modified) {
                    return *cached;
                }
                (modified, modified.is_some() && read_directive(path))
            });
            if *client {
                clients.insert(name.clone());
            }
        }
        self.files = files;
        clients
    }
}
