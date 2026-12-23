mod browse;
use anyhow::{Result, bail};
pub use browse::{DatabaseTarget, PageRequest, Relation, RelationKind};
use rusqlite::{Connection, OpenFlags, types::ValueRef};
use std::{collections::HashMap, path::Path};

#[derive(Clone, Default, serde::Deserialize)]
pub struct Column {
    pub name: String,
    pub data_type: String,
    pub primary_key: bool,
    pub foreign_key: bool,
}

#[derive(Default)]
pub struct Grid {
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<String>>,
    pub message: String,
}
pub fn create(path: &Path) -> Result<()> {
    // Refuse to replace an existing file even when the save panel offers to.
    std::fs::File::create_new(path)?;
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    conn.execute_batch("VACUUM")?;
    Ok(())
}
pub fn tables(path: &Path) -> Result<Vec<String>> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut stmt=conn.prepare("SELECT name FROM sqlite_schema WHERE type IN ('table','view') AND name NOT LIKE 'sqlite_%' ORDER BY name")?;
    Ok(stmt
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?)
}
pub fn query(path: &Path, sql: &str, write: bool) -> Result<Grid> {
    let flags = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let conn = Connection::open_with_flags(path, flags)?;
    conn.pragma_update(None, "foreign_keys", true)?;
    if !write {
        conn.pragma_update(None, "query_only", true)?
    }
    read_grid(&conn, sql, write, [])
}
fn sqlite_keys(conn: &Connection, db: &str, table: &str) -> Result<HashMap<String, (bool, bool)>> {
    let mut keys = conn.prepare(
        r#"SELECT name, pk > 0, EXISTS (
               SELECT 1 FROM pragma_foreign_key_list(?1, ?2) f
               WHERE f."from" = c.name COLLATE NOCASE
           ) FROM pragma_table_xinfo(?1, ?2) c"#,
    )?;
    Ok(keys
        .query_map([table, db], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))?
        .collect::<rusqlite::Result<_>>()?)
}

fn read_grid(
    conn: &Connection,
    sql: &str,
    write: bool,
    params: impl rusqlite::Params,
) -> Result<Grid> {
    let mut stmt = conn.prepare(sql)?;
    if !write && !stmt.readonly() {
        bail!("Enable writes to modify this database")
    }
    // Look up keys once per source table, using origins even for aliases and joins.
    let sources = stmt.columns_with_metadata();
    let mut keys = HashMap::new();
    let mut columns: Vec<_> = stmt
        .columns()
        .into_iter()
        .zip(&sources)
        .map(|(column, source)| {
            let mut result = Column {
                name: column.name().to_owned(),
                data_type: column.decl_type().unwrap_or_default().to_owned(),
                ..Default::default()
            };
            if let (Some(db), Some(table), Some(name)) = (
                source.database_name(),
                source.table_name(),
                source.origin_name(),
            ) {
                let columns = keys
                    .entry((db, table))
                    .or_insert_with(|| sqlite_keys(conn, db, table).unwrap_or_default());
                if let Some(&flags) = columns.get(name) {
                    (result.primary_key, result.foreign_key) = flags;
                }
            }
            result
        })
        .collect();
    if columns.is_empty() {
        let n = stmt.execute([])?;
        return Ok(Grid {
            message: row_count(n, true),
            ..Default::default()
        });
    }
    // Undeclared SQLite expressions can vary in type across result rows.
    let mut observed = vec![None; columns.len()];
    let mut result = stmt.query(params)?;
    let mut rows = vec![];
    while let Some(row) = result.next()? {
        if rows.len() == 500 {
            break;
        }
        let mut cells = vec![];
        for (i, column) in columns.iter_mut().enumerate() {
            let value = row.get_ref(i)?;
            if column.data_type.is_empty() && value != ValueRef::Null {
                let kind = value.data_type();
                if *observed[i].get_or_insert(kind) != kind {
                    column.data_type = "Mixed".into();
                }
            }
            cells.push(match value {
                ValueRef::Null => "NULL".into(),
                ValueRef::Integer(n) => n.to_string(),
                ValueRef::Real(f) => f.to_string(),
                ValueRef::Text(s) => String::from_utf8_lossy(s).chars().take(2048).collect(),
                ValueRef::Blob(b) => format!("BLOB · {} bytes", b.len()),
            });
        }
        rows.push(cells)
    }
    for (column, kind) in columns.iter_mut().zip(observed) {
        if column.data_type.is_empty() {
            column.data_type = match kind {
                None => "Dynamic".into(),
                Some(kind) => kind.to_string().to_uppercase(),
            };
        }
    }
    Ok(Grid {
        columns,
        message: row_count(rows.len(), false),
        rows,
    })
}
pub(crate) fn row_count(n: usize, affected: bool) -> String {
    let unit = if n == 1 { "row" } else { "rows" };
    let suffix = if affected {
        " affected"
    } else if n == 500 {
        " (limit)"
    } else {
        ""
    };
    format!("{n} {unit}{suffix}")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sqlite_keys_follow_origin_across_aliases() -> Result<()> {
        let db = Connection::open_in_memory()?;
        db.execute_batch(
            "CREATE TABLE parent (id INTEGER PRIMARY KEY);
            CREATE TABLE child (parent_id INTEGER, seq INTEGER, PRIMARY KEY(parent_id, seq),
                FOREIGN KEY(PARENT_ID) REFERENCES parent(id)) WITHOUT ROWID;",
        )?;
        let grid = read_grid(
            &db,
            "SELECT parent_id AS id, seq, parent.id, 0 AS parent_id FROM child JOIN parent ON parent.id = child.parent_id",
            false,
            [],
        )?;
        let keys: Vec<_> = grid
            .columns
            .iter()
            .map(|c| (c.primary_key, c.foreign_key))
            .collect();
        assert_eq!(
            keys,
            [(true, true), (true, false), (true, false), (false, false)]
        );
        Ok(())
    }

    #[test]
    fn sqlite_result_types() -> Result<()> {
        let db = Connection::open_in_memory()?;
        db.execute_batch("CREATE TABLE sample(id INTEGER PRIMARY KEY, price DECIMAL(9,2))")?;
        let grid = read_grid(&db, "SELECT price AS total, id FROM sample", false, [])?;
        assert_eq!(grid.columns[0].name, "total");
        assert_eq!(grid.columns[0].data_type, "DECIMAL(9,2)");
        assert_eq!(grid.columns[1].data_type, "INTEGER");
        let grid = read_grid(&db, "SELECT 1, NULL UNION ALL SELECT 'a', 2", false, [])?;
        assert_eq!(grid.columns[0].data_type, "Mixed");
        assert_eq!(grid.columns[1].data_type, "INTEGER");
        Ok(())
    }
    #[test]
    fn sqlite_browser() {
        let p = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        create(&p).unwrap();
        assert!(create(&p).is_err());
        Connection::open(&p)
            .unwrap()
            .execute("CREATE TABLE fruit (name TEXT)", [])
            .unwrap();
        assert_eq!(tables(&p).unwrap(), ["fruit"]);
        let insert = "INSERT INTO fruit VALUES ('lime')";
        assert!(query(&p, insert, false).is_err());
        assert_eq!(query(&p, insert, true).unwrap().message, "1 row affected");
        assert_eq!(
            query(&p, "SELECT * FROM fruit", false).unwrap().message,
            "1 row"
        );
        assert_eq!(row_count(0, false), "0 rows");
        assert_eq!(row_count(500, false), "500 rows (limit)");
        assert_eq!(row_count(500, true), "500 rows affected");
        assert_eq!(
            query(&p, "SELECT * FROM fruit", false).unwrap().rows[0][0],
            "lime"
        );
        std::fs::remove_file(p).unwrap();
    }
}
