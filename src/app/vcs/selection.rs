use super::*;
use std::sync::OnceLock;
pub(super) type Check = Arc<OnceLock<Result<git::Selected, String>>>;

impl Ide {
    pub(in crate::app) fn check_files(&mut self, paths: Vec<String>, cx: &mut Cx) {
        let root = self.root.clone();
        let mut pending = Vec::new();
        for path in paths {
            if self.vcs.checked.contains_key(&path) {
                continue;
            }
            let stamp = match git::Stamp::read(&root.join(&path)) {
                Ok(s) => s,
                Err(e) => {
                    self.status = format!("{path}: {e}");
                    continue;
                }
            };
            let slot = Check::default();
            self.vcs.checked.insert(path.clone(), slot.clone());
            let shown = self.vcs.diff.rollback.clone().filter(|r| r.path == path);
            pending.push((path, stamp, slot, shown));
        }
        let task = cx.background_executor().spawn(async move {
            for (path, stamp, slot, shown) in pending {
                if Arc::strong_count(&slot) == 1 {
                    continue;
                }
                let result = git::Selected::read(&root, path, stamp).and_then(|item| {
                    if let Some(shown) = shown {
                        shown.verify(&root)?;
                    }
                    Ok(item)
                });
                let _ = slot.set(result.map_err(|e| e.to_string()));
            }
        });
        cx.spawn(async move |weak, cx| {
            task.await;
            let _ = weak.update(cx, |v, cx| {
                v.vcs.checked.retain(|_, check| {
                    if let Some(Err(error)) = check.get() {
                        v.status = error.clone();
                        return false;
                    }
                    true
                });
                cx.notify()
            });
        })
        .detach();
    }
}

impl Vcs {
    pub(in crate::app) fn selection_ready(&self) -> bool {
        self.checked
            .values()
            .all(|slot| matches!(slot.get(), Some(Ok(_))))
    }
    pub(super) fn selected_files(&self) -> Option<Vec<git::Selected>> {
        self.checked
            .values()
            .map(|slot| slot.get()?.as_ref().ok().cloned())
            .collect()
    }
}
