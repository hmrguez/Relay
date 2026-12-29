use super::*;
impl Ide {
    pub(in crate::app::ui) fn page_header(&self, width: f32, w: &Window, cx: &Cx) -> Div {
        let compact = width < 420.;
        let bar = strip()
            .pl(px(8.))
            .child(
                tool("arrow-left", "Back", A::Back, cx)
                    .when(self.history.is_empty(), |d| d.opacity(0.4)),
            )
            .child(
                tool("arrow-right", "Forward", A::Forward, cx)
                    .when(self.forward.is_empty(), |d| d.opacity(0.4)),
            );
        match &self.page {
            Page::File(p) => bar
                .child(
                    click("current", A::Pick(Picker::Recent), cx)
                        .gap(px(7.))
                        .px(px(6.))
                        .h(px(28.))
                        .child(file_icon(p))
                        .w(px((label_width(&name(p), w)
                            + 58.
                            + if self.editor.buffers.get(p).is_some_and(|b| b.dirty()) {
                                13.
                            } else {
                                0.
                            })
                        .min(360.)))
                        .child(fitted(name(p), true))
                        .map(|d| self.full_label(d, p.display().to_string()))
                        .when(self.editor.buffers.get(p).is_some_and(|b| b.dirty()), |d| {
                            d.child(div().rounded_full().size(px(6.)).bg(tone(LINK)))
                        })
                        .child(down()),
                )
                .child(spacer())
                .when(compact, |d| {
                    d.child(tool(
                        "ellipsis",
                        "Editor Actions",
                        A::Pick(Picker::FileActions),
                        cx,
                    ))
                })
                .when(!compact, |bar| {
                    bar.when_some(
                        self.editor
                            .raw_buffer(p)
                            .and_then(|b| b.input.read(cx).diagnostics().map(|d| d.len()))
                            .filter(|n| {
                                *n > 0 && cx.global::<Preferences>().behavior.diagnostic_count
                            }),
                        |d, n| {
                            d.child(
                                div()
                                    .mr(px(8.))
                                    .text_size(px(12.))
                                    .text_color(tone(DANGER))
                                    .child(format!(
                                        "{n} diagnostic{}",
                                        if n == 1 { "" } else { "s" }
                                    )),
                            )
                        },
                    )
                    .when(
                        PreviewKind::for_path(p).is_some_and(PreviewKind::editable),
                        |d| d.child(self.preview_toggle(cx)),
                    )
                    .when_some(self.wrap_enabled(cx), |d, on| d.child(wrap_tool(on, cx)))
                    .child(tool(
                        "target",
                        "Reveal in Project",
                        A::Explorer(ExplorerAction::Reveal),
                        cx,
                    ))
                    .child(tool(
                        "close",
                        "Close Editor",
                        A::Editor(EditorAction::Close),
                        cx,
                    ))
                }),
            _ => bar
                .child(folder_icon(&self.root))
                .child(dim(name(&self.root)))
                .child(icon("chevron-right").size(px(12.)))
                .child(heading("Workspace"))
                .child(spacer())
                .child(tool(
                    "history",
                    "Recent Files, Sessions, and Tables",
                    A::Pick(Picker::Recent),
                    cx,
                )),
        }
    }
    pub(in crate::app::ui) fn home(&self, width: f32, w: &Window, cx: &Cx) -> Div {
        let mut actions = col()
            .w(px(300.))
            .max_w(relative(0.95))
            .gap(px(3.))
            .child(
                row()
                    .justify_center()
                    .mb(px(8.))
                    .child(icon("agents").size(px(44.))),
            )
            .child(
                div()
                    .text_center()
                    .text_size(px(20.))
                    .line_height(px(28.))
                    .font_weight(FontWeight::MEDIUM)
                    .truncate()
                    .child(name(&self.root))
                    .mb(px(15.)),
            );
        for (n, label, a) in [
            (
                "compose",
                "New session",
                A::new_session(cx.global::<Preferences>()),
            ),
            ("review", "Review changes", A::Review),
            ("find-file", "Go to file", A::Pick(Picker::Files)),
            ("folder-open", "Open project", A::Project),
        ] {
            let key = self.shortcut_hint(&a, cx);
            actions = actions.child(
                click(label, a, cx)
                    .h(px(36.))
                    .gap(px(10.))
                    .px(px(12.))
                    .when(n == "compose", |d| {
                        d.bg(tone(RAISED)).border_1().border_color(tone(EDGE))
                    })
                    .child(icon(n))
                    .child(label)
                    .child(spacer())
                    .when(
                        cx.global::<Preferences>().behavior.home_keys && !key.is_empty(),
                        |d| d.child(keycap(key)),
                    ),
            );
        }
        panel()
            .flex_1()
            .child(self.page_header(width, w, cx))
            .child(
                col()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .child(appear(cx, "home", actions)),
            )
    }
    pub(in crate::app::ui) fn workspace(
        &mut self,
        top: f32,
        width: f32,
        w: &Window,
        cx: &Cx,
    ) -> Div {
        if self.page == Page::Review {
            self.vcs.fit_review(top, width, w, cx);
        }
        match &self.page {
            Page::Empty if !self.ready => panel()
                .flex_1()
                .justify_center()
                .items_center()
                .gap(px(14.))
                .child(dim(self.status.clone()))
                .child(button("choose-folder", "Open Project…", A::Project, cx)),
            Page::Empty => self.home(width, w, cx),
            Page::File(p) => panel()
                .flex_1()
                .h_full()
                .child(self.page_header(width, w, cx))
                .child(self.file_view(p, width, cx)),
            Page::DataSource => {
                if let Some(bucket) = self.bucket() {
                    self.objects(bucket, cx)
                } else {
                    self.console(top, width, cx)
                }
            }
            Page::Agent(id) => self.session_page(id, top, cx).flex_1(),
            Page::Review => self.diff_view(cx),
        }
    }
    pub(in crate::app::ui) fn bottom(&self, height: f32, cx: &Cx) -> Div {
        let header = self.terminal_header(cx);
        let tab = &self.shells.tabs[self.shells.selected];
        let t = tab.term.clone();
        let pane = panel()
            .track_focus(&self.shells.focus)
            .h(px(height))
            .flex_none()
            .child(header);
        if let Some(results) = tab.test_results(cx)
            && !results.raw
        {
            return pane.child(self.test_panel(results, cx).track_focus(&t.read(cx).focus));
        }
        pane.child(
            div()
                .flex_1()
                .min_h_0()
                .bg(tone(TERM_BG))
                .px(px(10.))
                .py(px(5.))
                .child(t),
        )
    }
}
