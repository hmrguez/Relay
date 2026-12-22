use super::*;
use git::pulls::Stack;

pub(super) fn chip(stack: &Stack) -> Div {
    row()
        .flex_none()
        .h(px(18.))
        .px(px(6.))
        .gap(px(4.))
        .rounded_full()
        .bg(Hsla::from(tone(LINK)).opacity(0.13))
        .text_color(tone(LINK))
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .child(icon("stack").size(px(13.)).text_color(tone(LINK)))
        .child(stack.label())
}

impl Ide {
    pub(in crate::app::ui::version) fn stack_navigation(&self, stack: &Stack, cx: &Cx) -> Div {
        let p = &self.vcs.pulls;
        let arrow = |next| {
            let (id, glyph, direction) = if next {
                ("pr-stack-next", "chevron-right", "Next")
            } else {
                ("pr-stack-previous", "chevron-left", "Previous")
            };
            let button =
                if let Some(target) = stack.neighbor(next).filter(|_| !p.busy && !p.sending) {
                    let tip = format!(
                        "{direction} PR in stack · #{} {}",
                        target.number, target.title
                    );
                    click(id, pr(P::Stack(next)), cx)
                        .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
                } else {
                    row().id(id).opacity(0.32)
                };
            button
                .debug_selector(move || id.into())
                .size(px(25.))
                .flex_none()
                .justify_center()
                .rounded_full()
                .child(icon(glyph))
        };
        row()
            .flex_none()
            .child(arrow(false))
            .child(chip(stack).debug_selector(|| "pr-stack".into()))
            .child(arrow(true))
    }
}
