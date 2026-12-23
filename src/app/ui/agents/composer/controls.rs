use super::*;
use terminal::ClaudeUsage;

impl Ide {
    pub(super) fn claude_control(&self, panel: ClaudePanel, chat: &Chat, cx: &Cx) -> Stateful<Div> {
        let enabled = !chat.busy() && chat.activity != Activity::Blocked;
        let command = panel.command().unwrap();
        let usage = self.sessions.usage.reading;
        let label = if panel == ClaudePanel::Usage {
            usage_label(usage)
        } else {
            panel.button_label(chat).to_owned()
        };
        let button = button_control(row().id(command))
            .debug_selector(move || command.to_string())
            .h(px(26.))
            .px(px(5.))
            .rounded(px(7.))
            .gap(px(4.));
        let button = if panel == ClaudePanel::Usage {
            let percent = usage.map(|u| u.session);
            let text = percent.map_or_else(|| "—".into(), |n| format!("{n}%"));
            button.flex_none().child(ring(percent)).child(
                div()
                    .child(text.clone())
                    .debug_selector(move || format!("usage-{text}")),
            )
        } else {
            button
                .child(div().truncate().child(label.clone()))
                .child(down())
        };
        button
            .when(enabled, |d| {
                d.cursor_pointer()
                    .hover(|d| d.bg(tone(SELECTED)))
                    .on_click(cx.listener(move |v, _, w, cx| v.live_panel(Some(panel), w, cx)))
            })
            .when(!enabled && panel == ClaudePanel::Model, |d| d.opacity(0.5))
            .tooltip(move |w, cx| {
                let hint = if enabled {
                    command
                } else {
                    "Available when Claude is idle"
                };
                Tooltip::new(format!("{label} · {hint}")).build(w, cx)
            })
    }
}

fn usage_label(usage: Option<ClaudeUsage>) -> String {
    let Some(usage) = usage else {
        return "Session usage unavailable".into();
    };
    let mut label = format!(
        "Current session · {}% used · {}% left",
        usage.session,
        100 - usage.session
    );
    if let Some(week) = usage.week {
        label.push_str(&format!(" · Weekly usage {week}%"));
    }
    label
}

fn ring(percent: Option<u8>) -> impl IntoElement {
    let color = match percent {
        Some(95..) => DANGER,
        Some(80..) => WARNING,
        _ => LINK,
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let center = bounds.center();
            let radius = bounds.size.width / 2. - px(1.);
            let radii = point(radius, radius);
            let top = center - point(px(0.), radius);
            for (value, tint) in [(100, EDGE), (percent.unwrap_or(0), color)] {
                if value == 0 {
                    continue;
                }
                let mut path = PathBuilder::stroke(px(2.));
                path.move_to(top);
                if value == 100 {
                    path.arc_to(radii, px(0.), false, true, center + point(px(0.), radius));
                    path.arc_to(radii, px(0.), false, true, top);
                } else {
                    let angle = std::f32::consts::TAU * f32::from(value) / 100.;
                    let end = center + point(radius * angle.sin(), radius * -angle.cos());
                    path.arc_to(radii, px(0.), value > 50, true, end);
                }
                if let Ok(path) = path.build() {
                    w.paint_path(path, tone(tint));
                }
            }
        },
    )
    .size(px(16.))
    .flex_none()
}
