use super::{Server, file, registry::DocumentLanguage, uri};
use anyhow::{Result, anyhow};
use gpui_component::input::{Rope, RopeExt};
use lsp_types::{Hover, Position};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
mod providers;
pub struct Document {
    server: Arc<Server>,
    language: DocumentLanguage,
    uri: String,
    text: Mutex<(i32, String)>,
}
impl Document {
    pub(super) fn new(
        server: Arc<Server>,
        path: &Path,
        language: DocumentLanguage,
        text: String,
    ) -> Self {
        let uri = uri(path);
        server.notify(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":uri,"languageId":language.id,"version":1,"text":text}}),
        );
        Self {
            server,
            language,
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
    pub(super) fn params(&self, text: &Rope, offset: usize) -> Value {
        let pos = server_position(text, offset);
        json!({"textDocument":{"uri":self.uri},"position":pos})
    }
    pub fn jsx_resolver(&self) -> super::jsx::Resolver {
        super::jsx::Resolver {
            server: Arc::downgrade(&self.server),
            uri: self.uri.clone(),
        }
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

pub(super) fn server_position(text: &Rope, offset: usize) -> Position {
    let mut pos = text.offset_to_position(offset);
    pos.character = text
        .slice_line(pos.line as usize)
        .chars()
        .take(pos.character as usize)
        .map(|c| c.len_utf16() as u32)
        .sum();
    pos
}
