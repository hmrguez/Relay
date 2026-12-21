use super::*;
impl Ide {
    fn location(&self, cx: &App) -> (Page, Option<Position>) {
        let pos = if let Page::File(p) = &self.page {
            self.editor
                .raw_buffer(p)
                .map(|b| b.input.read(cx).cursor_position())
        } else {
            None
        };
        (self.page.clone(), pos)
    }
    pub(super) fn visit(&mut self, page: Page, cx: &App) {
        if self.page != page {
            self.history.push(self.location(cx));
            self.forward.clear();
            self.editor.preview = None;
        }
        self.page = page;
    }
    pub(super) fn open(
        &mut self,
        path: PathBuf,
        pos: Option<Position>,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        if matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("db" | "sqlite" | "sqlite3")
        ) {
            self.connect(path, w, cx);
            self.focus_page(w, cx);
            return;
        }
        if let Err(e) = self.buffer(&path, w, cx) {
            self.status = e.to_string();
            return;
        }
        if pos.is_some() && self.page == Page::File(path.clone()) {
            self.history.push(self.location(cx));
            self.forward.clear()
        }
        self.visit(Page::File(path.clone()), cx);
        self.editor.open_file(&path, pos.is_some(), cx);
        self.settings.recent.retain(|p| p != &path);
        self.settings.recent.insert(0, path.clone());
        self.settings.recent.truncate(80);
        self.persist();
        if cx.global::<Preferences>().behavior.auto_reveal {
            self.reveal(false, cx);
        }
        self.focus_page(w, cx);
        if let Some(pos) = pos {
            self.jump(pos, w, cx)
        }
    }
    pub(super) fn jump(&mut self, pos: Position, w: &mut Window, cx: &mut Cx) {
        self.show_raw(w, cx);
        if let Page::File(p) = &self.page
            && let Some(b) = self.editor.raw_buffer(p)
        {
            let input = b.input.clone();
            // The input can only scroll to a remote line after its initial layout.
            w.on_next_frame(move |w, cx| {
                if !input.focus_handle(cx).is_focused(w) {
                    return;
                }
                input.update(cx, |state, cx| {
                    let mut pos = pos;
                    pos.line = pos
                        .line
                        .min(state.text().lines_len().saturating_sub(1) as u32);
                    state.set_cursor_position(pos, w, cx);
                    cx.notify()
                });
            });
        }
    }
    pub(super) fn page_handle(&self, cx: &App) -> FocusHandle {
        match &self.page {
            Page::File(p) => self
                .editor
                .raw_buffer(p)
                .map(|b| b.input.focus_handle(cx))
                .unwrap_or_else(|| self.workspace_focus.clone()),
            Page::DataSource if matches!(self.console.view, DataView::Console) => {
                self.console.sql.focus_handle(cx)
            }
            Page::DataSource => self.workspace_focus.clone(),
            Page::Review => self.workspace_focus.clone(),
            Page::Agent(id) => self
                .terminal(id)
                .map(|t| t.read(cx).focus.clone())
                .unwrap_or(self.workspace_focus.clone()),
            Page::Empty => self.workspace_focus.clone(),
        }
    }
    pub(super) fn focus_page(&self, w: &mut Window, cx: &App) {
        self.focus_area(self.zoom.unwrap_or(ui::layout::Area::Workspace), w, cx)
    }
    pub(super) fn navigate(&mut self, back: bool, w: &mut Window, cx: &mut Cx) {
        let stack = if back {
            &mut self.history
        } else {
            &mut self.forward
        };
        if let Some((page, pos)) = stack.pop() {
            let loc = self.location(cx);
            if back {
                self.forward.push(loc)
            } else {
                self.history.push(loc)
            }
            self.page = page;
            if let Page::File(path) = &self.page {
                self.editor.open_file(path, pos.is_some(), cx);
            } else {
                self.editor.preview = None;
            }
            if cx.global::<Preferences>().behavior.auto_reveal {
                self.reveal(false, cx);
            }
            self.focus_page(w, cx);
            if let Some(pos) = pos {
                self.jump(pos, w, cx);
            }
            if let Page::Agent(id) = &self.page {
                self.sessions.last_agent = Some(id.clone())
            }
        }
    }
}
