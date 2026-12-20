use super::*;
impl Ide {
    pub(in crate::app::ui) fn page_header(&self, cx: &Cx) -> Div {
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
                        .child(div().truncate().child(name(p)))
                        .when(self.editor.buffers[p].dirty(), |d| {
                            d.child(div().rounded_full().size(px(6.)).bg(tone(LINK)))
                        })
                        .child(down()),
                )
                .child(spacer())
                .when_some(
                    self.editor.buffers[p]
                        .input
                        .read(cx)
                        .diagnostics()
                        .map(|d| d.len())
                        .filter(|n| *n > 0),
                    |d, n| {
                        d.child(
                            div()
                                .mr(px(8.))
                                .text_size(px(12.))
                                .text_color(tone(DANGER))
                                .child(format!("{n} diagnostic{}", if n == 1 { "" } else { "s" })),
                        )
                    },
                )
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
                )),
            _ => bar
                .child(icon("folder"))
                .child(dim(name(&self.root)))
                .child(icon("chevron-right").size(px(12.)))
                .child(heading("Workspace"))
                .child(spacer())
                .child(tool("history", "Recent Files", A::Pick(Picker::Recent), cx)),
        }
    }
    pub(in crate::app::ui) fn home(&self, cx: &Cx) -> Div {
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
            ("compose", "New session", A::Pick(Picker::Agents)),
            ("review", "Review changes", A::Review),
            ("search", "Go to file", A::Pick(Picker::Files)),
            ("folder-open", "Open project", A::Project),
        ] {
            let key = hint(&a, cx);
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
                    .when(!key.is_empty(), |d| d.child(keycap(key))),
            );
        }
        panel().flex_1().child(self.page_header(cx)).child(
            col()
                .flex_1()
                .items_center()
                .justify_center()
                .child(appear(cx, "home", actions)),
        )
    }
    pub(in crate::app::ui) fn workspace(&self, top: f32, cx: &Cx) -> Div {
        match &self.page {
            Page::Empty if !self.ready => panel()
                .flex_1()
                .justify_center()
                .items_center()
                .gap(px(14.))
                .child(dim(self.status.clone()))
                .child(button("choose-folder", "Open Project…", A::Project, cx)),
            Page::Empty => self.home(cx),
            Page::File(p) => panel().flex_1().h_full().child(self.page_header(cx)).child(
                div()
                    .flex_1()
                    .min_h_0()
                    .size_full()
                    .pt(px(8.))
                    .pl(px(4.))
                    .bg(tone(EDITOR))
                    .child(code(&self.editor.buffers[p].input, cx).text_color(tone(CODE)))
                    .on_scroll_wheel(cx.listener(|v, _, _, cx| {
                        v.editor.docs.dismiss(cx);
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|v, e: &MouseDownEvent, w, cx| {
                            v.act(A::Git(GitAction::Menu(Some(e.position))), w, cx)
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|v, e: &MouseUpEvent, w, cx| {
                            if e.modifiers.platform {
                                v.definition(w, cx)
                            }
                        }),
                    ),
            ),
            Page::DataSource => {
                if let Some(bucket) = self.bucket() {
                    self.objects(bucket, cx)
                } else {
                    self.console(top, cx)
                }
            }
            Page::Agent(id) => self.session_page(id, cx).flex_1(),
            Page::Review => self.diff_view(cx),
        }
    }
    pub(in crate::app::ui) fn bottom(&self, height: f32, cx: &Cx) -> Div {
        let mut header = strip()
            .child(icon("square-terminal"))
            .child(heading("Terminal").mr(px(8.)));
        for (i, _) in self.shells.tabs.iter().enumerate() {
            header = header.child(
                click(("shell", i), A::Terminal(ShellAction::Select(i)), cx)
                    .h(px(24.))
                    .gap(px(6.))
                    .pl(px(9.))
                    .pr(px(4.))
                    .text_size(px(12.))
                    .when(i == self.shells.selected, |d| {
                        d.bg(tone(HOVER)).rounded_full()
                    })
                    .child(if i == 0 {
                        "Local".into()
                    } else {
                        format!("Local {}", i + 1)
                    })
                    .child(
                        click(("close-shell", i), A::Terminal(ShellAction::Close(i)), cx)
                            .size(px(15.))
                            .child(icon("close").size(px(13.)).text_color(tone(MUTED))),
                    ),
            )
        }
        header = header
            .child(tool(
                "plus",
                "New Terminal",
                A::Terminal(ShellAction::New),
                cx,
            ))
            .child(spacer())
            .child(tool(
                "minus",
                "Hide Terminal",
                A::Terminal(ShellAction::Toggle),
                cx,
            ));
        let t = self.shells.tabs[self.shells.selected].clone();
        panel()
            .track_focus(&self.shells.focus)
            .h(px(height))
            .flex_none()
            .child(header)
            .when(t.read(cx).ended(), |d| d.child(dim("Process exited")))
            .child(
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
