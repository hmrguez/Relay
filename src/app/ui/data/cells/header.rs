use super::*;

#[derive(IntoElement)]
pub(in crate::app::ui::data) struct Header {
    pub index: usize,
    pub column: database::Column,
    pub width: f32,
}

impl RenderOnce for Header {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let i = self.index;
        let target = Target::Header(i);
        let hover = w.use_keyed_state(("header-hover", i), cx, |_, _| Hover::default());
        let scroll = hover.clone();
        let state = hover.read(cx);
        column(self.width)
            .id(("header", i))
            .debug_selector(|| format!("column-{i}"))
            .relative()
            .h_full()
            .flex()
            .items_center()
            .child(div().truncate().child(self.column.name))
            .map(|d| track(d, target, &hover))
            .on_scroll_wheel(move |_, _, cx| scroll.update(cx, Hover::clear))
            .when(state.cell == Some(target) && state.pending.is_none(), |d| {
                let popup = div()
                    .debug_selector(|| format!("column-type-{i}"))
                    .flex_none()
                    .max_w(px(400.).min(w.viewport_size().width - px(16.)))
                    .whitespace_normal()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(tone(EDGE))
                    .shadow_md()
                    .bg(tone(MENU))
                    .text_color(tone(INK))
                    .text_size(px(12.))
                    .px(px(10.))
                    .py(px(6.))
                    .child(self.column.data_type);
                d.child(popover(popup, state.origin, w))
            })
    }
}
