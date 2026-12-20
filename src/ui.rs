mod data;
mod version;
use super::*;
use CommandId as A;
use gpui_component::{input::Input, tooltip::Tooltip};
use std::borrow::Cow;
const BG: u32 = 0x191a1c;
const FRAME: u32 = 0x25272a;
const LINE: u32 = 0x2b2d30;
const HOVER: u32 = 0x34363b;
const BLUE: u32 = 0x2e436e;
const INK: u32 = 0xd4d6db;
const MUTED: u32 = 0x858991;
const ICON: u32 = 0xbcbec4;
pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let body = match path {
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
            "icons/agents.svg" => {
                r#"<rect x="7" y="3" width="13" height="4" rx="1"/><rect x="4" y="10" width="13" height="4" rx="1"/><rect x="7" y="17" width="13" height="4" rx="1"/>"#
            }
            "icons/claude.svg" => {
                r#"<path stroke-width="2.1" d="M12 2v20M2 12h20M5 5l14 14M5 19L19 5M8 3l8 18M3 16l18-8M3 8l18 8M8 21l8-18"/>"#
            }
            "icons/codex.svg" => {
                r#"<path d="M12 3a5 5 0 0 1 8 5 5 5 0 0 1 0 8 5 5 0 0 1-8 5 5 5 0 0 1-8-5 5 5 0 0 1 0-8 5 5 0 0 1 8-5ZM8 10l4-2 4 2v5l-4 2-4-2zM8 10V6l5-3m3 7 4-2m-4 7 4 1m-8 1v4m-4-6-4 1m8-8V3"/>"#
            }
            "icons/react.svg" => {
                r#"<ellipse cx="12" cy="12" rx="11" ry="4"/><ellipse cx="12" cy="12" rx="11" ry="4" transform="rotate(60 12 12)"/><ellipse cx="12" cy="12" rx="11" ry="4" transform="rotate(-60 12 12)"/><circle cx="12" cy="12" r="1"/>"#
            }
            "icons/target.svg" => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M12 0v7m0 10v7M0 12h7m10 0h7"/>"#
            }
            "icons/review.svg" => r#"<path d="M3 15h15l-5 5m5-5-5-5M21 7H6l5-5M6 7l5 5"/>"#,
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
pub fn theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    let t = Theme::global_mut(cx);
    t.font_size = px(13.);
    t.mono_font_family = "JetBrains Mono".into();
    t.mono_font_size = px(13.);
    t.colors.background = rgb(BG).into();
    t.colors.foreground = rgb(INK).into();
    t.colors.border = rgb(HOVER).into();
    t.colors.caret = rgb(0xdcdfe4).into();
    t.colors.selection = rgb(0x244775).into();
    let h = &mut Arc::make_mut(&mut t.highlight_theme).style;
    h.editor_background = Some(rgb(BG).into());
    h.editor_foreground = Some(rgb(ICON).into());
    h.editor_active_line = Some(rgb(0x211f25).into());
    h.editor_line_number = Some(rgb(0x555962).into());
    h.editor_active_line_number = Some(rgb(0xa6aabb).into());
    let syntax = &mut h.syntax;
    let style = |v: &str| serde_json::from_value(serde_json::json!({"color":v})).ok();
    syntax.keyword = style("#cf8e6d");
    syntax.string = style("#6aab73");
    syntax.number = style("#2aacb8");
    syntax.comment = style("#7a7e85");
    syntax.function = style("#56a8f5");
    syntax.type_ = style("#56a8f5");
    syntax.variable = style("#bcbec4");
    syntax.operator = style("#bcbec4");
    syntax.property = style("#c77dbb");
    syntax.tag = style("#2eb8a6");
    syntax.constant = style("#c77dbb");
    syntax.constructor = style("#56a8f5");
    syntax.punctuation = style("#bcbec4");
    syntax.punctuation_bracket = style("#bcbec4");
}
fn row() -> Div {
    div().flex().flex_row().items_center().min_w_0()
}
fn col() -> Div {
    div().flex().flex_col().min_h_0().min_w_0()
}
fn panel() -> Div {
    col().bg(rgb(BG)).rounded(px(7.)).overflow_hidden()
}
fn spacer() -> Div {
    div().flex_1()
}
fn dim(s: impl Into<SharedString>) -> Div {
    div().text_color(rgb(MUTED)).truncate().child(s.into())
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
        .size(px(16.))
        .flex_none()
        .text_color(rgb(ICON))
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
fn badge(s: String, c: u32, sz: f32) -> Div {
    row()
        .justify_center()
        .flex_none()
        .rounded(px(2.))
        .bg(rgb(c))
        .size(px(sz))
        .text_color(rgb(0xffffff))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(sz * 0.62))
        .child(s)
}
fn file_icon(p: &Path) -> Div {
    if p.file_name().is_some_and(|s| s == ".gitignore") {
        return row().size(px(16.)).justify_center().child("⊘");
    }
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
    let d = row().justify_center().flex_none().size(px(16.));
    match ext {
        "tsx" | "jsx" => d.child(icon("react").text_color(rgb(0x548af7))),
        "ts" | "mts" | "cts" => d.child(badge("TS".into(), 0x3874cb, 12.)),
        "js" | "mjs" | "cjs" => d.child(badge("JS".into(), 0xc6a336, 12.)),
        "css" | "scss" => d.child(badge("≡".into(), 0x3977cf, 13.)),
        "json" | "jsonc" => d
            .text_size(px(12.))
            .font_family("JetBrains Mono")
            .text_color(rgb(0xb78af2))
            .child("{}"),
        "rs" => d.child(badge("R".into(), 0xb96140, 12.)),
        "sqlite" | "db" | "sqlite3" => d.child(icon("db").text_color(rgb(0x70b0ff))),
        "gitignore" => d.child("⊘"),
        _ => d.child(icon("file").size(px(14.)).text_color(rgb(MUTED))),
    }
}
fn click(id: impl Into<ElementId>, action: A, cx: &Cx) -> Stateful<Div> {
    row()
        .id(id)
        .rounded(px(4.))
        .cursor_pointer()
        .hover(|d| d.bg(rgb(HOVER)))
        .on_click(cx.listener(move |v, _, w, cx| {
            cx.stop_propagation();
            v.act(action.clone(), w, cx)
        }))
}
fn tool(n: &'static str, tip: &'static str, a: A, cx: &Cx) -> Stateful<Div> {
    click(tip, a, cx)
        .justify_center()
        .size(px(24.))
        .flex_none()
        .child(icon(n))
        .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
}
fn button(id: &'static str, label: &'static str, a: A, cx: &Cx) -> Stateful<Div> {
    click(id, a, cx)
        .h(px(25.))
        .px(px(9.))
        .gap(px(5.))
        .border_1()
        .border_color(rgb(0x484b50))
        .child(label)
}
fn code(field: &Field) -> Input {
    Input::new(field)
        .appearance(false)
        .bordered(false)
        .focus_bordered(false)
        .h_full()
        .p_0()
        .text_size(px(13.))
        .line_height(px(22.))
        .font_family("JetBrains Mono")
}
impl Ide {
    fn toolbar(&self, cx: &Cx) -> Div {
        let title = name(&self.root);
        let mut current = click("current", A::Pick(Picker::Recent), cx)
            .max_w(px(280.))
            .gap(px(5.))
            .px(px(6.))
            .h(px(25.));
        current = match &self.page {
            Page::File(p) => current
                .child(file_icon(p))
                .child(div().truncate().child(format!(
                    "{}{}",
                    name(p),
                    if self.buffers[p].dirty { " •" } else { "" }
                ))),
            Page::Agent(id) => current
                .child(agent(self.settings.agent))
                .child(div().truncate().child(self.title(id))),
            Page::Sql => current.child(icon("db")).child("Query Console"),
            Page::Review => current.child(icon("review")).child(format!(
                "{} Diff: {}",
                if self.vcs.revision.is_some() {
                    "Repository"
                } else {
                    "Local"
                },
                name(Path::new(&self.vcs.diff.path))
            )),
            Page::Empty => current.child("Recent Files"),
        };
        let drag = || {
            div()
                .flex_1()
                .h_full()
                .on_mouse_down(MouseButton::Left, |_, w, _| w.start_window_move())
        };
        row()
            .w_full()
            .h(px(34.))
            .flex_none()
            .pl(px(86.))
            .pr(px(6.))
            .text_size(px(12.))
            .text_color(rgb(ICON))
            .bg(linear_gradient(
                90.,
                linear_color_stop(rgb(0x40344e), 0.),
                linear_color_stop(rgb(FRAME), 0.58),
            ))
            .child(
                row()
                    .flex_1()
                    .h_full()
                    .overflow_hidden()
                    .gap(px(10.))
                    .child(
                        click("project", A::Project, cx)
                            .px(px(5.))
                            .gap(px(5.))
                            .h(px(24.))
                            .child(badge(title.chars().take(1).collect(), 0x824ca9, 16.))
                            .child(div().truncate().child(title))
                            .child(down()),
                    )
                    .when(!self.branch.is_empty(), |d| {
                        d.child(
                            click("branch", A::Pick(Picker::Branches), cx)
                                .px(px(6.))
                                .h(px(24.))
                                .gap(px(6.))
                                .child(icon("branch"))
                                .child(div().truncate().child(self.branch.clone()))
                                .child(down()),
                        )
                    })
                    .child(drag()),
            )
            .child(current.child(down()))
            .child(
                row()
                    .flex_1()
                    .h_full()
                    .justify_end()
                    .gap(px(5.))
                    .child(drag())
                    .child(
                        tool("arrow-left", "Back   ⌘⌥←", A::Back, cx)
                            .when(self.history.is_empty(), |d| d.opacity(0.35)),
                    )
                    .child(
                        tool("arrow-right", "Forward   ⌘⌥→", A::Forward, cx)
                            .when(self.forward.is_empty(), |d| d.opacity(0.35)),
                    )
                    .child(
                        tool("split", "Split Editor and Session   ⌘\\", A::Split, cx)
                            .when(self.split, |d| d.bg(rgb(BLUE))),
                    )
                    .child(
                        click("new", A::New(self.settings.agent), cx)
                            .h(px(24.))
                            .gap(px(6.))
                            .px(px(5.))
                            .child(agent(self.settings.agent))
                            .child("New Session"),
                    )
                    .child(tool(
                        "chevron-down",
                        "Choose agent   ⌥⇧↩",
                        A::Pick(Picker::Agents),
                        cx,
                    ))
                    .child(tool(
                        "search",
                        "Search Everywhere   ⇧⇧",
                        A::Pick(Picker::Files),
                        cx,
                    ))
                    .child(tool(
                        "settings",
                        "Actions and shortcuts   ⇧⌘A",
                        A::Pick(Picker::Actions),
                        cx,
                    )),
            )
    }
    fn rail(&self, left: bool, cx: &Cx) -> Div {
        let rail = col()
            .items_center()
            .w(px(35.))
            .h_full()
            .flex_none()
            .py(px(3.))
            .gap(px(8.));
        let active = |d: Stateful<Div>| d.bg(rgb(0x3574d9));
        if !left {
            return rail.child(tool("db", "Database", A::Db, cx).when(self.show_db, active));
        }
        rail.child(
            tool("folder", "Project   ⌘1", A::Panel(Panel::Files), cx)
                .when(self.panel == Panel::Files, active),
        )
        .child(
            tool("commit", "Commit   ⌘K", A::Panel(Panel::Commit), cx)
                .when(self.panel == Panel::Commit, active),
        )
        .child(
            tool("agents", "Agent Sessions   ⌘2", A::Panel(Panel::Agents), cx)
                .when(self.panel == Panel::Agents, active),
        )
        .child(tool(
            "ellipsis",
            "Find Action   ⇧⌘A",
            A::Pick(Picker::Actions),
            cx,
        ))
        .child(spacer())
        .child(
            tool("square-terminal", "Terminal   ⌥F12", A::Shell, cx)
                .when(self.show_shell, |d| d.bg(rgb(0x404247))),
        )
        .child(tool("branch", "Git   ⌘9", A::Git(G::Toggle), cx).when(self.vcs.visible, active))
    }
    fn project_panel(&self, w: &Window, cx: &Cx) -> Div {
        let header = row()
            .h(px(34.))
            .flex_none()
            .pl(px(13.))
            .pr(px(10.))
            .gap(px(4.))
            .child(
                click("projectMenu", A::Pick(Picker::Files), cx)
                    .gap(px(4.))
                    .child(heading("Project"))
                    .child(down()),
            )
            .child(spacer())
            .child(tool("plus", "New File   ⌘N", A::Pick(Picker::NewFile), cx))
            .child(tool("target", "Select Opened File", A::Reveal, cx))
            .child(tool("chevrons-up-down", "Collapse All", A::Collapse, cx))
            .child(tool(
                "ellipsis-vertical",
                "Project actions",
                A::Pick(Picker::Actions),
                cx,
            ))
            .child(tool("minus", "Hide Project", A::Panel(Panel::Files), cx));
        let mut list = col()
            .id("files")
            .track_focus(&self.tree_focus)
            .track_scroll(&self.tree_scroll)
            .flex_1()
            .overflow_y_scroll();
        for (i, (p, depth, folder)) in self.tree.iter().enumerate() {
            let excluded = project::excluded(p);
            let selected = matches!(&self.page,Page::File(path) if path==p);
            let color = if excluded { 0xc78d77 } else { INK };
            let action = if *folder {
                A::Toggle(p.clone())
            } else {
                A::Open(p.clone(), None)
            };
            let item = click(("file", i), action, cx)
                .h(px(22.))
                .min_h(px(22.))
                .mx(px(12.))
                .pl(px(*depth as f32 * 19.))
                .gap(px(3.))
                .text_color(rgb(color))
                .when(selected, |d| d.bg(rgb(HOVER)))
                .when(self.tree_focus.is_focused(w) && self.tree_index == i, |d| {
                    d.bg(rgb(BLUE))
                })
                .when(*depth == 0, |d| d.font_weight(FontWeight::SEMIBOLD))
                .child(
                    row()
                        .size(px(15.))
                        .justify_center()
                        .flex_none()
                        .when(*folder, |d| {
                            d.child(
                                icon(if self.dirs.contains(p) {
                                    "chevron-down"
                                } else {
                                    "chevron-right"
                                })
                                .size(px(13.)),
                            )
                        }),
                )
                .child(if *folder {
                    row()
                        .size(px(16.))
                        .flex_none()
                        .child(icon("folder").text_color(rgb(if excluded { color } else { ICON })))
                } else {
                    file_icon(p)
                })
                .child(div().truncate().child(name(p)))
                .when(*depth == 0, |d| {
                    d.child(
                        dim(project::short(p))
                            .font_weight(FontWeight::NORMAL)
                            .ml(px(3.)),
                    )
                })
                .when(name(p) == "node_modules", |d| d.child(dim("library root")));
            list = list.child(
                col()
                    .flex_none()
                    .when(excluded, |d| d.bg(rgb(0x2b211c)))
                    .child(item),
            )
        }
        panel().h_full().child(header).child(list)
    }
    fn agent_panel(&self, cx: &Cx) -> Div {
        let top = row()
            .h(px(32.))
            .flex_none()
            .pl(px(13.))
            .pr(px(10.))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(heading("Agent Sessions"))
            .child(spacer())
            .child(tool(
                "ellipsis-vertical",
                "Session actions",
                A::Pick(Picker::Actions),
                cx,
            ))
            .child(tool(
                "minus",
                "Hide Agent Sessions",
                A::Panel(Panel::Agents),
                cx,
            ));
        let bar = row()
            .h(px(31.))
            .flex_none()
            .px(px(13.))
            .gap(px(5.))
            .child(
                row()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(0x45484e))
                    .h(px(24.))
                    .child(
                        click("start", A::New(self.settings.agent), cx)
                            .w(px(132.))
                            .h_full()
                            .px(px(12.))
                            .gap(px(5.))
                            .child(agent(self.settings.agent))
                            .child("New Session"),
                    )
                    .child(
                        click("choose", A::Pick(Picker::Agents), cx)
                            .w(px(26.))
                            .justify_center()
                            .border_l_1()
                            .border_color(rgb(0x45484e))
                            .child(down()),
                    ),
            )
            .child(
                tool("folder", "Open Project   ⌘O", A::Project, cx)
                    .border_1()
                    .border_color(rgb(0x45484e)),
            )
            .child(spacer())
            .child(
                tool("settings-2", "Toggle archived sessions", A::Filter, cx)
                    .when(self.show_archived, |d| d.bg(rgb(BLUE))),
            )
            .child(tool(
                "search",
                "Search Sessions",
                A::Pick(Picker::Sessions),
                cx,
            ));
        let mut list = col()
            .id("chats")
            .flex_1()
            .px(px(13.))
            .overflow_y_scroll()
            .child(
                row()
                    .h(px(31.))
                    .flex_none()
                    .pl(px(3.))
                    .gap(px(6.))
                    .child(icon("folder-open"))
                    .child(name(&self.root))
                    .child(dim(if self.show_archived {
                        "Archived"
                    } else {
                        "Opened as project"
                    })),
            );
        let mut count = 0;
        for (i, chat) in self.chats.iter().enumerate() {
            let id = &chat.info.id;
            if self.settings.archived.contains(id) != self.show_archived {
                continue;
            }
            count += 1;
            let selected = self.last_agent.as_ref() == Some(id);
            let live = chat.terminal.as_ref().is_some_and(|t| !t.read(cx).ended());
            let menu = A::Pick(Picker::Session(id.clone()));
            list = list.child(
                click(("chat", i), A::Session(id.clone()), cx)
                    .group("chat")
                    .flex_none()
                    .h(px(28.))
                    .gap(px(5.))
                    .pl(px(23.))
                    .pr(px(4.))
                    .when(selected, |d| d.bg(rgb(HOVER)))
                    .child(agent(chat.info.agent).when(live, |d| d.text_color(rgb(0x6bb78d))))
                    .when(self.settings.pins.contains(id), |d| {
                        d.child(icon("star").size(px(12.)).text_color(rgb(0xe4b765)))
                    })
                    .child(div().flex_1().truncate().child(self.title(id)))
                    .child(
                        dim(project::age(chat.info.time))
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
                        cx.listener(move |v, _, w, cx| v.act(menu.clone(), w, cx)),
                    ),
            );
        }
        if count == 0 {
            list = list.child(
                dim(if self.show_archived {
                    "No archived sessions"
                } else {
                    "No sessions yet"
                })
                .ml(px(23.))
                .mt(px(7.)),
            )
        }
        panel().h_full().child(top).child(bar).child(list)
    }
    fn console(&self, cx: &Cx) -> Div {
        let mut head = row().h(px(26.)).flex_none();
        let cell = |text: String| {
            div()
                .w(px(156.))
                .flex_none()
                .truncate()
                .px(px(7.))
                .border_r_1()
                .border_color(rgb(HOVER))
                .child(text)
        };
        for c in &self.grid.columns {
            head = head.child(cell(c.clone()).font_weight(FontWeight::SEMIBOLD))
        }
        let mut table = col().id("results").flex_1().overflow_scroll().child(head);
        for (i, values) in self.grid.rows.iter().enumerate() {
            let copy = values.join("\t");
            table = table.child(
                row()
                    .id(("result", i))
                    .h(px(23.))
                    .flex_none()
                    .w(px(156. * values.len() as f32))
                    .when(i % 2 == 0, |d| d.bg(rgb(0x202124)))
                    .hover(|d| d.bg(rgb(BLUE)))
                    .children(values.iter().cloned().map(cell))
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
                    .h(px(36.))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(icon("db"))
                    .child(
                        self.source()
                            .map(|s| s.name.clone())
                            .or_else(|| self.db.as_deref().map(name))
                            .unwrap_or_default(),
                    )
                    .child(spacer())
                    .child(
                        button(
                            "writes",
                            if self.writes {
                                "Writes enabled"
                            } else {
                                "Read-only"
                            },
                            A::Writes,
                            cx,
                        )
                        .when(self.writes, |d| d.text_color(rgb(0xe4ac67))),
                    )
                    .child(button("query", "Run   ⌘↩", A::Query, cx).bg(rgb(BLUE))),
            )
            .child(div().h(relative(0.35)).child(code(&self.sql)))
            .child(
                row()
                    .h(px(30.))
                    .border_y_1()
                    .border_color(rgb(LINE))
                    .px(px(12.))
                    .gap(px(12.))
                    .child(heading("Results"))
                    .child(dim(self.grid.message.clone())),
            )
            .child(table)
    }
    fn session_page(&self, id: &str, cx: &Cx) -> Div {
        let top = row()
            .h(px(40.))
            .flex_none()
            .px(px(14.))
            .gap(px(6.))
            .text_color(rgb(ICON))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(name(&self.root))
            .child(icon("branch").ml(px(12.)))
            .child(self.branch.clone())
            .child(spacer())
            .when(self.split && matches!(self.page, Page::File(_)), |d| {
                d.child(tool("plus", "Attach current file and line", A::Attach, cx))
            })
            .child(
                click("review", A::Review, cx)
                    .h(px(24.))
                    .px(px(7.))
                    .gap(px(5.))
                    .child(icon("review"))
                    .child("Review Code"),
            )
            .child(tool(
                "ellipsis-vertical",
                "Manage session",
                A::Pick(Picker::Session(id.into())),
                cx,
            ));
        let term = self.terminal(id);
        panel()
            .flex_1()
            .h_full()
            .child(top)
            .child(div().flex_1().min_h_0().p(px(8.)).children(term.cloned()))
            .when(term.is_none_or(|t| t.read(cx).ended()), |d| {
                d.child(
                    row()
                        .p(px(10.))
                        .gap(px(9.))
                        .child(dim("Session ended"))
                        .child(button("resume", "Reopen", A::Session(id.into()), cx)),
                )
            })
    }
    fn workspace(&self, cx: &Cx) -> Div {
        match &self.page {
            Page::Empty if !self.ready => panel()
                .flex_1()
                .justify_center()
                .items_center()
                .gap(px(14.))
                .child(dim(self.status.clone()))
                .child(button(
                    "choose-folder",
                    "Open Project…   ⌘O",
                    A::Project,
                    cx,
                )),
            Page::Empty => panel()
                .flex_1()
                .justify_center()
                .items_center()
                .gap(px(8.))
                .children(
                    [
                        ("Go to File", "⇧⌘O", A::Pick(Picker::Files)),
                        ("Recent Files", "⌘E", A::Pick(Picker::Recent)),
                        ("New Session", "⌥⇧↩", A::Pick(Picker::Agents)),
                        ("Open Project", "⌘O", A::Project),
                    ]
                    .into_iter()
                    .map(|(label, key, a)| {
                        click(label, a, cx)
                            .w(px(235.))
                            .px(px(12.))
                            .h(px(28.))
                            .child(dim(label))
                            .child(spacer())
                            .child(dim(key))
                    }),
                ),
            Page::File(p) => panel().flex_1().h_full().child(
                div()
                    .flex_1()
                    .min_h_0()
                    .size_full()
                    .pl(px(2.))
                    .child(code(&self.buffers[p].input).text_color(rgb(ICON)))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|v, e: &MouseDownEvent, w, cx| {
                            v.act(A::Git(G::Menu(Some(e.position))), w, cx)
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
            Page::Sql => self.console(cx),
            Page::Agent(id) => self.session_page(id, cx),
            Page::Review => self.diff_view(cx),
        }
    }
    fn bottom(&self, height: f32, cx: &Cx) -> Div {
        let mut header = row()
            .h(px(32.))
            .gap(px(8.))
            .flex_none()
            .px(px(13.))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(heading("Terminal").mr(px(8.)));
        for (i, _) in self.shells.iter().enumerate() {
            header = header.child(
                click(("shell", i), A::SelectShell(i), cx)
                    .h(px(24.))
                    .gap(px(6.))
                    .pl(px(9.))
                    .pr(px(4.))
                    .text_size(px(12.))
                    .when(i == self.shell, |d| {
                        d.bg(rgb(0x282a2e)).border_1().border_color(rgb(0x43454b))
                    })
                    .child(if i == 0 {
                        "Local".into()
                    } else {
                        format!("Local {}", i + 1)
                    })
                    .child(
                        click(("close-shell", i), A::CloseShell(i), cx)
                            .size(px(15.))
                            .child(icon("close").size(px(13.)).text_color(rgb(MUTED))),
                    ),
            )
        }
        header = header
            .child(tool("plus", "New Terminal", A::NewShell, cx))
            .child(spacer())
            .child(tool("minus", "Hide Terminal", A::Shell, cx));
        let t = self.shells[self.shell].clone();
        panel()
            .h(px(height))
            .flex_none()
            .child(header)
            .when(t.read(cx).ended(), |d| d.child(dim("Process exited")))
            .child(div().flex_1().min_h_0().px(px(10.)).py(px(5.)).child(t))
    }
    fn footer(&self, cx: &Cx) -> Div {
        let mut bar = row()
            .h(px(26.))
            .flex_none()
            .text_size(px(12.))
            .gap(px(7.))
            .px(px(13.))
            .text_color(rgb(ICON))
            .overflow_hidden();
        match &self.page {
            Page::File(p) => {
                bar = bar
                    .child(icon("folder").size(px(12.)).text_color(rgb(0x5b9aff)))
                    .child(name(&self.root));
                for s in p
                    .strip_prefix(&self.root)
                    .unwrap_or(p)
                    .iter()
                    .rev()
                    .take(6)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                {
                    bar = bar.child(icon("chevron-right").size(px(12.)));
                    if p.file_name() == Some(s) {
                        bar = bar.child(file_icon(p))
                    }
                    bar = bar.child(s.to_string_lossy().to_string())
                }
                let b = &self.buffers[p];
                let input = b.input.read(cx);
                let pos = input.cursor_position();
                bar = bar.child(spacer()).child(dim(self.status.clone()));
                if b.doc.is_some() {
                    let errors = input.diagnostics().map(|d| d.len()).unwrap_or_default();
                    if errors > 0 {
                        bar = bar.child(
                            div()
                                .text_color(rgb(0xe98e83))
                                .child(format!("{errors} diagnostics")),
                        )
                    }
                    bar = bar.child(file_icon(p)).child(dim(self.lsp_status.clone()))
                }
                return bar
                    .child(click("position", A::Pick(Picker::Line), cx).child(format!(
                        "{}:{}",
                        pos.line + 1,
                        pos.character + 1
                    )))
                    .child(dim("UTF-8"));
            }
            Page::Agent(id) => {
                bar = bar
                    .child(agent(self.settings.agent))
                    .child(div().truncate().child(self.title(id)))
            }
            Page::Sql => {
                bar = bar.child(icon("db")).child(if self.source().is_some() {
                    "PostgreSQL"
                } else {
                    "SQLite"
                })
            }
            Page::Review => bar = bar.child(icon("branch")).child(self.branch.clone()),
            Page::Empty => bar = bar.child(name(&self.root)),
        }
        bar.child(spacer()).child(dim(self.status.clone()))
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
            Picker::Branches => "Git",
            Picker::BranchActions(_) => "Branch",
            Picker::GitRevision(_) => "Commit Actions",
            Picker::Sources => "Create Data Source",
            Picker::NewBranch => "New Branch",
            Picker::Messages => "Commit Message History",
            Picker::GitFilter(label) => label,
            Picker::Conflict(_) => "Couldn’t save file",
        };
        let choices = self.choices(cx);
        let rows = ((f32::from(w.viewport_size().height) * 0.58 / 29.) as usize).min(16);
        let mut popup = col()
            .w(px(590.))
            .rounded(px(9.))
            .bg(rgb(0x2b2d30))
            .border_1()
            .border_color(rgb(0x494c50))
            .shadow_lg()
            .overflow_hidden()
            .child(
                row()
                    .px(px(13.))
                    .h(px(31.))
                    .child(heading(title))
                    .child(spacer())
                    .child(dim("esc")),
            )
            .child(
                row()
                    .px(px(12.))
                    .gap(px(8.))
                    .h(px(38.))
                    .bg(rgb(0x202124))
                    .child(icon("search"))
                    .child(
                        div().flex_1().child(
                            Input::new(&self.filter)
                                .appearance(false)
                                .bordered(false)
                                .text_size(px(15.)),
                        ),
                    ),
            )
            .when(!self.status.is_empty(), |d| {
                d.child(dim(self.status.clone()).p(px(8.)))
            });
        let start = self.selected.saturating_sub(rows - 1);
        for (i, (label, hint, a)) in choices.into_iter().enumerate().skip(start).take(rows) {
            popup = popup.child(
                click(("choice", i), a.clone(), cx)
                    .h(px(29.))
                    .mx(px(5.))
                    .gap(px(8.))
                    .px(px(10.))
                    .when(i == self.selected, |d| d.bg(rgb(0x315384)))
                    .map(|d| match a {
                        A::Open(p, _) | A::Usage(p, _) => d.child(file_icon(&p)),
                        A::New(provider) => d.child(agent(provider)),
                        _ => d,
                    })
                    .child(div().flex_1().truncate().child(label))
                    .child(dim(hint).max_w(px(280.))),
            )
        }
        div()
            .absolute()
            .inset_0()
            .flex()
            .justify_center()
            .pt(px(78.))
            .items_start()
            .bg(rgba(0x00000030))
            .occlude()
            .child(
                popup
                    .pb(px(6.))
                    .on_mouse_down_out(cx.listener(|v, _, w, cx| {
                        v.picker = None;
                        v.focus_page(w, cx);
                        cx.notify()
                    })),
            )
    }
}
impl Render for Ide {
    fn render(&mut self, w: &mut Window, cx: &mut Cx) -> impl IntoElement {
        let size = w.viewport_size();
        let width = (f32::from(size.width) - if self.show_db { 640. } else { 405. })
            .max(190.)
            .min(self.settings.sidebar);
        self.editor_origin = point(
            px(if self.panel == Panel::Hidden {
                37.
            } else {
                40. + width
            }),
            px(34.),
        );
        let height = (f32::from(size.height) - 370.)
            .max(95.)
            .min(if self.vcs.visible {
                if self.settings.git_height < 85. {
                    320.
                } else {
                    self.settings.git_height
                }
            } else {
                self.settings.bottom
            });
        let mut middle = div().flex().flex_row().min_w_0().flex_1().min_h_0();
        if self.panel != Panel::Hidden {
            middle = middle
                .child(
                    if self.panel == Panel::Files {
                        self.project_panel(w, cx)
                    } else if self.panel == Panel::Commit {
                        self.commit_panel(cx)
                    } else {
                        self.agent_panel(cx)
                    }
                    .w(px(width))
                    .flex_none(),
                )
                .child(
                    div()
                        .w(px(3.))
                        .flex_none()
                        .cursor(CursorStyle::ResizeLeftRight)
                        .hover(|d| d.bg(rgb(BLUE)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|v, _, _, _| v.drag = Some('x')),
                        ),
                )
        }
        middle = middle.child(self.workspace(cx));
        if self.split
            && matches!(self.page, Page::File(_))
            && let Some(id) = &self.last_agent
        {
            middle = middle
                .child(div().w(px(3.)))
                .child(self.session_page(id, cx))
        }
        if self.show_db {
            middle = middle.child(self.db_panel(w, cx))
        }
        let mut center = col().flex_1().h_full().child(middle);
        if self.vcs.visible || (self.show_shell && !self.shells.is_empty()) {
            center = center
                .child(
                    div()
                        .h(px(3.))
                        .flex_none()
                        .cursor(CursorStyle::ResizeUpDown)
                        .hover(|d| d.bg(rgb(BLUE)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|v, _, _, _| v.drag = Some('y')),
                        ),
                )
                .child(if self.vcs.visible {
                    self.log_panel(height, w, cx)
                } else {
                    self.bottom(height, cx)
                })
        }
        col()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .text_color(rgb(INK))
            .text_size(px(13.))
            .line_height(px(18.))
            .bg(rgb(FRAME))
            .whitespace_nowrap()
            .on_action(cx.listener(Self::menu))
            .capture_key_down(cx.listener(Self::keys))
            .on_modifiers_changed(cx.listener(Self::modifiers))
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, w, cx| {
                if !e.dragging() {
                    v.drag = None;
                    return;
                }
                match v.drag {
                    Some('x') => {
                        v.settings.sidebar = (f32::from(e.position.x) - 35.).clamp(190., 650.)
                    }
                    Some('y') => {
                        let h = (f32::from(w.viewport_size().height - e.position.y) - 26.).max(85.);
                        if v.vcs.visible {
                            v.settings.git_height = h
                        } else {
                            v.settings.bottom = h
                        }
                    }
                    _ => return,
                }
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
            .child(self.toolbar(cx))
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .child(self.rail(true, cx))
                    .child(center)
                    .child(self.rail(false, cx)),
            )
            .child(self.footer(cx))
            .when_some(self.data.form.as_ref(), |d, f| {
                d.child(self.source_form(f, cx))
            })
            .when_some(self.vcs.menu, |d, p| d.child(self.git_menu(p, w, cx)))
            .when_some(self.picker.as_ref(), |d, m| d.child(self.overlay(m, w, cx)))
    }
}
