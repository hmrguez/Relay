use super::*;

pub(super) fn controls(q: &Queue, id: usize, cx: &Cx) -> Option<Div> {
    let all = !q.folds.hidden.is_empty();
    let mut bar = row()
        .h(px(26.))
        .gap(px(8.))
        .flex_none()
        .text_color(tone(LINK));
    if matches!(q.level, Level::Group(_)) && q.folds.enabled.contains(&id) {
        let batch = &q.outline.batches[&id];
        let count = batch
            .members
            .iter()
            .filter(|i| q.folds.hidden.contains(i))
            .count();
        let label = if count > 0 {
            format!("Show {count} more")
        } else {
            "Collapse set".into()
        };
        let pin = if q.folds.promoted.contains(&id) {
            "Unpin"
        } else {
            "Keep open"
        };
        let sites = batch
            .members
            .iter()
            .map(|&m| {
                let e = &q.outline.edits[m];
                format!(
                    "{} · {} L{}",
                    e.symbol, q.outline.files[e.file].path, e.spans[1].lines.start
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        bar = bar
            .child(
                click("toggle-set", guided(G::ToggleSet), cx)
                    .debug_selector(|| "toggle-set".into())
                    .child(label)
                    .tooltip(move |w, cx| Tooltip::new(sites.clone()).build(w, cx)),
            )
            .child(
                click("promote-edit", guided(G::Promote), cx)
                    .debug_selector(|| "promote-edit".into())
                    .child(pin),
            );
    } else if !all {
        return None;
    }
    if all {
        bar = bar.child(spacer()).child(
            click("expand-sets", guided(G::ExpandAll), cx)
                .debug_selector(|| "expand-sets".into())
                .child("Expand all"),
        );
    }
    Some(bar)
}
