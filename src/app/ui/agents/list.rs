use super::*;
use sessions::SessionRow;

impl Ide {
    pub(in crate::app::ui) fn agent_panel(&self, cx: &Cx) -> Div {
        let prefs = cx.global::<Preferences>();
        let compose = if prefs.only_agent.is_some() {
            "New Session"
        } else {
            "Choose Agent"
        };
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
            .child(tool("compose", compose, A::new_session(prefs), cx))
            .child(tool(
                "panel-left-close",
                "Hide Sessions",
                A::Panel(Panel::Agents),
                cx,
            ));
        let bar = row()
            .h(px(46.))
            .px(px(12.))
            .gap(px(4.))
            .flex_none()
            .children([("Recent", false), ("Archived", true)].map(|(label, on)| {
                compact_tab(
                    label,
                    on == self.sessions.show_archived,
                    A::Sessions(SessionAction::ToggleArchived),
                    cx,
                )
            }))
            .child(spacer())
            .when(!self.sessions.show_archived, |bar| {
                bar.child(
                    tool(
                        "folder-plus",
                        "New Session Folder",
                        A::Pick(Picker::NewSessionFolder(None)),
                        cx,
                    )
                    .debug_selector(|| "new-session-folder".into()),
                )
            });
        let rows = self.sessions.sidebar_rows(&self.settings, prefs);
        let list = col().flex_1().px(px(7.));
        let list = if rows.is_empty() {
            list.child(
                dim(if self.sessions.show_archived {
                    "No archived sessions"
                } else {
                    "No sessions yet"
                })
                .text_center()
                .mt(px(20.)),
            )
        } else {
            list.child(
                uniform_list(
                    "chats",
                    rows.len(),
                    cx.processor(move |v, r: std::ops::Range<usize>, _, cx| {
                        r.map(|j| match rows[j] {
                            SessionRow::Chat { index, nested } => v.chat_row(index, nested, cx),
                            SessionRow::Folder {
                                index,
                                count,
                                unread,
                            } => v.session_folder_row(index, count, unread, cx),
                        })
                        .collect::<Vec<_>>()
                    }),
                )
                .flex_1()
                .w_full(),
            )
        };
        panel().h_full().child(top).child(bar).child(list)
    }
    fn chat_row(&self, i: usize, nested: bool, cx: &Cx) -> Stateful<Div> {
        let chat = &self.sessions.chats[i];
        let id = &chat.info.id;
        let title = self.session_title(id, Some(&chat.info.title));
        let selected = self.sessions.last_agent.as_ref() == Some(id);
        let live = chat.terminal.as_ref().is_some_and(|t| !t.read(cx).ended());
        let state = Indicator::for_chat(chat, &self.settings, cx);
        let menu = A::Pick(Picker::Session(id.clone()));
        click(
            ("chat", i),
            A::Sessions(SessionAction::Open(id.clone())),
            cx,
        )
        .group("chat")
        .w_full()
        .debug_selector(|| format!("chat-{i}"))
        .flex_none()
        .h(px(cx
            .global::<Preferences>()
            .behavior
            .session_height
            .into()))
        .gap(px(8.))
        .pl(px(if nested { 25. } else { 5. }))
        .when(!self.settings.session_folders.is_empty(), |d| {
            d.on_drag(DragSession(id.clone(), title.clone()), |drag, _, _, cx| {
                cx.new(|_| drag.clone())
            })
        })
        .pr(px(4.))
        .when(selected, |d| {
            d.bg(tone(HOVER))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tone(LINK))
        })
        .child(agent(chat.info.agent).when(live, |d| d.text_color(tone(SUCCESS))))
        .when(self.settings.pins.contains(id), |d| {
            d.child(icon("star").size(px(12.)).text_color(tone(WARNING)))
        })
        .child(fitted(title.clone(), false))
        .children(state.view(cx))
        .map(|d| self.full_label(d, format!("{title}  ·  {}", state.label())))
        .when(cx.global::<Preferences>().behavior.session_time, |d| {
            d.child(
                dim(utils::age(chat.info.time))
                    .text_size(px(12.))
                    .group_hover("chat", |d| d.invisible()),
            )
        })
        .map(|row| options(row, ("options", i), menu, cx))
    }

    fn session_folder_row(&self, i: usize, count: usize, unread: bool, cx: &Cx) -> Stateful<Div> {
        let folder = &self.settings.session_folders[i];
        let name = folder.name.clone();
        let menu = A::Pick(Picker::SessionFolder(name.clone()));
        click(
            ("session-folder", i),
            A::Sessions(SessionAction::ToggleFolder(name.clone())),
            cx,
        )
        .debug_selector(|| format!("session-folder-{i}"))
        .group("chat")
        .w_full()
        .flex_none()
        .h(px(cx
            .global::<Preferences>()
            .behavior
            .session_height
            .into()))
        .gap(px(6.))
        .px(px(4.))
        .child(
            icon(if folder.collapsed {
                "chevron-right"
            } else {
                "chevron-down"
            })
            .size(px(13.)),
        )
        .child(icon(if folder.collapsed {
            "folder"
        } else {
            "folder-open"
        }))
        .child(fitted(name.clone(), false).font_weight(FontWeight::SEMIBOLD))
        .when(unread, |d| {
            d.child(div().size(px(7.)).flex_none().rounded_full().bg(tone(LINK)))
        })
        .child(
            dim(count.to_string())
                .text_size(px(12.))
                .min_w(px(20.))
                .text_center()
                .group_hover("chat", |d| d.invisible()),
        )
        .map(|d| self.full_label(d, name.clone()))
        .map(|row| options(row, ("folder-options", i), menu, cx))
        .drag_over::<DragSession>(|d, _, _, _| d.bg(tone(SELECTION)))
        .on_drop(cx.listener(move |v, drag: &DragSession, w, cx| {
            v.act(
                A::Sessions(SessionAction::MoveToFolder(
                    drag.0.clone(),
                    Some(name.clone()),
                )),
                w,
                cx,
            )
        }))
    }
}

fn options(row: Stateful<Div>, id: (&'static str, usize), menu: A, cx: &Cx) -> Stateful<Div> {
    row.child(
        click(id, menu.clone(), cx)
            .debug_selector(move || format!("{}-{}", id.0, id.1))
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
    )
}

#[derive(Clone)]
struct DragSession(String, String);

impl Render for DragSession {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded(px(7.))
            .shadow_md()
            .px(px(12.))
            .py(px(6.))
            .bg(tone(MENU))
            .text_color(tone(INK))
            .max_w(px(260.))
            .truncate()
            .child(self.1.clone())
    }
}
