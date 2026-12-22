use super::*;
use git::pulls::{Review, Scope};
use vcs::pulls::{Action as P, Editor, Tab};
mod comments;
mod compose;
use comments::prose;
mod files;
pub(super) fn pr(action: P) -> A {
    A::Git(GitAction::Pull(action))
}
impl Ide {
    pub(in crate::app::ui) fn pull_panel(&self, cx: &Cx) -> Div {
        let p = &self.vcs.pulls;
        let detail = p.review.as_ref().filter(|_| !p.browsing);
        let header = strip()
            .px(px(8.))
            .gap(px(2.))
            .when(!p.browsing, |d| {
                d.child(tool("arrow-left", "All Pull Requests", pr(P::Back), cx))
            })
            .map(|d| {
                if let Some(r) = detail {
                    d.child(heading("PR"))
                        .child(dim(format!("#{}", r.pull.number)))
                        .child(spacer())
                        .child(tool("external-link", "Open on GitHub", pr(P::Web), cx))
                } else {
                    d.child(heading("Pull Requests")).child(spacer())
                }
            })
            .child(tool("refresh", "Refresh Pull Requests", pr(P::Refresh), cx))
            .child(tool(
                "panel-left-close",
                "Hide Pull Requests",
                A::Panel(Panel::Pulls),
                cx,
            ));
        let view = panel()
            .child(header)
            .when(p.busy, |d| {
                d.child(
                    div()
                        .text_color(tone(MUTED))
                        .child("Loading…")
                        .px(px(12.))
                        .py(px(6.)),
                )
            })
            .when(!p.error.is_empty(), |d| {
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
        let Some(r) = detail else { return view };
        let title = &r.pull;
        let author = title.author.as_ref().map_or("ghost", |a| &a.login);
        let desc = format!("{} → {}", title.head_ref_name, title.base_ref_name);
        let files = format!("Files  {}", r.files.len());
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
            col()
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
                    row().child(
                        fitted(
                            format!(
                                "@{author}{}",
                                if title.is_draft { "  ·  Draft" } else { "" }
                            ),
                            false,
                        )
                        .text_size(px(12.))
                        .text_color(tone(MUTED)),
                    ),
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
        )
        .child(
            strip().px(px(7.)).h(px(36.)).gap(px(2.)).children(
                [(Tab::Files, files), (Tab::Comments, comments)]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (tab, label))| {
                        click(("pr-tab", i), pr(P::Tab(tab)), cx)
                            .px(px(8.))
                            .h(px(26.))
                            .text_size(px(12.))
                            .child(label)
                            .when(tab == p.tab && p.editor.is_none(), |d| d.bg(tone(SELECTED)))
                    }),
            ),
        )
        .map(|d| {
            if p.sending {
                d.child(div().p(px(12.)).child("Posting to GitHub…"))
            } else {
                d.when(p.editor.is_none(), |d| {
                    d.child(match p.tab {
                        Tab::Files => self.pull_files(r, cx),
                        Tab::Comments => self.pull_comments(r, cx),
                    })
                })
                .child(self.review_controls(r, cx))
            }
        })
    }
}
mod list;
#[cfg(test)]
mod tests;
