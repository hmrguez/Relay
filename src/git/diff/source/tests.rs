use super::*;
use gpui_component::highlighter::HighlightTheme;

fn lines(text: &str) -> Vec<SourceLine> {
    highlighted(text, "sample.rs", &HighlightTheme::default_dark())
        .into_iter()
        .flatten()
        .collect()
}

#[test]
fn keep_blank_lines_and_number_the_unterminated_last_line() {
    let rows = lines("first\r\n\r\nlast");
    let actual = rows
        .iter()
        .map(|row| (row.number, row.text.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(actual, [(1, "first"), (2, ""), (3, "last")]);
}

#[test]
fn syntax_ranges_stay_on_character_boundaries_after_expanding_tabs() {
    let rows = lines("\tlet city = \"Zürich\";\r\n\tlet gate = 3;\r\n");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].text, "    let city = \"Zürich\";");
    for row in rows {
        assert!(!row.styles.is_empty());
        for (range, _) in row.styles {
            assert!(row.text.get(range).is_some());
        }
    }
}
