use super::*;
pub(super) fn group_row(q: &Queue, id: usize, cx: &Cx) -> Option<Stateful<Div>> {
    let out = &q.outline;
    let e = out.edits.get(id)?;
    let group = &out.groups[out.owners[id]];
    let overview = q.level == Level::Overview;
    let selected = q.selected() == Some(id);
    let path = &out.files[e.file].path;
    let position = e.target().map_or_else(String::new, |(left, n)| {
        format!("{}L{n}", if left { "−" } else { "" })
    });
    let title = if overview || e.symbol.is_empty() {
        group.title.clone()
    } else {
        e.symbol.clone()
    };
    let reason = if let Level::Links(origin) = q.level {
        out.edits[origin]
            .links
            .iter()
            .filter(|(to, _)| *to == id)
            .map(|(_, why)| why.as_str())
            .collect::<Vec<_>>()
            .join(" · ")
    } else {
        if q.folds.promoted.contains(&id) {
            format!("Pinned · {}", e.reason)
        } else if matches!(q.level, Level::Group(_))
            && let Some(b) = out.batches.get(&id)
            && b.members.iter().any(|m| q.folds.hidden.contains(m))
        {
            format!("Example · {}", e.reason)
        } else {
            e.reason.clone()
        }
    };
    let tip = format!("{title}\n{path} {position}\n{reason}");
    let done = group
        .members
        .iter()
        .filter(|m| q.checked.contains(m))
        .count();
    let ink = if e.rank == 0 { WARNING } else { MUTED };
    Some(
        list_item(("group-edit", id), guided(G::Select(id)), cx)
            .debug_selector(move || format!("group-edit-{id}"))
            .w_full()
            .h(px(62.))
            .px(px(5.))
            .gap(px(4.))
            .when(selected, |d| d.bg(tone(SELECTED)))
            .map(|d| {
                if overview {
                    d.child(icon("chevron-right").size(px(13.)))
                } else {
                    d.child(
                        click(("check-edit", id), guided(G::Check(id)), cx)
                            .debug_selector(move || format!("check-edit-{id}"))
                            .child(commit::check(q.checked.contains(&id)))
                            .tooltip(|w, cx| Tooltip::new("Check this edit locally").build(w, cx)),
                    )
                }
            })
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .gap(px(4.))
                            .child(fitted(title, false).font_weight(FontWeight::SEMIBOLD))
                            .when(overview, |d| {
                                d.child(
                                    dim(format!("{done}/{}", group.members.len()))
                                        .text_size(px(11.)),
                                )
                            }),
                    )
                    .child(row().child(fitted(reason, false).text_color(tone(ink))))
                    .child(
                        row()
                            .gap(px(3.))
                            .text_color(tone(MUTED))
                            .text_size(px(11.))
                            .child(fitted(path.clone(), true))
                            .child(position),
                    ),
            )
            .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
    )
}
