use super::*;
use crate::sources::{Source, quote};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatabaseTarget {
    Sqlite(PathBuf),
    Postgres(usize),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Relation {
    pub schema: Option<String>,
    pub name: String,
    pub kind: RelationKind,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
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
    pub filter: String,
    pub column: Option<String>,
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
        if self.filter.is_empty() {
            return read_grid(&conn, &self.sql(&from, &order), false, []);
        }
        let columns = match self.column.as_deref() {
            Some(column) if columns.contains(&column) => vec![column],
            Some(_) => bail!("Column no longer exists. Choose All columns to search again."),
            None => columns,
        };
        let from = format!("{from} WHERE {}", sqlite_matches(&columns));
        read_grid(&conn, &self.sql(&from, &order), false, [&self.filter])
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
                    "(SELECT column_name, data_type, is_nullable, column_default, ordinal_position FROM information_schema.columns WHERE table_schema = {} AND table_name = {}) AS relay_row",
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
        let from = if self.filter.is_empty() {
            from
        } else {
            let needle = pg_literal(&self.filter);
            let predicate = match &self.column {
                Some(name) => format!(
                    "strpos(lower(relay_row.{}::text), lower({needle})) > 0",
                    quote(name)
                ),
                None => {
                    let row = if self.relation.kind == RelationKind::Columns {
                        "ROW(column_name, data_type, is_nullable, column_default)"
                    } else {
                        "ROW(relay_row.*)"
                    };
                    format!(
                        "EXISTS (SELECT FROM json_each_text(row_to_json({row})) AS field WHERE strpos(lower(field.value), lower({needle})) > 0)"
                    )
                }
            };
            format!("{from} WHERE {predicate}")
        };
        let sql = self.sql(&from, order);
        if self.relation.kind == RelationKind::Columns {
            return source.query(&sql, false);
        }
        let metadata = format!(
            "SELECT coalesce(json_agg(cols), '[]') FROM (
                SELECT a.attname AS name, pg_catalog.format_type(a.atttypid, a.atttypmod) AS data_type,
                    EXISTS (SELECT FROM pg_catalog.pg_constraint c WHERE c.conrelid = a.attrelid
                        AND c.contype = 'p' AND a.attnum = ANY(c.conkey)) AS primary_key,
                    EXISTS (SELECT FROM pg_catalog.pg_constraint c WHERE c.conrelid = a.attrelid
                        AND c.contype = 'f' AND a.attnum = ANY(c.conkey)) AS foreign_key
                FROM pg_catalog.pg_attribute a
                JOIN pg_catalog.pg_class t ON t.oid = a.attrelid
                JOIN pg_catalog.pg_namespace n ON n.oid = t.relnamespace
                WHERE n.nspname = {} AND t.relname = {} AND a.attnum > 0 AND NOT a.attisdropped
                ORDER BY a.attnum
            ) cols",
            pg_literal(schema), pg_literal(name)
        );
        source.run_sql(&sql, false, Some(&metadata))
    }
}

// Keep wide tables below SQLite's expression depth limit.
fn sqlite_matches(columns: &[&str]) -> String {
    match columns {
        [] => "0".into(),
        [name] => format!("instr(lower(CAST({} AS TEXT)), lower(?1)) > 0", quote(name)),
        _ => {
            let (left, right) = columns.split_at(columns.len() / 2);
            format!("({} OR {})", sqlite_matches(left), sqlite_matches(right))
        }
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
            filter: String::new(),
            column: None,
        };
        assert_eq!(request.sqlite(&path)?.rows.len(), 101);
        request.offset = 500;
        assert_eq!(request.sqlite(&path)?.rows[0][0], "501");
        request.relation.name = "sample".into();
        request.offset = 600;
        let grid = request.sqlite(&path)?;
        assert_eq!(grid.rows.len(), 50);
        assert_eq!(grid.rows[49][0], "650");
        request.offset = 0;
        request.filter = "ROW 650".into();
        assert_eq!(request.sqlite(&path)?.rows[0][0], "650");
        request.column = Some("id".into());
        assert!(request.sqlite(&path)?.rows.is_empty());
        request.filter = "650".into();
        assert_eq!(request.sqlite(&path)?.rows.len(), 1);
        request.column = None;
        request.filter = "row".into();
        request.offset = 100;
        assert_eq!(request.sqlite(&path)?.rows[0][0], "101");
        request.offset = 0;
        request.filter = "O'Brien%_".into();
        Connection::open(&path)?.execute(
            r#"INSERT INTO "quo""ted" VALUES(651, ?)"#,
            [&request.filter],
        )?;
        assert_eq!(request.sqlite(&path)?.rows, [["651", "O'Brien%_"]]);
        request.filter = "' OR 1=1 --".into();
        assert!(request.sqlite(&path)?.rows.is_empty());
        Ok(())
    }
}
