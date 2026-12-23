use super::*;
use git::pulls::{Review, Scope};
use vcs::pulls::{Action as P, Editor, Tab};
mod comments;
mod compose;
use comments::prose;
mod files;
mod stack;
pub(super) fn pr(action: P) -> A {
    A::Git(GitAction::Pull(action))
}
impl Ide {
    pub(in crate::app::ui) fn pull_panel(&self, cx: &Cx) -> Div {
        let p = &self.vcs.pulls;
        let title = p.current().filter(|_| !p.browsing);
        let refresh = if p.busy {
            row()
                .id("pr-progress")
                .debug_selector(|| "pr-progress".into())
                .size(px(28.))
                .flex_none()
                .justify_center()
                .child(spinner("pulls", cx))
                .tooltip(move |w, cx| Tooltip::new("Fetching pull requests").build(w, cx))
        } else {
            tool("refresh", "Refresh Pull Requests", pr(P::Refresh), cx)
                .debug_selector(|| "pr-refresh".into())
        };
        let header = strip()
            .px(px(8.))
            .gap(px(2.))
            .when(!p.browsing, |d| {
                d.child(tool("arrow-left", "All Pull Requests", pr(P::Back), cx))
            })
            .map(|d| {
                if let Some(pull) = title {
                    d.child(heading("PR"))
                        .child(dim(format!("#{}", pull.number)))
                        .child(spacer())
                        .child(tool("external-link", "Open on GitHub", pr(P::Web), cx))
                } else {
                    d.child(heading("Pull Requests")).child(spacer())
                }
            })
            .child(refresh)
            .child(tool(
                "panel-left-close",
                "Hide Pull Requests",
                A::Panel(Panel::Pulls),
                cx,
            ));
        let view = panel()
            .child(header)
            .when(p.editor.is_none() && !p.error.is_empty(), |d| {
                d.child(
                    div()
                        .whitespace_normal()
                        .p(px(10.))
                        .text_color(tone(DANGER))
                        .child(p.error.clone()),
                )
            });
        if p.browsing {
            return view.child(self.pull_list(cx));
        }
        let Some(title) = title else { return view };
        let author = title.author.as_ref().map_or("ghost", |a| &a.login);
        let desc = format!("{} → {}", title.head_ref_name, title.base_ref_name);
        let view = view.child(
            col()
                .debug_selector(|| "pr-title".into())
                .px(px(12.))
                .py(px(9.))
                .gap(px(3.))
                .flex_none()
                .child(
                    div()
                        .whitespace_normal()
                        .max_h(px(54.))
                        .overflow_hidden()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title.title.clone()),
                )
                .child(
                    row()
                        .gap(px(5.))
                        .child(
                            fitted(
                                format!(
                                    "@{author}{}",
                                    if title.is_draft { "  ·  Draft" } else { "" }
                                ),
                                false,
                            )
                            .text_size(px(12.))
                            .text_color(tone(MUTED)),
                        )
                        .when_some(title.stack.as_ref(), |d, stack| {
                            d.child(self.stack_navigation(stack, cx))
                        }),
                )
                .child(
                    row()
                        .id("pr-branch")
                        .gap(px(5.))
                        .child(icon("branch").size(px(13.)))
                        .child(
                            fitted(desc.clone(), true)
                                .text_color(tone(MUTED))
                                .text_size(px(12.)),
                        )
                        .tooltip(move |w, cx| Tooltip::new(desc.clone()).build(w, cx)),
                ),
        );
        let Some(r) = &p.review else { return view };
        let groups = cx.global::<Preferences>().behavior.groups(true);
        let files = if groups {
            "Files".into()
        } else {
            format!("Files  {}", r.files.len())
        };
        let discussions = &r.discussion;
        let comments = format!(
            "Discussion  {}",
            discussions.comments.len()
                + discussions.review_threads.len()
                + discussions
                    .reviews
                    .iter()
                    .filter(|c| !c.body.is_empty())
                    .count()
        );
        view.child(
            strip().px(px(7.)).h(px(36.)).gap(px(2.)).children(
                [
                    (Tab::Files, files),
                    (Tab::Groups, "Groups".into()),
                    (Tab::Comments, comments),
                ]
                .into_iter()
                .filter(|(t, _)| groups || *t != Tab::Groups)
                .enumerate()
                .map(|(i, (tab, label))| {
                    click(("pr-tab", i), pr(P::Tab(tab)), cx)
                        .debug_selector(move || format!("pr-tab-{i}"))
                        .px(px(if groups { 4. } else { 8. }))
                        .h(px(26.))
                        .text_size(px(12.))
                        .child(label)
                        .when(tab == p.tab, |d| d.bg(tone(SELECTED)))
                }),
            ),
        )
        .child(match p.tab {
            Tab::Files => self.pull_files(r, cx),
            Tab::Comments => self.pull_comments(r, cx),
            Tab::Groups if groups => self.groups_list(1, cx),
            Tab::Groups => self.pull_files(r, cx),
        })
        .child(self.review_controls(cx))
    }
}
mod list;
#[cfg(test)]
mod tests;
