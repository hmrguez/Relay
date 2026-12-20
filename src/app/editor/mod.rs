use super::*;
mod symbols;
pub(super) struct Editor {
    pub(super) usages: Vec<(PathBuf, Position)>,
    pub(super) buffers: HashMap<PathBuf, Buffer>,
    languages: language::Workspace,
    pub(super) docs: ui::docs::Documentation,
    pub(super) origin: Point<Pixels>,
}
impl Editor {
    pub(super) fn new() -> Self {
        Self {
            usages: vec![],
            buffers: Default::default(),
            languages: language::Workspace::new(),
            docs: Default::default(),
            origin: Default::default(),
        }
    }

    pub(super) fn reset(&mut self) {
        self.buffers.clear();
        self.languages = language::Workspace::new();
        self.usages.clear();
    }
}
pub(super) struct Buffer {
    pub(super) input: Field,
    pub(super) doc: Option<Rc<language::Document>>,
    original: String,
    stamp: Option<SystemTime>,
    pub(super) dirty: bool,
    _sub: Subscription,
}
pub(super) fn code_input(lang: &'static str, text: String, w: &mut Window, cx: &mut App) -> Field {
    cx.new(|cx| {
        InputState::new(w, cx)
            .code_editor(lang)
            .line_number(true)
            .soft_wrap(false)
            .default_value(text)
    })
}
impl Ide {
    pub(super) fn buffer(
        &mut self,
        path: &Path,
        w: &mut Window,
        cx: &mut Cx,
    ) -> anyhow::Result<()> {
        if self.editor.buffers.contains_key(path) {
            return Ok(());
        }
        let original = project::read(path)?;

        let language = language::for_path(path);
        let input = code_input(language.syntax, original.clone(), w, cx);
        let doc = match self
            .editor
            .languages
            .open(&self.root, path, &original, language)
        {
            Ok(doc) => doc.map(Rc::new),
            Err(error) => {
                self.status = format!("{error:#}");
                None
            }
        };
        if let Some(link) = &doc {
            let provider =
                self.editor
                    .docs
                    .provider(link.clone(), path.to_owned(), cx.weak_entity());
            input.update(cx, |s, _| {
                s.lsp.hover_provider = Some(provider);
                s.lsp.definition_provider = Some(link.clone());
                s.lsp.completion_provider = Some(link.clone());
            });
        }
        let p = path.to_owned();
        let sub = cx.subscribe(&input, move |v, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(b) = v.editor.buffers.get_mut(&p)
            {
                let value = input.read(cx).value().to_string();
                b.dirty = value != b.original;
                if let Some(doc) = &b.doc {
                    doc.update(value)
                }
                cx.notify()
            }
        });
        self.editor.buffers.insert(
            path.to_owned(),
            Buffer {
                input,
                doc,
                original,
                stamp: stamp(path),
                dirty: false,
                _sub: sub,
            },
        );
        Ok(())
    }
    pub(super) fn reload_clean(&mut self, w: &mut Window, cx: &mut Cx) {
        for (path, b) in self.editor.buffers.iter_mut() {
            let new = stamp(path);
            if b.stamp == new || b.dirty || new.is_none() {
                continue;
            }
            if let Ok(value) = project::read(path) {
                b.stamp = new;
                if b.original == value {
                    continue;
                }
                let focus = w.focused(cx);
                b.original = value.clone();
                b.input.update(cx, |s, cx| {
                    let mut pos = s.cursor_position();
                    s.set_value(value, w, cx);
                    pos.line = pos.line.min(s.text().lines_len().saturating_sub(1) as u32);
                    s.set_cursor_position(pos, w, cx)
                });
                if let Some(handle) = focus {
                    w.focus(&handle)
                }
            }
        }
    }
    pub(super) fn save_all(&mut self, w: &mut Window, cx: &mut Cx) -> bool {
        for (path, b) in self.editor.buffers.iter_mut() {
            if !b.dirty {
                continue;
            }
            let value = b.input.read(cx).value().to_string();
            if let Err(e) = project::save(path, &b.original, &value) {
                self.status = e.to_string();
                let path = path.clone();
                self.pick(Picker::Conflict(path), w, cx);
                return false;
            }
            b.original = value;
            b.stamp = stamp(path);
            b.dirty = false;
            if let Some(doc) = &b.doc {
                doc.saved()
            }
        }
        self.persist();
        cx.notify();
        true
    }

    pub(super) fn reload_draft(&mut self, path: &Path, w: &mut Window, cx: &mut Cx) {
        if let Ok(value) = project::read(path) {
            let buffer = self.editor.buffers.get_mut(path).unwrap();
            buffer.original = value.clone();
            buffer.stamp = stamp(path);
            buffer.dirty = false;
            buffer.input.update(cx, |s, cx| s.set_value(value, w, cx))
        }
    }
}
