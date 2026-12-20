use super::{Cx, Ide, IdeAction};
use gpui::Window;

#[derive(Clone, PartialEq)]
pub enum ShellAction {
    Toggle,
    New,
    Select(usize),
    Close(usize),
}
impl IdeAction for ShellAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        use ShellAction::*;
        match self {
            Toggle => {
                ide.vcs.visible = false;
                ide.shells.visible = !ide.shells.visible;
                if ide.shells.visible {
                    if let Some(t) = ide.shells.tabs.get(ide.shells.selected) {
                        w.focus(&t.term.read(cx).focus)
                    } else {
                        ide.new_shell(true, w, cx)
                    }
                } else {
                    ide.focus_page(w, cx)
                }
            }
            New => ide.new_shell(true, w, cx),
            Close(i) => {
                ide.shells.tabs.remove(i);
                if i < ide.shells.selected {
                    ide.shells.selected -= 1;
                }
                ide.shells.selected = ide
                    .shells
                    .selected
                    .min(ide.shells.tabs.len().saturating_sub(1));
                ide.shells.visible = !ide.shells.tabs.is_empty();
                ide.focus_page(w, cx)
            }
            Select(i) => {
                ide.shells.selected = i;
                let tab = &ide.shells.tabs[i];
                w.focus(&tab.term.read(cx).focus);
                if let Some(run) = &tab.run
                    && ide.configuration(&run.id).is_some()
                {
                    ide.settings.selected_run = Some(run.id.clone());
                    ide.persist();
                }
            }
        }
    }
}
