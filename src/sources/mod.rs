mod passwords;
mod postgres;
pub use passwords::Keychain;
mod s3;
use anyhow::{Context, Result, ensure};
pub use postgres::{SCHEMA, quote};
pub use s3::Listing;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Postgres,
    S3,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Source {
    pub kind: Kind,
    pub name: String,
    pub host: String,
    pub port: String,
    pub user: String,
    pub database: String,
    pub mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_id: Option<String>,
    #[serde(skip)]
    pub password: String,
}
impl Source {
    pub fn fields(&self) -> [&str; 7] {
        [
            &self.name,
            &self.host,
            &self.port,
            &self.user,
            &self.database,
            &self.mode,
            &self.password,
        ]
    }
    pub fn blank(kind: Kind) -> Self {
        let [name, host, port, user, database, mode] = match kind {
            Kind::Postgres => ["PostgreSQL", "localhost", "5432", "", "postgres", "prefer"],
            Kind::S3 => ["Amazon S3", "", "us-east-1", "", "", ""],
        };
        Self {
            kind,
            name: name.into(),
            host: host.into(),
            port: port.into(),
            user: user.into(),
            database: database.into(),
            mode: mode.into(),
            credential_id: None,
            password: String::new(),
        }
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(!self.name.trim().is_empty(), "Enter a name");
        match self.kind {
            Kind::Postgres => {
                self.port.parse::<u16>().context("Invalid port")?;
                ensure!(
                    !self.host.is_empty() && !self.database.is_empty(),
                    "Host and database required"
                );
                ensure!(
                    !self.database.contains(['=', ':']),
                    "Use a database name, not a connection string"
                );
                ensure!(
                    matches!(
                        self.mode.as_str(),
                        "disable" | "allow" | "prefer" | "require" | "verify-ca" | "verify-full"
                    ),
                    "Invalid SSL mode"
                );
            }
            Kind::S3 => {
                ensure!(
                    !self.database.is_empty() && !self.database.contains('/'),
                    "Enter a bucket name without a path"
                );
                if !self.host.is_empty() {
                    let url = url::Url::parse(&self.host)?;
                    ensure!(
                        matches!(url.scheme(), "http" | "https")
                            && url.username().is_empty()
                            && url.password().is_none()
                            && url.query().is_none()
                            && url.fragment().is_none(),
                        "Enter an HTTP(S) endpoint without credentials"
                    );
                }
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_saved_password() {
        let mut s = Source::blank(Kind::Postgres);
        s.password = "test-secret".into();
        assert!(!serde_json::to_string(&s).unwrap().contains(&s.password));
        assert_eq!(quote("a\"b"), "\"a\"\"b\"")
    }
}
