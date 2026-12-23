use super::*;
use std::cell::Cell;

impl Render for Markdown {
    fn render(&mut self, _: &mut Window, cx: &mut ContextMd) -> impl IntoElement {
        if self.doc.blocks.is_empty() {
            return col()
                .size_full()
                .justify_center()
                .items_center()
                .child(dim("Loading preview…"));
        }
        let state = self.list.clone();
        let reset = std::mem::take(&mut self.remeasure);
        let width = Rc::new(Cell::new(None));
        let measuring = width.clone();
        // On a width change GPUI invalidates all heights. measure_all visits
        // every row in order, then runs the ordinary visible-row layout.
        // Our final "add paragraph" row ends the measurement pass.
        let measure = canvas(
            move |bounds, _, _| {
                if reset || bounds.size.width != state.viewport_bounds().size.width {
                    measuring.set(Some(bounds.size.width));
                    state.measure_all();
                }
            },
            |_, _, _, _| {},
        );
        let render = cx.processor(move |v, i, w, cx| {
            if i == v.doc.blocks.len() {
                width.set(None);
            } else if let Some(width) = width.get()
                && let Some(height) = v.measure_block(i, width, w, cx)
            {
                return div().w_full().h(height).into_any_element();
            }
            v.block(i, w, cx).into_any_element()
        });
        self.selection
            .gestures(&self.list, cx, |v| {
                v.selection.copy(|_| Some(&v.doc.blocks))
            })
            .size_full()
            .relative()
            .child(measure.absolute().inset_0())
            .child(list(self.list.clone(), render).size_full())
            .vertical_scrollbar(&self.list)
    }
}

impl Markdown {
    fn measure_block(&self, i: usize, width: Pixels, w: &Window, cx: &App) -> Option<Pixels> {
        if self.editing.as_ref().is_some_and(|e| e.index == i) {
            return None;
        }
        let block = &self.doc.blocks[i];
        let inline = self.prepared.get(block)?;
        let compact = self.compact.get();
        let (font, height) = reading::type_size(block.kind, self.is_title(i), compact);
        let inset = match block.kind {
            Kind::Text | Kind::Heading(_) => 0.,
            Kind::Bullet => 27.,
            Kind::Task(_) => 25.,
            Kind::Quote => 18.,
            _ => return None,
        };
        let available =
            width.min(px(reading::WIDTH + 94.)) - px(if compact { 64. } else { 94. }) - px(inset);
        if available <= px(0.) {
            return None;
        }
        let h = inline.height(block.kind, font, height, available, w, cx)?;
        let top = if i == 0 {
            if compact { 20. } else { 44. }
        } else {
            reading::gap(&self.doc.blocks, i)
        };
        Some(px(top) + h)
    }
}

#[cfg(test)]
mod tests {
    use super::{Markdown, code_input};
    use gpui::{TestAppContext, px, size};

    #[gpui::test]
    fn fast_measurement_matches_full_layout_after_resize(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut doc = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let text = "Long **word** with `code` and café. ".repeat(5);
            let section = format!("## {text}\n\n{text}\n\n- {text}\n- [x] {text}\n\n> {text}\n\n");
            let raw = code_input("markdown", section.repeat(7), w, cx);
            let md = Markdown::new(raw, cx);
            doc = Some(md.clone());
            gpui_component::Root::new(md, w, cx)
        });
        let doc = doc.unwrap();
        cx.run_until_parked();
        for width in [340., 440., 560., 750., 1000.] {
            cx.update(|_, cx| doc.read(cx).compact.set(width < 450.));
            cx.simulate_resize(size(px(width), px(420.)));
            cx.run_until_parked();
            let list = cx.update(|_, cx| doc.read(cx).list.clone());
            let heights = || {
                (0..list.item_count())
                    .map(|i| list.bounds_for_item(i).unwrap().size.height)
                    .collect::<Vec<_>>()
            };
            let measured = heights();
            cx.update(|_, cx| {
                doc.update(cx, |v, cx| {
                    v.list.reset(v.list.item_count());
                    v.list.clone().measure_all();
                    cx.notify();
                })
            });
            cx.run_until_parked();
            assert_eq!(measured, heights(), "width {width}");
            assert!(cx.debug_bounds("read-0").is_some());
        }
    }
}
