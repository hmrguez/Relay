use super::{Preferences, Section};
pub struct Setting {
    pub(super) requires_groups: bool,
    pub section: Section,
    pub group: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub get: fn(&Preferences) -> u16,
    pub set: fn(&mut Preferences, u16),
    pub default: u16,
    pub values: &'static [u16],
    pub choices: &'static [&'static str],
    pub unit: &'static str,
}

impl Setting {
    pub fn enabled(&self, p: &Preferences) -> bool {
        !self.requires_groups || p.behavior.review_groups
    }
    pub fn modified(&self, p: &Preferences) -> bool {
        (self.get)(p) != self.default
    }
    pub fn display(&self, value: u16) -> String {
        if let Some(label) = self.choices.get(value as usize) {
            (*label).into()
        } else if self.values.is_empty() {
            if value == 0 { "Off" } else { "On" }.into()
        } else {
            format!("{value}{}", self.unit)
        }
    }
}
