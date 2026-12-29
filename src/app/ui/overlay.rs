use super::*;
impl Ide {
    pub(in crate::app::ui) fn overlay(&self, mode: &Picker, w: &Window, cx: &Cx) -> Div {
        let title = match mode {
            Picker::Runs => return self.run_picker(w, cx),
            Picker::Files => "Go to File",
            Picker::FileActions => "Editor Actions",
            Picker::Recent => "Recent Files, Sessions, and Tables",
            Picker::Line => "Go to Line or Column",
            Picker::NewFile => "New File · path from project root",
            Picker::Text => "Find in Files",
            Picker::Usages => "Find Usages",
            Picker::Sessions => "Search Sessions",
            Picker::Agents => "New Session",
            Picker::Name(_) => "Rename Session",
            Picker::Actions => "Find Action",
            Picker::Session(_) => "Manage Session",
            Picker::MoveSession(_) => "Move to Folder",
            Picker::SessionFolder(_) => "Manage Session Folder",
            Picker::NewSessionFolder(_) => "New Session Folder",
            Picker::RenameSessionFolder(_) => "Rename Session Folder",
            Picker::Branches
            | Picker::NewBranch
            | Picker::BranchActions(_)
            | Picker::WorkingFiles(_)
            | Picker::BranchPrompt(_) => return self.branch_overlay(mode, w, cx),
            Picker::GitRevision(_) => "Commit Actions",
            Picker::FilterColumn => "Filter by Column",
            Picker::PageSize => "Rows per page",
            Picker::Database(_) => "Data Source Actions",
            Picker::Sources => "Create Data Source",
            Picker::Messages => "Commit Message History",
            Picker::GitFilter(label) => label,
            Picker::Conflict(_) => "Couldn’t save file",
        };
        let choices = self.choices(cx);
        let filtering_git = matches!(mode, Picker::GitFilter(_));
        let rows = ((f32::from(w.viewport_size().height) * 0.58 / 33.) as usize).clamp(1, 16);
        let compact = matches!(
            mode,
            Picker::FileActions
                | Picker::Agents
                | Picker::Session(_)
                | Picker::SessionFolder(_)
                | Picker::MoveSession(_)
                | Picker::FilterColumn
                | Picker::PageSize
                | Picker::Database(_)
                | Picker::Sources
                | Picker::GitRevision(_)
        );
        let long = choices.len() > rows;
        let direct = matches!(
            mode,
            Picker::NewFile
                | Picker::Line
                | Picker::Name(_)
                | Picker::NewSessionFolder(_)
                | Picker::RenameSessionFolder(_)
        );
        let empty_search =
            matches!(mode, Picker::Text) && self.picker.filter.read(cx).value().is_empty();
        let show_results = !direct && !empty_search;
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
                    .when(show_results, |d| d.border_b_1())
                    .border_color(tone(EDGE))
                    .when(!compact, |d| d.bg(tone(RAISED)))
                    .child(icon(action_icons::picker(mode)))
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
        if choices.is_empty() && show_results {
            results = results.child(
                div()
                    .text_color(tone(MUTED))
                    .child(if self.picker.searching {
                        "Searching…"
                    } else {
                        "No matches"
                    })
                    .p(px(12.)),
            );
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
                        A::Editor(EditorAction::Open(p, _))
                        | A::Editor(EditorAction::Usage(p, _)) => d.child(file_icon(&p)),
                        A::Git(GitAction::Filter(_)) if filtering_git => {
                            d.child(icon(match hint.as_str() {
                                "Branch" => "branch",
                                "User" => "user",
                                "Date" => "calendar",
                                _ => "filter-clear",
                            }))
                        }
                        _ => d.child(icon(action_icons::command(&a))),
                    })
                    .child(div().flex_1().truncate().child(label))
                    .child(dim(hint).text_size(px(12.)).max_w(relative(0.48))),
            )
        }
        let popup = popup
            .when(show_results, |d| {
                d.child(col().relative().child(results).when(long, |d| {
                    use gpui_component::scroll::{Scrollbar, ScrollbarShow};
                    d.child(
                        Scrollbar::vertical(&self.picker.results_scroll)
                            .scrollbar_show(ScrollbarShow::Always),
                    )
                }))
                .pb(px(6.))
            })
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
