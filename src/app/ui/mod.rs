pub(crate) mod appearance;
pub(crate) mod layout;
use layout::{Pane, divider, extent};
pub(crate) mod branches;
mod data;
pub(crate) mod dialogs;
pub(crate) mod docs;
mod file_icons;
mod folders;
use file_icons::file_icon;
pub(crate) use folders::FolderMotion;
pub(crate) mod options;
mod version;
use super::*;
use IdeCommand as A;
use actions::hint;
use gpui_component::{input::Input, tooltip::Tooltip};
use palette::{Token, Token::*, tone};
use std::borrow::Cow;
pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if let Some(svg) = file_icons::asset(path) {
            return Ok(Some(Cow::Borrowed(svg)));
        }
        let body = match path {
            "icons/upload.svg" => {
                r#"<path d="M12 16V3m-6 6 6-6 6 6M3 16v3q0 2 2 2h14q2 0 2-2v-3"/>"#
            }
            "icons/compose.svg" => {
                r#"<path d="M12 4H6a3 3 0 0 0-3 3v11a3 3 0 0 0 3 3h11a3 3 0 0 0 3-3v-6"/><path d="m11 10 8-8 3 3-8 8-4 1z"/>"#
            }
            "icons/agents.svg" => {
                r#"<path d="M6 4h12a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3h-7l-6 4v-4a3 3 0 0 1-2-3V7a3 3 0 0 1 3-3z"/><path d="m8 8 3 3-3 3m5 0h3"/>"#
            }
            "icons/keyboard.svg" => {
                r#"<rect x="2" y="5" width="20" height="14" rx="3"/><path d="M6 9h.2M10 9h.2M14 9h.2M18 9h.2M6 12h.2M10 12h.2M14 12h.2M18 12h.2M9 15h6"/>"#
            }
            "icons/commit.svg" => r#"<circle cx="12" cy="12" r="4"/><path d="M1 12h7m8 0h7"/>"#,
            "icons/refresh.svg" => {
                r#"<path d="M2 12a9 9 0 0 1 16-6l2 3m0-6v6h-6m8 3a9 9 0 0 1-16 6l-2-3m0 6v-6h6"/>"#
            }
            "icons/history.svg" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 6v6l4 2"/>"#,
            "icons/tag.svg" => {
                r#"<path d="M2 13 13 2h9v9L11 22z"/><circle cx="17" cy="7" r="1.5"/>"#
            }
            "icons/db.svg" => {
                r#"<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14a8 3 0 0 0 16 0V5M4 12a8 3 0 0 0 16 0"/>"#
            }
            "icons/branch.svg" => {
                r#"<circle cx="6" cy="5" r="3"/><circle cx="18" cy="8" r="3"/><path d="M6 8v14m0-4c0-6 12 0 12-7"/>"#
            }
            "icons/claude.svg" => {
                r#"<path stroke-width="2.1" d="M12 2v20M2 12h20M5 5l14 14M5 19L19 5M8 3l8 18M3 16l18-8M3 8l18 8M8 21l8-18"/>"#
            }
            "icons/codex.svg" => {
                r#"<path d="M12 3a5 5 0 0 1 8 5 5 5 0 0 1 0 8 5 5 0 0 1-8 5 5 5 0 0 1-8-5 5 5 0 0 1 0-8 5 5 0 0 1 8-5ZM8 10l4-2 4 2v5l-4 2-4-2zM8 10V6l5-3m3 7 4-2m-4 7 4 1m-8 1v4m-4-6-4 1m8-8V3"/>"#
            }
            "icons/target.svg" => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M12 0v7m0 10v7M0 12h7m10 0h7"/>"#
            }
            "icons/review.svg" => r#"<path d="M3 15h15l-5 5m5-5-5-5M21 7H6l5-5M6 7l5 5"/>"#,
            "icons/fold-lines.svg" => r#"<path d="M6 4l6 5 6-5M6 20l6-5 6 5"/>"#,
            "icons/unfold-lines.svg" => r#"<path d="M6 9l6-5 6 5M6 15l6 5 6-5"/>"#,
            "icons/unified.svg" => {
                r#"<rect x="3" y="3" width="18" height="18" rx="3"/><path d="M7 8h10M7 12h10M7 16h6"/>"#
            }
            "icons/restore-pane.svg" => r#"<path d="M9 3v6H3M15 3v6h6M3 15h6v6M21 15h-6v6"/>"#,
            "icons/split.svg" => {
                r#"<rect x="2" y="4" width="20" height="16" rx="2"/><path d="M12 4v16"/>"#
            }
            _ => return gpui_component_assets::Assets.load(path),
        };
        Ok(Some(Cow::Owned(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#).into_bytes())))
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        gpui_component_assets::Assets.list(path)
    }
}
fn row() -> Div {
    div().flex().flex_row().items_center().min_w_0()
}
fn col() -> Div {
    div().flex().flex_col().min_h_0().min_w_0()
}
fn panel() -> Div {
    col()
        .bg(tone(BG))
        .border_1()
        .border_color(tone(LINE))
        .rounded(px(12.))
        .overflow_hidden()
}
fn strip() -> Div {
    row()
        .h(px(42.))
        .px(px(12.))
        .gap(px(5.))
        .flex_none()
        .border_b_1()
        .border_color(tone(LINE))
}
fn keycap(text: impl Into<SharedString>) -> Div {
    dim(text)
        .text_size(px(12.))
        .px(px(5.))
        .rounded(px(5.))
        .border_1()
        .border_color(tone(EDGE))
}
fn motion(cx: &App, ms: u64) -> Duration {
    if cx.global::<Preferences>().reduce_motion {
        Duration::from_nanos(1)
    } else {
        Duration::from_millis(ms)
    }
}
fn appear(cx: &App, id: &'static str, view: Div) -> impl IntoElement {
    view.relative().with_animation(
        id,
        Animation::new(motion(cx, 155)).with_easing(ease_out_quint()),
        |d, t| d.opacity(0.35 + 0.65 * t).top(px((1. - t) * 6.)),
    )
}
fn backdrop() -> Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .justify_center()
        .items_center()
        .occlude()
        .bg(Hsla::from(tone(SCRIM)).opacity(0.54))
}
fn spacer() -> Div {
    div().flex_1()
}
fn dim(s: impl Into<SharedString>) -> Div {
    div().text_color(tone(MUTED)).truncate().child(s.into())
}
fn heading(s: &'static str) -> Div {
    div()
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(s)
}
fn icon(n: &str) -> Svg {
    svg()
        .path(format!("icons/{n}.svg"))
        .size(px(15.))
        .flex_none()
        .text_color(tone(ICON))
}
fn down() -> Svg {
    icon("chevron-down").size(px(13.))
}
fn agent(a: Agent) -> Svg {
    icon(if a == Agent::Claude {
        "claude"
    } else {
        "codex"
    })
}
fn badge(s: String, c: Token, sz: f32) -> Div {
    row()
        .justify_center()
        .flex_none()
        .rounded(px(2.))
        .bg(tone(c))
        .size(px(sz))
        .text_color(tone(ON_ACCENT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(sz * 0.62))
        .child(s)
}
fn keyboard_control(d: Stateful<Div>) -> Stateful<Div> {
    d.tab_index(0)
        .focus(|d| d.visible().border_1().border_color(tone(LINK)))
}
fn click(id: impl Into<ElementId>, action: A, cx: &Cx) -> Stateful<Div> {
    keyboard_control(list_item(id, action, cx))
}
// Arrow-key lists have a single focus stop, independent of their length.
fn list_item(id: impl Into<ElementId>, action: A, cx: &Cx) -> Stateful<Div> {
    row()
        .id(id)
        .rounded(px(7.))
        .cursor_pointer()
        .active(|d| d.bg(tone(SELECTED)).opacity(0.82))
        .hover(|d| d.bg(tone(HOVER)))
        .on_click(cx.listener(move |v, e: &ClickEvent, w, cx| {
            cx.stop_propagation();
            if matches!(e, ClickEvent::Keyboard(_)) {
                v.act(action.clone(), w, cx)
            } else {
                v.pointer_action(action.clone(), w, cx)
            }
        }))
}
fn tool(n: &'static str, tip: &'static str, a: A, cx: &Cx) -> Stateful<Div> {
    let key = hint(&a, cx);
    let title = if key.is_empty() {
        tip.to_owned()
    } else {
        format!("{tip}   {key}")
    };
    click(tip, a, cx)
        .justify_center()
        .size(px(28.))
        .rounded_full()
        .flex_none()
        .child(icon(n))
        .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx))
}
fn button(id: &'static str, label: &'static str, a: A, cx: &Cx) -> Stateful<Div> {
    click(id, a, cx)
        .h(px(29.))
        .bg(tone(RAISED))
        .px(px(10.))
        .gap(px(5.))
        .border_1()
        .border_color(tone(EDGE))
        .child(label)
}
fn code(field: &Field, cx: &App) -> Input {
    Input::new(field)
        .appearance(false)
        .bordered(false)
        .focus_bordered(false)
        .h_full()
        .p_0()
        .text_size(px(13.))
        .line_height(px(22.))
        .font_family(Theme::global(cx).mono_font_family.clone())
}
impl Ide {
    fn history_button(&mut self, back: bool, w: &mut Window, cx: &mut Cx) {
        if self.dialog.is_some()
            || self.options.open
            || self.data.form.is_some()
            || self.picker.mode.is_some()
            || self.vcs.menu.is_some()
        {
            return;
        }
        cx.stop_propagation();
        self.act(if back { A::Back } else { A::Forward }, w, cx);
    }

    fn pointer_action(&mut self, action: A, w: &mut Window, cx: &mut Cx) {
        let picker = matches!(action, A::Pick(_));
        self.act(action, w, cx);
        if picker && !(self.picker.mode == Some(Picker::Branches) && w.mouse_position().y < px(46.))
        {
            self.picker.anchor = Some(w.mouse_position());
        }
    }

    fn toolbar(&self, cx: &Cx) -> Div {
        let title = name(&self.root);
        let drag = || {
            div()
                .flex_1()
                .h_full()
                .on_mouse_down(MouseButton::Left, |_, w, _| w.start_window_move())
        };
        let divider = || div().h(px(16.)).w(px(1.)).bg(tone(LINE)).mx(px(6.));
        let active = |d: Stateful<Div>| d.bg(tone(SELECTED)).rounded(px(8.));
        row()
            .h(px(46.))
            .flex_none()
            .pl(px(84.))
            .pr(px(10.))
            .gap(px(3.))
            .child(
                row()
                    .flex_1()
                    .overflow_hidden()
                    .h_full()
                    .child(
                        click("project", A::Project, cx)
                            .h(px(30.))
                            .px(px(6.))
                            .gap(px(6.))
                            .child(
                                badge(
                                    title.chars().take(2).collect::<String>().to_uppercase(),
                                    AVATAR,
                                    20.,
                                )
                                .rounded_full()
                                .text_size(px(10.)),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(title),
                            )
                            .child(down()),
                    )
                    .when(!self.branch.is_empty(), |d| {
                        d.child(icon("chevron-right").size(px(12.))).child(
                            click("branch", A::Pick(Picker::Branches), cx)
                                .relative()
                                .child({
                                    let cell = self.picker.branches.anchor.clone();
                                    canvas(
                                        move |bounds, _, _| cell.set(bounds.bottom_left()),
                                        |_, _, _, _| {},
                                    )
                                    .absolute()
                                    .inset_0()
                                })
                                .when(self.picker.mode == Some(Picker::Branches), |d| {
                                    d.bg(tone(SELECTED))
                                })
                                .h(px(30.))
                                .gap(px(6.))
                                .px(px(7.))
                                .child(icon("branch"))
                                .child(dim(self.branch.clone()))
                                .child(down()),
                        )
                    })
                    .child(drag()),
            )
            .child(
                tool("agents", "Agent Sessions", A::Panel(Panel::Agents), cx)
                    .when(self.panel == Panel::Agents, active),
            )
            .child(
                tool("folder", "Project", A::Panel(Panel::Files), cx)
                    .when(self.panel == Panel::Files, active),
            )
            .child(
                tool("commit", "Commit", A::Panel(Panel::Commit), cx)
                    .when(self.panel == Panel::Commit, active),
            )
            .child(divider())
            .child(
                tool("review", "Review Code", A::Review, cx)
                    .when(self.page == Page::Review, active),
            )
            .child(
                tool(
                    "split",
                    "Split Editor and Session",
                    A::Sessions(SessionAction::Split),
                    cx,
                )
                .when(self.split_visible(), active),
            )
            .child(divider())
            .child(
                tool("branch", "Git Log", A::Git(GitAction::Toggle), cx)
                    .when(self.vcs.visible, active),
            )
            .child(
                tool(
                    "square-terminal",
                    "Terminal",
                    A::Terminal(ShellAction::Toggle),
                    cx,
                )
                .when(self.shells.visible, active),
            )
            .child(tool("db", "Database", A::Db, cx).when(self.console.visible, active))
            .child(
                row()
                    .flex_1()
                    .h_full()
                    .justify_end()
                    .gap(px(3.))
                    .child(drag())
                    .when(self.zoom.is_some(), |d| {
                        d.child(
                            tool("restore-pane", "Restore Panes", A::Maximize, cx)
                                .text_color(tone(LINK)),
                        )
                    })
                    .child(tool("search", "Go to File", A::Pick(Picker::Files), cx))
                    .child(tool(
                        "ellipsis",
                        "Find Action",
                        A::Pick(Picker::Actions),
                        cx,
                    ))
                    .child(tool("settings", "Settings", A::Preferences, cx))
                    .child(divider())
                    .child(
                        tool(
                            "compose",
                            "New Session",
                            A::Sessions(SessionAction::New(self.settings.agent)),
                            cx,
                        )
                        .bg(tone(RAISED))
                        .border_1()
                        .border_color(tone(EDGE)),
                    )
                    .child(
                        tool("chevron-down", "Choose agent", A::Pick(Picker::Agents), cx)
                            .w(px(20.)),
                    ),
            )
    }
    fn page_header(&self, cx: &Cx) -> Div {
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
                        .when(self.editor.buffers[p].dirty, |d| {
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
                .child(tool("target", "Reveal in Project", A::Reveal, cx))
                .child(tool("close", "Close Editor", A::Close, cx)),
            _ => bar
                .child(icon("folder"))
                .child(dim(name(&self.root)))
                .child(icon("chevron-right").size(px(12.)))
                .child(heading("Workspace"))
                .child(spacer())
                .child(tool("history", "Recent Files", A::Pick(Picker::Recent), cx)),
        }
    }
    fn home(&self, cx: &Cx) -> Div {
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
    fn project_panel(&self, w: &Window, cx: &Cx) -> Div {
        let header = strip()
            .child(heading("Project"))
            .child(spacer())
            .child(tool("target", "Select Opened File", A::Reveal, cx))
            .child(tool("chevrons-up-down", "Collapse All", A::Collapse, cx))
            .child(tool("plus", "New File", A::Pick(Picker::NewFile), cx))
            .child(tool(
                "panel-left-close",
                "Hide Project",
                A::Panel(Panel::Files),
                cx,
            ));
        let mut list = col()
            .id("files")
            .py(px(8.))
            .track_focus(&self.files.focus)
            .track_scroll(&self.files.scroll)
            .flex_1()
            .overflow_y_scroll();
        let motion = self.files.motion.as_ref();
        let tree = motion
            .and_then(|m| m.outgoing.as_ref())
            .unwrap_or(&self.files.entries);
        let fraction = motion.map_or(1., |m| m.fraction(Instant::now()));
        let mut child = 0;
        for (i, (p, depth, folder)) in tree.iter().enumerate() {
            let visible = if let Some(m) = motion.filter(|m| m.affects(p, *depth)) {
                let amount = m.visible(child, fraction);
                child += 1;
                if amount <= 0. {
                    continue;
                }
                amount
            } else {
                1.
            };
            let open = if motion.is_some_and(|m| m.rotating(p, *depth, tree.get(i + 1))) {
                fraction
            } else if self.files.dirs.contains(p) {
                1.
            } else {
                0.
            };
            let excluded = project::excluded(p);
            let selected = matches!(&self.page,Page::File(path) if path==p);
            let color = if excluded { MUTED } else { INK };
            let action = if *folder {
                A::Toggle(p.clone())
            } else {
                A::Open(p.clone(), None)
            };
            let item = list_item(("file", i), action, cx)
                .h(px(29.))
                .flex_none()
                .mx(px(7.))
                .pl(px(4. + *depth as f32 * 15.))
                .gap(px(6.))
                .text_color(tone(color))
                .when(selected, |d| d.bg(tone(HOVER)))
                .when(
                    self.files.focus.is_focused(w)
                        && self
                            .files
                            .entries
                            .get(self.files.index)
                            .is_some_and(|e| e.0 == *p),
                    |d| d.bg(tone(SELECTED)),
                )
                .when(*depth == 0, |d| d.font_weight(FontWeight::SEMIBOLD))
                .child(
                    row()
                        .size(px(15.))
                        .justify_center()
                        .flex_none()
                        .when(*folder, |d| {
                            d.child(icon("chevron-right").size(px(13.)).with_transformation(
                                Transformation::rotate(radians(std::f32::consts::FRAC_PI_2 * open)),
                            ))
                        }),
                )
                .child(if *folder {
                    row()
                        .size(px(16.))
                        .flex_none()
                        .child(icon("folder").text_color(tone(if excluded { color } else { ICON })))
                } else {
                    file_icon(p)
                })
                .child(div().truncate().child(name(p)));
            list = if visible < 1. {
                list.child(
                    col()
                        .relative()
                        .flex_none()
                        .h(px(visible * 29.))
                        .overflow_hidden()
                        .opacity(visible)
                        .child(item)
                        .child(div().absolute().inset_0().occlude()),
                )
            } else {
                list.child(item)
            }
        }
        panel().h_full().child(header).child(list)
    }
    fn agent_panel(&self, cx: &Cx) -> Div {
        let top = strip()
            .id(("sessions-strip", self.picker.mode.is_some() as usize))
            .child(heading("Sessions"))
            .child(spacer())
            .child(tool(
                "search",
                "Search Sessions",
                A::Pick(Picker::Sessions),
                cx,
            ))
            .child(tool("compose", "Choose Agent", A::Pick(Picker::Agents), cx))
            .child(tool(
                "panel-left-close",
                "Hide Sessions",
                A::Panel(Panel::Agents),
                cx,
            ));
        let bar = row()
            .h(px(46.))
            .px(px(10.))
            .gap(px(4.))
            .flex_none()
            .children([("Recent", false), ("Archived", true)].map(|(label, on)| {
                let selected = on == self.sessions.show_archived;
                row()
                    .id(label)
                    .px(px(11.))
                    .h(px(27.))
                    .rounded_full()
                    .bg(tone(if selected { SELECTED } else { RAISED }))
                    .text_size(px(12.))
                    .text_color(tone(if selected { INK } else { MUTED }))
                    .border_1()
                    .border_color(tone(LINE))
                    .when(!selected, |d| {
                        keyboard_control(d)
                            .cursor_pointer()
                            .hover(|d| d.bg(tone(HOVER)))
                            .on_click(cx.listener(|v, _, w, cx| {
                                v.act(A::Sessions(SessionAction::ToggleArchived), w, cx)
                            }))
                    })
                    .child(label)
            }));
        let mut list = col().id("chats").flex_1().px(px(7.)).overflow_y_scroll();
        let mut count = 0;
        for (i, chat) in self.sessions.chats.iter().enumerate() {
            let id = &chat.info.id;
            if self.settings.archived.contains(id) != self.sessions.show_archived {
                continue;
            }
            count += 1;
            let selected = self.sessions.last_agent.as_ref() == Some(id);
            let live = chat.terminal.as_ref().is_some_and(|t| !t.read(cx).ended());
            let menu = A::Pick(Picker::Session(id.clone()));
            list = list.child(
                click(
                    ("chat", i),
                    A::Sessions(SessionAction::Open(id.clone())),
                    cx,
                )
                .group("chat")
                .flex_none()
                .h(px(32.))
                .gap(px(8.))
                .pl(px(9.))
                .pr(px(4.))
                .when(selected, |d| d.bg(tone(HOVER)))
                .child(agent(chat.info.agent).when(live, |d| d.text_color(tone(SUCCESS))))
                .when(self.settings.pins.contains(id), |d| {
                    d.child(icon("star").size(px(12.)).text_color(tone(WARNING)))
                })
                .child(div().flex_1().truncate().child(self.title(id)))
                .child(
                    dim(utils::age(chat.info.time))
                        .text_size(px(12.))
                        .group_hover("chat", |d| d.invisible()),
                )
                .child(
                    click(("options", i), menu.clone(), cx)
                        .absolute()
                        .right(px(1.))
                        .h(px(22.))
                        .w(px(24.))
                        .justify_center()
                        .invisible()
                        .group_hover("chat", |d| d.visible())
                        .child(icon("ellipsis")),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |v, _, w, cx| v.pointer_action(menu.clone(), w, cx)),
                ),
            );
        }
        if count == 0 {
            list = list.child(
                div()
                    .text_color(tone(MUTED))
                    .child(if self.sessions.show_archived {
                        "No archived sessions"
                    } else {
                        "No sessions yet"
                    })
                    .text_center()
                    .mt(px(20.)),
            )
        }
        panel().h_full().child(top).child(bar).child(list)
    }
    fn console(&self, top: f32, cx: &Cx) -> Div {
        let h = extent(self.settings.query_height, top * 0.35, 72., top - 168.);
        let widths: Vec<f32> = self
            .console
            .grid
            .columns
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let longest = self
                    .console
                    .grid
                    .rows
                    .iter()
                    .filter_map(|row| row.get(i))
                    .take(80)
                    .map(|s| s.chars().take(40).count())
                    .max()
                    .unwrap_or_default();
                (longest.max(name.chars().count()) as f32 * 7.8 + 24.).clamp(54., 320.)
            })
            .collect();
        let width = widths.iter().sum::<f32>();
        let cell = |(i, text): (usize, String)| {
            div()
                .w(px(widths.get(i).copied().unwrap_or(100.)))
                .flex_none()
                .truncate()
                .px(px(10.))
                .border_r_1()
                .border_color(tone(LINE))
                .child(text)
        };
        let mut table = col().id("results").flex_1().overflow_scroll();
        if !widths.is_empty() {
            table = table.child(
                row()
                    .h(px(32.))
                    .w(px(width))
                    .min_w_full()
                    .bg(tone(RAISED))
                    .flex_none()
                    .font_weight(FontWeight::MEDIUM)
                    .children(
                        self.console
                            .grid
                            .columns
                            .iter()
                            .cloned()
                            .enumerate()
                            .map(cell),
                    ),
            );
        } else if self.console.grid.message.is_empty() {
            table = table.child(
                row()
                    .p(px(16.))
                    .gap(px(7.))
                    .child(icon("frame"))
                    .child(dim("Run a query or select a table to preview rows.")),
            );
        } else {
            table = table.child(
                div()
                    .whitespace_normal()
                    .p(px(14.))
                    .text_color(tone(MUTED))
                    .child(self.console.grid.message.clone()),
            );
        }
        for (i, values) in self.console.grid.rows.iter().enumerate() {
            let copy = values.join("\t");
            table = table.child(
                row()
                    .id(("result", i))
                    .h(px(29.))
                    .font_family(Theme::global(cx).mono_font_family.clone())
                    .text_size(px(12.))
                    .flex_none()
                    .w(px(width))
                    .min_w_full()
                    .when(i % 2 == 0, |d| d.bg(tone(RAISED)))
                    .hover(|d| d.bg(tone(SELECTED)))
                    .children(values.iter().cloned().enumerate().map(cell))
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()))
                    })
                    .tooltip(|w, cx| Tooltip::new("Copy row").build(w, cx)),
            );
        }
        panel()
            .flex_1()
            .child(
                row()
                    .px(px(10.))
                    .gap(px(8.))
                    .h(px(42.))
                    .flex_none()
                    .border_b_1()
                    .border_color(tone(LINE))
                    .child(icon("db"))
                    .child(
                        div().truncate().flex_1().child(
                            self.source()
                                .map(|s| s.name.clone())
                                .or_else(|| self.console.db.as_deref().map(name))
                                .unwrap_or_default(),
                        ),
                    )
                    .child(
                        button(
                            "writes",
                            if self.console.writes {
                                "Writes enabled"
                            } else {
                                "Read-only"
                            },
                            A::Sql(DatabaseAction::ToggleWrites),
                            cx,
                        )
                        .when(self.console.writes, |d| d.text_color(tone(WARNING))),
                    )
                    .child(
                        button("query", "Run", A::Sql(DatabaseAction::Query), cx)
                            .child(hint(&A::Sql(DatabaseAction::Query), cx))
                            .bg(tone(ACCENT))
                            .text_color(tone(ON_ACCENT)),
                    ),
            )
            .child(
                div()
                    .h(px(h))
                    .pt(px(6.))
                    .flex_none()
                    .bg(tone(EDITOR))
                    .child(code(&self.console.sql, cx)),
            )
            .child(divider(Pane::Query, h, cx))
            .child(
                row()
                    .h(px(30.))
                    .border_y_1()
                    .border_color(tone(LINE))
                    .px(px(12.))
                    .gap(px(12.))
                    .child(heading("Results"))
                    .when(!widths.is_empty(), |d| {
                        d.child(dim(self.console.grid.message.clone()))
                    }),
            )
            .child(table)
    }
    fn session_page(&self, id: &str, cx: &Cx) -> Div {
        let top = strip()
            .id(("session-strip", self.picker.mode.is_some() as usize))
            .child(agent(self.settings.agent))
            .child(div().truncate().flex_1().child(self.title(id)))
            .when(
                self.sessions.split && matches!(self.page, Page::File(_)),
                |d| {
                    d.child(tool(
                        "plus",
                        "Attach current file and line",
                        A::Sessions(SessionAction::Attach),
                        cx,
                    ))
                },
            )
            .when(self.page != Page::Review, |d| {
                d.child(tool("review", "Review changes", A::Review, cx))
            })
            .when(self.split_visible(), |d| {
                d.child(tool(
                    "panel-right-close",
                    "Hide session",
                    A::Sessions(SessionAction::Split),
                    cx,
                ))
            })
            .child(tool(
                "ellipsis",
                "Manage session",
                A::Pick(Picker::Session(id.into())),
                cx,
            ));
        let term = self.terminal(id);
        panel()
            .h_full()
            .child(top)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .bg(tone(TERM_BG))
                    .p(px(10.))
                    .children(term.cloned()),
            )
            .when(term.is_none_or(|t| t.read(cx).ended()), |d| {
                d.child(
                    row()
                        .p(px(10.))
                        .gap(px(9.))
                        .child(dim("Session ended"))
                        .child(button(
                            "resume",
                            "Reopen",
                            A::Sessions(SessionAction::Open(id.into())),
                            cx,
                        )),
                )
            })
    }
    fn workspace(&self, top: f32, cx: &Cx) -> Div {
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
    fn bottom(&self, height: f32, cx: &Cx) -> Div {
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
    fn overlay(&self, mode: &Picker, w: &Window, cx: &Cx) -> Div {
        let title = match mode {
            Picker::Files => "Search Everywhere",
            Picker::Recent => "Recent Files",
            Picker::Line => "Go to Line or Column",
            Picker::NewFile => "New File · path from project root",
            Picker::Text => "Find in Files",
            Picker::Usages => "Find Usages",
            Picker::Sessions => "Search Sessions",
            Picker::Agents => "New Session",
            Picker::Name(_) => "Rename Session",
            Picker::Actions => "Find Action",
            Picker::Session(_) => "Manage Session",
            Picker::Branches
            | Picker::NewBranch
            | Picker::BranchActions(_)
            | Picker::WorkingFiles(_)
            | Picker::BranchPrompt(_) => return self.branch_overlay(mode, w, cx),
            Picker::GitRevision(_) => "Commit Actions",
            Picker::Sources => "Create Data Source",
            Picker::Messages => "Commit Message History",
            Picker::GitFilter(label) => label,
            Picker::Conflict(_) => "Couldn’t save file",
        };
        let choices = self.choices(cx);
        let rows = ((f32::from(w.viewport_size().height) * 0.58 / 33.) as usize).clamp(1, 16);
        let compact = matches!(
            mode,
            Picker::Agents | Picker::Session(_) | Picker::Sources | Picker::GitRevision(_)
        );
        let long = choices.len() > rows;
        let popup = col()
            .w(px(if compact { 284. } else { 590. }))
            .rounded(px(12.))
            .bg(tone(MENU))
            .border_1()
            .border_color(tone(EDGE))
            .shadow_lg()
            .overflow_hidden()
            .when(!compact, |d| {
                d.child(
                    row()
                        .px(px(13.))
                        .h(px(40.))
                        .child(heading(title))
                        .child(spacer())
                        .child(keycap("esc")),
                )
            })
            .child(
                row()
                    .px(px(12.))
                    .gap(px(8.))
                    .h(px(38.))
                    .border_b_1()
                    .border_color(tone(EDGE))
                    .when(!compact, |d| d.bg(tone(RAISED)))
                    .child(icon("search"))
                    .child(
                        div().flex_1().child(
                            Input::new(&self.picker.filter)
                                .appearance(false)
                                .bordered(false)
                                .text_size(px(14.)),
                        ),
                    ),
            )
            .when(!self.status.is_empty(), |d| {
                d.child(dim(self.status.clone()).p(px(8.)))
            });
        let mut results = col()
            .id("picker-list")
            .track_scroll(&self.picker.results_scroll)
            .overflow_y_scroll()
            .max_h(px(rows as f32 * 33.))
            .mt(px(5.));
        if choices.is_empty()
            && !matches!(
                mode,
                Picker::NewFile | Picker::Line | Picker::Name(_) | Picker::Text
            )
        {
            results = results.child(dim("No matches").p(px(12.)));
        }
        for (i, (label, hint, a)) in choices.into_iter().enumerate() {
            results = results.child(
                list_item(("choice", i), a.clone(), cx)
                    .h(px(33.))
                    .flex_none()
                    .mx(px(5.))
                    .when(long, |d| d.mr(px(13.)))
                    .gap(px(8.))
                    .px(px(10.))
                    .when(i == self.picker.selected, |d| d.bg(tone(SELECTED)))
                    .on_mouse_move(cx.listener(move |v, _, _, cx| {
                        if v.picker.selected != i {
                            v.picker.selected = i;
                            cx.notify();
                        }
                    }))
                    .map(|d| match a {
                        A::Open(p, _) | A::Usage(p, _) => d.child(file_icon(&p)),
                        A::Sessions(SessionAction::New(provider)) => d.child(agent(provider)),
                        A::Data(SourceAction::Form(sources::Kind::S3, _)) => d.child(icon("inbox")),
                        A::Data(_)
                        | A::Sql(DatabaseAction::Connect)
                        | A::Sql(DatabaseAction::Create) => d.child(icon("db")),
                        A::Preferences => d.child(icon("settings")),
                        A::Pick(Picker::Agents) => d.child(icon("compose")),
                        A::Panel(Panel::Agents) | A::Sessions(SessionAction::Open(_)) => {
                            d.child(icon("agents"))
                        }
                        A::Panel(Panel::Files) | A::Project => d.child(icon("folder")),
                        A::Panel(Panel::Commit) => d.child(icon("commit")),
                        A::Pick(Picker::Recent) => d.child(icon("history")),
                        A::Pick(Picker::NewFile) => d.child(icon("plus")),
                        A::Db | A::Pick(Picker::Sources) => d.child(icon("db")),
                        A::Review => d.child(icon("review")),
                        A::Sessions(SessionAction::Split) => d.child(icon("split")),
                        A::Terminal(ShellAction::Toggle) | A::Terminal(ShellAction::New) => {
                            d.child(icon("square-terminal"))
                        }
                        A::Refresh => d.child(icon("refresh")),
                        A::Pick(Picker::Branches) | A::Git(_) => d.child(icon("branch")),
                        A::Find | A::Pick(_) => d.child(icon("search")),
                        A::Sessions(SessionAction::Pin(_)) => d.child(icon("star")),
                        A::Sessions(SessionAction::Archive(_)) => d.child(icon("inbox")),
                        A::Sessions(SessionAction::Stop(_)) => d.child(icon("circle-x")),
                        _ => d.child(icon("chevron-right").size(px(13.))),
                    })
                    .child(div().flex_1().truncate().child(label))
                    .child(dim(hint).text_size(px(12.)).max_w(relative(0.48))),
            )
        }
        let popup = popup
            .child(col().relative().child(results).when(long, |d| {
                use gpui_component::scroll::{Scrollbar, ScrollbarShow};
                d.child(
                    Scrollbar::vertical(&self.picker.results_scroll)
                        .scrollbar_show(ScrollbarShow::Always),
                )
            }))
            .pb(px(6.))
            .on_mouse_down_out(cx.listener(|v, _, w, cx| {
                v.picker.mode = None;
                v.focus_page(w, cx);
                cx.notify()
            }));
        if compact && let Some(mut pos) = self.picker.anchor {
            pos.y += px(14.);
            return div().absolute().inset_0().occlude().child(
                anchored()
                    .position(pos)
                    .snap_to_window_with_margin(px(8.))
                    .child(appear(cx, "context-picker", popup)),
            );
        }
        backdrop()
            .items_start()
            .pt(px(70.))
            .child(appear(cx, "picker", popup))
    }
}
impl Render for Ide {
    fn render(&mut self, w: &mut Window, cx: &mut Cx) -> impl IntoElement {
        self.tick_folders(w, cx);
        if self.status.is_empty() {
            self.status_since = None;
        } else if self
            .status_since
            .as_ref()
            .is_none_or(|(msg, _)| msg != &self.status)
        {
            self.status_since = Some((self.status.clone(), Instant::now()));
        }
        let center = self.panes(w, cx);
        let docs = self.editor.docs.view(w, cx);
        col()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .text_color(tone(INK))
            .text_size(px(13.))
            .line_height(px(18.))
            .bg(tone(FRAME))
            .whitespace_nowrap()
            .on_action(cx.listener(Self::menu))
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|v, _, w, cx| v.history_button(true, w, cx)),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                cx.listener(|v, _, w, cx| v.history_button(false, w, cx)),
            )
            .on_modifiers_changed(cx.listener(Self::modifiers))
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, _, cx| {
                if e.modifiers.platform {
                    v.editor.docs.dismiss(cx);
                } else {
                    v.editor.docs.moved(e.position, cx);
                }
                if !e.dragging() {
                    v.drag = None;
                    return;
                }
                let Some(drag) = &v.drag else { return };
                drag.resize(e.position, &mut v.settings);
                cx.notify()
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, _, _, _| {
                    if v.drag.take().is_some() {
                        v.persist()
                    }
                }),
            )
            // Invalidate pending hover tooltips when an overlay takes the pointer.
            .child(self.toolbar(cx).track_focus(&self.toolbar_focus).id((
                "toolbar",
                (self.picker.mode.is_some()
                    || self.options.open
                    || self.data.form.is_some()
                    || self.dialog.is_some()) as usize,
            )))
            .child(row().flex_1().min_h_0().px(px(7.)).pb(px(7.)).child(center))
            .when(
                self.ready && !self.status.is_empty() && self.picker.mode.is_none(),
                |d| {
                    d.child(
                        row()
                            .id("status")
                            .absolute()
                            .right(px(19.))
                            .bottom(px(19.))
                            .max_w(relative(0.65))
                            .px(px(12.))
                            .py(px(8.))
                            .gap(px(10.))
                            .bg(tone(MENU))
                            .rounded(px(9.))
                            .border_1()
                            .border_color(tone(EDGE))
                            .shadow_lg()
                            .occlude()
                            .child(div().truncate().child(self.status.clone()))
                            .child(icon("close").size(px(13.)))
                            .cursor_pointer()
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.status.clear();
                                cx.notify()
                            }))
                            .tooltip({
                                let message = self.status.clone();
                                move |w, cx| Tooltip::new(message.clone()).build(w, cx)
                            }),
                    )
                },
            )
            .children(docs)
            .when_some(self.data.form.as_ref(), |d, f| {
                d.child(self.source_form(f, cx))
            })
            .when_some(self.vcs.menu, |d, p| d.child(self.git_menu(p, w, cx)))
            .when_some(self.picker.mode.as_ref(), |d, m| {
                d.child(self.overlay(m, w, cx))
            })
            .when(self.options.open, |d| d.child(self.options_view(w, cx)))
            .when_some(self.dialog.as_ref(), |d, dialog| {
                d.child(self.dialog_view(dialog, cx))
            })
    }
}
