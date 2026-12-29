use super::*;

impl Ide {
    pub(super) fn test_tree(&self, results: &TestResults, cx: &Cx) -> Div {
        let mut rows = vec![];
        for (i, suite) in results.suites.iter().enumerate() {
            let cases = suite
                .cases
                .iter()
                .enumerate()
                .filter(|(_, c)| results.filter.is_none_or(|filter| c.status == filter));
            if cases.clone().next().is_none() {
                continue;
            }
            rows.push((i, None));
            if !results.collapsed.contains(&i) {
                rows.extend(cases.map(|(j, _)| (i, Some(j))));
            }
        }
        if rows.is_empty() {
            return col().flex_1().p(px(14.)).child(dim("No matching tests"));
        }
        let list = uniform_list(
            "test-tree",
            rows.len(),
            cx.processor(move |v, range: std::ops::Range<usize>, _, cx| {
                let mut items = vec![];
                let Some(r) = v
                    .shells
                    .tabs
                    .get(v.shells.selected)
                    .and_then(|t| t.results.as_ref())
                else {
                    return items;
                };
                for index in range {
                    let (i, case) = rows[index];
                    let suite = &r.suites[i];
                    let item = control(("test-row", index), cx, move |v, _, _| {
                        let Some(r) = v.results_mut() else { return };
                        if let Some(j) = case {
                            r.selected = Some((i, j));
                            r.detail = ScrollHandle::new();
                        } else if !r.collapsed.remove(&i) {
                            r.collapsed.insert(i);
                        }
                    })
                    .h(px(27.))
                    .w_full()
                    .gap(px(6.))
                    .pr(px(10.));
                    let item = if let Some(j) = case {
                        let c = &suite.cases[j];
                        let (glyph, color, _) = style(c.status);
                        item.debug_selector(move || format!("test-case-{i}-{j}"))
                            .pl(px(29.))
                            .when(r.selected == Some((i, j)), |d| d.bg(tone(SELECTED)))
                            .child(icon(glyph).text_color(tone(color)))
                            .child(fitted(c.name.clone(), false))
                            .when_some(c.duration, |d, ms| {
                                d.child(dim(format!("{ms:.0} ms")).text_size(px(12.)))
                            })
                    } else {
                        let path = suite.file.strip_prefix(&v.root).unwrap_or(&suite.file);
                        let glyph = if r.collapsed.contains(&i) {
                            "chevron-right"
                        } else {
                            "chevron-down"
                        };
                        item.debug_selector(move || format!("test-suite-{i}"))
                            .pl(px(7.))
                            .child(icon(glyph))
                            .child(
                                fitted(path.display().to_string(), true)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(dim(suite.cases.len().to_string()).text_size(px(12.)))
                    };
                    items.push(item);
                }
                items
            }),
        )
        .track_scroll(results.scroll.clone())
        .w_full()
        .flex_1();
        col().flex_1().p(px(5.)).child(list)
    }
}
