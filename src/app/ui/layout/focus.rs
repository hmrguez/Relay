use super::*;
impl Ide {
    pub(super) fn focused_area(&self, w: &Window, cx: &App) -> Option<Area> {
        [
            (&self.sidebar_focus, Area::Sidebar),
            (&self.console.focus, Area::Data),
            (&self.split_focus, Area::Session),
            (&self.vcs.log_focus, Area::Git),
            (&self.shells.focus, Area::Shell),
            (&self.workspace_focus, Area::Workspace),
        ]
        .into_iter()
        .find_map(|(f, area)| (f.is_focused(w) || f.contains_focused(w, cx)).then_some(area))
    }

    pub(crate) fn focus_area(&self, area: Area, w: &mut Window, cx: &App) {
        let handle = match area {
            Area::Sidebar if self.panel == Panel::Files => Some(self.files.focus.clone()),
            Area::Sidebar if self.panel == Panel::Commit => Some(self.vcs.message.focus_handle(cx)),
            Area::Sidebar if matches!(self.panel, Panel::Agents | Panel::Pulls) => {
                Some(self.sidebar_focus.clone())
            }
            Area::Data if self.console.visible => Some(self.console.focus.clone()),
            Area::Git if self.vcs.visible => Some(self.vcs.log_focus.clone()),
            Area::Shell if self.shells.visible => self
                .shells
                .tabs
                .get(self.shells.selected)
                .map(|t| t.term.read(cx).focus.clone()),
            Area::Session if self.split_visible() => self
                .sessions
                .last_agent
                .as_deref()
                .and_then(|id| self.terminal(id))
                .map(|t| t.read(cx).focus.clone()),
            _ => None,
        };
        w.focus(&handle.unwrap_or_else(|| self.page_handle(cx)));
    }

    pub(crate) fn toggle_maximized(&mut self, w: &mut Window, cx: &App) {
        self.exits = Exits::default();
        self.drag = None;
        let area = self.focused_area(w, cx);
        if let Some(old) = self.zoom.take() {
            if area.is_none() {
                self.focus_area(old, w, cx);
            }
        } else {
            self.zoom = Some(area.unwrap_or(self.last_area));
            if area.is_none() {
                self.focus_area(self.last_area, w, cx);
            }
        }
    }
}
