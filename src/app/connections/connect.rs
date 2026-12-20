use super::*;
impl Ide {
    pub(super) fn reset_connection(&mut self, w: &mut Window, cx: &mut Cx) {
        self.data.id += 1;
        self.console.query_id += 1;
        self.data.active = None;
        self.data.listing = Default::default();
        self.data.schema.clear();
        self.data.folders.clear();
        self.data.feedback.clear();
        self.data.collapsed.clear();
        self.console.db = None;
        self.console.tables.clear();
        self.console.writes = false;
        self.console.grid = Default::default();
        self.console.sql = code_input("sql", "SELECT version();".into(), w, cx);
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
                        v.settings.sources[i] = s.clone()
                    }
                    v.persist();
                    v.data.form = None;
                }
                let switch = v.data.active != Some(i) || save;
                if switch {
                    v.reset_connection(w, cx)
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
                if switch {
                    v.visit(Page::DataSource, cx);
                    v.focus_page(w, cx)
                }
                cx.notify()
            });
        })
        .detach()
    }
}
