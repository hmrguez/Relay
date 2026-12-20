# JSX highlighting performance

Run the release benchmarks from the project root after `make check`.

```sh
cargo test --release --locked jsx_benchmark -- --ignored --nocapture --test-threads=1
```

## Editing and opening a file

These results come from one local Apple Silicon run. The benchmark alternates the previous grammar, the new grammar before resolution, and the new grammar with a cached client component. Each file has 1,000 repeated JSX rows, with four tag names per row. Each variant gets one warm-up, 20 highlighter initializations, and 240 single-character insertions or deletions in the middle of the file.

| Median in milliseconds | TSX before | TSX cached | JSX before | JSX cached |
|---|---:|---:|---:|---:|
| Highlighter setup and initial parse | 15.53 | 16.33 | 61.44 | 12.51 |
| Incremental edit | 0.236 | 0.236 | 0.236 | 0.237 |
| Edit and highlight 40 visible lines | 1.205 | 1.624 | 1.200 | 1.654 |
| Thread CPU for edit and highlighting | 1.204 | 1.622 | 1.199 | 1.654 |

The 95th percentile for an edit plus highlighting rose from 1.28 to 1.70 ms in TSX and from 1.31 to 1.76 ms in JSX. Most of the extra time goes to distinguishing native elements from components. With that distinction already enabled, the cached client names added 0.006 ms in TSX and 0.012 ms in JSX at the median.

The measurements include incremental parsing, visible-line styles and highlight merging. They exclude disk loading, application event handling, text shaping, painting and display latency.

### When setup repeats

GPUI rebuilds the highlighter when the set of client names changes, including when the first client result arrives. This can cause a brief pause on the UI thread after background resolution. Ordinary edits reuse the highlighter. The JSX numbers above use files without backticks. JSX files containing backticks also load the embedded language grammars. With a template literal, median JSX setup took 49.79 ms compared with 61.22 ms previously. Adding or removing the last backtick also changes which grammars load.

## Background resolution

The second benchmark runs the bundled TypeScript language server on a temporary TSX project with 1,000 component uses across 12 imported components. Cold startup and resolution took 466 ms for 12 definition requests. The editor can display basic colors while waiting. The benchmark bypasses the editor's debounce timer.

Forty repeat scans sent zero additional requests. Median background scan time was 3.30 ms, with 3.30 ms mean worker CPU time. Checking saved dependencies without rescanning the editor took 0.021 ms at the median. Thread CPU measurements exclude the separate Node.js process.
