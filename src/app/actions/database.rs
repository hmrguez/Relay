use super::{Cx, Ide, IdeAction};
use crate::app::{DataView, DatabaseTarget, Page, Relation};
use gpui::Window;
use std::path::PathBuf;

#[derive(Clone, PartialEq)]
pub enum DatabaseAction {
    Toggle,
    Connect,
    Create,
    Forget(PathBuf),
    Open(PathBuf),
    Preview(Relation),
    OpenConsole(DatabaseTarget),
    OpenTable(DatabaseTarget, Relation),
    PageOffset(usize),
    PageSize(usize),
    FilterColumn(Option<String>),
    RefreshTable,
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
                                    v.connect(path, w, cx);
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
                let target = DatabaseTarget::Sqlite(path.clone());
                ide.settings.recent_tables.retain(|t| t.target != target);
                if ide.console.db.as_ref() == Some(&path) {
                    ide.reset_connection(w, cx);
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
                ide.connect(path, w, cx);
                ide.focus_page(w, cx)
            }
            Preview(t) => {
                ide.open_table(t, w, cx);
                ide.focus_page(w, cx)
            }
            OpenConsole(target) => ide.open_database(target, None, w, cx),
            OpenTable(target, t) => ide.open_database(target, Some(t), w, cx),
            PageOffset(offset) => {
                if let DataView::Table(t) = &mut ide.console.view
                    && !t.loading
                {
                    t.request.offset = offset;
                    ide.load_page(cx)
                }
            }
            PageSize(limit) => {
                if let DataView::Table(t) = &mut ide.console.view {
                    ide.console.page_size = limit;
                    t.request.limit = limit;
                    t.request.offset = 0;
                    ide.load_page(cx)
                }
            }
            FilterColumn(column) => {
                if let DataView::Table(t) = &mut ide.console.view {
                    t.request.column = column;
                    t.filter.update(cx, |s, cx| s.focus(w, cx));
                    if !t.request.filter.is_empty() {
                        t.request.offset = 0;
                        ide.load_page(cx);
                    }
                }
            }
            RefreshTable => ide.load_page(cx),
            Query => ide.query(cx),
            ToggleWrites => ide.console.writes = !ide.console.writes,
        }
    }
}
