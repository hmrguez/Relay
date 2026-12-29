use super::*;
use project::TestPreset;

pub(super) fn test_presets(cx: &Cx) -> Div {
    row()
        .gap(px(6.))
        .child(dim("Test presets").text_size(px(12.)).mr(px(4.)))
        .children(TestPreset::ALL.iter().map(|&preset| {
            let label = preset.label();
            control(label, cx, move |v, w, cx| {
                let root = v.root.clone();
                let Some(f) = v.run_form_mut() else { return };
                let name = f.fields[0].read(cx).value();
                if name.trim().is_empty()
                    || TestPreset::ALL.iter().any(|p| p.label() == name.as_ref())
                {
                    f.fields[0].update(cx, |input, cx| input.set_value(label, w, cx));
                }
                let command = f.fields[1].clone();
                let mut generated = preset.command(&root, f.fields[2].read(cx).value().trim());
                command.update(cx, |input, cx| input.set_value(generated.clone(), w, cx));
                // A nested project may use another package manager. Follow
                // directory changes until the user customizes the command.
                f.preset_subscription = Some(cx.subscribe_in(
                    &f.fields[2],
                    w,
                    move |_, directory, event: &InputEvent, w, cx| {
                        if !matches!(event, InputEvent::Change)
                            || command.read(cx).value().as_ref() != generated
                        {
                            return;
                        }
                        let directory = directory.read(cx).value();
                        if !root.join(directory.trim()).is_dir() {
                            return;
                        }
                        let next = preset.command(&root, directory.trim());
                        if next != generated {
                            generated = next;
                            command
                                .update(cx, |input, cx| input.set_value(generated.clone(), w, cx));
                        }
                    },
                ));
                f.error.clear();
                w.focus(&f.fields[2].focus_handle(cx));
            })
            .debug_selector(move || format!("preset-{label}"))
            .h(px(28.))
            .px(px(9.))
            .text_size(px(12.))
            .border_1()
            .border_color(tone(EDGE))
            .child(label)
        }))
}
