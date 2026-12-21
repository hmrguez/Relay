use super::*;
impl Ide {
    pub(in crate::app::ui::options) fn appearance(&self, height: f32, cx: &Cx) -> Div {
        let key = self.options.color.selected;
        let compact = height < 560.;
        let gap = if compact { 7. } else { 14. };
        let git = key.group() == "Git";
        let strip = matches!(key.group(), "Terminal" | "Git" | "File icons");
        let extra =
            if strip { 36. + gap } else { 0. } + if git || key == COMMENT { 26. + gap } else { 0. };
        // Keep the entire editor visible. Only the token list scrolls.
        let room = height - 32. - if compact { 32. } else { 48. } - 34. - 3. * gap - extra;
        let show_preview = room >= 235.;
        let room = if show_preview { room } else { room + 34. + gap };
        let controls = if room >= 360. { 330. } else { room.min(240.) };
        let prefs = &cx.global::<Preferences>().behavior;
        let line_height = f32::from(prefs.font_size + prefs.leading);
        let lines = ((room - controls - 6.) / line_height).floor().clamp(0., 7.);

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
            .when(lines > 0., |d| {
                d.child(
                    div()
                        .h(px(6. + lines * line_height))
                        .pt(px(6.))
                        .child(code(&self.options.color.sample, cx).text_color(tone(CODE))),
                )
            });
        col()
            .flex_1()
            .gap(px(gap))
            .child(
                row()
                    .flex_none()
                    .child(title("Appearance"))
                    .child(spacer())
                    .when(!self.options.draft.palette.overrides.is_empty(), |d| {
                        d.child(dim("Custom colors"))
                    }),
            )
            .child(self.presets(compact, cx))
            .when(show_preview, |d| d.child(preview))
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
            .when(key.group() == "Git" || key == COMMENT, |d| {
                let bg = if matches!(key, ADDED | REMOVED | MODIFIED) {
                    key
                } else {
                    MODIFIED
                };
                d.child(
                    row()
                        .h(px(26.))
                        .flex_none()
                        .px(px(10.))
                        .rounded(px(5.))
                        .font_family(Theme::global(cx).mono_font_family.clone())
                        .bg(tone(bg))
                        .child(div().text_color(tone(KEYWORD)).child("return "))
                        .child(div().text_color(tone(CODE)).child("project.name;  "))
                        .child(div().text_color(tone(COMMENT)).child("// Updated title")),
                )
            })
            .when(key.group() == "File icons", |d| {
                d.child(
                    row()
                        .h(px(36.))
                        .flex_none()
                        .gap(px(9.))
                        .px(px(10.))
                        .rounded(px(7.))
                        .bg(tone(BG))
                        .child(folder_icon(Path::new(".github")))
                        .child(folder_icon(Path::new("src")))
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
                    .h(px(controls))
                    .flex_none()
                    .items_start()
                    .gap(px(12.))
                    .child(self.color_list(cx))
                    .child(self.color_controls(controls < 330., cx)),
            )
    }
}
