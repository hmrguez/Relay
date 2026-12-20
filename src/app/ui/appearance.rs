use super::options::{control, scrolling, title};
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
    sample: Field,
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
    fn presets(&self, cx: &Cx) -> Div {
        let p = &self.options.draft.palette;
        row()
            .gap(px(8.))
            .flex_none()
            .children(PRESETS.iter().enumerate().map(|(i, name)| {
                control(("preset", i), cx, move |v, w, cx| {
                    v.options.draft.palette = palette::Palette {
                        preset: i,
                        ..Default::default()
                    };
                    v.preview(cx);
                    v.options.color.sync(w, cx);
                })
                .flex_1()
                .h(px(48.))
                .gap(px(8.))
                .justify_center()
                .border_1()
                .bg(rgb(BG.base(i)))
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
    fn color_controls(&self, cx: &Cx) -> Div {
        let e = &self.options.color;
        let key = e.selected;
        let color = value(key);
        let other = match key {
            ACCENT => ON_ACCENT,
            ON_ACCENT => ACCENT,
            TERM_BG => TERM_FG,
            EDITOR | ACTIVE_LINE | ADDED | REMOVED | MODIFIED => CODE,
            _ if key.group() == "Terminal" => TERM_BG,
            _ if matches!(key.group(), "Syntax" | "Editor") => EDITOR,
            FRAME | BG | MENU | RAISED | SELECTED | HOVER => INK,
            _ => BG,
        };
        let ratio = palette::contrast(color, value(other));
        let mut edit = col()
            .h_full()
            .flex_1()
            .gap(px(12.))
            .p(px(16.))
            .bg(tone(MENU))
            .rounded(px(11.))
            .border_1()
            .border_color(tone(EDGE))
            .child(
                row()
                    .gap(px(7.))
                    .child(heading(key.name()))
                    .child(spacer())
                    .child(
                        control("reset-color", cx, move |v, w, cx| {
                            v.set_color(key.base(v.options.draft.palette.preset), w, cx)
                        })
                        .p(px(5.))
                        .gap(px(6.))
                        .child(icon("undo-2").size(px(13.)))
                        .child(dim("Reset")),
                    ),
            )
            .child(
                row()
                    .gap(px(10.))
                    .child(swatch(color, 34.))
                    .child(
                        row()
                            .h(px(34.))
                            .flex_1()
                            .rounded(px(8.))
                            .bg(tone(RAISED))
                            .border_1()
                            .border_color(tone(if e.valid(cx) { EDGE } else { DANGER }))
                            .px(px(10.))
                            .in_focus(|d| d.border_color(tone(LINK)))
                            .child(
                                Input::new(&e.input)
                                    .appearance(false)
                                    .p_0()
                                    .bordered(false)
                                    .text_size(px(13.))
                                    .font_family(Theme::global(cx).mono_font_family.clone()),
                            ),
                    )
                    .child(
                        control("copy-hex", cx, move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(hex(color)))
                        })
                        .p(px(6.))
                        .child(icon("copy"))
                        .tooltip(|w, cx| Tooltip::new("Copy hex value").build(w, cx)),
                    ),
            );
        for (i, (label, slider)) in ["Hue", "Saturation", "Lightness"]
            .into_iter()
            .zip(&e.sliders)
            .enumerate()
        {
            let n = slider.read(cx).value().start();
            edit = edit.child(
                keyboard_control(row().id(("color-slider", i)))
                    .rounded(px(5.))
                    .on_key_down(cx.listener(move |v, event: &KeyDownEvent, w, cx| {
                        let step = if event.keystroke.modifiers.shift {
                            10.
                        } else {
                            1.
                        };
                        let max = if i == 0 { 360. } else { 100. };
                        let value = match event.keystroke.key.as_str() {
                            "left" | "down" => n - step,
                            "right" | "up" => n + step,
                            "home" => 0.,
                            "end" => max,
                            _ => return,
                        };
                        v.options.color.sliders[i]
                            .update(cx, |s, cx| s.set_value(value.clamp(0., max), w, cx));
                        let color = v.options.color.slider_color(cx);
                        v.options.draft.palette.set(v.options.color.selected, color);
                        v.options.color.set_hex(color, w, cx);
                        v.preview(cx);
                        cx.stop_propagation();
                        w.prevent_default();
                    }))
                    .gap(px(11.))
                    .h(px(23.))
                    .child(dim(label).w(px(74.)))
                    .child(div().flex_1().child(Slider::new(slider)))
                    .child(
                        div()
                            .w(px(40.))
                            .text_right()
                            .text_size(px(12.))
                            .child(format!("{n:.0}{}", if i == 0 { "°" } else { "%" })),
                    ),
            );
        }
        let mut suggestions = row().gap(px(6.));
        for (i, (angle, label)) in [
            (30., "Analogous +30°"),
            (-30., "Analogous −30°"),
            (120., "Triad +120°"),
            (-120., "Triad −120°"),
            (180., "Complement 180°"),
        ]
        .into_iter()
        .enumerate()
        {
            let c = harmony(color, angle);
            suggestions = suggestions.child(
                control(("harmony", i), cx, move |v, w, cx| v.set_color(c, w, cx))
                    .h(px(29.))
                    .flex_1()
                    .p(px(2.))
                    .child(div().size_full().rounded(px(6.)).bg(rgb(c)))
                    .tooltip(move |w, cx| {
                        Tooltip::new(format!("{label}   {}", hex(c))).build(w, cx)
                    }),
            );
        }
        edit.child(div().h(px(1.)).bg(tone(EDGE)))
            .child(
                row()
                    .child(heading("Color harmonies"))
                    .child(spacer())
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(tone(MUTED))
                            .child(format!("{ratio:.1}∶1 vs {}", other.name())),
                    ),
            )
            .child(suggestions)
            .child(
                div()
                    .text_size(px(12.))
                    .whitespace_normal()
                    .text_color(tone(MUTED))
                    .child("Analogous, triadic and complementary hues."),
            )
    }
    pub(super) fn appearance(&self, height: f32, cx: &Cx) -> Div {
        let key = self.options.color.selected;
        let extra = matches!(key.group(), "Terminal" | "Git" | "File icons");
        let preview = col()
            .flex_none()
            .rounded(px(10.))
            .bg(tone(EDITOR))
            .border_1()
            .border_color(tone(EDGE))
            .overflow_hidden()
            .child(
                row()
                    .h(px(32.))
                    .gap(px(7.))
                    .px(px(12.))
                    .bg(tone(MENU))
                    .rounded_t(px(10.))
                    .child(file_icon(Path::new("review.ts")))
                    .child("review.ts")
                    .child(spacer())
                    .child(dim("Code font").text_size(px(12.)))
                    .children(preferences::CodeFont::ALL.map(|font| {
                        let selected = self.options.draft.font == font;
                        control(font.family(), cx, move |v, _, cx| {
                            v.options.draft.font = font;
                            v.preview(cx);
                        })
                        .px(px(8.))
                        .h(px(23.))
                        .text_size(px(12.))
                        .when(selected, |d| d.bg(tone(SELECTED)))
                        .text_color(tone(if selected { INK } else { MUTED }))
                        .child(font.family())
                    })),
            )
            .child(
                div()
                    .h(px(
                        (height - if extra { 639. } else { 589. }).clamp(78., 164.)
                    ))
                    .pt(px(6.))
                    .child(
                        code(&self.options.color.sample, cx)
                            .text_color(tone(CODE))
                            .line_height(px(21.)),
                    ),
            );
        scrolling(
            col()
                .id("appearance")
                .flex_1()
                .gap(px(if height < 670. { 9. } else { 14. }))
                .pr(px(12.))
                .child(
                    row()
                        .flex_none()
                        .child(title("Appearance"))
                        .child(spacer())
                        .when(!self.options.draft.palette.overrides.is_empty(), |d| {
                            d.child(dim("Custom colors"))
                        }),
                )
                .child(self.presets(cx))
                .child(preview)
                .when(key.group() == "Terminal", |d| {
                    d.child(
                        row()
                            .h(px(36.))
                            .flex_none()
                            .px(px(8.))
                            .rounded(px(7.))
                            .bg(tone(TERM_BG))
                            .gap(px(6.))
                            .child(
                                div()
                                    .font_family(Theme::global(cx).mono_font_family.clone())
                                    .text_color(tone(TERM_FG))
                                    .child("$ git status"),
                            )
                            .child(spacer())
                            .children(palette::ANSI.map(|k| swatch(value(k), 16.))),
                    )
                })
                .when(key.group() == "Git", |d| {
                    d.child(
                        row()
                            .h(px(36.))
                            .flex_none()
                            .gap(px(6.))
                            .text_color(tone(CODE))
                            .children(
                                [
                                    (ADDED, "+ Added"),
                                    (REMOVED, "− Removed"),
                                    (MODIFIED, "~ Modified"),
                                ]
                                .map(|(k, label)| {
                                    row()
                                        .flex_1()
                                        .px(px(8.))
                                        .h_full()
                                        .bg(tone(k))
                                        .rounded(px(6.))
                                        .child(label)
                                }),
                            )
                            .children(
                                [LANE1, LANE2, LANE3, LANE4, LANE5].map(|k| swatch(value(k), 14.)),
                            ),
                    )
                })
                .when(key.group() == "File icons", |d| {
                    d.child(
                        row()
                            .h(px(36.))
                            .flex_none()
                            .gap(px(12.))
                            .px(px(10.))
                            .rounded(px(7.))
                            .bg(tone(BG))
                            .children(
                                [
                                    "ui.tsx",
                                    "index.ts",
                                    "app.js",
                                    "ui.css",
                                    "data.json",
                                    "main.rs",
                                    "local.db",
                                    "index.html",
                                    "Form.vue",
                                    "main.go",
                                    "run.py",
                                    "setup.sh",
                                    "README.md",
                                    "config.yml",
                                    "photo.jpg",
                                ]
                                .map(|s| file_icon(Path::new(s))),
                            ),
                    )
                })
                .child(
                    row()
                        .h(px(330.))
                        .flex_none()
                        .items_start()
                        .gap(px(12.))
                        .child(self.color_list(cx))
                        .child(self.color_controls(cx)),
                ),
            &self.options.appearance_scroll,
        )
    }
}
