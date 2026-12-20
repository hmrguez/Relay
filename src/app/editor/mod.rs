use super::*;
mod picture;
mod preview;
pub(super) use picture::Picture;
pub(super) use preview::Preview;
mod save;
mod symbols;
use save::SaveState;
pub(super) use save::SaveTrigger;
pub(super) struct Editor {
    pub(super) preview: Option<Preview>,
    pub(super) usages: Vec<(PathBuf, Position)>,
    pub(super) buffers: HashMap<PathBuf, Buffer>,
    languages: language::Workspace,
    pub(super) docs: ui::docs::Documentation,
    pub(super) origin: Point<Pixels>,
}
impl Editor {
    pub(super) fn new() -> Self {
        Self {
            preview: None,
            usages: vec![],
            buffers: Default::default(),
            languages: language::Workspace::new(),
            docs: Default::default(),
            origin: Default::default(),
        }
    }

    pub(super) fn reset(&mut self) {
        self.preview = None;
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
    state: SaveState,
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
        if PreviewKind::for_path(path) == Some(PreviewKind::Image)
            || self.editor.buffers.contains_key(path)
        {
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
        let sub = cx.subscribe_in(&input, w, move |v, input, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::Blur) {
                v.save_buffers(SaveTrigger::Blur(&p), w, cx);
                return;
            }
            if matches!(event, InputEvent::Change)
                && let Some(b) = v.editor.buffers.get_mut(&p)
            {
                let value = input.read(cx).value().to_string();
                b.state = SaveState::changed(value != b.original, Instant::now());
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
                state: SaveState::Clean,
                _sub: sub,
            },
        );
        Ok(())
    }
    pub(super) fn reload_clean(&mut self, w: &mut Window, cx: &mut Cx) {
        let mut changed = None;
        for (path, b) in self.editor.buffers.iter_mut() {
            let new = stamp(path);
            if b.stamp == new || b.dirty() || new.is_none() {
                continue;
            }
            if let Ok(value) = project::read(path) {
                b.stamp = new;
                if b.original == value {
                    continue;
                }
                if matches!(&self.page, Page::File(p) if p == path) {
                    changed = Some(path.clone());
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
        self.refresh_preview(changed.as_deref(), cx);
    }
    pub(super) fn reload_draft(&mut self, path: &Path, w: &mut Window, cx: &mut Cx) {
        if let Ok(value) = project::read(path) {
            let buffer = self.editor.buffers.get_mut(path).unwrap();
            buffer.original = value.clone();
            buffer.stamp = stamp(path);
            buffer.state = SaveState::Clean;
            buffer.input.update(cx, |s, cx| s.set_value(value, w, cx));
            self.refresh_preview(Some(path), cx);
        }
    }
}
