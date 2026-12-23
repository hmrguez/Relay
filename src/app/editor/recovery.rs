use super::*;
use std::io::Write;

impl Ide {
    pub(in crate::app) fn save_draft_as(&mut self, path: PathBuf, w: &mut Window, cx: &mut Cx) {
        let id = self.load_id;
        let Some(buffer) = self.editor.buffers.get(&path) else {
            return;
        };
        let input = buffer.input.clone();
        let prompt = cx.prompt_for_new_path(&self.root, Some(&name(&path)));
        cx.spawn_in(w, async move |weak, cx| {
            let Ok(result) = prompt.await else { return };
            let _ = weak.update_in(cx, |v, w, cx| {
                if v.load_id != id
                    || !v
                        .editor
                        .buffers
                        .get(&path)
                        .is_some_and(|b| b.input == input)
                {
                    return;
                }
                match result {
                    Ok(Some(dest)) => v.recover_draft(path, dest, w, cx),
                    Ok(None) => return,
                    Err(error) => v.status = error.to_string(),
                }
                cx.notify()
            });
        })
        .detach()
    }

    pub(in crate::app) fn recover_draft(
        &mut self,
        path: PathBuf,
        dest: PathBuf,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let Some(b) = self.editor.buffers.get(&path) else {
            return;
        };
        if path != dest && self.editor.buffers.contains_key(&dest) {
            self.status = "Choose a new file without an open buffer".into();
            return;
        }
        let value = b.input.read(cx).value().to_string();
        let save = || -> anyhow::Result<()> {
            let parent = dest
                .parent()
                .ok_or_else(|| anyhow::anyhow!("Choose a file"))?;
            let mut temp = tempfile::NamedTempFile::new_in(parent)?;
            temp.write_all(value.as_bytes())?;
            temp.as_file().sync_all()?;
            // If another app recreated the original, never replace its changes.
            temp.persist_noclobber(&dest)?;
            Ok(())
        };
        if let Err(e) = save() {
            self.status = format!("Draft kept. Could not create {}. {e}", dest.display());
            return;
        }
        if dest == path {
            let b = self.editor.buffers.get_mut(&path).unwrap();
            b.original = value;
            b.state = SaveState::Clean;
            b.stamp = stamp(&path);
            if let Some(doc) = &b.doc {
                doc.saved()
            }
        } else {
            let visible = self.page == Page::File(path.clone());
            self.discard_draft(path, w, cx);
            if visible {
                self.open(dest.clone(), None, w, cx)
            }
        }
        self.status = format!("Saved draft to {}", dest.display());
        self.refresh(cx);
    }

    pub(in crate::app) fn discard_draft(&mut self, path: PathBuf, w: &mut Window, cx: &mut Cx) {
        self.editor.buffers.remove(&path);
        self.settings.recent.retain(|p| *p != path);
        let page = Page::File(path);
        self.history.retain(|(p, _)| *p != page);
        self.forward.retain(|(p, _)| *p != page);
        if self.page == page {
            self.editor.preview = None;
            self.page = Page::Empty;
            self.focus_page(w, cx);
        }
        self.persist();
        cx.notify();
    }
}
