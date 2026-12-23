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
        s: Source,
        index: Option<usize>,
        request: Request,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let test = request == Request::Test;
        let save = test || request == Request::Save;
        let more = request == Request::More;
        if let Err(e) = s.validate() {
            if let Some(f) = &mut self.data.form {
                f.feedback = e.to_string()
            }
            return;
        }
        self.data.id += 1;
        let id = (self.load_id, self.data.id);
        let prefix = if !save && index == self.data.active {
            self.data.prefix.clone()
        } else {
            s.mode.clone()
        };
        let token = if more {
            self.data.listing.next.clone()
        } else {
            None
        };
        let source = s.clone();
        let pre = prefix.clone();
        let task = cx.background_executor().spawn(async move {
            match source.kind {
                Kind::Postgres => source
                    .sql(sources::SCHEMA, false)
                    .map(|g| (g.rows, Listing::default())),
                Kind::S3 => source.list(&pre, token.as_deref()).map(|l| (vec![], l)),
            }
        });
        if let Some(f) = &mut self.data.form {
            f.feedback = "Connecting…".into()
        } else {
            self.data.feedback = "Connecting…".into()
        }
        cx.spawn_in(w, async move |weak, cx| {
            let result = task.await;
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
                let Ok((schema, listing)) = result else {
                    v.data.feedback = msg;
                    cx.notify();
                    return;
                };
                let i = index.unwrap_or(v.settings.sources.len());
                if save {
                    if index.is_none() {
                        v.settings.sources.push(s.clone())
                    } else {
                        let old = &v.settings.sources[i];
                        if old.host != s.host || old.port != s.port || old.database != s.database {
                            v.settings
                                .recent_tables
                                .retain(|t| t.target != DatabaseTarget::Postgres(i));
                        }
                        v.settings.sources[i] = s.clone()
                    }
                    v.persist();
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
        })
        .detach()
    }
}
