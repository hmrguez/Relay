use super::*;
use RunAction as Run;
impl Ide {
    pub(super) fn terminal_header(&self, cx: &Cx) -> Div {
        let mut tabs = row()
            .id("terminal-tabs")
            .flex_1()
            .overflow_x_scroll()
            .track_scroll(&self.shells.scroll)
            .gap(px(4.));
        let mut local = 0;
        for (i, tab) in self.shells.tabs.iter().enumerate() {
            let name = match &tab.run {
                Some(run) => run.name.clone(),
                None => {
                    local += 1;
                    if local == 1 {
                        "Local".into()
                    } else {
                        format!("Local {local}")
                    }
                }
            };
            let active = tab.run.is_some() && !tab.term.read(cx).ended();
            tabs = tabs.child(
                click(("shell", i), A::Terminal(ShellAction::Select(i)), cx)
                    .h(px(26.))
                    .flex_none()
                    .gap(px(6.))
                    .pl(px(9.))
                    .pr(px(4.))
                    .text_size(px(12.))
                    .when(i == self.shells.selected, |d| d.bg(tone(SELECTED)))
                    .when(active, |d| {
                        d.child(div().rounded_full().size(px(6.)).bg(tone(SUCCESS)))
                    })
                    .child(
                        div()
                            .truncate()
                            .max_w(px(cx.global::<Preferences>().behavior.tab_width.into()))
                            .child(name),
                    )
                    .child(
                        click(("close-shell", i), A::Terminal(ShellAction::Close(i)), cx)
                            .size(px(22.))
                            .justify_center()
                            .child(icon("close").size(px(13.)).text_color(tone(MUTED))),
                    ),
            );
        }
        let i = self.shells.selected;
        let tab = &self.shells.tabs[i];
        let term = tab.term.read(cx);
        strip()
            .child(icon("square-terminal"))
            .child(tabs)
            .when_some(tab.results.as_ref(), |d, results| {
                d.child(self.test_switch(results, cx))
            })
            .when_some(term.result(), |d, (result, ok)| {
                d.child(
                    dim(result.clone())
                        .max_w(px(140.))
                        .text_size(px(12.))
                        .text_color(tone(if ok {
                            SUCCESS
                        } else if result == "Stopped" {
                            MUTED
                        } else {
                            DANGER
                        })),
                )
            })
            .when_some(tab.run.as_ref(), |d, run| {
                if !term.ended() {
                    d.child(tool(
                        "stop",
                        if term.stopping() {
                            "Force Stop"
                        } else {
                            "Stop Run"
                        },
                        A::Run(Run::StopTab(i)),
                        cx,
                    ))
                } else if self.configuration(&run.id).is_some() {
                    d.child(tool(
                        "refresh",
                        "Run Again",
                        A::Run(Run::Launch(run.id.clone())),
                        cx,
                    ))
                } else {
                    d
                }
            })
            .child(tool(
                "plus",
                "New Terminal",
                A::Terminal(ShellAction::New),
                cx,
            ))
            .child(tool(
                "minus",
                "Hide Terminal",
                A::Terminal(ShellAction::Toggle),
                cx,
            ))
    }
}
