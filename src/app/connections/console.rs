use super::*;
pub(in crate::app) struct Console {
    pub(in crate::app) focus: FocusHandle,
    pub(in crate::app) visible: bool,
    pub(in crate::app) db: Option<PathBuf>,
    pub(in crate::app) tables: Vec<String>,
    pub(in crate::app) writes: bool,
    pub(in crate::app) sql: Field,
    pub(in crate::app) grid: database::Grid,
    pub(in crate::app) query_id: u64,
}
impl Console {
    pub(in crate::app) fn new(w: &mut Window, cx: &mut Cx) -> Self {
        Self {
            focus: cx.focus_handle(),
            visible: false,
            db: None,
            tables: vec![],
            writes: false,
            sql: code_input("sql", "SELECT sqlite_version();".into(), w, cx),
            grid: Default::default(),
            query_id: 0,
        }
    }

    pub(in crate::app) fn reset(&mut self, w: &mut Window, cx: &mut Cx) {
        self.visible = false;
        self.db = None;
        self.tables.clear();
        self.writes = false;
        self.grid = Default::default();
        self.query_id += 1;
        self.sql = code_input("sql", "SELECT sqlite_version();".into(), w, cx);
    }
}
impl Ide {
    pub(in crate::app) fn connect(&mut self, path: PathBuf, cx: &mut Cx) {
        match database::tables(&path) {
            Ok(tables) => {
                self.data.id += 1;
                self.data.active = None;
                self.data.feedback.clear();
                self.console.tables = tables;
                self.console.visible = true;
                self.console.writes = false;
                if !self.settings.databases.contains(&path) {
                    self.settings.databases.push(path.clone());
                    self.persist()
                }
                self.console.query_id += 1;
                self.console.db = Some(path);
                self.console.grid = Default::default();
                self.visit(Page::DataSource, cx)
            }
            Err(e) => self.status = e.to_string(),
        }
    }
    pub(in crate::app) fn query(&mut self, cx: &mut Cx) {
        let path = self.console.db.clone();
        let source = self.source().cloned();
        if self.bucket().is_some() || (path.is_none() && source.is_none()) {
            return;
        }
        let sql = self.console.sql.read(cx).value();
        let write = self.console.writes;
        self.console.query_id += 1;
        let id = self.console.query_id;
        self.console.grid = database::Grid {
            message: "Running…".into(),
            ..Default::default()
        };
        let task = cx.background_executor().spawn(async move {
            if let Some(s) = source {
                (s.sql(&sql, write), Ok(vec![]))
            } else {
                let path = path.unwrap();
                (database::query(&path, &sql, write), database::tables(&path))
            }
        });
        cx.spawn(async move |weak, cx| {
            let (result, tables) = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id != v.console.query_id {
                    return;
                }
                if let Ok(t) = tables {
                    v.console.tables = t
                }
                v.console.grid = result.unwrap_or_else(|e| database::Grid {
                    message: e.to_string(),
                    ..Default::default()
                });
                cx.notify()
            });
        })
        .detach()
    }
}
