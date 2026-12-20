# Relay

A single-project macOS editor built in Rust with GPUI. Relay keeps the project tree, editor, agent sessions, terminal, and database console in one window.

## First session

1. Open `dist/Relay.app` and press **⌘O** to select a project. Relay remembers your last folder and recent files. If macOS holds the window at “Opening…”, use **⌘O** and select that folder again.
2. Open a file from the tree or press **⇧⌘O** and type part of a path.
3. Press **⌥⇧Return** and select Codex or Claude Code. The terminal starts in the project directory with your existing CLI configuration. Complete any sign-in or trust prompt there.
4. Press **⌘\\** to put the last editor and session side by side. Use the **+** button in the session header to paste the current file path and line into the prompt. Review it before pressing Return.
5. Press **⌘2** to switch sessions. Right-click a session to rename, pin, archive, or stop its terminal. The sliders show archived sessions. Green icons indicate a running process.
6. **Review Code** opens the Commit tool window and the first changed file. Click another file to compare it with HEAD, including untracked files. Changes belong to the shared working directory. Every running session uses the same checkout.

## Keyboard navigation

| Shortcut | Action |
| --- | --- |
| ⌘1 / ⌘2 | Toggle Project or Agent Sessions |
| Double Shift, ⇧⌘O or ⌘P | Search files by path |
| ⌘E | Recent files |
| ⌘F / ⇧⌘F | Find in the editor or across files |
| ⌘B or ⌘-click | Go to definition |
| ⌥F7 | Find usages |
| ⌘L | Go to a line or line and column, such as `42:8` |
| ⌘⌥← / ⌘⌥→ | Navigate back or forward |
| ⇧⌘A | Find an action |
| ⌘N / ⌘S / ⌘W | Create a file, save all, close the current editor |
| ⌥F12 | Toggle the local shell |
| ⌥⇧Return | Choose an agent |
| ⌘\\ | Toggle the code and agent split |
| ⌘K | Toggle the Commit tool window |
| ⌘9 | Toggle Git Log |
| ⇧⌘K | Review the push confirmation |
| ⌃. or right-click in the editor | Git actions for the current file or selected lines |
| ⌃Return | Add a data source while Database is open |
| ⌘Return | Commit checked files from the message field or run the SQL console |

Use arrows and Return in the Project tree and search results. Escape returns focus to the editor. Drag the dividers to resize the sidebar and bottom terminal.

## Editing and language services

The editor uses Tree-sitter for coloring. The bundled TypeScript language server supplies completions, hover information, inline diagnostics, definitions, and references for JavaScript, TypeScript, JSX, and TSX. Install the project's own packages to resolve local imports. Relay needs Node.js 20 or newer on the Mac.

Save with **⌘S**. Relay also saves changed buffers before creating a session, switching projects, closing an editor, or quitting normally. It reloads clean files after external edits. If the file changed on disk while your buffer was dirty, Relay offers to copy your draft or reload the file. The editor accepts UTF-8 files up to 5 MB. File search respects ignore rules and indexes up to 100,000 files. Content search returns up to 100 matching lines and skips files over 2 MB.

## Session history

Relay reads the current folder's entries from the Codex local thread index and Claude Code project logs. Titles, pins, and archives you set in Relay live under `~/Library/Application Support/Relay`. They do not modify those providers' records. Sessions stay alive while you navigate. Closing Relay or changing projects ends the running terminals. Sessions that the CLI has recorded can be reopened through its resume command. Empty sessions may disappear.

Relay prefers the Codex CLI bundled with ChatGPT on macOS and falls back to `codex`. Claude Code runs through `claude`. Override the executable paths with `RELAY_CODEX` or `RELAY_CLAUDE`. The app uses your CLI permissions and sign-in state. The Codex index format is version-dependent. Relay associates newly created Codex threads by project and creation time, so simultaneous starts in the same folder can be ambiguous.

## Git

Select a file in **Commit** to review its working copy. Use the split or unified controls to change layout, the arrows to move between differences, and the eye to expand unchanged lines. Each revision uses the editor’s syntax highlighter. Open the source file with the arrow button to edit it or use language-server navigation.

Checkboxes select whole files. The plus or minus control on hover stages or unstages a file separately. Relay uses Git’s path-limited commit to preserve other staged files. Resolve partially staged files first. The rollback button discards both staged and unstaged changes in the displayed tracked file after confirmation. The terminal is available for conflicts and interactive authentication.

**Git Log** shows branches, tags, the commit graph and changed files. Select a commit and click a filename for its comparison with the first parent. Right-click a branch or commit for additional actions. Text and hash searches filter the loaded results. Use **Load Older Commits** to extend the first 500. File and selection history use Git's committed line numbers, which can differ from an edited buffer. **Console** displays Git output and selected-line blame. Relay uses the installed Git executable, identity, hooks, and upstream configuration.

## Database

Use the cylinder on the right, then **+**. Data sources are saved per project. Removing a connection leaves the underlying data in place.

### PostgreSQL

Requires `psql` with CSV support. Set the host, port, user, database and SSL mode. Passwords entered in the form last for this Relay session. Leave the password blank for libpq authentication such as `~/.pgpass`. Test the connection before saving. Expand a schema, click a table to preview 200 rows, or click **Columns** to inspect its definition. Refresh the tree after DDL.

Run one SQL statement at a time. Each run starts a separate psql process with a 30-second statement timeout. Use a read-only database role to enforce access restrictions. The UI starts with PostgreSQL's read-only transaction default, which SQL can override. The grid displays at most 500 rows after the command finishes. Use LIMIT for large results. SQL is passed as a command argument, so keep secrets out of queries.

### S3 and compatible storage

Requires AWS CLI v2. Enter a bucket, region, optional prefix (include the trailing slash for folders), and an AWS profile configured locally. Leave the endpoint blank for AWS or set your provider's endpoint URL. The default CLI credential chain applies when the profile is blank. Browse prefixes and click an object to download it to a new file. The upload button sends a single file to the current prefix after confirmation. An upload can replace an object of the same name. The browser requests 500 keys at a time.

### SQLite

Click the database cylinder on the right. Open an existing SQLite file or create one. Click a table or view to preview 200 rows. Run one SQL statement at a time. Connections start read-only. Click **Read-only** to explicitly enable writes. Successful writes commit immediately. A result grid shows at most 500 rows, with 2,048 characters per text cell. Click a row to copy its displayed cells as tab-separated text. Disconnecting leaves the database file in place.

## Development

Use a recent stable Rust compiler, Xcode with the Metal toolchain, Node.js 20+, and npm. The reference typeface is JetBrains Mono. Run the following in this directory.

```sh
make build
make check
cargo clippy --locked --all-targets -- -D warnings
make build PROFILE=release
```

The Makefile packages the editor, app icon, TypeScript, and language server into an ad hoc signed macOS app. The CLI programs, Node, and fonts are external. To open a particular directory from a shell, run `dist/Relay.app/Contents/MacOS/Relay "/path/to/project"`. The main app uses native GPUI views and a PTY with a VT100 screen model. It has no WebView or hosted chat service.


The default suite uses disposable Git repositories and exercises the linked macOS reopen delegate. Run `sh tests/postgres.sh` for the private Unix-socket PostgreSQL test and `python3 tests/s3.py` for the AWS CLI round trip against a loopback test server. Both integration tests are opt-in. The PostgreSQL test requires server binaries including initdb and pg_ctl.
