use super::{Cx, Ide, IdeAction};
use crate::app::Page;
use gpui::Window;
use std::path::PathBuf;

#[derive(Clone, PartialEq)]
pub enum DatabaseAction {
    Toggle,
    Connect,
    Create,
    Forget(PathBuf),
    Open(PathBuf),
    Preview(String),
    Query,
    ToggleWrites,
}
impl IdeAction for DatabaseAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        use DatabaseAction::*;
        match self {
            Toggle => {
                ide.console.visible = !ide.console.visible;
                if ide.console.visible {
                    w.focus(&ide.console.focus)
                } else {
                    ide.focus_page(w, cx)
                }
            }
            Connect => ide.prompt(true, w, cx),
            Create => {
                let rx = cx.prompt_for_new_path(&ide.root, Some("local.sqlite"));
                cx.spawn_in(w, async move |weak, cx| {
                    if let Ok(Ok(Some(path))) = rx.await {
                        let _ = weak.update_in(cx, |v, w, cx| {
                            match crate::database::create(&path) {
                                Ok(()) => {
                                    v.connect(path, cx);
                                    v.focus_page(w, cx);
                                    v.refresh(cx)
                                }
                                Err(e) => v.status = e.to_string(),
                            }
                            cx.notify()
                        });
                    }
                })
                .detach();
            }
            Forget(path) => {
                ide.settings.databases.retain(|p| p != &path);
                if ide.console.db.as_ref() == Some(&path) {
                    ide.console.db = None;
                    ide.console.tables.clear();
                    ide.console.grid = Default::default();
                    ide.console.writes = false;
                    ide.console.query_id += 1;
                    if ide.page == Page::DataSource {
                        ide.navigate(true, w, cx);
                        if ide.page == Page::DataSource {
                            ide.page = Page::Empty
                        }
                    }
                    ide.history.retain(|(p, _)| *p != Page::DataSource);
                    ide.forward.retain(|(p, _)| *p != Page::DataSource);
                    ide.focus_page(w, cx);
                }
                ide.persist()
            }
            Open(path) => {
                ide.connect(path, cx);
                ide.focus_page(w, cx)
            }
            Preview(t) => {
                ide.console
                    .sql
                    .update(cx, |s, cx| s.set_value(crate::database::preview(&t), w, cx));
                ide.visit(Page::DataSource, cx);
                ide.query(cx);
                ide.focus_page(w, cx)
            }
            Query => ide.query(cx),
            ToggleWrites => ide.console.writes = !ide.console.writes,
        }
    }
}
