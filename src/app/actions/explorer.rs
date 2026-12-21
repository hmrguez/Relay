use super::{Cx, Ide, IdeAction, Panel};
use gpui::Window;
use std::{collections::HashSet, path::PathBuf};

#[derive(Clone, PartialEq)]
pub enum ExplorerAction {
    Toggle(PathBuf),
    Collapse,
    Reveal,
}
impl IdeAction for ExplorerAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        use ExplorerAction::*;
        match self {
            Toggle(p) => {
                ide.files.index = ide
                    .files
                    .entries
                    .iter()
                    .position(|(path, _, _)| *path == p)
                    .unwrap_or_default();
                w.focus(&ide.files.focus);
                let opening = !ide.files.dirs.remove(&p);
                if opening {
                    ide.files.dirs.insert(p.clone());
                }
                ide.refresh_folders(Some(p), opening, cx);
            }
            Reveal => {
                ide.panel = Panel::Files;
                w.focus(&ide.files.focus);
                ide.reveal(true, cx)
            }
            Collapse => {
                let root_closed = !ide.files.dirs.contains(&ide.root);
                ide.files.dirs = HashSet::from([ide.root.clone()]);
                ide.files.index = 0;
                ide.files
                    .scroll
                    .scroll_to_item(0, gpui::ScrollStrategy::Center);
                w.focus(&ide.files.focus);
                ide.refresh_folders(root_closed.then(|| ide.root.clone()), root_closed, cx);
            }
        }
    }
}
