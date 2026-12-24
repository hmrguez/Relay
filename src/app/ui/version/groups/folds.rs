use super::*;

pub(super) fn controls(q: &Queue, id: usize, cx: &Cx) -> Div {
    let mut bar = row().flex_none().gap(px(1.));
    if matches!(q.level, Level::Group(_)) && q.folds.enabled.contains(&id) {
        let batch = &q.outline.batches[&id];
        let count = batch
            .members
            .iter()
            .filter(|i| q.folds.hidden.contains(i))
            .count();
        let pinned = q.folds.promoted.contains(&id);
        let (glyph, title) = if count > 0 {
            ("chevron-right", format!("Show {count} more"))
        } else {
            ("chevron-down", "Collapse set".into())
        };
        let sites = batch
            .members
            .iter()
            .take(6)
            .map(|&m| {
                let e = &q.outline.edits[m];
                format!(
                    "{}  L{}",
                    q.outline.files[e.file].path, e.spans[1].lines.start
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let extra = batch.members.len().saturating_sub(6);
        let suffix = if extra == 0 {
            String::new()
        } else {
            format!("\n+{extra} more")
        };
        let tip = format!("{title}\n{sites}{suffix}");
        bar = bar
            .child(
                click("toggle-set", guided(G::ToggleSet), cx)
                    .debug_selector(|| "toggle-set".into())
                    .h(px(24.))
                    .px(px(5.))
                    .gap(px(2.))
                    .bg(tone(RAISED))
                    .child(icon(glyph).size(px(13.)))
                    .when(count > 0, |d| d.child(format!("+{count}")))
                    .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
            )
            .child(
                tool(
                    "star",
                    if pinned {
                        "Unpin edit"
                    } else {
                        "Keep edit open"
                    },
                    guided(G::Promote),
                    cx,
                )
                .debug_selector(|| "promote-edit".into())
                .when(pinned, |d| d.bg(tone(SELECTED))),
            );
    }
    bar.when(!q.folds.hidden.is_empty(), |d| {
        d.child(
            tool(
                "unfold-lines",
                "Expand all repeated edits",
                guided(G::ExpandAll),
                cx,
            )
            .debug_selector(|| "expand-sets".into()),
        )
    })
}
