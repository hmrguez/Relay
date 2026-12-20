use super::*;
use crate::language::to_editor;
impl Ide {
    /// Locations returned by a server use UTF-16 columns in the destination file.
    pub(in crate::app) fn open_symbol(
        &mut self,
        path: PathBuf,
        pos: Position,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        if let Err(e) = self.buffer(&path, w, cx) {
            self.status = e.to_string();
            return;
        }
        let pos = self
            .editor
            .buffers
            .get(&path)
            .map(|b| to_editor(b.input.read(cx).text(), pos));
        self.open(path, pos, w, cx)
    }

    pub(in crate::app) fn diagnostics(&mut self, cx: &mut Cx) {
        while let Some(event) = self.editor.languages.next_event() {
            match event {
                language::Event::Ready => {}
                language::Event::Error(s) => self.status = s,
                language::Event::Diagnostics(d) => {
                    if let Some(path) = language::file(d.uri.as_str())
                        && let Some(b) = self.editor.buffers.get(&path)
                    {
                        b.input.update(cx, |state, cx| {
                            let text = state.text().clone();
                            if let Some(set) = state.diagnostics_mut() {
                                set.reset(&text);
                                for mut error in d.diagnostics {
                                    for pos in [&mut error.range.start, &mut error.range.end] {
                                        *pos = to_editor(&text, *pos)
                                    }
                                    set.push(error)
                                }
                            }
                            cx.notify()
                        });
                    }
                }
            }
            cx.notify()
        }
    }
    pub(in crate::app) fn usages(&mut self, w: &mut Window, cx: &mut Cx) {
        let Page::File(path) = &self.page else { return };
        let Some(b) = self.editor.raw_buffer(path) else {
            return;
        };
        let Some(doc) = &b.doc else {
            self.status = "Find Usages is unavailable for this file".into();
            return;
        };
        let input = b.input.read(cx);
        let task = doc.usages(input.text(), input.cursor());
        let source = self.page.clone();
        self.editor.usages.clear();
        self.pick(Picker::Usages, w, cx);
        self.status = "Searching…".into();
        cx.spawn_in(w, async move |weak, cx| {
            let result = task.await;
            let _ = weak.update_in(cx, |v, _, cx| {
                if v.page != source || v.picker.mode != Some(Picker::Usages) {
                    return;
                }
                v.status = match result {
                    Ok(locations) => {
                        v.editor.usages = locations;
                        format!("{} locations", v.editor.usages.len())
                    }
                    Err(e) => e.to_string(),
                };
                cx.notify()
            });
        })
        .detach()
    }
    pub(in crate::app) fn definition(&mut self, w: &mut Window, cx: &mut Cx) {
        let Page::File(path) = &self.page else { return };
        let Some(b) = self.editor.raw_buffer(path) else {
            return;
        };
        let Some(doc) = &b.doc else { return };
        let input = b.input.read(cx);
        let task = doc.definition(input.text(), input.cursor());
        let source = self.page.clone();
        cx.spawn_in(w, async move |weak, cx| {
            let result = task.await;
            let _ = weak.update_in(cx, |v, w, cx| {
                if v.page != source {
                    return;
                }
                match result {
                    Ok((path, pos)) => v.open_symbol(path, pos, w, cx),
                    Err(e) => v.status = e.to_string(),
                }
                cx.notify()
            });
        })
        .detach();
    }
}
