---
version: 1
slug: "src-ui-rs"
primary_target: "src/ui.rs"
related_targets: ["src/ui/appearance.rs","src/ui/data.rs","src/ui/options.rs","src/ui/version.rs","src/ui/layout.rs"]
---

# Relay desktop

Operate mode. Developers work with a coding agent, check its changes against Git and inspect local and remote data.

## Direction contract

**Thesis** — Keep the prompt and the evidence for a change together. Manual editing is available when the review requires it.

**Own-world** — Linear's graphite panels, quiet icons, compact search menus and precise type in a native, resizable IDE.

**Story** — Start or resume a session, inspect changes alongside the active terminal, then open a file, table or object without losing context.

**First viewport** — One grouped toolbar above a 268-point sessions list and a central workspace. With no recent file, lead with New session and Review changes. Otherwise restore the latest file. Stack narrow splits vertically.

**Form** — seed: none (pinned). “Agent sessions with quick actions for prompting and review” and “islands or panels (but making them resizable)”.

**Finish** — unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
