use super::*;
use futures::future::{AbortHandle, Abortable};
use language::jsx::{Cache, Slot};
use std::collections::BTreeSet;

// Reuse the editor's existing 200ms tick. Typing only advances a deadline.
// A source scan and definition requests run after a pause on the active tab.
pub(super) struct Highlighting {
    syntax: &'static str,
    changed: bool,
    due: Instant,
    cache: Option<Cache>,
    pending: Option<AbortHandle>,
    clients: BTreeSet<String>,
    slot: Option<Slot>,
}
impl Highlighting {
    pub(super) fn new(syntax: &'static str) -> Self {
        Self {
            syntax,
            changed: true,
            due: Instant::now(),
            cache: Some(Cache::default()),
            pending: None,
            clients: Default::default(),
            slot: None,
        }
    }
    pub(super) fn edited(&mut self) {
        if let Some(job) = self.pending.take() {
            job.abort();
        }
        self.changed = true;
        self.due = Instant::now() + Duration::from_millis(350);
    }
}

impl Drop for Highlighting {
    fn drop(&mut self) {
        if let Some(job) = self.pending.take() {
            job.abort();
        }
    }
}

impl Buffer {
    pub(super) fn reset_jsx(&mut self, syntax: &'static str, cx: &mut Cx) {
        if self
            .jsx
            .take()
            .is_some_and(|s| s.slot.is_some() || s.syntax != syntax)
        {
            self.input.update(cx, |s, cx| s.set_highlighter(syntax, cx));
        }
    }
}

impl Ide {
    pub(in crate::app) fn highlight_jsx(&mut self, cx: &mut Cx) {
        let Page::File(path) = &self.page else { return };
        let Some(buffer) = self.editor.buffers.get_mut(path) else {
            return;
        };
        let (Some(state), Some(doc)) = (&mut buffer.jsx, &buffer.doc) else {
            return;
        };
        if Instant::now() < state.due {
            return;
        }
        let Some(cache) = state.cache.as_ref() else {
            return;
        };
        if !state.changed && !cache.watching() {
            return;
        }
        let syntax = language::for_path(path).syntax;
        let source =
            (state.changed || cache.needs_scan()).then(|| buffer.input.read(cx).text().clone());
        let mut cache = state.cache.take().unwrap();
        state.changed = false;
        let path = path.clone();
        let resolver = doc.jsx_resolver();
        let document = Rc::downgrade(doc);
        let (abort, registration) = AbortHandle::new_pair();
        state.pending = Some(abort);
        let work = cx.background_executor().spawn(async move {
            let clients =
                Abortable::new(cache.refresh(syntax, source, resolver), registration).await;
            (cache, clients)
        });
        cx.spawn(async move |weak, cx| {
            let (cache, clients) = work.await;
            let _ = weak.update(cx, |v, cx| {
                let Some(buffer) = v.editor.buffers.get_mut(&path) else {
                    return;
                };
                let Some(state) = &mut buffer.jsx else { return };
                if !buffer
                    .doc
                    .as_ref()
                    .is_some_and(|d| document.ptr_eq(&Rc::downgrade(d)))
                {
                    return;
                }
                state.pending = None;
                let syntax = cache.syntax;
                state.cache = Some(cache);
                // Even a completed job may have raced an edit on the UI thread.
                if state.changed {
                    return;
                }
                let Ok(clients) = clients else { return };
                state.due = Instant::now() + Duration::from_secs(2);
                if state.syntax == syntax && state.clients == clients {
                    return;
                }
                state.syntax = syntax;
                state.clients = clients;
                let name = if state.clients.is_empty() {
                    state.slot = None;
                    syntax.to_owned()
                } else {
                    state
                        .slot
                        .get_or_insert_with(Slot::new)
                        .install(syntax, &state.clients)
                };
                buffer.input.update(cx, |s, cx| s.set_highlighter(name, cx));
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::{Ide, Instant, Page, Preferences, fs, language};
    use gpui::{AppContext, TestAppContext};
    #[gpui::test]
    fn updates_only_after_idle_and_resets_on_disable(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            language::register_syntax();
            cx.set_global(Preferences::default());
        });
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("view.jsx");
        fs::write(&path, "'use client'; function Local(){} const x=<Local/>;").unwrap();
        let mut editor = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let ide = cx.new(|cx| {
                let mut v = Ide::new(root.path().to_owned(), w, cx);
                v.load_id += 1;
                v.buffer(&path, w, cx).unwrap();
                v.page = Page::File(path.clone());
                v.highlight_jsx(cx);
                v
            });
            editor = Some(ide.clone());
            gpui_component::Root::new(ide, w, cx)
        });
        let ide = editor.unwrap();
        cx.run_until_parked();
        cx.update(|w, cx| {
            ide.update(cx, |v, cx| {
                let b = &v.editor.buffers[&path];
                let state = b.jsx.as_ref().unwrap();
                assert!(state.clients.contains("Local"));
                assert_eq!(state.syntax, "jsx-simple");
                b.input.update(cx, |s, cx| {
                    s.set_value("const x=<Local/>; const y=`abc`;", w, cx)
                });
            })
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            ide.update(cx, |v, cx| {
                let state = v
                    .editor
                    .buffers
                    .get_mut(&path)
                    .unwrap()
                    .jsx
                    .as_mut()
                    .unwrap();
                assert!(state.changed);
                assert!(state.cache.is_some());
                state.due = Instant::now();
                v.highlight_jsx(cx);
            })
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            ide.update(cx, |v, cx| {
                let state = v.editor.buffers[&path].jsx.as_ref().unwrap();
                assert!(state.clients.is_empty());
                assert_eq!(state.syntax, "jsx");
                let name = language::for_path(&path).server_name().unwrap();
                cx.global_mut::<Preferences>()
                    .disabled_servers
                    .insert(name.to_owned());
                v.refresh_server(name, cx);
                assert!(v.editor.buffers[&path].jsx.is_none());
            })
        });
    }
}
