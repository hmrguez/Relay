use super::{Cx, Ide, IdeAction};
use crate::app::Page;
use gpui::{ClipboardItem, Window};
use gpui_component::input::Position;
use std::path::PathBuf;

#[derive(Clone, PartialEq)]
pub enum EditorAction {
    Find,
    Open(PathBuf, Option<Position>),
    Usage(PathBuf, Position),
    TogglePreview,
    Close,
    Save,
    Reload(PathBuf),
    CopyDraft(PathBuf),
    SaveAs(PathBuf),
    Recreate(PathBuf),
    Discard(PathBuf),
    Documentation,
    Definition,
    FindUsages,
}
impl IdeAction for EditorAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        use EditorAction::*;
        match self {
            TogglePreview => ide.toggle_preview(w, cx),
            Find => {
                if ide.page == Page::DataSource
                    && let crate::app::DataView::Table(t) = &ide.console.view
                {
                    t.filter.update(cx, |s, cx| s.focus(w, cx));
                } else if ide.editor.preview.is_some() {
                    ide.show_raw(w, cx);
                    if ide.editor.preview.is_none() {
                        w.on_next_frame(|w, cx| {
                            w.dispatch_action(Box::new(gpui_component::input::Search), cx)
                        });
                    }
                } else {
                    w.dispatch_action(Box::new(gpui_component::input::Search), cx);
                }
            }
            Open(path, pos) => ide.open(path, pos, w, cx),
            Usage(path, pos) => ide.open_symbol(path, pos, w, cx),
            Close => {
                if !ide.save_all(w, cx) {
                    return;
                }
                let closed = ide.page.clone();
                if let Page::File(ref path) = closed {
                    ide.editor.preview = None;
                    ide.editor.buffers.remove(path);
                    ide.settings.recent.retain(|p| p != path);
                }
                ide.history.retain(|x| x.0 != closed);
                ide.forward.clear();
                ide.page = Page::Empty;
                ide.navigate(true, w, cx);
                ide.forward.clear();
                ide.focus_page(w, cx)
            }
            Save => {
                ide.save_all(w, cx);
            }
            CopyDraft(path) => {
                cx.write_to_clipboard(ClipboardItem::new_string(
                    ide.editor.buffers[&path].input.read(cx).value().to_string(),
                ));
                ide.status = "Draft copied".into()
            }
            SaveAs(path) => ide.save_draft_as(path, w, cx),
            Recreate(path) => ide.recover_draft(path.clone(), path, w, cx),
            Discard(path) => ide.show_dialog(crate::app::ui::dialogs::Body::Discard(path), w, cx),
            Reload(path) => ide.reload_draft(&path, w, cx),
            Documentation => ide.documentation(cx),
            Definition => ide.definition(w, cx),
            FindUsages => ide.usages(w, cx),
        }
    }
}
