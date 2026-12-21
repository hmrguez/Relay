use super::*;
use crate::sources::{Source, quote};

#[derive(Clone, PartialEq)]
pub struct Relation {
    pub schema: Option<String>,
    pub name: String,
    pub kind: RelationKind,
}

#[derive(Clone, Copy, PartialEq)]
pub enum RelationKind {
    Table,
    View,
    Columns,
}

#[derive(Clone)]
pub struct PageRequest {
    pub relation: Relation,
    pub offset: usize,
    pub limit: usize,
}

impl PageRequest {
    // Read one extra row instead of requiring a full count on every navigation.
    fn sql(&self, from: &str, order: &str) -> String {
        let projection = if self.relation.kind == RelationKind::Columns {
            "column_name, data_type, is_nullable, column_default"
        } else {
            "*"
        };
        format!(
            "SELECT {projection} FROM {from} ORDER BY {order} LIMIT {} OFFSET {}",
            self.limit + 1,
            self.offset
        )
    }

    pub fn sqlite(&self, path: &Path) -> Result<Grid> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        conn.pragma_update(None, "query_only", true)?;
        let name = &self.relation.name;
        let from = format!("main.{}", quote(name));
        let has_rowid: bool = conn.query_row(
            "SELECT type != 'view' AND wr = 0 FROM pragma_table_list WHERE schema='main' AND name=?",
            [name], |r| r.get(0)
        )?;
        let meta = conn.prepare(&format!("SELECT * FROM {from} LIMIT 0"))?;
        let columns = meta.column_names();
        let rowid = ["rowid", "_rowid_", "oid"]
            .into_iter()
            .find(|key| has_rowid && !columns.iter().any(|c| c.eq_ignore_ascii_case(key)));
        let order = rowid.map(str::to_owned).unwrap_or_else(|| {
            // Views and WITHOUT ROWID tables have no physical key.
            (1..=columns.len())
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        });
        read_grid(&conn, &self.sql(&from, &order), false)
    }

    pub fn postgres(&self, source: &Source) -> Result<Grid> {
        let schema = self
            .relation
            .schema
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("Select a schema"))?;
        let name = &self.relation.name;
        let (from, order) = match self.relation.kind {
            RelationKind::Columns => (
                format!(
                    "(SELECT column_name, data_type, is_nullable, column_default, ordinal_position FROM information_schema.columns WHERE table_schema = {} AND table_name = {}) AS cols",
                    pg_literal(schema),
                    pg_literal(name)
                ),
                "ordinal_position",
            ),
            kind => (
                format!("{}.{} AS relay_row", quote(schema), quote(name)),
                if kind == RelationKind::Table {
                    "tableoid, ctid"
                } else {
                    "ROW(relay_row.*)::text"
                },
            ),
        };
        source.sql(&self.sql(&from, order), false)
    }
}

fn pg_literal(value: &str) -> String {
    format!("E'{}'", value.replace('\\', "\\\\").replace('\'', "''"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sqlite_pages_cover_tables_views_and_quoted_names() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let path = tmp.path().join("example.db");
        Connection::open(&path)?.execute_batch(
            r#"
            CREATE TABLE "quo""ted" (id INTEGER PRIMARY KEY, label TEXT) WITHOUT ROWID;
            WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<650)
            INSERT INTO "quo""ted" SELECT i, 'row ' || i FROM n;
            CREATE VIEW sample AS SELECT * FROM "quo""ted";
        "#,
        )?;
        let mut request = PageRequest {
            relation: Relation {
                schema: None,
                name: "quo\"ted".into(),
                kind: RelationKind::Table,
            },
            offset: 0,
            limit: 100,
        };
        assert_eq!(request.sqlite(&path)?.rows.len(), 101);
        request.offset = 500;
        assert_eq!(request.sqlite(&path)?.rows[0][0], "501");
        request.relation.name = "sample".into();
        request.offset = 600;
        let grid = request.sqlite(&path)?;
        assert_eq!(grid.rows.len(), 50);
        assert_eq!(grid.rows[49][0], "650");
        Ok(())
    }
}
