mod controls;
mod preview;
use super::*;
use gpui_component::slider::{Slider, SliderEvent, SliderState};
use palette::{ALL, PRESETS, harmony, hex, pack, parse, value};

const SAMPLE: &str = r#"// Review a project's pending changes
type Project = { name: string; changes: number };

export function review(project: Project) {
  const ready = project.changes > 0;
  return ready ? project.name : "No changes";
}"#;

pub(crate) struct ColorEditor {
    pub(super) selected: Token,
    input: Field,
    sliders: [Entity<SliderState>; 3],
    pub(in crate::app) sample: Field,
}
impl ColorEditor {
    pub fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let input = cx.new(|cx| InputState::new(w, cx));
        cx.subscribe_in(&input, w, |v, field, event: &InputEvent, w, cx| {
            if !v.options.open || !matches!(event, InputEvent::Change) {
                return;
            }
            let Some(color) = parse(&field.read(cx).value()) else {
                cx.notify();
                return;
            };
            let key = v.options.color.selected;
            if color != v.options.draft.palette.get(key) {
                v.options.draft.palette.set(key, color);
                v.options.color.set_sliders(color, w, cx);
                v.preview(cx);
            }
        })
        .detach();
        let sliders = std::array::from_fn(|i| {
            let slider = cx.new(|_| {
                SliderState::new()
                    .max(if i == 0 { 360. } else { 100. })
                    .step(1.)
            });
            cx.subscribe_in(&slider, w, |v, _, _: &SliderEvent, w, cx| {
                let color = v.options.color.slider_color(cx);
                v.options.draft.palette.set(v.options.color.selected, color);
                v.options.color.set_hex(color, w, cx);
                v.preview(cx)
            })
            .detach();
            slider
        });
        Self {
            selected: ACCENT,
            input,
            sliders,
            sample: code_input("typescript", SAMPLE.to_owned(), w, cx),
        }
    }
    fn slider_color(&self, cx: &App) -> u32 {
        let [h, s, l] = self
            .sliders
            .each_ref()
            .map(|slider| slider.read(cx).value().start());
        pack(hsla(h / 360., s / 100., l / 100., 1.))
    }
    fn set_sliders(&self, color: u32, w: &mut Window, cx: &mut Cx) {
        let h = Hsla::from(rgb(color));
        for (slider, n) in self
            .sliders
            .iter()
            .zip([h.h * 360., h.s * 100., h.l * 100.])
        {
            slider.update(cx, |v, cx| v.set_value(n.round(), w, cx))
        }
    }
    fn set_hex(&self, color: u32, w: &mut Window, cx: &mut Cx) {
        self.input
            .update(cx, |field, cx| field.set_value(hex(color), w, cx))
    }
    pub fn sync(&self, w: &mut Window, cx: &mut Cx) {
        self.set_sliders(value(self.selected), w, cx);
        self.set_hex(value(self.selected), w, cx);
    }
    pub fn valid(&self, cx: &App) -> bool {
        parse(&self.input.read(cx).value()).is_some()
    }
}
fn swatch(c: u32, size: f32) -> Div {
    div()
        .size(px(size))
        .flex_none()
        .bg(rgb(c))
        .rounded(px(5.))
        .border_1()
        .border_color(tone(EDGE))
}

impl Ide {
    fn preview(&self, cx: &mut Cx) {
        self.options.draft.apply(cx);
        cx.notify()
    }
    fn set_color(&mut self, c: u32, w: &mut Window, cx: &mut Cx) {
        self.options
            .draft
            .palette
            .set(self.options.color.selected, c);
        self.preview(cx);
        self.options.color.sync(w, cx);
    }
    fn presets(&self, compact: bool, cx: &Cx) -> Div {
        let p = &self.options.draft.palette;
        row()
            .gap(px(8.))
            .flex_none()
            .children(PRESETS.iter().enumerate().map(|(i, name)| {
                plain_control(("preset", i), cx, move |v, w, cx| {
                    v.options.draft.palette = palette::Palette {
                        preset: i,
                        ..Default::default()
                    };
                    v.preview(cx);
                    v.options.color.sync(w, cx);
                })
                .flex_1()
                .h(px(if compact { 32. } else { 48. }))
                .gap(px(8.))
                .justify_center()
                .border_1()
                .bg(rgb(BG.base(i)))
                .hover(move |d| d.border_color(rgb(INK.base(i))))
                .active(|d| d.border_color(tone(LINK)))
                .border_color(tone(if i == p.preset { LINK } else { EDGE }))
                .child(
                    row().gap(px(2.)).children(
                        [ACCENT, KEYWORD, STRING]
                            .map(|k| div().size(px(9.)).rounded_full().bg(rgb(k.base(i)))),
                    ),
                )
                .child(div().text_color(rgb(INK.base(i))).child(*name))
            }))
    }
    fn color_list(&self, cx: &Cx) -> Div {
        let selected = self.options.color.selected;
        let mut list = col()
            .id((
                "color-list",
                ALL.iter()
                    .position(|k| k.group() == selected.group())
                    .unwrap_or_default(),
            ))
            .flex_1()
            .gap(px(1.))
            .p(px(7.))
            .pr(px(12.));
        for &k in ALL.iter().filter(|k| k.group() == selected.group()) {
            list = list.child(
                control(("token", k as usize), cx, move |v, w, cx| {
                    v.options.color.selected = k;
                    v.options.color.sync(w, cx);
                })
                .map(|d| self.options.color_targets[k as usize].track(d))
                .flex_none()
                .h(px(31.))
                .gap(px(8.))
                .px(px(8.))
                .when(k == selected, |d| d.bg(tone(SELECTED)))
                .child(swatch(value(k), 16.))
                .child(div().truncate().child(k.name()))
                .child(spacer())
                .when(
                    self.options.draft.palette.overrides.contains_key(k.id()),
                    |d| d.child(div().rounded_full().bg(tone(LINK)).size(px(5.))),
                )
                .when(k == selected, |d| d.child(icon("check").size(px(13.)))),
            );
        }
        col()
            .h_full()
            .w(relative(0.39))
            .bg(tone(MENU))
            .rounded(px(11.))
            .border_1()
            .border_color(tone(EDGE))
            .child(scrolling(list, &self.options.color_scroll))
    }
}
