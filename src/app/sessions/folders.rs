use super::*;

#[derive(Debug, PartialEq)]
pub(in crate::app) enum SessionRow {
    Folder {
        index: usize,
        count: usize,
        unread: bool,
    },
    Chat {
        index: usize,
        nested: bool,
    },
}

impl Sessions {
    pub(in crate::app) fn sidebar_rows(
        &self,
        settings: &Settings,
        prefs: &Preferences,
    ) -> Vec<SessionRow> {
        let folders = &settings.session_folders;
        let visible = self.visible_rows(settings, prefs);
        if folders.is_empty() {
            return visible
                .into_iter()
                .map(|index| SessionRow::Chat {
                    index,
                    nested: false,
                })
                .collect();
        }
        let mut rows = Vec::with_capacity(visible.len() + folders.len());
        let mut groups = vec![Vec::new(); folders.len()];
        let mut loose = Vec::new();
        // Keep the existing pin and recency order within each folder.
        let membership = settings.session_folder_indices();
        for index in visible {
            let id = &self.chats[index].info.id;
            if let Some(&group) = membership.get(id.as_str()) {
                groups[group].push(index);
            } else if settings.pins.contains(id) {
                rows.push(SessionRow::Chat {
                    index,
                    nested: false,
                });
            } else {
                loose.push(SessionRow::Chat {
                    index,
                    nested: false,
                });
            }
        }
        for (index, children) in groups.into_iter().enumerate() {
            if self.show_archived && children.is_empty() {
                continue;
            }
            let collapsed = folders[index].collapsed;
            let unread = collapsed
                && children.iter().any(|&i| {
                    settings
                        .results
                        .get(&self.chats[i].info.id)
                        .is_some_and(|r| r.unread)
                });
            rows.push(SessionRow::Folder {
                index,
                count: children.len(),
                unread,
            });
            if !collapsed {
                rows.extend(children.into_iter().map(|index| SessionRow::Chat {
                    index,
                    nested: true,
                }));
            }
        }
        rows.extend(loose);
        rows
    }
}

#[cfg(test)]
mod tests;
