use super::*;
mod jsx;
pub(super) mod markdown;
mod picture;
mod preview;
pub(super) use picture::Picture;
pub(super) use preview::Preview;
mod recovery;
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
            languages: language::Workspace::default(),
            docs: Default::default(),
            origin: Default::default(),
        }
    }

    pub(super) fn reset(&mut self) {
        self.preview = None;
        self.buffers.clear();
        self.languages = language::Workspace::default();
        self.usages.clear();
    }
}
pub(super) struct Buffer {
    pub(super) input: Field,
    pub(super) doc: Option<Rc<language::Document>>,
    jsx: Option<Box<jsx::Highlighting>>,
    original: String,
    stamp: Option<SystemTime>,
    state: SaveState,
    _sub: Subscription,
}
pub(super) fn code_input(lang: &'static str, text: String, w: &mut Window, cx: &mut App) -> Field {
    let prefs = cx
        .try_global::<Preferences>()
        .map(|p| p.behavior)
        .unwrap_or_default();
    cx.new(|cx| {
        InputState::new(w, cx)
            .code_editor(lang)
            .line_number(prefs.line_numbers)
            .soft_wrap(prefs.soft_wrap)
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
                if let Some(state) = &mut b.jsx {
                    state.edited();
                }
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
                doc: None,
                jsx: None,
                original,
                stamp: stamp(path),
                state: SaveState::Clean,
                _sub: sub,
            },
        );
        self.connect_server(path, cx);
        Ok(())
    }

    fn connect_server(&mut self, path: &Path, cx: &mut Cx) {
        let language = language::for_path(path);
        let Some(name) = language.server_name() else {
            return;
        };
        let buffer = self.editor.buffers.get_mut(path).unwrap();
        let syntax = language.syntax;
        buffer.reset_jsx(syntax, cx);
        if cx.global::<Preferences>().disabled_servers.contains(name) {
            buffer.doc = None;
            buffer.input.update(cx, |state, cx| {
                state.lsp = Default::default();
                let text = state.text().clone();
                if let Some(set) = state.diagnostics_mut() {
                    set.reset(&text);
                }
                cx.notify();
            });
            return;
        }
        let text = buffer.input.read(cx).value();
        let doc = match self
            .editor
            .languages
            .open(&self.root, path, &text, language)
        {
            Ok(Some(doc)) => Rc::new(doc),
            Ok(None) => return,
            Err(error) => {
                self.status = format!("{error:#}");
                return;
            }
        };
        let provider = self
            .editor
            .docs
            .provider(doc.clone(), path.to_owned(), cx.weak_entity());
        buffer.input.update(cx, |s, _| {
            s.lsp.hover_provider = Some(provider);
            s.lsp.definition_provider = Some(doc.clone());
            s.lsp.completion_provider = Some(doc.clone());
        });
        if matches!(syntax, "tsx" | "jsx") {
            let initial = language::jsx::editor_syntax(syntax, &text);
            if initial != syntax {
                buffer
                    .input
                    .update(cx, |s, cx| s.set_highlighter(initial, cx));
            }
            buffer.jsx = Some(Box::new(jsx::Highlighting::new(initial)));
        }
        buffer.doc = Some(doc);
    }

    pub(super) fn refresh_server(&mut self, name: &str, cx: &mut Cx) {
        self.editor.docs.dismiss(cx);
        self.editor.languages.stop(name);
        let paths: Vec<_> = self
            .editor
            .buffers
            .keys()
            .filter(|p| language::for_path(p).server_name() == Some(name))
            .cloned()
            .collect();
        for path in paths {
            self.connect_server(&path, cx);
        }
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
        let value = match project::read(path) {
            Ok(value) => value,
            Err(e) => {
                self.status = format!("Draft kept. Could not reload {}. {e}", path.display());
                cx.notify();
                return;
            }
        };
        let Some(buffer) = self.editor.buffers.get_mut(path) else {
            return;
        };
        buffer.original = value.clone();
        buffer.stamp = stamp(path);
        buffer.state = SaveState::Clean;
        buffer.input.update(cx, |s, cx| s.set_value(value, w, cx));
        self.refresh_preview(Some(path), cx);
    }
}
