use super::*;
mod actions;
mod console;
pub(super) use console::{Console, DataView};
#[derive(Clone, PartialEq, Eq)]
pub enum DatabaseTarget {
    Sqlite(PathBuf),
    Postgres(usize),
}
#[derive(Clone, PartialEq)]
pub struct Relation {
    pub schema: Option<String>,
    pub name: String,
    pub columns: bool,
}

mod connect;
mod transfer;
use sources::{Kind, Listing, Source};
#[derive(Clone, PartialEq)]
pub enum SourceAction {
    Form(Kind, Option<usize>),
    Cancel,
    Save(bool),
    Open(usize),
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
    pub form: Option<Form>,
    pub prefix: String,
    pub listing: Listing,
    pub folders: std::collections::BTreeSet<String>,
    pub schema: Vec<Vec<String>>,
    pub collapsed: HashSet<String>,
    pub feedback: String,
    pub id: u64,
}
impl Data {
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
        assert!(!data.folders.contains("base/src/ui/"));
        data.prefix = "base/".into();
        data.update_folders(&Listing::default(), false);
        assert!(data.folders.is_empty());
    }
}
