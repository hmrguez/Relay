use super::*;
impl Ide {
    pub(in crate::app) fn open_database(
        &mut self,
        target: DatabaseTarget,
        table: Option<Relation>,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        match target {
            DatabaseTarget::Sqlite(path) => {
                if !self.connect(path, w, cx) {
                    return;
                }
            }
            DatabaseTarget::Postgres(i) if self.data.active != Some(i) => {
                let Some(s) = self
                    .settings
                    .sources
                    .get(i)
                    .filter(|s| s.kind == Kind::Postgres)
                else {
                    return;
                };
                let request = table.map_or(Request::Console, Request::Table);
                self.console.visible = true;
                self.connect_source(s.clone(), Some(i), request, w, cx);
                return;
            }
            DatabaseTarget::Postgres(_) => {}
        }
        if let Some(relation) = table {
            self.console.visible = true;
            self.open_table(relation, w, cx);
            self.focus_page(w, cx);
        } else {
            SourceAction::Console.perform(self, w, cx)
        }
    }
}
impl IdeAction for SourceAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        let a = self;
        use SourceAction::*;
        ide.console.visible = true;
        match a {
            Form(kind, index) => {
                ide.data.id += 1;
                let s =
                    index.map_or_else(|| Source::blank(kind), |i| ide.settings.sources[i].clone());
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
                ide.data.form = Some(crate::app::connections::Form {
                    focus: cx.focus_handle(),
                    close: cx.focus_handle().tab_stop(true),
                    save: cx.focus_handle().tab_stop(true),
                    fields,
                    kind,
                    index,
                    credential_id: s.credential_id,
                    feedback: String::new(),
                })
            }
            Cancel => {
                ide.data.id += 1;
                ide.data.form = None;
                ide.focus_page(w, cx)
            }
            ClearPassword => {
                if let Some(f) = &mut ide.data.form {
                    ide.data.id += 1;
                    f.credential_id = None;
                    f.fields[6].update(cx, |input, cx| input.set_value("", w, cx));
                    f.feedback = "Save to remove the password from Keychain.".into();
                }
            }
            Save(test) => {
                let Some(f) = &ide.data.form else { return };
                let get = |i: usize| f.fields[i].read(cx).value().trim().to_string();
                let s = Source {
                    kind: f.kind,
                    name: get(0),
                    host: get(1),
                    port: get(2),
                    user: get(3),
                    database: get(4),
                    mode: get(5),
                    credential_id: f.credential_id.clone(),
                    password: f.fields[6].read(cx).value().to_string(),
                };
                ide.connect_source(
                    s,
                    f.index,
                    if test { Request::Test } else { Request::Save },
                    w,
                    cx,
                )
            }
            Open(i) if ide.data.active == Some(i) => {
                ide.visit(Page::DataSource, cx);
                ide.focus_page(w, cx)
            }
            Open(i) => ide.connect_source(
                ide.settings.sources[i].clone(),
                Some(i),
                Request::Open,
                w,
                cx,
            ),
            ToggleChildren => ide.data.children_collapsed = !ide.data.children_collapsed,
            Forget(i) => {
                ide.data.id += 1;
                let mut next = ide.settings.clone();
                next.remove_source(i);
                if let Err(e) = next.save(&ide.root) {
                    ide.data.feedback = format!("Could not remove connection · {e}");
                    return;
                }
                let account = ide.settings.sources[i].saved_account();
                ide.settings = next;
                if let Some(account) = account {
                    ide.delete_password(account, cx);
                }
                if ide.data.active == Some(i) {
                    ide.reset_connection(w, cx);
                    ide.history.retain(|(p, _)| *p != Page::DataSource);
                    ide.forward.retain(|(p, _)| *p != Page::DataSource);
                    if ide.page == Page::DataSource {
                        ide.page = Page::Empty;
                        ide.focus_page(w, cx)
                    }
                } else if let Some(a) = ide.data.active
                    && a > i
                {
                    ide.data.active = Some(a - 1)
                }
            }
            Refresh | More | Folder(_) => {
                let more = matches!(a, More);
                if let Folder(p) = a {
                    ide.visit(Page::DataSource, cx);
                    ide.focus_page(w, cx);
                    ide.data.prefix = p;
                    ide.data.listing = Default::default()
                }
                if let Some(i) = ide.data.active {
                    ide.connect_source(
                        ide.settings.sources[i].clone(),
                        Some(i),
                        if more { Request::More } else { Request::Open },
                        w,
                        cx,
                    )
                } else if let Some(p) = ide.console.db.clone() {
                    ide.connect(p, w, cx);
                }
            }
            Download(k) => ide.transfer(Some(k), w, cx),
            Upload => ide.transfer(None, w, cx),
            Schema(s) => {
                if !ide.data.collapsed.remove(&s) {
                    ide.data.collapsed.insert(s);
                }
            }
            Console => {
                if ide.bucket().is_some() {
                    return;
                }
                ide.console.view = DataView::Console;
                ide.visit(Page::DataSource, cx);
                ide.focus_page(w, cx)
            }
        }
    }
}
