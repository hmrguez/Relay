use super::{Kind, Source};
use crate::database::Grid;
use anyhow::{Context, Result, bail, ensure};
use std::process::{Command, Stdio};
impl Source {
    pub fn sql(&self, sql: &str, write: bool) -> Result<Grid> {
        self.validate()?;
        ensure!(
            self.kind == Kind::Postgres,
            "Select a PostgreSQL connection"
        );
        ensure!(
            !sql.trim().is_empty() && !sql.trim_start().starts_with('\\'),
            "Enter SQL, not a psql command"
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
        if !self.password.is_empty() {
            cmd.env("PGPASSWORD", &self.password);
        }
        let out = cmd
            .args([
                "-X",
                "-w",
                "--csv",
                "--set=ON_ERROR_STOP=1",
                "--pset=null=NULL",
                "-c",
                sql,
            ])
            .stdin(Stdio::null())
            .output()
            .context("Start psql")?;
        if !out.status.success() {
            bail!("{}", String::from_utf8_lossy(&out.stderr).trim())
        }
        let mut csv = csv::Reader::from_reader(&out.stdout[..]);
        let mut columns = csv
            .headers()?
            .iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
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
            let status = String::from_utf8_lossy(&out.stdout);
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
        s.sql("create table sample(id int)", true)?;
        assert!(s.sql(SCHEMA, false)?.rows.iter().any(|r| r[1] == "sample"));
        let grid = s.sql("select 'a,b' as value, 2", false)?;
        assert_eq!(grid.rows[0][0], "a,b");
        Ok(())
    }
}
