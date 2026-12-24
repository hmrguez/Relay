use super::*;
#[derive(Clone, Copy)]
pub(super) enum Target {
    Page(Section),
    Setting(usize),
    Color(Token),
    Key(&'static str),
}

pub(crate) fn search_index_len() -> usize {
    search_index("", &Preferences::default()).len()
}
pub(super) fn search_index(query: &str, prefs: &Preferences) -> Vec<(&'static str, Target)> {
    let names = Section::ALL.iter().map(|&(s, label, _)| (label, s)).chain([
        ("Code font", Section::Appearance),
        ("Language servers (LSP)", Section::Languages),
        ("Keyboard shortcuts", Section::Keys),
    ]);
    let matches = |s: &str| s.to_lowercase().contains(query);
    let mut hits: Vec<_> = names
        .filter(|(name, _)| matches(name))
        .map(|(name, section)| (name, Target::Page(section)))
        .chain(
            SETTINGS
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    let text = format!(
                        "{} {} {} {} {}",
                        s.section.label(),
                        s.group,
                        s.label,
                        s.help,
                        s.choices.join(" ")
                    )
                    .to_lowercase();
                    query.split_whitespace().all(|word| text.contains(word))
                })
                .map(|(i, s)| (s.label, Target::Setting(i))),
        )
        .chain(
            language::SERVERS
                .iter()
                .copied()
                .filter(|(label, name)| matches(label) || matches(name))
                .map(|(label, _)| (label, Target::Page(Section::Languages))),
        )
        .chain(
            palette::ALL
                .iter()
                .copied()
                .filter(|k| matches(k.name()) || matches(k.group()))
                .map(|k| (k.name(), Target::Color(k))),
        )
        .chain(
            SHORTCUTS
                .iter()
                .filter_map(|s| Some((s.label(prefs)?, s.group)))
                .filter(|(label, group)| matches(label) || matches(group))
                .map(|(label, _)| (label, Target::Key(label))),
        )
        .collect();
    hits.sort_by_key(|(name, _)| {
        let name = name.to_lowercase();
        if name == query {
            0
        } else if name.starts_with(query) {
            1
        } else if name.contains(query) {
            2
        } else {
            3
        }
    });
    hits
}

impl Ide {
    pub(in crate::app) fn first_setting(&mut self, w: &mut Window, cx: &mut Cx) {
        let q = self.options.index.read(cx).value().trim().to_lowercase();
        if !q.is_empty()
            && let Some(&(_, target)) = search_index(&q, &self.options.draft).first()
        {
            self.select_setting(target, w, cx);
        }
    }

    pub(super) fn select_setting(&mut self, target: Target, w: &mut Window, cx: &mut Cx) {
        let opts = &mut self.options;
        opts.recording = None;
        opts.message.clear();
        opts.index.update(cx, |f, cx| f.set_value("", w, cx));
        opts.page_scroll.scroll_to_item(0);
        w.focus(&opts.focus);
        opts.section = match target {
            Target::Setting(i) => {
                let section = SETTINGS[i].section;
                let row = page::rows(section)
                    .iter()
                    .position(|row| *row == Some(i))
                    .unwrap();
                opts.page_scroll.scroll_to_item(row);
                if SETTINGS[i].enabled(&opts.draft) {
                    w.focus(&opts.page_targets[i * 3].focus);
                }
                section
            }
            Target::Page(s) => s,
            Target::Color(k) => {
                opts.color.selected = k;
                opts.color.sync(w, cx);
                let row = palette::ALL
                    .iter()
                    .filter(|c| c.group() == k.group())
                    .position(|c| *c == k)
                    .unwrap_or_default();
                opts.color_scroll.scroll_to_item(row);

                Section::Appearance
            }
            Target::Key(name) => {
                opts.search.update(cx, |f, cx| f.set_value(name, w, cx));
                Section::Keys
            }
        };
    }
}
