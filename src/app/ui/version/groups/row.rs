use super::*;

pub(super) enum Labels {
    Overview(HashSet<String>),
    SingleFile,
    Mixed,
}

pub(super) fn labels(q: &Queue, current: usize) -> Labels {
    let out = &q.outline;
    match q.level {
        Level::Overview => {
            // Only spend row space on parent paths when two files share a name.
            let mut seen = HashSet::new();
            let mut duplicates = HashSet::new();
            for file in &out.files {
                let path = Path::new(&file.path);
                if !seen.insert(path.file_name()) {
                    duplicates.insert(name(path));
                }
            }
            Labels::Overview(duplicates)
        }
        Level::File(_) => Labels::SingleFile,
        Level::Group(n)
            if out.groups[n]
                .members
                .iter()
                .all(|&id| out.edits[id].file == out.edits[current].file) =>
        {
            Labels::SingleFile
        }
        _ => Labels::Mixed,
    }
}

// Inside a symbol the actual change distinguishes neighboring edits. The
// sidebar title already identifies the owner. Never copy a whole hunk here.
fn preview(q: &Queue, id: usize) -> Option<String> {
    let out = &q.outline;
    let edit = &out.edits[id];
    let (left, _) = edit.target()?;
    let side = usize::from(!left);
    let source = out.files[edit.file].source.as_ref().ok()?;
    let text = &source.text[side][edit.spans[side].bytes.clone()];
    let mut lines = text
        .lines()
        .take(5)
        .map(str::trim)
        .filter(|line| line.contains(char::is_alphanumeric));
    let first = lines.next()?;
    let line = if first == "return (" {
        lines.next().unwrap_or(first)
    } else {
        first
    };
    Some(line.chars().take(120).collect())
}

pub(super) fn group_row(
    ide: &Ide,
    q: &Queue,
    id: usize,
    labels: &Labels,
    cx: &Cx,
) -> Option<Stateful<Div>> {
    let out = &q.outline;
    let e = out.edits.get(id)?;
    let group = &out.groups[out.owners[id]];
    let path = Path::new(&out.files[e.file].path);
    let position = e.target().map_or_else(String::new, |(left, n)| {
        format!("{}L{n}", if left { "−" } else { "" })
    });
    let reason = if let Level::Links(from) = q.level {
        out.edits[from]
            .links
            .iter()
            .filter(|(to, _)| *to == id)
            .map(|(_, why)| why.as_str())
            .collect::<Vec<_>>()
            .join(" · ")
    } else {
        e.reason.clone()
    };
    let tip = format!("{}\n{}  {position}\n{reason}", group.title, path.display());
    let ink = if e.rank == 0 { WARNING } else { MUTED };
    let mut item = list_item(("group-edit", id), guided(G::Select(id)), cx)
        .debug_selector(move || format!("group-edit-{id}"))
        .w_full()
        .h(px(29.))
        .px(px(5.))
        .gap(px(5.))
        .text_size(px(13.))
        .when(q.selected() == Some(id), |d| d.bg(tone(SELECTED)));
    if let Labels::Overview(duplicates) = labels {
        let total = group.members.len();
        let done = group
            .members
            .iter()
            .filter(|m| q.checked.contains(m))
            .count();
        let count = if done == 0 {
            total.to_string()
        } else {
            format!("{done}/{total}")
        };
        item = item
            .child(icon("chevron-right").size(px(13.)))
            .when_else(
                group.title == "Unconnected changes",
                |d| d.child(icon("stack")),
                |d| d.child(file_icon(path)),
            )
            .child(
                if duplicates.contains(&group.title) && group.title == name(path) {
                    file_label(path)
                } else {
                    fitted(group.title.clone(), group.title == name(path))
                },
            )
            .child(
                if total == 1 && done == 0 && out.files[e.file].source.is_err() {
                    chip("Unavailable".into(), WARNING)
                } else if total == 1 && done == 0 && !position.is_empty() {
                    dim(position)
                        .text_color(tone(ink))
                        .text_size(px(11.))
                        .flex_none()
                } else {
                    chip(count, if done == total { SUCCESS } else { ink })
                },
            );
    } else {
        let single_file = matches!(labels, Labels::SingleFile);
        let checked = q.checked.contains(&id);
        let pinned = q.folds.promoted.contains(&id);
        let batch = out.batches.get(&id).filter(|b| {
            matches!(q.level, Level::Group(_))
                && !pinned
                && b.members.iter().any(|m| q.folds.hidden.contains(m))
        });
        let label = if let Some(batch) = batch {
            fitted(batch.label.clone(), false)
        } else if single_file && let Some(line) = preview(q, id) {
            fitted(line, false)
        } else if !e.symbol.is_empty() {
            fitted(e.symbol.clone(), false)
        } else {
            file_label(path)
        };
        item = item
            .child(
                click(("check-edit", id), guided(G::Check(id)), cx)
                    .debug_selector(move || format!("check-edit-{id}"))
                    .size(px(17.))
                    .flex_none()
                    .justify_center()
                    .child(commit::check(checked))
                    .tooltip(move |w, cx| {
                        Tooltip::new(if checked {
                            "Uncheck edit"
                        } else {
                            "Check edit locally"
                        })
                        .build(w, cx)
                    }),
            )
            .when(!single_file, |d| d.child(file_icon(path)))
            .child(label.when(checked, |d| d.opacity(0.6)))
            .when(pinned, |d| {
                d.child(icon("star").size(px(13.)).text_color(tone(LINK)))
            })
            .when_some(batch, |d, b| {
                d.child(chip(format!("×{}", b.members.len()), LINK))
            })
            .when(!checked && reason.starts_with("Exception · "), |d| {
                d.child(chip("Exception".into(), WARNING))
            })
            .child(
                dim(position)
                    .text_size(px(11.))
                    .flex_none()
                    .when(!checked, |d| d.text_color(tone(ink))),
            );
    }
    Some(ide.full_label(item, tip))
}
