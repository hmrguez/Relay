use super::*;
use crate::app::ui::markdown::reading::Discussion;
use git::pulls::Decision;
use vcs::pulls::Draft;

pub(super) fn decisions(selected: Decision, cx: &Cx) -> Div {
    row().flex_none().gap(px(3.)).children(
        [
            (Decision::Comment, "Comment"),
            (Decision::Approve, "Approve"),
            (Decision::Changes, "Request changes"),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (decision, name))| {
            let on = decision == selected;
            click(("decision", i), pr(P::Decide(decision)), cx)
                .debug_selector(move || format!("pr-decision-{i}"))
                .gap(px(4.))
                .h(px(28.))
                .text_size(px(12.))
                .px(px(8.))
                .when(on, |d| d.bg(tone(SELECTED)))
                .child(
                    icon("check")
                        .size(px(13.))
                        .text_color(tone(LINK))
                        .when(!on, |d| d.invisible()),
                )
                .child(name)
        }),
    )
}

pub(super) fn pending(r: &Review, draft: &Draft, cx: &Cx) -> Option<Div> {
    let notes = draft.notes(cx);
    if notes.is_empty() {
        return None;
    }
    let mut list = col()
        .flex_none()
        .gap(px(5.))
        .child(heading("Pending comments"));
    if draft.head != r.pull.head_ref_oid {
        let warning = "The pull request changed. Remove older comments and review the new diff.";
        list = list.child(prose(warning).text_color(tone(WARNING)));
    }
    for (i, (a, body)) in notes.into_iter().enumerate() {
        list = list.child(
            col()
                .id(("pending-note", i))
                .flex_none()
                .gap(px(3.))
                .border_t_1()
                .border_color(tone(EDGE))
                .child(
                    row()
                        .child(
                            click(("edit-note", i), pr(P::Edit(Editor::Line(a.clone()))), cx)
                                .debug_selector(move || format!("pr-edit-{i}"))
                                .flex_1()
                                .h(px(28.))
                                .child(fitted(label(&a), true).text_color(tone(LINK))),
                        )
                        .child(
                            click(("remove-note", i), pr(P::Remove(Editor::Line(a))), cx)
                                .debug_selector(move || format!("pr-remove-{i}"))
                                .size(px(26.))
                                .justify_center()
                                .child(icon("delete"))
                                .tooltip(|w, cx| Tooltip::new("Remove comment").build(w, cx)),
                        ),
                )
                .child(Discussion(body)),
        )
    }
    Some(list)
}
