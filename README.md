# Relay

Relay is a native macOS IDE for prompting coding agents and reviewing their changes. Each window brings a local project, agent sessions, Git, code, a shell and data tools together.

## First session

1. Open `dist/Relay.app` and press **⌘O** to select a project. Relay remembers your last folder and recent files. If macOS holds the window at “Opening…”, use **⌘O** and select that folder again.
2. Relay opens Agent Sessions with **New session** and **Review changes** when there is no recent file. Otherwise it restores the latest available file. Use **⌘2** for the project tree or **⇧⌘O** to search by path.
3. Press **⌥⇧Return** and select Codex or Claude Code. The terminal starts in the project directory with your existing CLI configuration. Complete any sign-in or trust prompt there.
4. Press **⌘\\** to put the last editor and session side by side. Use the **+** button in the session header to paste the current file path and line into the prompt. Review it before pressing Return.
5. Press **⌘1** to switch sessions. Right-click a session to rename, pin, archive, or stop its terminal. Use **Archived** for older sessions. Green icons indicate a running process.
6. **Review changes** (⇧⌘R) opens the Commit tool window and the first changed file. Click another file to compare it with HEAD, including untracked files. Changes belong to the shared working directory. Every running session uses the same checkout.

## Keyboard navigation

| Shortcut | Action |
| --- | --- |
| ⌘, | Settings |
| ⌘1 / ⌘2 / ⌘3 | Agent Sessions, Project, Commit |
| ⌘4 / ⌘5 | Review changes, split editor and session |
| ⌘6 / ⌘7 / ⌘8 | Git Log, Terminal, Database |
| ⇧⌘M | Maximize or restore the focused pane |
| F6 / ⇧F6 | Focus the next or previous pane |
| Tab / ⇧Tab | Move between controls in either direction |
| ⇧⌘R | Review changes |
| Double Shift, ⇧⌘O or ⌘P | Search files by path |
| ⌘E | Recent files |
| ⌘F / ⇧⌘F | Find in the editor or across files |
| ⌘I | Show documentation at the caret or pin an open tooltip |
| ⌘B or ⌘-click | Go to definition |
| ⌥F7 | Find usages |
| ⌘L | Go to a line or line and column, such as `42:8` |
| ⌘⌥← / ⌘⌥→ | Navigate back or forward |
| ⇧⌘A | Find an action |
| ⌘N | Start a chat with the last-used agent when Agent Sessions is visible. Otherwise, enter a new file path. |
| ⌘S / ⌘W | Save all, close the current editor |
| ⌥F12 | Toggle the local shell |
| ⌥⇧Return | Choose an agent |
| ⌘\\ | Toggle the code and agent split |
| ⌘K | Toggle the Commit tool window |
| ⌘9 | Toggle Git Log |
| ⇧⌘K | Review the push confirmation |
| ⌃. or right-click in the editor | Git actions for the current file or selected lines |
| ⌃Return | Add a data source while Database is open |
| ⌘Return | Commit checked files from the message field or run the SQL console |

The eight central tools follow toolbar order. Hover for names and shortcuts. Change the numbered keys and alternate bindings separately in **Settings → Shortcuts**. Mouse buttons 4 and 5 also navigate back and forward.

Use arrows and Return in the Project tree and search results. Left collapses a folder or selects the parent. Right expands a folder or selects its first child. In a diff, scroll with the arrow keys, Page Up, Page Down, Home and End. Escape returns from the diff.

Use Tab and Shift-Tab within Settings, then Return or Space to activate a focused button. Adjust focused color sliders with the arrow keys. Use F6 to leave the editor or terminal, where Tab stays available for indentation and completion.

## Layout and settings

Use **⇧⌘M** or **View → Maximize or Restore Pane** to fill the workspace with the focused pane. Use the same shortcut or the restore icon in the toolbar to return to the previous layout. The shortcut is editable under **Settings → Shortcuts**.

When the resize cursor appears, drag the gap between panels. Double-click the divider to restore its default. Relay saves pane dimensions per project, including SQL results, Git sections and the agent split. When space gets tight, the agent moves below the file or diff.

Open **Settings** with **⌘,** or the gear in the toolbar. Search by option, command or color name. **⌘Return** saves your preferences across projects. Cancel, Escape or **⌘W** discards the preview and leaves the editor open.

- **General** controls the startup shell, Double Shift and reduced motion. The shell opens on demand by default.
- **Appearance** offers Graphite, Dusk, Grove and Paper. Switch the code font between JetBrains Mono (default), Menlo and Monaco above the live preview. Relay uses installed fonts. The File icons section previews the custom glyphs and their shared colors. Choosing a preset clears custom colors in the draft. Select a color to edit its hex value or move the hue, saturation and lightness sliders. The code preview reflects changes as you edit. Click a suggested hue to apply it or Reset to restore that color. Terminal settings cover the foreground, background and 16 ANSI colors. Programs can still request explicit RGB or extended terminal colors.
- **Languages** lets you switch language servers on or off across projects. JavaScript and TypeScript share one switch. Saving updates open files immediately and keeps syntax highlighting on.
- **Shortcuts** lets you select a command and press a new combination. Delete clears the binding and Escape stops recording. **New file** and **New session** can share a shortcut that follows the sidebar, or use separate shortcuts that work anywhere. The SQL and commit actions can also share a shortcut. Relay flags other duplicates and reserves common text editing combinations. Use the undo icon for a single binding or **Reset all** for the default keymap.

## Editing and language services

Images, SVGs and Markdown open in preview. Choose **Raw** to edit SVG or Markdown and **Preview** to see your changes. Find and Go to Line switch to source. Raster images are preview-only and show the first frame. Relay displays transparency over a checkerboard. SVG previews support embedded images and skip external file references.

Tree-sitter highlights code in the editor and Git diffs even when a language server is unavailable. Relay starts each server when you open a matching file.

| Language | Server | Setup on macOS |
| --- | --- | --- |
| JavaScript, TypeScript, JSX, TSX | Bundled TypeScript language server | Node.js 20 or newer and the project's packages |
| Rust | rust-analyzer | `rustup component add rust-analyzer` |
| Python | Pyright | `brew install pyright` |
| Java | Eclipse JDT LS | `brew install jdtls` |

Hover over a symbol or press **⌘I** to see its signature and documentation, including JSDoc, Rust doc comments, Python docstrings and Javadoc. While pinned, scroll with the arrow or page keys and dismiss with Escape or **⌘I**. Use **⌘-click** or **⌘B** for the definition and **⌥F7** for usages. Project files reveal their location automatically. Dependency and generated folders such as `node_modules` stay collapsed until you use the target icon. JavaScript and TypeScript also have automatic completions and inline diagnostics.

Relay saves each file about a second after you stop typing, or immediately when the editor loses focus or you switch apps. Press **⌘S** to save all files immediately. Relay also saves changed buffers before creating a session, switching projects, closing an editor, or quitting normally. It reloads clean files after external edits. If the file changed on disk while your buffer was dirty, Relay offers to copy your draft or reload the file. The editor accepts UTF-8 files up to 5 MB. File search respects ignore rules and indexes up to 100,000 files. Content search returns up to 100 matching lines and skips files over 2 MB.

## Session history

Relay reads the current folder's entries from the Codex local thread index and Claude Code project logs. Titles, pins, and archives you set in Relay live under `~/Library/Application Support/Relay`. They do not modify those providers' records. Sessions stay alive while you navigate. Closing Relay or changing projects ends the running terminals. Sessions that the CLI has recorded can be reopened through its resume command. Empty sessions may disappear.

Relay prefers the Codex CLI bundled with ChatGPT on macOS and falls back to `codex`. Claude Code runs through `claude`. Override the executable paths with `RELAY_CODEX` or `RELAY_CLAUDE`. The app uses your CLI permissions and sign-in state. The Codex index format is version-dependent. Relay associates newly created Codex threads by project and creation time, so simultaneous starts in the same folder can be ambiguous.

## Git

Click the branch name in the toolbar and type to search branches, tags and actions. **Local** starts collapsed. Search includes its branches. Use ↑ and ↓ to select a row and ← and → to move between **Update**, **Push** and **Fetch**. Press → or Return on a branch to open its menu, then ← or Escape to go back. **Compare** opens the Git log with commits unique to either side. **Show Diff with Working Tree** lists tracked files that differ from the selected ref. Worktrees open at a detached revision and require an absolute path. Branch deletion uses Git’s merged-branch check.

Select a file in **Commit** to review its working copy. The layout button switches between split and unified views. Use the arrows to move between differences and the paired chevrons to expand or collapse unchanged lines. Click a wavy divider to reveal hidden lines. Each revision uses the editor’s syntax highlighter. Open the source file with the arrow button to edit it or use language-server navigation.

Checkboxes select whole files. The plus or minus control on hover stages or unstages a file separately. Relay uses Git’s path-limited commit to preserve other staged files. Resolve partially staged files first. The rollback button discards both staged and unstaged changes in the displayed tracked file after confirmation. The terminal is available for conflicts and interactive authentication.

**Git Log** shows branches, tags, the commit graph and changed files. Select a commit and click a filename for its comparison with the first parent. Right-click a branch or commit for additional actions. Text and hash searches filter the loaded results. Use **Load Older Commits** to extend the first 500. File and selection history use Git's committed line numbers, which can differ from an edited buffer. **Console** displays Git output and selected-line blame. Relay uses the installed Git executable, identity, hooks, and upstream configuration.

## Database

Press **⌘8** or click the cylinder in the toolbar, then click **+** in Data. Data sources are saved per project. Removing a connection leaves the underlying data in place.

### PostgreSQL

Requires `psql` with CSV support. Set the host, port, user, database and SSL mode. Passwords entered in the form last for this Relay session. Leave the password blank for libpq authentication such as `~/.pgpass`. Test the connection before saving. Expand a schema, click a table to preview 200 rows, or click the **Columns** icon at the end of its row to inspect the definition. Refresh the tree after DDL.

Run one SQL statement at a time. Each run starts a separate psql process with a 30-second statement timeout. Use a read-only database role to enforce access restrictions. The UI starts with PostgreSQL's read-only transaction default, which SQL can override. The grid displays at most 500 rows after the command finishes. Use LIMIT for large results. SQL is passed as a command argument, so keep secrets out of queries.

### S3 and compatible storage

Requires AWS CLI v2. Enter a bucket, region, optional prefix (include the trailing slash for folders), and an AWS profile configured locally. Leave the endpoint blank for AWS or set your provider's endpoint URL. The default CLI credential chain applies when the profile is blank. Open the bucket to browse folders. Use the folder tree or the up arrow to change prefixes. Click the copy icon for an S3 URI or the object row to download it to a new file. The upload button sends a single file to the current prefix after confirmation. An upload can replace an object of the same name. The browser requests 500 keys at a time.

### SQLite

Open Data with **⌘8**. Open an existing SQLite file or create one. Click a table or view to preview 200 rows. Run one SQL statement at a time. Connections start read-only. Click **Read-only** to explicitly enable writes. Successful writes commit immediately. A result grid shows at most 500 rows, with 2,048 characters per text cell. Click a row to copy its displayed cells as tab-separated text. Disconnecting leaves the database file in place.

## Development

See the [source guide](ARCHITECTURE.md) for panel ownership and instructions on adding actions or languages. `make check` enforces a maximum of 250 lines per Rust file, including tests and comments.

Use a recent stable Rust compiler, Xcode with the Metal toolchain, Node.js 20+, and npm. The reference typeface is JetBrains Mono. Run the following in this directory.

```sh
make build
make check
cargo clippy --locked --all-targets -- -D warnings
make build PROFILE=release
```

The Makefile packages the editor, app icon, TypeScript, and language server into an ad hoc signed macOS app. The CLI programs, Node, and fonts are external. To open a particular directory from a shell, run `dist/Relay.app/Contents/MacOS/Relay "/path/to/project"`. The main app uses native GPUI views and a PTY with a VT100 screen model. It has no WebView or hosted chat service.


The default suite uses disposable Git repositories and exercises the linked macOS reopen delegate. Run `sh tests/postgres.sh` for the private Unix-socket PostgreSQL test and `python3 tests/s3.py` for the AWS CLI round trip against a loopback test server. Both integration tests are opt-in. The PostgreSQL test requires server binaries including initdb and pg_ctl.
