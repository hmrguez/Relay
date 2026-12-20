# Relay source guide

[Relay](README.md) · [Build and test](CONTRIBUTING.md) · [Product goals](PRODUCT.md) · [Design guide](DESIGN.md)

[`main.rs`](src/main.rs) starts the app. [`startup.rs`](src/app/startup.rs) initializes GPUI, menus, themes, and language providers. Each window owns one [`Ide`](src/app/mod.rs), which coordinates project loading, navigation, and the state of its panels.

## Find the code for a panel

Paths in this table are relative to `src/`. Keep rendering and pointer handlers in `app/ui/`. Put state and operations with the corresponding feature. Code that can run independently of the IDE window lives outside `app/`.

| Feature | View | State and operations |
| --- | --- | --- |
| Window layout and focus | `app/ui/layout/`, `app/ui/toolbar.rs` | `app/window.rs`, `app/lifecycle.rs`, `app/actions/focus.rs` |
| Project tree | `app/ui/explorer/` | `app/files.rs`, `project/tree.rs` |
| Editor and documentation | `app/ui/workspace.rs`, `app/ui/docs/` | `app/editor/`, `app/navigation.rs`, `project/files.rs`, `language/` |
| File previews | `app/ui/preview.rs` | `app/editor/preview.rs`, `app/editor/picture.rs`, `project/preview.rs` |
| Sessions and terminals | `app/ui/agents.rs`, `app/ui/workspace.rs` | `app/sessions.rs`, `project/agents.rs`, `app/shells.rs`, `terminal/` |
| Git | `app/ui/version/{branches,commit,diff,log}/` | `app/vcs/`, `git/` |
| SQL and object storage | `app/ui/data/` | `app/connections/`, `database.rs`, `sources/` |
| Settings | `app/ui/options/` | `app/preferences/`, `palette/` |
| Search and pickers | `app/ui/overlay.rs` | `app/picker/` |

Shared GPUI controls live in [widgets.rs](src/app/ui/widgets.rs). Shared path, time, and fuzzy matching helpers live in [utils](src/utils/). Keep feature-specific helpers close to their callers.

## Follow a change through the app

- **Opening a project.** [Lifecycle code](src/app/lifecycle.rs) loads per-project settings, checks folder access, and starts indexing. A load ID keeps late background results from a previous project out of the active window.
- **Saving a file.** The [window](src/app/window.rs) schedules idle and focus-loss saves. [Editor save logic](src/app/editor/save.rs) coordinates buffers. [Project file operations](src/project/files.rs) compare disk contents with the expected version before replacing the file.
- **Reviewing a diff.** [Version control state](src/app/vcs/changes.rs) requests status and revisions. The [diff backend](src/git/diff.rs) builds a comparison for the [diff view](src/app/ui/version/diff/). Git operations use the local executable.
- **Running an agent.** [Session state](src/app/sessions.rs) matches CLI history to running terminals. [Agent adapters](src/project/agents.rs) select the executable and resume arguments. [Terminal code](src/terminal/) runs a pseudoterminal and renders a VT100 screen.

## Add an action

1. Pick a family in [`IdeCommand`](src/app/actions/mod.rs). Add a variant and handle it in that family's `IdeAction::perform`. Git and data source handlers live alongside their state in `app/vcs/actions.rs` and `app/connections/actions.rs`.
2. Dispatch the typed command through [`Ide::act`](src/app/actions/dispatch.rs) from UI controls. This handles project readiness, transient menus, pane restoration, and redraws. A command carrying a runtime path or selection can be dispatched directly.
3. For a named action, add a row in [registry.rs](src/app/actions/registry.rs). The string ID is the saved preferences key. Keep it stable when renaming a label. Provide an empty default for an unbound action. Find Action lists the first binding for each command.
4. Reference the generated `ActionId` in [menu.rs](src/app/actions/menu.rs) for native menu items. For focus-dependent bindings, update `ShortcutContext::accepts` and its tests in [shortcuts.rs](src/app/actions/shortcuts.rs).

## Add a language

Both editor buffers and Git revisions call [`language::for_path`](src/language/registry.rs). Unknown extensions use plain text.

* **Existing Tree-sitter grammar** — Add the extension and grammar name to `Builtins::resolve`. A syntax-only file never starts a server.
* **Custom highlighting or language server** — Create a module in `src/language/`, implement `LanguageProvider`, and add it to `PROVIDERS`. The first match wins. Use `register_syntax` for custom captures. [TypeScript](src/language/typescript.rs) shows how TSX uses different grammar and server language IDs.
* **Server behavior** — Set `DocumentLanguage` for identifier rules, completion triggers, and the LSP language ID. Provide a `ServerConfig` for the process and initialization options. Languages sharing a server name share a process within one project. The current client uses stdio, full-document changes, and UTF-16 positions.

Test resolution, representative token colors, and any server behavior. [Language tests](src/language/tests.rs) and [Git diff tests](src/git/diff.rs) exercise these paths. Run `make check` before committing. Use `make check-lines` for just the 250-line limit.
