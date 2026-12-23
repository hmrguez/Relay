use super::*;

#[derive(Default)]
pub(in crate::app) enum DataView {
    #[default]
    Overview,
    Table(Box<Table>),
    Console,
}

pub(in crate::app) struct Console {
    pub(in crate::app) focus: FocusHandle,
    pub(in crate::app) visible: bool,
    pub(in crate::app) db: Option<PathBuf>,
    pub(in crate::app) tables: Vec<String>,
    pub(in crate::app) writes: bool,
    pub(in crate::app) sql: Field,
    pub(in crate::app) view: DataView,
    pub(in crate::app) page_size: usize,
    pub(in crate::app) table_id: u64,
    pub(in crate::app) grid: database::Grid,
    pub(in crate::app) query_id: u64,
    // A connection switch invalidates the grid, but cannot cancel a submitted statement.
    pub(in crate::app) running: Option<String>,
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
            view: DataView::Overview,
            page_size: cx.global::<Preferences>().behavior.page_size.into(),
            table_id: 0,
            grid: Default::default(),
            query_id: 0,
            running: None,
        }
    }

    pub(in crate::app) fn grid(&self) -> &database::Grid {
        match &self.view {
            DataView::Table(t) => &t.grid,
            _ => &self.grid,
        }
    }

    pub(in crate::app) fn selected(&self, schema: Option<&str>, name: &str) -> bool {
        matches!(&self.view, DataView::Table(t) if t.request.relation.schema.as_deref() == schema && t.request.relation.name == name)
    }

    pub(in crate::app) fn reset(&mut self, w: &mut Window, cx: &mut Cx) {
        self.visible = false;
        self.view = DataView::Overview;
        self.db = None;
        self.tables.clear();
        self.writes = false;
        self.grid = Default::default();
        self.query_id += 1;
        self.sql = code_input("sql", "SELECT sqlite_version();".into(), w, cx);
    }
}
impl Ide {
    pub(in crate::app) fn connect(&mut self, path: PathBuf, w: &mut Window, cx: &mut Cx) -> bool {
        match database::tables(&path) {
            Ok(tables) => {
                self.data.id += 1;
                if self.console.db.as_ref() != Some(&path) {
                    self.reset_connection(w, cx);
                }
                self.data.feedback.clear();
                self.console.tables = tables;
                self.console.visible = true;
                if !self.settings.databases.contains(&path) {
                    self.settings.databases.push(path.clone());
                    self.persist()
                }
                self.console.db = Some(path);
                self.visit(Page::DataSource, cx);
                true
            }
            Err(e) => {
                self.status = e.to_string();
                false
            }
        }
    }
    pub(in crate::app) fn query(&mut self, cx: &mut Cx) {
        if self.page != Page::DataSource || !matches!(self.console.view, DataView::Console) {
            return;
        }
        let path = self.console.db.clone();
        let source = self.source().cloned();
        if self.bucket().is_some() || (path.is_none() && source.is_none()) {
            return;
        }
        if let Some(target) = &self.console.running {
            self.status = format!("Query still running on {target}");
            return;
        }
        let target = source
            .as_ref()
            .map(|s| s.name.clone())
            .or_else(|| path.as_deref().map(name))
            .unwrap_or_default();
        self.console.running = Some(target.clone());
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
                (s.query(&sql, write), Ok(vec![]))
            } else {
                let path = path.unwrap();
                (database::query(&path, &sql, write), database::tables(&path))
            }
        });
        cx.spawn(async move |weak, cx| {
            let (result, tables) = task.await;
            let _ = weak.update(cx, |v, cx| {
                v.console.running = None;
                if id != v.console.query_id
                    || (write
                        && (v.page != Page::DataSource
                            || !matches!(v.console.view, DataView::Console)))
                {
                    v.status = match &result {
                        Ok(grid) => format!("{target} query finished. {}", grid.message),
                        Err(error) => format!("{target} query failed. {error}"),
                    };
                }
                if id != v.console.query_id {
                    cx.notify();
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
