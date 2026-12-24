use super::*;

pub(super) fn tools(q: &Queue, cx: &Cx) -> Div {
    let Some(id) = q.current.filter(|_| q.job.is_none()) else {
        return row();
    };
    row().flex_none().child(folds::controls(q, id, cx)).child(
        tool("search", "Find review edits", guided(G::Search), cx)
            .debug_selector(|| "group-search".into()),
    )
}

pub(super) fn header(q: &Queue, cx: &Cx) -> Div {
    let out = &q.outline;
    let title = match q.level {
        Level::Overview => format!("{} groups", out.groups.len()),
        Level::Group(n) => out.groups[n].title.clone(),
        Level::Links(_) => "Related".into(),
        Level::Search => "Find edits".into(),
        Level::File(n) => name(Path::new(&out.files[n].path)),
        Level::Unchecked => "Unchecked".into(),
    };
    let bar = row()
        .h(px(32.))
        .gap(px(2.))
        .flex_none()
        .when(q.level != Level::Overview, |d| {
            d.child(tool("arrow-left", "All groups", guided(G::Overview), cx))
        });
    if q.level == Level::Search
        && let Some(field) = &q.search
    {
        return bar.child(text_field(field).flex_1());
    }
    bar.child(fitted(title, true).font_weight(FontWeight::SEMIBOLD))
        .child(tools(q, cx))
}

pub(super) fn footer(q: &Queue, id: usize, threads: usize, cx: &Cx) -> Div {
    let out = &q.outline;
    let checked = q.checked.len();
    let total = out.edits.len();
    let visited = q.visited.len();
    let files = out.files.len();
    let links = out.edits[id]
        .links
        .iter()
        .map(|(i, _)| i)
        .collect::<HashSet<_>>()
        .len();
    let remaining = total - checked;
    let progress = if remaining == 0 { SUCCESS } else { MUTED };
    row()
        .h(px(33.))
        .flex_none()
        .gap(px(2.))
        .border_t_1()
        .border_color(tone(LINE))
        .child(
            click("unchecked", guided(G::Unchecked), cx)
                .debug_selector(|| "group-unchecked".into())
                .px(px(5.))
                .gap(px(4.))
                .h(px(25.))
                .when(q.level == Level::Unchecked, |d| d.bg(tone(SELECTED)))
                .child(icon("task").text_color(tone(progress)))
                .child(dim(format!("{checked}/{total}")).text_color(tone(progress)))
                .tooltip(move |w, cx| {
                    Tooltip::new(format!(
                        "{checked} of {total} edits checked\nShow {remaining} unchecked"
                    ))
                    .build(w, cx)
                }),
        )
        .child(
            click("group-file", guided(G::File), cx)
                .debug_selector(|| "group-file".into())
                .gap(px(4.))
                .px(px(5.))
                .h(px(25.))
                .when(matches!(q.level, Level::File(_)), |d| d.bg(tone(SELECTED)))
                .child(icon("file").size(px(14.)))
                .child(dim(format!("{visited}/{files}")))
                .tooltip(move |w, cx| {
                    Tooltip::new(format!(
                        "Edits in this file\n{visited} of {files} files opened"
                    ))
                    .build(w, cx)
                }),
        )
        .child(spacer())
        .when(threads > 0, |d| {
            d.child(
                click(
                    "groups-discussion",
                    pulls::pr(vcs::pulls::Action::Tab(vcs::pulls::Tab::Comments)),
                    cx,
                )
                .gap(px(3.))
                .h(px(26.))
                .px(px(4.))
                .child(icon("messages").text_color(tone(LINK)))
                .child(threads.to_string())
                .tooltip(move |w, cx| {
                    Tooltip::new(format!("{threads} unresolved threads")).build(w, cx)
                }),
            )
        })
        .when(links > 0, |d| {
            d.child(
                click("group-related", guided(G::Related), cx)
                    .debug_selector(|| "group-related".into())
                    .gap(px(3.))
                    .h(px(26.))
                    .px(px(4.))
                    .when(matches!(q.level, Level::Links(_)), |d| d.bg(tone(SELECTED)))
                    .child(icon("branch"))
                    .child(links.to_string())
                    .tooltip(move |w, cx| {
                        Tooltip::new(format!("{links} related edits")).build(w, cx)
                    }),
            )
        })
}
