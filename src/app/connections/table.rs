use super::*;
use database::{Grid, PageRequest};

pub(in crate::app) struct Table {
    pub request: PageRequest,
    pub grid: Grid,
    pub more: bool,
    pub loading: bool,
}

impl Ide {
    pub(in crate::app) fn open_table(&mut self, relation: Relation, cx: &mut Cx) {
        self.console.view = DataView::Table(Table {
            request: PageRequest {
                relation,
                offset: 0,
                limit: self.console.page_size,
            },
            grid: Grid::default(),
            more: false,
            loading: false,
        });
        self.visit(Page::DataSource, cx);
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
                table.more = table.grid.rows.len() > table.request.limit;
                table.grid.rows.truncate(table.request.limit);
                cx.notify()
            });
        })
        .detach()
    }
}
