use super::*;
mod actions;
mod columns;
mod console;
use columns::Columns;
pub(super) use console::{Console, DataView};
#[derive(Clone, PartialEq, Eq)]
pub enum DatabaseTarget {
    Sqlite(PathBuf),
    Postgres(usize),
}
mod table;
pub(super) use table::Table;
mod connect;
mod transfer;
use sources::{Kind, Listing, Source};
#[derive(Clone, PartialEq)]
pub enum SourceAction {
    Form(Kind, Option<usize>),
    Cancel,
    Save(bool),
    Open(usize),
    ToggleChildren,
    Forget(usize),
    Refresh,
    Folder(String),
    More,
    Download(String),
    Upload,
    Schema(String),
    Console,
}
pub(crate) struct Transfer {
    pub source: Source,
    pub key: String,
    pub path: PathBuf,
}
pub struct Form {
    pub focus: FocusHandle,
    pub close: FocusHandle,
    pub save: FocusHandle,
    pub kind: Kind,
    pub index: Option<usize>,
    pub fields: Vec<Field>,
    pub feedback: String,
}
#[derive(Default)]
pub struct Data {
    pub active: Option<usize>,
    pub children_collapsed: bool,
    pub form: Option<Form>,
    pub prefix: String,
    pub listing: Listing,
    pub folders: Vec<String>,
    pub schema_rows: Vec<SchemaRow>,
    pub schema: Vec<Vec<String>>,
    pub collapsed: HashSet<String>,
    pub feedback: String,
    pub id: u64,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SchemaRow {
    Header(usize),
    Relation(usize),
}

impl Data {
    fn index_schema(&mut self) {
        self.schema_rows.clear();
        let mut last = None;
        let mut folded = false;
        for (i, t) in self.schema.iter().enumerate() {
            if t.len() < 3 {
                continue;
            }
            if last != Some(&t[0]) {
                last = Some(&t[0]);
                folded = self.collapsed.contains(&t[0]);
                self.schema_rows.push(SchemaRow::Header(i));
            }
            if !folded {
                self.schema_rows.push(SchemaRow::Relation(i));
            }
        }
    }

    // Reuse loaded common prefixes for the open branch of the bucket tree.
    // Refresh replaces just the current folder's children, including pagination.
    fn update_folders(&mut self, listing: &Listing, more: bool) {
        if !more {
            self.folders.retain(|key| {
                let parent = key
                    .strip_suffix('/')
                    .unwrap_or(key)
                    .rfind('/')
                    .map_or("", |i| &key[..=i]);
                parent != self.prefix && self.prefix.starts_with(parent)
            });
        }
        self.folders.extend(
            listing
                .items
                .iter()
                .filter(|(_, _, folder)| *folder)
                .map(|(key, _, _)| key.clone()),
        );
        self.folders.sort_unstable();
        self.folders.dedup();
    }
}

#[derive(PartialEq)]
enum Request {
    Test,
    Save,
    Open,
    Console,
    More,
}
impl Ide {
    pub fn bucket(&self) -> Option<&Source> {
        self.source().filter(|s| s.kind == Kind::S3)
    }
    pub fn source(&self) -> Option<&Source> {
        self.data.active.and_then(|i| self.settings.sources.get(i))
    }
}
#[cfg(test)]
mod tests {
    use super::{Data, Listing};
    #[test]
    fn schema_rows_preserve_source_indices_after_folding() {
        use super::SchemaRow::*;
        let mut data = Data::default();
        for name in ["a", "a", "b"] {
            data.schema
                .push(vec![name.into(), "test".into(), "VIEW".into()]);
        }
        data.index_schema();
        assert_eq!(
            data.schema_rows,
            [Header(0), Relation(0), Relation(1), Header(2), Relation(2)]
        );
        data.collapsed.insert("a".into());
        data.index_schema();
        assert_eq!(data.schema_rows, [Header(0), Header(2), Relation(2)]);
    }

    #[test]
    fn bucket_keeps_siblings_and_prunes_closed_branches() {
        let page = |key: &str| Listing {
            items: vec![(key.into(), String::new(), true)],
            next: None,
        };
        let mut data = Data {
            prefix: "base/".into(),
            ..Default::default()
        };
        data.update_folders(&page("base/src/"), false);
        data.update_folders(&page("base/docs/"), true);
        data.prefix = "base/src/".into();
        data.update_folders(&page("base/src/ui/"), false);
        assert_eq!(data.folders.len(), 3);
        data.prefix = "base/docs/".into();
        data.update_folders(&Listing::default(), false);
        assert_eq!(data.folders.len(), 2);
        assert!(!data.folders.iter().any(|key| key == "base/src/ui/"));
        data.prefix = "base/".into();
        data.update_folders(&Listing::default(), false);
        assert!(data.folders.is_empty());
    }
}
