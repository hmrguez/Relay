use super::*;

const ICON_SIZE: f32 = 14.;
const GAP: f32 = 5.;

#[derive(IntoElement)]
pub(in crate::app::ui::data) struct Header {
    pub index: usize,
    pub column: database::Column,
    pub width: f32,
}

impl Header {
    pub fn width(column: &database::Column) -> f32 {
        let icons = u8::from(column.primary_key) + u8::from(column.foreign_key);
        column.name.chars().count() as f32 * 7.8 + f32::from(icons) * (ICON_SIZE + GAP)
    }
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
            .gap(px(GAP))
            .when(self.column.primary_key, |d| {
                d.child(
                    icon("primary-key")
                        .size(px(ICON_SIZE))
                        .text_color(tone(YELLOW))
                        .debug_selector(|| format!("primary-key-{i}")),
                )
            })
            .when(self.column.foreign_key, |d| {
                d.child(
                    icon("foreign-key")
                        .size(px(ICON_SIZE))
                        .text_color(tone(LINK))
                        .debug_selector(|| format!("foreign-key-{i}")),
                )
            })
            .child(div().truncate().child(self.column.name))
            .map(|d| track(d, target, &hover))
            .on_scroll_wheel(move |_, _, cx| scroll.update(cx, Hover::clear))
            .when(state.cell == Some(target) && state.pending.is_none(), |d| {
                let mut detail = self.column.data_type;
                if self.column.primary_key {
                    detail.push_str("  ·  Primary key");
                }
                if self.column.foreign_key {
                    detail.push_str("  ·  Foreign key");
                }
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
                    .child(detail);
                d.child(popover(popup, state.origin, w))
            })
    }
}
