use super::*;
impl Ide {
    pub(super) fn transfer(&mut self, download: Option<String>, w: &mut Window, cx: &mut Cx) {
        let Some(s) = self.source().cloned() else {
            return;
        };
        let prefix = self.data.prefix.clone();
        let id = self.load_id;
        let save = download
            .as_ref()
            .map(|key| cx.prompt_for_new_path(&self.root, Some(&name(Path::new(key)))));
        let open = download.is_none().then(|| {
            cx.prompt_for_paths(PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: Some("Upload".into()),
            })
        });
        cx.spawn_in(w, async move |weak, cx| {
            let (path, key, upload) = if let Some(rx) = save {
                let Ok(Ok(Some(path))) = rx.await else { return };
                (path, download.unwrap(), false)
            } else {
                let Ok(Ok(Some(paths))) = open.unwrap().await else {
                    return;
                };
                let Some(path) = paths.into_iter().next() else {
                    return;
                };
                let key = format!("{prefix}{}", name(&path));
                (path, key, true)
            };
            let _ = weak.update_in(cx, |v, w, cx| {
                if v.load_id != id {
                    return;
                }
                let transfer = Transfer {
                    source: s,
                    key,
                    path,
                };
                if upload {
                    v.show_dialog(ui::dialogs::Body::Upload(Box::new(transfer)), w, cx)
                } else {
                    v.start_transfer(transfer, false, w, cx)
                }
            });
        })
        .detach()
    }
    pub(crate) fn start_transfer(
        &mut self,
        transfer: Transfer,
        upload: bool,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let id = (self.load_id, self.data.id);
        self.data.feedback = "Transferring…".into();
        cx.notify();
        let task = cx.background_executor().spawn(async move {
            transfer
                .source
                .transfer(&transfer.key, &transfer.path, upload)
        });
        cx.spawn_in(w, async move |weak, cx| {
            let result = task.await;
            let _ = weak.update_in(cx, |v, w, cx| {
                if (v.load_id, v.data.id) == id {
                    match result {
                        Ok(()) if upload => SourceAction::Refresh.perform(v, w, cx),
                        Ok(()) => v.data.feedback = "Downloaded".into(),
                        Err(e) => v.data.feedback = e.to_string(),
                    }
                    cx.notify()
                }
            });
        })
        .detach()
    }
}
