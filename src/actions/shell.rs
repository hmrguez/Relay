use super::*;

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
                ide.show_shell = !ide.show_shell;
                if ide.show_shell {
                    if let Some(t) = ide.shells.get(ide.shell) {
                        w.focus(&t.read(cx).focus)
                    } else {
                        ide.new_shell(true, w, cx)
                    }
                } else {
                    ide.focus_page(w, cx)
                }
            }
            New => ide.new_shell(true, w, cx),
            Close(i) => {
                ide.shells.remove(i);
                ide.shell = ide.shell.min(ide.shells.len().saturating_sub(1));
                ide.show_shell = !ide.shells.is_empty();
                ide.focus_page(w, cx)
            }
            Select(i) => {
                ide.shell = i;
                w.focus(&ide.shells[i].read(cx).focus)
            }
        }
    }
}
