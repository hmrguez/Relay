use super::*;
impl Ide {
    fn sidebar(&self, panel: Panel, height: f32, w: &Window, cx: &Cx) -> Div {
        match panel {
            Panel::Pulls => self.pull_panel(cx),
            Panel::Commit => self.commit_panel(height, cx),
            Panel::Files => self.project_panel(w, cx),
            _ => self.agent_panel(cx),
        }
        .track_focus(&self.sidebar_focus)
    }

    // Render only the selected surface. Pane visibility, terminal entities and
    // stored divider positions remain untouched until the layout is restored.
    fn maximized(
        &mut self,
        area: Area,
        width: f32,
        height: f32,
        w: &Window,
        cx: &Cx,
    ) -> Option<Div> {
        let view = match area {
            Area::Sidebar if self.panel != Panel::Hidden => self.sidebar(self.panel, height, w, cx),
            Area::Workspace => {
                self.editor.origin = point(px(7.), px(97.));
                self.workspace(height, width, w, cx)
                    .track_focus(&self.workspace_focus)
            }
            Area::Data if self.console.visible => {
                self.db_panel(width, cx).track_focus(&self.console.focus)
            }
            Area::Session if self.split_visible() => self
                .session_page(self.sessions.last_agent.as_ref()?, height, cx)
                .track_focus(&self.split_focus),
            Area::Git if self.vcs.visible => {
                self.log_panel(height, if self.vcs.branches { 1. } else { 0. }, w, cx)
            }
            Area::Shell if self.shells.visible && self.shells.selected < self.shells.tabs.len() => {
                self.bottom(height, cx)
            }
            _ => return None,
        };
        Some(
            col()
                .flex_1()
                .h_full()
                .child(appear(cx, "maximized", view.size_full())),
        )
    }

    pub(in crate::app::ui) fn panes(&mut self, w: &Window, cx: &Cx) -> Div {
        let size = w.viewport_size();
        let height = f32::from(size.height) - 46. - 7.;
        if let Some(area) = self.focused_area(w, cx) {
            self.last_area = area;
        }
        if let Some(area) = self.zoom {
            if let Some(view) = self.maximized(area, f32::from(size.width) - 14., height, w, cx) {
                return view;
            }
            self.zoom = None;
        }
        let (left, side_fraction) =
            self.exits
                .left
                .frame((self.panel != Panel::Hidden).then_some(self.panel), w, cx);
        let (right, data_fraction) =
            self.exits
                .data
                .frame(self.console.visible.then_some(()), w, cx);
        let prefs = &cx.global::<Preferences>().behavior;
        let (sidebar, data, available) = widths(
            &self.settings,
            prefs,
            size.width.into(),
            left.is_some(),
            right.is_some(),
        );
        self.editor.origin = point(px(7. + (sidebar + GAP) * side_fraction), px(97.));
        let active = if self.vcs.visible {
            Some(Pane::Git)
        } else if self.shells.visible && !self.shells.tabs.is_empty() {
            Some(Pane::Shell)
        } else {
            None
        };
        let (dock, dock_fraction) = self.exits.dock.frame(active, w, cx);
        let (_, branch_fraction) =
            self.exits
                .branches
                .frame(self.vcs.branches.then_some(()), w, cx);
        let h = match dock {
            Some(Pane::Git) => extent(
                self.settings.git_height,
                prefs.git_height.into(),
                160.,
                height - 290.,
            ),
            Some(_) => extent(
                self.settings.bottom,
                prefs.shell_height.into(),
                105.,
                height - 290.,
            ),
            None => 0.,
        };
        let top = height - (h + GAP) * dock_fraction;
        let mut middle = div().flex().flex_row().min_w_0().flex_1().min_h_0();
        if let Some(panel) = left {
            let view = self.sidebar(panel, top, w, cx);
            middle = middle
                .child(appear(
                    cx,
                    "sidebar",
                    clip(
                        view.w(px(sidebar)).flex_none(),
                        Pane::Sidebar,
                        sidebar,
                        side_fraction,
                    ),
                ))
                .child(gutter(Pane::Sidebar, sidebar, side_fraction, cx))
        }
        let mut work = div().flex().flex_1().min_w_0().min_h_0();
        let mut work_width = available;
        let mut split_view = None;
        let mut work_height = top;
        let (split, split_fraction) =
            self.exits
                .split
                .frame(self.split_visible().then_some(()), w, cx);
        if split.is_some()
            && matches!(self.page, Page::File(_) | Page::Review)
            && let Some(id) = &self.sessions.last_agent
        {
            let min = if self.page == Page::Review {
                310.
            } else {
                250.
            };
            let (pane, n, session) = if !prefs.stack_session && available >= min + 260. {
                let n = extent(
                    self.settings.session_width,
                    available * (f32::from(prefs.split_percent) / 100.),
                    250.,
                    available - min - GAP,
                );
                work_width -= (n + GAP) * split_fraction;
                (
                    Pane::Session,
                    n,
                    self.session_page(id, top, cx).flex_none().w(px(n)),
                )
            } else {
                work = work.flex_col();
                // Keep one editable line, attachment chips and the activity
                // strip visible together even at the smallest stacked size.
                let composer = self
                    .sessions
                    .chats
                    .iter()
                    .any(|c| &c.info.id == id && c.draft(cx).is_some());
                let n = extent(
                    self.settings.session_height,
                    top * (f32::from(prefs.stack_percent) / 100.),
                    if composer { 190. } else { 130. },
                    top - 136.,
                );
                work_height -= (n + GAP) * split_fraction;
                (
                    Pane::StackedSession,
                    n,
                    self.session_page(id, n, cx).flex_none().h(px(n)),
                )
            };
            split_view = Some((pane, n, session));
        }
        work = work.child(
            self.workspace(work_height, work_width, w, cx)
                .track_focus(&self.workspace_focus),
        );
        if let Some((pane, n, session)) = split_view {
            work = work
                .child(gutter(pane, n, split_fraction, cx))
                .child(appear(
                    cx,
                    "split-session",
                    clip(
                        session.track_focus(&self.split_focus),
                        pane,
                        n,
                        split_fraction,
                    ),
                ))
        }

        middle = middle.child(work);
        if right.is_some() {
            middle = middle
                .child(gutter(Pane::Data, data, data_fraction, cx))
                .child(appear(
                    cx,
                    "data-pane",
                    clip(
                        self.db_panel(data, cx).track_focus(&self.console.focus),
                        Pane::Data,
                        data,
                        data_fraction,
                    ),
                ))
        }
        let mut center = col().flex_1().h_full().child(middle);
        if let Some(pane) = dock {
            let (id, view) = match pane {
                Pane::Git => ("git-pane", self.log_panel(h, branch_fraction, w, cx)),
                _ if !self.shells.tabs.is_empty() => ("terminal-pane", self.bottom(h, cx)),
                _ => ("terminal-pane", panel().h(px(h)).flex_none()),
            };
            center = center
                .child(gutter(pane, h, dock_fraction, cx))
                .child(appear(cx, id, clip(view, pane, h, dock_fraction)))
        }
        center
    }
}
