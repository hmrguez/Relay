use super::*;
use sessions::Composer;

impl Ide {
    pub(super) fn add_files(&self, draft: &Composer, cx: &Cx) -> Stateful<Div> {
        let input = draft.input.clone();
        button_control(row().id("attach-files"))
            .debug_selector(|| "attach-files".into())
            .size(px(26.))
            .rounded_full()
            .justify_center()
            .flex_none()
            .cursor_pointer()
            .hover(|d| d.bg(tone(SELECTED)))
            .child(icon("plus"))
            .tooltip(|w, cx| Tooltip::new("Attach files or paste an image").build(w, cx))
            .on_click(cx.listener(move |v, _, w, cx| v.choose_attachments(input.clone(), w, cx)))
    }
    pub(super) fn attachment_row(&self, draft: &Composer, cx: &Cx) -> Option<Stateful<Div>> {
        let files = &draft.attachments;
        if files.files.is_empty() && files.preparing == 0 {
            return None;
        }
        let chips = files.files.iter().enumerate().map(|(index, file)| {
            let input = draft.input.clone();
            let path = file.path.display().to_string();
            let title = if let Some(line) = file.line {
                format!("{} · {line}", name(&file.path))
            } else {
                name(&file.path)
            };
            button_control(row().id(("attachment", index)))
                .debug_selector(move || format!("remove-attachment-{index}"))
                .gap(px(5.))
                .rounded(px(7.))
                .h(px(25.))
                .max_w(px(174.))
                .flex_none()
                .bg(tone(RAISED))
                .px(px(7.))
                .cursor_pointer()
                .hover(|s| s.bg(tone(SELECTED)))
                .child(file_icon(&file.path))
                .child(div().truncate().child(title))
                .child(icon("close").size(px(12.)))
                .tooltip(move |w, cx| Tooltip::new(format!("Remove {path}")).build(w, cx))
                .on_click(cx.listener(move |v, _, w, cx| v.remove_attachment(&input, index, w, cx)))
        });
        Some(
            row()
                .id("attachments")
                .gap(px(5.))
                .flex_none()
                .overflow_x_scroll()
                .when(files.preparing > 0, |d| d.child(dim("Attaching…")))
                .children(chips),
        )
    }
}
