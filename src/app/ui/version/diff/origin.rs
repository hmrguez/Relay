use super::super::groups::{chip, guided};
use super::*;
use vcs::groups::Action as G;

impl Ide {
    pub(super) fn origin_button(&self, cx: &Cx) -> Option<Stateful<Div>> {
        let q = self.active_groups()?;
        let origin = q.outline.origins.get(&q.current?)?;
        let tip = format!(
            "Compare with origin\n{}\n{}",
            origin.locations.join(" → "),
            origin.label
        );
        Some(
            click("compare-origin", guided(G::Compare(true)), cx)
                .debug_selector(|| "compare-origin".into())
                .h(px(24.))
                .px(px(7.))
                .gap(px(4.))
                .rounded_full()
                .flex_none()
                .bg(Hsla::from(tone(LINK)).opacity(0.12))
                .text_color(tone(LINK))
                .text_size(px(12.))
                .child(icon("file-history").text_color(tone(LINK)).size(px(14.)))
                .child("Origin")
                .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
        )
    }
    // Separate surface: no synthetic revision, thread gutter or comment targets.
    pub(super) fn origin_view(&self, cx: &Cx) -> Option<Div> {
        let q = self.active_groups().filter(|q| q.comparing)?;
        let id = q.current?;
        let origin = q.outline.origins.get(&id)?.clone();
        let mut bar = strip().gap(px(6.)).px(px(7.)).child(
            tool(
                "arrow-left",
                "Return to diff",
                guided(G::Compare(false)),
                cx,
            )
            .debug_selector(|| "back-to-source".into()),
        );
        for side in 0..2 {
            if side == 1 {
                bar = bar.child(icon("arrow-right"))
            }
            let location = &origin.locations[side];
            let (path, line) = location.rsplit_once(" L")?;
            let tip = format!(
                "{} · {location}\n{}",
                ["Before", "After"][side],
                origin.label
            );
            let item = if let Some(target) = origin.targets[side] {
                click(("origin-side", side), guided(G::Select(target)), cx)
            } else {
                row().id(("origin-side", side))
            };
            let path = Path::new(path);
            bar = bar.child(
                item.flex_1()
                    .gap(px(5.))
                    .px(px(5.))
                    .h(px(28.))
                    .child(file_icon(path))
                    .child(fitted(name(path), true))
                    .child(dim(format!("L{line}")).text_size(px(12.)))
                    .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
            );
        }
        if let Some(warning) = origin.warning {
            bar = bar.child(chip(warning.into(), WARNING));
        }
        let view = panel()
            .flex_1()
            .text_size(px(13.))
            .child(bar.child(chip("Read-only".into(), MUTED)));
        let list = uniform_list(
            ("origin-lines", id),
            origin.rows.len(),
            cx.processor(move |_, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|i| {
                        let (old, new, text) = origin.rows.get(i)?;
                        let number = |n: &Option<usize>| {
                            dim(n.map(|n| n.to_string()).unwrap_or_default())
                                .w(px(52.))
                                .text_right()
                        };
                        Some(
                            row()
                                .w_full()
                                .h(px(22.))
                                .gap(px(8.))
                                .font_family(Theme::global(cx).mono_font_family.clone())
                                .when(old.is_none(), |d| d.bg(tone(ADDED)))
                                .when(new.is_none(), |d| d.bg(tone(REMOVED)))
                                .child(number(old))
                                .child(number(new))
                                .child(
                                    div()
                                        .id(("origin-text", i))
                                        .overflow_x_scroll()
                                        .whitespace_nowrap()
                                        .child(text.clone()),
                                ),
                        )
                    })
                    .collect()
            }),
        )
        .flex_1()
        .w_full();
        Some(view.child(list))
    }
}
