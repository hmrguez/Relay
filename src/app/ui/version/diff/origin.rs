use super::super::groups::guided;
use super::*;
use vcs::groups::Action as G;

impl Ide {
    // Separate surface: no synthetic revision, thread gutter or comment targets.
    pub(super) fn origin_view(&self, cx: &Cx) -> Option<Div> {
        let q = self.active_groups().filter(|q| q.comparing)?;
        let id = q.current?;
        let origin = q.outline.origins.get(&id)?.clone();
        let mut view = panel().flex_1().text_size(px(13.)).child(
            strip()
                .px(px(10.))
                .gap(px(8.))
                .child(
                    click("back-to-source", guided(G::Compare(false)), cx)
                        .debug_selector(|| "back-to-source".into())
                        .text_color(tone(LINK))
                        .child("Return to diff"),
                )
                .child(fitted(origin.label.clone(), false))
                .child(dim("Read-only")),
        );
        for side in 0..2 {
            let label = format!("{}  {}", ["Before", "After"][side], origin.locations[side]);
            let mut item = row().h(px(26.)).flex_none().px(px(10.));
            if let Some(target) = origin.targets[side] {
                item = item.child(
                    click(("origin-side", side), guided(G::Select(target)), cx)
                        .text_color(tone(LINK))
                        .child(label),
                );
            } else {
                item = item.child(dim(label))
            }
            view = view.child(item);
        }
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
                                .h(px(21.))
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
