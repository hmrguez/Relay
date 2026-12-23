use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};
pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}
#[cfg(not(test))]
pub fn config() -> PathBuf {
    home().join("Library/Application Support/Relay")
}
// Tests open disposable projects and auto-save on the window thread.
// Never replace the user's last project or write test connections to it.
#[cfg(test)]
pub fn config() -> PathBuf {
    thread_local! {
        static CONFIG: tempfile::TempDir = tempfile::tempdir().unwrap();
    }
    CONFIG.with(|dir| dir.path().to_owned())
}
pub fn name(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into()
}
pub fn stamp(p: &Path) -> Option<SystemTime> {
    p.metadata().ok()?.modified().ok()
}
