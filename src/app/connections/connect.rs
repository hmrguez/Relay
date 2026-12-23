use super::*;
impl Ide {
    pub(in crate::app) fn reset_connection(&mut self, w: &mut Window, cx: &mut Cx) {
        self.data = Data {
            id: self.data.id + 1,
            ..Default::default()
        };
        let visible = self.console.visible;
        self.console.reset(w, cx);
        self.console.visible = visible;
    }
    pub(super) fn connect_source(
        &mut self,
        mut s: Source,
        index: Option<usize>,
        request: Request,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let test = request == Request::Test;
        let save = request == Request::Save;
        let more = request == Request::More;
        if let Err(e) = s.validate() {
            if let Some(f) = &mut self.data.form {
                f.feedback = e.to_string()
            }
            return;
        }
        self.data.id += 1;
        let id = (self.load_id, self.data.id);
        let prefix = if !test && !save && index == self.data.active {
            self.data.prefix.clone()
        } else {
            s.mode.clone()
        };
        let token = if more {
            self.data.listing.next.clone()
        } else {
            None
        };

        let pre = prefix.clone();
        let task = cx.background_executor().spawn(async move {
            let (schema, listing) = match s.kind {
                Kind::Postgres => (s.sql(sources::SCHEMA, false)?.rows, Listing::default()),
                Kind::S3 => (vec![], s.list(&pre, token.as_deref())?),
            };
            let staged = if save { s.stage_password()? } else { None };
            Ok::<_, anyhow::Error>((s, schema, listing, staged))
        });
        if let Some(f) = &mut self.data.form {
            f.feedback = "Connecting…".into()
        } else {
            self.data.feedback = "Connecting…".into()
        }
        cx.spawn_in(w, async move |weak, cx| {
            let mut result = task.await;
            // A cancellation, project switch or settings write failure discards
            // only the new item. A committed save retires only the old item.
            let mut cleanup = result.as_mut().ok().and_then(|(_, _, _, key)| key.take());
            let _ = weak.update_in(cx, |v, w, cx| {
                if id != (v.load_id, v.data.id) {
                    return;
                }
                let msg = result
                    .as_ref()
                    .map_or_else(|e| e.to_string(), |_| "Connection successful".into());
                if let Some(f) = &mut v.data.form {
                    f.feedback = msg.clone()
                }
                if test {
                    cx.notify();
                    return;
                }
                let Ok((s, schema, listing, _)) = result else {
                    v.data.feedback = msg;
                    cx.notify();
                    return;
                };
                let i = index.unwrap_or(v.settings.sources.len());
                if save {
                    match v.save_source(i, &s) {
                        Ok(old) => cleanup = old,
                        Err(e) => {
                            if let Some(f) = &mut v.data.form {
                                f.feedback = format!("Could not save connection · {e}");
                            }
                            cx.notify();
                            return;
                        }
                    }
                    v.data.form = None;
                }
                let switch = v.data.active != Some(i) || save;
                if switch {
                    v.reset_connection(w, cx);
                    if s.kind == Kind::Postgres {
                        v.console.sql = code_input("sql", "SELECT version();".into(), w, cx);
                    }
                }
                v.data.active = Some(i);
                v.data.prefix = prefix;
                v.data.schema = schema;
                if s.kind == Kind::S3 {
                    v.data.update_folders(&listing, more);
                }
                v.data.feedback.clear();
                if more {
                    v.data.listing.items.extend(listing.items);
                    v.data.listing.next = listing.next
                } else {
                    v.data.listing = listing
                }
                if request == Request::Console {
                    v.console.view = DataView::Console;
                }
                if let Request::Table(relation) = request {
                    v.open_table(relation, w, cx);
                    v.focus_page(w, cx);
                } else if switch || request == Request::Console {
                    v.visit(Page::DataSource, cx);
                    v.focus_page(w, cx)
                }
                cx.notify()
            });
            if let Some(key) = cleanup {
                let _ = weak.update(cx, |v, cx| v.delete_password(key, cx));
            }
        })
        .detach()
    }

    fn save_source(&mut self, i: usize, source: &Source) -> anyhow::Result<Option<String>> {
        let mut next = self.settings.clone();
        let mut obsolete = None;
        if let Some(old) = next.sources.get_mut(i) {
            if old.host != source.host || old.port != source.port || old.database != source.database
            {
                next.recent_tables
                    .retain(|t| t.target != DatabaseTarget::Postgres(i));
            }
            if old.credential_id != source.credential_id {
                obsolete = old.saved_account();
            }
            *old = source.clone();
        } else {
            next.sources.push(source.clone());
        }
        next.save(&self.root)?;
        self.settings = next;
        Ok(obsolete)
    }

    pub(super) fn delete_password(&self, account: String, cx: &mut Cx) {
        let task = cx
            .background_executor()
            .spawn(async move { sources::Keychain::delete(&account) });
        cx.spawn(async move |weak, cx| {
            if let Err(e) = task.await {
                let _ = weak.update(cx, |v, cx| {
                    v.status = format!("Could not remove the old password from Keychain · {e}");
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests;
