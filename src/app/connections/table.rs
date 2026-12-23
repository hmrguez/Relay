use super::*;
use database::{Grid, PageRequest};

pub(in crate::app) struct Table {
    pub request: PageRequest,
    pub filter: Field,
    pub columns: Vec<String>,
    pub grid: Grid,
    pub more: bool,
    pub loading: bool,
}

impl Ide {
    pub(in crate::app) fn open_table(&mut self, relation: Relation, w: &mut Window, cx: &mut Cx) {
        self.visit(Page::DataSource, cx);
        if relation.kind != RelationKind::Columns {
            let target = self
                .console
                .db
                .clone()
                .map(DatabaseTarget::Sqlite)
                .or_else(|| self.data.active.map(DatabaseTarget::Postgres));
            if let Some(target) = target {
                self.settings
                    .remember_table(target, &relation, self.history.len());
                self.persist();
            }
        }
        let filter = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("Filter rows…")
                .validate(|text, _| !text.contains(['\n', '\r', '\0']))
        });
        cx.subscribe(&filter, |v, field, event: &InputEvent, cx| {
            let DataView::Table(table) = &mut v.console.view else {
                return;
            };
            if field != table.filter {
                return;
            }
            match event {
                InputEvent::Change => {
                    table.request.offset = 0;
                    table.request.filter = field.read(cx).value().to_string();
                    if table.request.filter.is_empty() {
                        v.load_page(cx);
                    } else {
                        // Ignore both late responses and superseded keystrokes.
                        table.loading = true;
                        table.more = false;
                        v.console.table_id += 1;
                        let id = v.console.table_id;
                        let delay = cx.background_executor().timer(Duration::from_millis(
                            cx.global::<Preferences>().behavior.filter_ms.into(),
                        ));
                        cx.spawn(async move |weak, cx| {
                            delay.await;
                            let _ = weak.update(cx, |v, cx| {
                                if id == v.console.table_id {
                                    v.load_page(cx);
                                    cx.notify();
                                }
                            });
                        })
                        .detach();
                    }
                }
                InputEvent::PressEnter { .. } => v.load_page(cx),
                _ => return,
            }
            cx.notify();
        })
        .detach();
        self.console.view = DataView::Table(Box::new(Table {
            filter,
            columns: vec![],
            request: PageRequest {
                relation,
                offset: 0,
                limit: self.console.page_size,
                filter: String::new(),
                column: None,
            },
            grid: Grid::default(),
            more: false,
            loading: false,
        }));
        self.load_page(cx);
    }

    pub(in crate::app) fn load_page(&mut self, cx: &mut Cx) {
        let path = self.console.db.clone();
        let source = self.source().cloned();
        let DataView::Table(table) = &mut self.console.view else {
            return;
        };
        let request = table.request.clone();
        table.loading = true;
        table.more = false;
        table.grid = Grid {
            message: "Loading…".into(),
            ..Default::default()
        };
        self.console.table_id += 1;
        let id = self.console.table_id;
        let task = cx.background_executor().spawn(async move {
            if let Some(s) = source {
                request.postgres(&s)
            } else if let Some(path) = path {
                request.sqlite(&path)
            } else {
                anyhow::bail!("Select a database")
            }
        });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id != v.console.table_id {
                    return;
                }
                let DataView::Table(table) = &mut v.console.view else {
                    return;
                };
                table.loading = false;
                table.grid = result.unwrap_or_else(|e| Grid {
                    message: e.to_string(),
                    ..Default::default()
                });
                if !table.grid.columns.is_empty() {
                    table.columns = table.grid.columns.iter().map(|c| c.name.clone()).collect();
                }
                table.more = table.grid.rows.len() > table.request.limit;
                table.grid.rows.truncate(table.request.limit);
                cx.notify()
            });
        })
        .detach()
    }
}
