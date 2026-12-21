use super::*;
impl Ide {
    pub(in crate::app::ui) fn overlay(&self, mode: &Picker, w: &Window, cx: &Cx) -> Div {
        let title = match mode {
            Picker::Runs => return self.run_picker(w, cx),
            Picker::Files => "Go to File",
            Picker::FileActions => "Editor Actions",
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
            Picker::FilterColumn => "Filter by Column",
            Picker::PageSize => "Rows per page",
            Picker::Database(_) => "Data Source Actions",
            Picker::Sources => "Create Data Source",
            Picker::Messages => "Commit Message History",
            Picker::GitFilter(label) => label,
            Picker::Conflict(_) => "Couldn’t save file",
        };
        let choices = self.choices(cx);
        let rows = ((f32::from(w.viewport_size().height) * 0.58 / 33.) as usize).clamp(1, 16);
        let compact = matches!(
            mode,
            Picker::FileActions
                | Picker::Agents
                | Picker::Session(_)
                | Picker::FilterColumn
                | Picker::PageSize
                | Picker::Database(_)
                | Picker::Sources
                | Picker::GitRevision(_)
        );
        let long = choices.len() > rows;
        let direct = matches!(mode, Picker::NewFile | Picker::Line | Picker::Name(_));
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
                    .child(icon(match mode {
                        Picker::Line => "target",
                        Picker::NewFile => "plus",
                        Picker::Name(_) => "compose",
                        _ => "search",
                    }))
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
        let mut results = col().mt(px(5.));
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
        } else if show_results {
            let count = choices.len();
            let list = virtual_rows("picker-list", count, cx, move |v, i, cx| {
                let (label, hint, a) = choices[i].clone();
                list_item(("choice", i), a.clone(), cx)
                    .h(px(33.))
                    .flex_none()
                    .w_full()
                    .debug_selector(|| format!("choice-{i}"))
                    .gap(px(8.))
                    .px(px(10.))
                    .when(i == v.picker.selected, |d| d.bg(tone(SELECTED)))
                    .on_mouse_move(cx.listener(move |v, _, _, cx| {
                        if v.picker.selected != i {
                            v.picker.selected = i;
                            cx.notify();
                        }
                    }))
                    .map(|d| match a {
                        A::Editor(EditorAction::Open(p, _))
                        | A::Editor(EditorAction::Usage(p, _)) => d.child(file_icon(&p)),
                        A::Sessions(SessionAction::New(provider)) => d.child(agent(provider)),
                        A::Data(SourceAction::Form(sources::Kind::S3, _)) => d.child(icon("inbox")),
                        A::Data(_)
                        | A::Sql(DatabaseAction::Connect)
                        | A::Sql(DatabaseAction::Create) => d.child(icon("db")),
                        A::Preferences => d.child(icon("settings")),
                        A::Pick(Picker::Agents) | A::Sessions(SessionAction::NewDefault) => {
                            d.child(icon("compose"))
                        }
                        A::Panel(Panel::Agents) | A::Sessions(SessionAction::Open(_)) => {
                            d.child(icon("agents"))
                        }
                        A::Panel(Panel::Files) | A::Project => d.child(icon("folder")),
                        A::Panel(Panel::Commit) => d.child(icon("commit")),
                        A::Editor(EditorAction::TogglePreview) => d.child(icon("eye")),
                        A::Editor(EditorAction::Close) => d.child(icon("close")),
                        A::Explorer(ExplorerAction::Reveal) => d.child(icon("target")),
                        A::Pick(Picker::Recent) => d.child(icon("history")),
                        A::Pick(Picker::NewFile) => d.child(icon("plus")),
                        A::Sql(DatabaseAction::Toggle) | A::Pick(Picker::Sources) => {
                            d.child(icon("db"))
                        }
                        A::Review => d.child(icon("review")),
                        A::Sessions(SessionAction::Split) => d.child(icon("split")),
                        A::Sql(DatabaseAction::FilterColumn(_) | DatabaseAction::PageSize(_)) => {
                            d.child(icon("frame"))
                        }
                        A::Sql(DatabaseAction::OpenConsole(_))
                        | A::Terminal(ShellAction::Toggle)
                        | A::Terminal(ShellAction::New) => d.child(icon("square-terminal")),
                        A::Run(RunAction::Stop | RunAction::StopTab(_)) => d.child(icon("stop")),
                        A::Run(RunAction::New) => d.child(icon("plus")),
                        A::Run(RunAction::Edit(_) | RunAction::EditSelected) => {
                            d.child(icon("compose"))
                        }
                        A::Pick(Picker::Runs) => d.child(icon("settings-2")),
                        A::Run(_) => d.child(icon("play")),
                        A::Refresh => d.child(icon("refresh")),
                        A::Pick(Picker::Branches) | A::Git(_) => d.child(icon("branch")),
                        A::Editor(EditorAction::Find) | A::Pick(_) => d.child(icon("search")),
                        A::Sessions(SessionAction::Pin(_)) => d.child(icon("star")),
                        A::Sessions(SessionAction::Archive(_)) => d.child(icon("inbox")),
                        A::Sessions(SessionAction::Stop(_)) => d.child(icon("circle-x")),
                        _ => d.child(icon("chevron-right").size(px(13.))),
                    })
                    .child(div().flex_1().truncate().child(label))
                    .child(dim(hint).text_size(px(12.)).max_w(relative(0.48)))
            })
            .track_scroll(self.picker.results_scroll.clone());
            results = results
                .h(px(33.) * rows.min(count))
                .px(px(5.))
                .when(long, |d| d.pr(px(13.)))
                .child(list);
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
