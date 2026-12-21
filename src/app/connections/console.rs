use super::*;

#[derive(Default)]
pub(in crate::app) enum DataView {
    #[default]
    Overview,
    Table(Relation, database::Grid),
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
    pub(in crate::app) table_id: u64,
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
            view: DataView::Overview,
            table_id: 0,
            grid: Default::default(),
            query_id: 0,
        }
    }

    pub(in crate::app) fn grid(&self) -> &database::Grid {
        match &self.view {
            DataView::Table(_, grid) => grid,
            _ => &self.grid,
        }
    }

    pub(in crate::app) fn selected(&self, schema: Option<&str>, name: &str) -> bool {
        matches!(&self.view, DataView::Table(t, _) if t.schema.as_deref() == schema && t.name == name)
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
    pub(in crate::app) fn open_table(&mut self, table: Relation, cx: &mut Cx) {
        let path = self.console.db.clone();
        let source = self.source().cloned();
        self.console.table_id += 1;
        let id = self.console.table_id;
        let sql = match &table.schema {
            None => database::preview(&table.name),
            Some(schema) if table.columns => format!(
                "SELECT column_name, data_type, is_nullable, column_default FROM information_schema.columns WHERE table_schema = '{}' AND table_name = '{}' ORDER BY ordinal_position",
                schema.replace('\'', "''"),
                table.name.replace('\'', "''")
            ),
            Some(schema) => format!(
                "SELECT * FROM {}.{} LIMIT 200",
                sources::quote(schema),
                sources::quote(&table.name)
            ),
        };
        self.console.view = DataView::Table(
            table,
            database::Grid {
                message: "Loading…".into(),
                ..Default::default()
            },
        );
        self.visit(Page::DataSource, cx);
        let task = cx.background_executor().spawn(async move {
            if let Some(s) = source {
                s.sql(&sql, false)
            } else if let Some(path) = path {
                database::query(&path, &sql, false)
            } else {
                anyhow::bail!("Select a database")
            }
        });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id == v.console.table_id
                    && let DataView::Table(_, grid) = &mut v.console.view
                {
                    *grid = result.unwrap_or_else(|e| database::Grid {
                        message: e.to_string(),
                        ..Default::default()
                    });
                    cx.notify()
                }
            });
        })
        .detach()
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
