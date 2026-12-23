use super::{Kind, Source};
use crate::database::{Column, Grid};
use anyhow::{Context, Result, bail, ensure};
use std::io::Write;
use std::process::{Command, Stdio};
impl Source {
    fn psql(&self, write: bool) -> Result<Command> {
        self.validate()?;
        ensure!(
            self.kind == Kind::Postgres,
            "Select a PostgreSQL connection"
        );
        let mut cmd = Command::new("psql");
        cmd.env("PGHOST", &self.host)
            .env("PGPORT", &self.port)
            .env("PGDATABASE", &self.database)
            .env("PGSSLMODE", &self.mode)
            .env("PGCONNECT_TIMEOUT", "8")
            .env("PGCLIENTENCODING", "UTF8")
            .env(
                "PGOPTIONS",
                format!(
                    "-c statement_timeout=30000 -c default_transaction_read_only={}",
                    if write { "off" } else { "on" }
                ),
            );
        if !self.user.is_empty() {
            cmd.env("PGUSER", &self.user);
        }
        if let Some(password) = self.connection_password(&super::Keychain)? {
            cmd.env("PGPASSWORD", password);
        }
        cmd.args([
            "-X",
            "-w",
            "--csv",
            "--set=ON_ERROR_STOP=1",
            "--pset=null=NULL",
        ]);
        Ok(cmd)
    }

    pub fn sql(&self, sql: &str, write: bool) -> Result<Grid> {
        self.run_sql(sql, write, None)
    }

    pub fn query(&self, sql: &str, write: bool) -> Result<Grid> {
        let mut grid = self.sql(sql, write)?;
        if !grid.columns.is_empty()
            && let Ok(types) = self.describe(sql)
            && types
                .iter()
                .map(|c| &c.name)
                .eq(grid.columns.iter().map(|c| &c.name))
        {
            grid.columns = types;
        }
        Ok(grid)
    }

    fn describe(&self, sql: &str) -> Result<Vec<Column>> {
        // Only a single unterminated statement can be passed to psql's script
        // reader for description. Never allow command separators or meta-commands.
        let sql = sql.trim();
        let sql = sql.strip_suffix(';').unwrap_or(sql);
        ensure!(!sql.contains([';', '\\']), "Cannot describe this statement");
        let mut child = self
            .psql(false)?
            .args(["-f", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut input = child.stdin.take().unwrap();
        let sent = writeln!(input, "{sql}\n\\gdesc");
        drop(input);
        let out = child.wait_with_output()?;
        sent?;
        ensure!(out.status.success(), "No type information");
        let mut csv = csv::Reader::from_reader(&out.stdout[..]);
        csv.records()
            .map(|row| {
                let row = row?;
                ensure!(row.len() == 2, "Unexpected column description");
                Ok(Column {
                    name: row[0].to_owned(),
                    data_type: row[1].to_owned(),
                    ..Default::default()
                })
            })
            .collect()
    }

    pub(crate) fn run_sql(&self, sql: &str, write: bool, metadata: Option<&str>) -> Result<Grid> {
        ensure!(
            !sql.trim().is_empty() && !sql.trim_start().starts_with('\\'),
            "Enter SQL, not a psql command"
        );
        let mut cmd = self.psql(write)?;
        if let Some(metadata) = metadata {
            cmd.args(["-c", metadata]);
        }
        let out = cmd
            .args(["-c", sql])
            .stdin(Stdio::null())
            .output()
            .context("Start psql")?;
        if !out.status.success() {
            bail!("{}", String::from_utf8_lossy(&out.stderr).trim())
        }
        let mut data = &out.stdout[..];
        let mut columns: Vec<Column> = Vec::new();
        if metadata.is_some() {
            // The first result is a single JSON field, even when the page is empty.
            let mut csv = csv::Reader::from_reader(data);
            let record = csv.records().next().context("Missing column data")??;
            columns = serde_json::from_str(&record[0])?;
            data = &data[csv.position().byte() as usize..];
        }
        let mut csv = csv::Reader::from_reader(data);
        let names = csv.headers()?;
        if !columns.iter().map(|c| c.name.as_str()).eq(names.iter()) {
            columns = names
                .iter()
                .map(|name| Column {
                    name: name.to_string(),
                    data_type: "Type unavailable".into(),
                    ..Default::default()
                })
                .collect();
        }
        let mut rows = vec![];
        for record in csv.records().take(500) {
            rows.push(
                record?
                    .iter()
                    .map(|s| s.chars().take(2048).collect())
                    .collect(),
            );
        }
        let message = if rows.is_empty() {
            let status = String::from_utf8_lossy(data);
            let status = status.trim();
            let parts = status.split_whitespace().collect::<Vec<_>>();
            let affected = match parts.as_slice() {
                ["UPDATE" | "DELETE" | "MERGE", n] | ["INSERT", "0", n] => n.parse().ok(),
                _ => None,
            };
            if let Some(n) = affected {
                columns.clear();
                crate::database::row_count(n, true)
            } else {
                status.to_owned()
            }
        } else {
            crate::database::row_count(rows.len(), false)
        };
        Ok(Grid {
            columns,
            rows,
            message,
        })
    }
}
pub fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}
pub const SCHEMA: &str = "SELECT table_schema,table_name,table_type FROM information_schema.tables WHERE table_schema NOT IN ('pg_catalog','information_schema') ORDER BY 1,2 LIMIT 500";
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "uses an isolated local PostgreSQL cluster"]
    fn postgres_live() -> Result<()> {
        let mut s = Source::blank(Kind::Postgres);
        s.host = std::env::var("RELAY_TEST_SOCKET")?;
        assert!(s.sql("create table sample(id int)", false).is_err());
        s.sql("create table sample(id int primary key)", true)?;
        assert!(s.sql(SCHEMA, false)?.rows.iter().any(|r| r[1] == "sample"));
        use crate::database::{PageRequest, Relation, RelationKind};
        s.sql("insert into sample select generate_series(1, 202)", true)?;
        let mut page = PageRequest {
            relation: Relation {
                name: "sample".into(),
                schema: Some("public".into()),
                kind: RelationKind::Table,
            },
            limit: 100,
            offset: 100,
            filter: String::new(),
            column: None,
        };
        let grid = page.postgres(&s)?;
        assert_eq!(grid.columns[0].data_type, "integer");
        assert!(grid.columns[0].primary_key);
        assert!(!grid.columns[0].foreign_key);
        s.sql(
            "CREATE TABLE child (id int REFERENCES sample, seq int, PRIMARY KEY(id, seq))",
            true,
        )?;
        let mut child = page.clone();
        child.relation.name = "child".into();
        let keys = child.postgres(&s)?.columns;
        assert!(keys[0].primary_key && keys[0].foreign_key);
        assert!(keys[1].primary_key && !keys[1].foreign_key);
        let rows = grid.rows;
        assert_eq!(rows.len(), 101);
        assert_eq!(rows[0][0], "101");
        page.offset = 200;
        assert_eq!(page.postgres(&s)?.rows.len(), 2);
        page.relation.kind = RelationKind::Columns;
        page.offset = 0;
        assert_eq!(page.postgres(&s)?.rows[0][0], "id");
        s.sql("create view sample_view as select * from sample", true)?;
        page.relation.name = "sample_view".into();
        page.relation.kind = RelationKind::View;
        assert_eq!(page.postgres(&s)?.rows.len(), 101);
        page.filter = "202".into();
        assert_eq!(page.postgres(&s)?.rows, [["202"]]);
        s.sql(
            r#"create view names as select 1 as id, E'O''Brien%_\\x' as "a""b" "#,
            true,
        )?;
        page.relation.name = "names".into();
        page.filter = "o'brien%_\\x".into();
        assert_eq!(page.postgres(&s)?.rows.len(), 1);
        page.column = Some("id".into());
        assert!(page.postgres(&s)?.rows.is_empty());
        page.column = Some("a\"b".into());
        assert_eq!(page.postgres(&s)?.rows.len(), 1);
        page.filter = "' OR 1=1 --".into();
        assert!(page.postgres(&s)?.rows.is_empty());
        assert!(s.describe("select 1; select 2").is_err());
        assert!(s.describe(r"select 1 \g").is_err());
        let grid = s.query("select 'a,b' as value, 2::numeric(8,3);", false)?;
        assert_eq!(grid.columns[0].data_type, "text");
        assert_eq!(grid.columns[1].data_type, "numeric(8,3)");
        assert_eq!(grid.rows[0][0], "a,b");
        Ok(())
    }
}
