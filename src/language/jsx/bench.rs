//! Run with cargo test --release jsx_benchmark -- --ignored --nocapture --test-threads=1
use super::*;
use gpui_component::{
    highlighter::{HighlightTheme, SyntaxHighlighter},
    input::{Rope, RopeExt},
};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};
use tree_sitter::InputEdit;

#[cfg(target_os = "macos")]
pub(super) fn cpu_time() -> Duration {
    unsafe extern "C" {
        fn clock_gettime_nsec_np(id: std::ffi::c_int) -> u64;
    }
    // CLOCK_THREAD_CPUTIME_ID in the Darwin SDK. No pointers or shared state.
    Duration::from_nanos(unsafe { clock_gettime_nsec_np(16) })
}

#[cfg(not(target_os = "macos"))]
pub(super) fn cpu_time() -> Duration {
    Duration::ZERO
}

fn baseline() {
    let registry = LanguageRegistry::singleton();
    let mut tsx = registry.language("tsx").unwrap();
    tsx.injections = "".into();
    tsx.injection_languages.clear();
    tsx.highlights = format!(
        r#"{}
(import_specifier name: (identifier) @function)
(jsx_opening_element name: (identifier) @tag)
(jsx_closing_element name: (identifier) @tag)
(jsx_self_closing_element name: (identifier) @tag)
(jsx_attribute (property_identifier) @attribute)
"#,
        registry.language("typescript").unwrap().highlights
    )
    .into();
    registry.register("before", &tsx);
    let mut js = registry.language("javascript").unwrap();
    for lang in &mut js.injection_languages {
        if lang == "tsx" {
            *lang = "before".into();
        }
    }
    registry.register("before-jsx", &js);
}

#[derive(Default)]
struct Times {
    cpu: Vec<Duration>,
    open: Vec<Duration>,
    edit: Vec<Duration>,
    frame: Vec<Duration>,
}

pub(super) fn report(label: &str, times: &mut [Duration]) {
    times.sort();
    println!(
        "{label} n={} median={:.1}µs p95={:.1}µs",
        times.len(),
        times[times.len() / 2].as_secs_f64() * 1e6,
        times[(times.len() * 95).div_ceil(100) - 1].as_secs_f64() * 1e6
    );
}

fn measure(lang: &str, text: &Rope, stats: &mut Times) {
    let mut text = text.clone();
    let mut theme = (*HighlightTheme::default_dark()).clone();
    use crate::palette::{Token::*, hex};
    for (field, token) in [
        (&mut theme.style.syntax.primary, JSX_CLIENT),
        (&mut theme.style.syntax.hint, JSX_NATIVE),
        (&mut theme.style.syntax.tag, TAG),
    ] {
        *field =
            Some(serde_json::from_value(serde_json::json!({"color":hex(token.base(0))})).unwrap());
    }
    let start = Instant::now();
    let mut h = SyntaxHighlighter::new(lang);
    h.update(None, &text);
    stats.open.push(start.elapsed());
    let row = text.lines_len() / 2;
    let offset = text.line_start_offset(row) + 9;
    for i in 0..12 {
        let start = Instant::now();
        let cpu = cpu_time();
        let old_end = offset + i % 2;
        let new_end = offset + 1 - i % 2;
        if i % 2 == 0 {
            text.insert(offset, "x")
        } else {
            text.remove(offset..old_end)
        }
        h.update(
            Some(InputEdit {
                start_byte: offset,
                old_end_byte: old_end,
                new_end_byte: new_end,
                start_position: text.offset_to_point(offset),
                old_end_position: text.offset_to_point(old_end),
                new_end_position: text.offset_to_point(new_end),
            }),
            &text,
        );
        stats.edit.push(start.elapsed());
        // Mirror InputElement::highlight_lines, including merging each visible line.
        let mut styles = vec![];
        for line in row - 20..row + 20 {
            let range = text.line_start_offset(line)..text.line_start_offset(line + 1);
            styles = gpui::combine_highlights(styles, h.styles(&range, &theme)).collect();
        }
        black_box(styles);
        stats.frame.push(start.elapsed());
        stats.cpu.push(cpu_time() - cpu);
    }
}

#[test]
#[ignore]
fn jsx_benchmark() {
    register();
    baseline();
    let config = grammar("tsx", "after", &BTreeSet::from(["Click".to_owned()]));
    LanguageRegistry::singleton().register("after", &config);
    let config = grammar(
        "jsx-simple",
        "after-jsx",
        &BTreeSet::from(["Click".to_owned()]),
    );
    LanguageRegistry::singleton().register("after-jsx", &config);
    let config = grammar(
        "jsx",
        "after-templates",
        &BTreeSet::from(["Click".to_owned()]),
    );
    LanguageRegistry::singleton().register("after-templates", &config);
    for (lines, labels) in [
        (100, ["before", "tsx", "after"]),
        (1000, ["before", "tsx", "after"]),
        (1000, ["before-jsx", "jsx-simple", "after-jsx"]),
        (1000, ["before-jsx", "jsx", "after-templates"]),
    ] {
        let src = format!(
            "import Click from './click';\nexport const App=()=> <>\n{}</>",
            "  <div>item <Click title='x'/><Other /></div>\n".repeat(lines)
        );
        let src = if labels[1] == "jsx" {
            format!("const label=`template`;\n{src}")
        } else {
            src
        };
        let text = Rope::from(src.as_str());
        let mut stats = [Times::default(), Times::default(), Times::default()];

        for i in 0..21 {
            for j in 0..3 {
                let k = (i + j) % 3;
                measure(labels[k], &text, &mut stats[k]);
            }
            if i == 0 {
                stats = Default::default();
            }
        }
        for (label, mut times) in labels.into_iter().zip(stats) {
            println!("{lines} rows {label}");
            report("init + parse", &mut times.open);
            report("edit", &mut times.edit);
            report("edit + 40 lines", &mut times.frame);
            report("thread CPU", &mut times.cpu);
        }
    }
}
