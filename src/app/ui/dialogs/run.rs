use super::*;
use crate::app::runs::RunForm;

impl Ide {
    pub(super) fn run_form_mut(&mut self) -> Option<&mut RunForm> {
        match &mut self.dialog.as_mut()?.body {
            Body::Run(f) => Some(f),
            _ => None,
        }
    }

    pub(super) fn toggle_delete(&mut self, w: &mut Window, cx: &mut Cx) {
        let Some(f) = self.run_form_mut() else { return };
        f.deleting = !f.deleting;
        f.error.clear();
        if f.deleting {
            w.focus(&self.dialog.as_ref().unwrap().cancel);
        } else {
            w.focus(&f.fields[0].focus_handle(cx));
        }
        cx.notify();
    }

    fn delete_run(&mut self, w: &mut Window, cx: &mut Cx) {
        let Some(id) = self.run_form_mut().and_then(|f| f.id.clone()) else {
            return;
        };
        if let Some(i) = self.run_tab(&id)
            && !self.shells.tabs[i].term.read(cx).ended()
        {
            self.run_form_mut().unwrap().error =
                "Stop this configuration before deleting it.".into();
            return;
        }
        self.settings.runs.retain(|c| c.id != id);
        self.settings.run_keys.remove(&id);
        if self.settings.selected_run.as_ref() == Some(&id) {
            self.settings.selected_run = None;
        }
        self.persist();
        self.close_dialog(false, w, cx);
    }

    pub(super) fn save_run(&mut self, launch: bool, w: &mut Window, cx: &mut Cx) {
        let Some(f) = self.run_form_mut() else { return };
        let config = f.config(cx);
        if let Err(e) = config.validate(&self.root, &self.settings.runs) {
            self.run_form_mut().unwrap().error = e.into();
            cx.notify();
            return;
        }
        let id = config.id.clone();
        if let Some(saved) = self.settings.runs.iter_mut().find(|c| c.id == id) {
            *saved = config;
        } else {
            self.settings.runs.push(config);
        }
        self.settings.selected_run = Some(id.clone());
        self.persist();
        self.close_dialog(false, w, cx);
        if launch {
            self.launch(&id, w, cx);
        }
    }

    pub(super) fn run_form(&self, d: &Dialog, f: &RunForm, cx: &Cx) -> Div {
        let mut content = form_panel(500., &d.focus).child(
            row()
                .gap(px(8.))
                .child(icon("play").text_color(tone(SUCCESS)))
                .child(
                    heading(if f.deleting {
                        "Delete configuration?"
                    } else if f.id.is_some() {
                        "Edit run configuration"
                    } else {
                        "New run configuration"
                    })
                    .text_size(px(17.))
                    .line_height(px(23.)),
                ),
        );
        let mut actions = row().gap(px(8.));
        if f.deleting {
            let name =
                f.id.as_deref()
                    .and_then(|id| self.configuration(id))
                    .map(|c| c.name.clone())
                    .unwrap_or_default();
            content = content.child(div().whitespace_normal().child(format!(
                "Remove “{name}” from this project? This can’t be undone."
            )));
            actions = actions
                .child(spacer())
                .child(
                    control("keep-run", cx, |v, w, cx| v.toggle_delete(w, cx))
                        .track_focus(&d.cancel)
                        .map(cancel),
                )
                .child(
                    control("confirm-delete-run", cx, |v, w, cx| v.delete_run(w, cx))
                        .track_focus(&d.accept)
                        .h(px(30.))
                        .px(px(11.))
                        .text_color(tone(DANGER))
                        .bg(Hsla::from(tone(DANGER)).opacity(0.13))
                        .child("Delete"),
                );
        } else {
            if f.id.is_none() {
                content = content.child(presets::test_presets(cx));
            }
            let mut fields = form_fields();
            for (i, label) in ["Name", "Command", "Working directory"]
                .into_iter()
                .enumerate()
            {
                fields = fields.child(form_row(i, label, &f.fields[i], i == 1, cx));
            }
            content = content.child(fields).child(
                dim("Saved locally for this project. Use a relative or absolute directory.")
                    .text_size(px(12.)),
            );
            let active =
                f.id.as_deref()
                    .and_then(|id| self.run_tab(id))
                    .is_some_and(|i| !self.shells.tabs[i].term.read(cx).ended());
            if active {
                content = content.child(dim("Changes apply on the next run."));
            }
            actions = actions
                .when(f.id.is_some(), |a| {
                    a.child(
                        control("delete-run", cx, |v, w, cx| v.toggle_delete(w, cx))
                            .h(px(30.))
                            .px(px(10.))
                            .text_color(tone(DANGER))
                            .child("Delete…"),
                    )
                })
                .child(spacer())
                .child(
                    control("cancel-run", cx, |v, w, cx| v.close_dialog(false, w, cx))
                        .track_focus(&d.cancel)
                        .map(cancel),
                )
                .when(!active, |a| {
                    a.child(
                        control("save-run", cx, |v, w, cx| v.save_run(false, w, cx))
                            .h(px(30.))
                            .px(px(11.))
                            .border_1()
                            .border_color(tone(EDGE))
                            .child("Save"),
                    )
                })
                .child(
                    button_control(row().id("save-and-run"))
                        .cursor_pointer()
                        .rounded(px(7.))
                        .on_click(cx.listener(move |v, _, w, cx| {
                            cx.stop_propagation();
                            v.save_run(!active, w, cx)
                        }))
                        .track_focus(&d.accept)
                        .map(primary)
                        .child(if active { "Save" } else { "Save & Run" })
                        .child(div().text_size(px(12.)).opacity(0.85).child("⌘↵")),
                );
        }
        let dialog = content
            .when(!f.error.is_empty(), |d| {
                d.child(div().text_color(tone(DANGER)).child(f.error.clone()))
            })
            .child(actions);
        backdrop().child(appear(cx, "run-form", dialog))
    }
}
