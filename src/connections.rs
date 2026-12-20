use super::*;
use sources::{Kind, Listing, Source};
#[derive(Clone, PartialEq)]
pub enum D {
    Form(Kind, Option<usize>),
    Cancel,
    Save(bool),
    Open(usize),
    Forget(usize),
    Refresh,
    Folder(String),
    More,
    Download(String),
    Upload,
    Preview(String),
    Schema(String),
    Console,
}
pub(crate) struct Transfer {
    pub source: Source,
    pub key: String,
    pub path: PathBuf,
}
pub struct Form {
    pub focus: FocusHandle,
    pub close: FocusHandle,
    pub save: FocusHandle,
    pub kind: Kind,
    pub index: Option<usize>,
    pub fields: Vec<Field>,
    pub feedback: String,
}
#[derive(Default)]
pub struct Data {
    pub active: Option<usize>,
    pub form: Option<Form>,
    pub prefix: String,
    pub listing: Listing,
    pub folders: std::collections::BTreeSet<String>,
    pub schema: Vec<Vec<String>>,
    pub collapsed: HashSet<String>,
    pub feedback: String,
    pub id: u64,
}
impl Data {
    // Reuse loaded common prefixes for the open branch of the bucket tree.
    // Refresh replaces just the current folder's children, including pagination.
    fn update_folders(&mut self, listing: &Listing, more: bool) {
        if !more {
            self.folders.retain(|key| {
                let parent = key
                    .strip_suffix('/')
                    .unwrap_or(key)
                    .rfind('/')
                    .map_or("", |i| &key[..=i]);
                parent != self.prefix && self.prefix.starts_with(parent)
            });
        }
        self.folders.extend(
            listing
                .items
                .iter()
                .filter(|(_, _, folder)| *folder)
                .map(|(key, _, _)| key.clone()),
        );
    }
}

#[derive(PartialEq)]
enum Request {
    Test,
    Save,
    Open,
    More,
}
impl Ide {
    pub fn bucket(&self) -> Option<&Source> {
        self.source().filter(|s| s.kind == Kind::S3)
    }
    pub fn source(&self) -> Option<&Source> {
        self.data.active.and_then(|i| self.settings.sources.get(i))
    }
    fn reset_connection(&mut self, w: &mut Window, cx: &mut Cx) {
        self.data.id += 1;
        self.query_id += 1;
        self.data.active = None;
        self.data.listing = Default::default();
        self.data.schema.clear();
        self.data.folders.clear();
        self.data.feedback.clear();
        self.data.collapsed.clear();
        self.db = None;
        self.tables.clear();
        self.writes = false;
        self.grid = Default::default();
        self.sql = editor("sql", "SELECT version();".into(), w, cx);
    }
    fn connect_source(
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
    fn transfer(&mut self, download: Option<String>, w: &mut Window, cx: &mut Cx) {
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
                        Ok(()) if upload => v.data_action(D::Refresh, w, cx),
                        Ok(()) => v.data.feedback = "Downloaded".into(),
                        Err(e) => v.data.feedback = e.to_string(),
                    }
                    cx.notify()
                }
            });
        })
        .detach()
    }
    pub fn data_action(&mut self, a: D, w: &mut Window, cx: &mut Cx) {
        use D::*;
        self.show_db = true;
        match a {
            Form(kind, index) => {
                self.data.id += 1;
                let s =
                    index.map_or_else(|| Source::blank(kind), |i| self.settings.sources[i].clone());
                let fields = s
                    .fields()
                    .iter()
                    .enumerate()
                    .map(|(i, value)| {
                        cx.new(|cx| {
                            InputState::new(w, cx)
                                .masked(i == 6)
                                .default_value(value.to_string())
                        })
                    })
                    .collect::<Vec<_>>();
                w.focus(&fields[0].focus_handle(cx));
                self.data.form = Some(crate::connections::Form {
                    focus: cx.focus_handle(),
                    close: cx.focus_handle().tab_stop(true),
                    save: cx.focus_handle().tab_stop(true),
                    fields,
                    kind,
                    index,
                    feedback: String::new(),
                })
            }
            Cancel => {
                self.data.id += 1;
                self.data.form = None;
                self.focus_page(w, cx)
            }
            Save(test) => {
                let Some(f) = &self.data.form else { return };
                let get = |i: usize| f.fields[i].read(cx).value().trim().to_string();
                let s = Source {
                    kind: f.kind,
                    name: get(0),
                    host: get(1),
                    port: get(2),
                    user: get(3),
                    database: get(4),
                    mode: get(5),
                    password: f.fields[6].read(cx).value().to_string(),
                };
                self.connect_source(
                    s,
                    f.index,
                    if test { Request::Test } else { Request::Save },
                    w,
                    cx,
                )
            }
            Open(i) if self.data.active == Some(i) => {
                self.visit(Page::DataSource, cx);
                self.focus_page(w, cx)
            }
            Open(i) => self.connect_source(
                self.settings.sources[i].clone(),
                Some(i),
                Request::Open,
                w,
                cx,
            ),
            Forget(i) => {
                self.data.id += 1;
                self.settings.sources.remove(i);
                if self.data.active == Some(i) {
                    self.reset_connection(w, cx);
                    self.history.retain(|(p, _)| *p != Page::DataSource);
                    self.forward.retain(|(p, _)| *p != Page::DataSource);
                    if self.page == Page::DataSource {
                        self.page = Page::Empty;
                        self.focus_page(w, cx)
                    }
                } else if let Some(a) = self.data.active
                    && a > i
                {
                    self.data.active = Some(a - 1)
                }
                self.persist()
            }
            Refresh | More | Folder(_) => {
                let more = matches!(a, More);
                if let Folder(p) = a {
                    self.visit(Page::DataSource, cx);
                    self.focus_page(w, cx);
                    self.data.prefix = p;
                    self.data.listing = Default::default()
                }
                if let Some(i) = self.data.active {
                    self.connect_source(
                        self.settings.sources[i].clone(),
                        Some(i),
                        if more { Request::More } else { Request::Open },
                        w,
                        cx,
                    )
                } else if let Some(p) = self.db.clone() {
                    self.connect(p, cx)
                }
            }
            Download(k) => self.transfer(Some(k), w, cx),
            Upload => self.transfer(None, w, cx),
            Preview(sql) => {
                self.sql.update(cx, |s, cx| s.set_value(sql, w, cx));
                self.visit(Page::DataSource, cx);
                self.query(cx);
                self.focus_page(w, cx)
            }
            Schema(s) => {
                if !self.data.collapsed.remove(&s) {
                    self.data.collapsed.insert(s);
                }
            }
            Console => {
                self.visit(Page::DataSource, cx);
                self.focus_page(w, cx)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Data, Listing};
    #[test]
    fn bucket_keeps_siblings_and_prunes_closed_branches() {
        let page = |key: &str| Listing {
            items: vec![(key.into(), String::new(), true)],
            next: None,
        };
        let mut data = Data {
            prefix: "base/".into(),
            ..Default::default()
        };
        data.update_folders(&page("base/src/"), false);
        data.update_folders(&page("base/docs/"), true);
        data.prefix = "base/src/".into();
        data.update_folders(&page("base/src/ui/"), false);
        assert_eq!(data.folders.len(), 3);
        data.prefix = "base/docs/".into();
        data.update_folders(&Listing::default(), false);
        assert_eq!(data.folders.len(), 2);
        assert!(!data.folders.contains("base/src/ui/"));
        data.prefix = "base/".into();
        data.update_folders(&Listing::default(), false);
        assert!(data.folders.is_empty());
    }
}
