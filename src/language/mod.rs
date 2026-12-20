//! A grammar is always available, even when a language server cannot start.
mod browsing;
mod document;
pub mod jsx;
mod registry;
mod server;
mod typescript;

use anyhow::{Context, Result};
pub use document::Document;
use gpui_component::input::{Position, RopeExt};
pub use registry::{for_path, register_syntax};
pub use server::Event;
use server::Server;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};
use url::Url;
fn uri(path: &Path) -> String {
    Url::from_file_path(path).unwrap().to_string()
}
pub fn file(uri: &str) -> Option<PathBuf> {
    Url::parse(uri).ok()?.to_file_path().ok()
}

pub const SERVERS: &[(&str, &str)] = &[
    ("JavaScript & TypeScript", typescript::SERVER.name),
    ("Rust", browsing::RUST.name),
    ("Python", browsing::PYTHON.name),
    ("Java", browsing::JAVA.name),
];

// Dropping a single server also disconnects its queued diagnostics and exit event.
struct Running {
    server: Arc<Server>,
    events: mpsc::Receiver<Event>,
}

#[derive(Default)]
pub struct Workspace {
    servers: HashMap<&'static str, Running>,
}

impl Workspace {
    pub fn stop(&mut self, name: &str) {
        self.servers.remove(name);
    }
    pub fn next_event(&self) -> Option<Event> {
        self.servers.values().find_map(|s| s.events.try_recv().ok())
    }
    pub fn open(
        &mut self,
        root: &Path,
        path: &Path,
        text: &str,
        language: registry::Language,
    ) -> Result<Option<Document>> {
        let Some(binding) = language.lsp else {
            return Ok(None);
        };
        let config = binding.server;
        let running = match self.servers.entry(config.name) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                let (sender, events) = mpsc::channel();
                let server = Server::spawn(root, sender, config)
                    .with_context(|| format!("{} unavailable", config.name))?;
                e.insert(Running { server, events })
            }
        };
        Ok(Some(Document::new(
            running.server.clone(),
            path,
            binding,
            text.to_owned(),
        )))
    }
}

pub fn to_editor(text: &gpui_component::input::Rope, mut p: Position) -> Position {
    p.line = p.line.min(text.lines_len().saturating_sub(1) as u32);
    let mut n = 0;
    p.character = text
        .slice_line(p.line as usize)
        .chars()
        .take_while(|c| {
            n += c.len_utf16() as u32;
            n <= p.character
        })
        .count() as u32;
    p
}

#[cfg(test)]
mod tests;
