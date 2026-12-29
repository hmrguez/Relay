# Workspace and sessions

[Relay](../README.md) · [Shortcuts](shortcuts.md) · [Git](git.md) · [Data tools](data.md)

## Open a project

Press **⌘O** and select a folder. Relay remembers the last project and reopens its most recent file if it still exists. Otherwise, the workspace offers **New session**, **Review changes**, **Go to file**, and **Open project**. If the window stays on “Opening…” while macOS asks for folder access, select the folder again with **⌘O**.

To open a folder from your shell, run this from the Relay checkout after [building](../README.md#build-and-run).

```sh
dist/Relay.app/Contents/MacOS/Relay "/path/to/project"
```

## Terminal links

Click an HTTP or HTTPS address in a shell, run output, or live agent terminal to open it in your default browser. Hover over the address to underline it. Drag across it to select text for copying.

## Run configurations

Open the **Run** dropdown in the toolbar or press **⌥⌘R**. Search by name or command. Select a row to make it the default, or click its play button to run it immediately. With the keyboard, use Return to select and **⌘Return** to run.

- **Package scripts** come from the project root’s `package.json`. Relay checks `packageManager`, then lockfiles, and defaults to npm. Use the copy icon to customize a script without changing the manifest.
- **New configuration** saves a name and a shell command, such as `PORT=4000 npm run dev`. The working directory defaults to the project root and accepts relative or absolute paths. Choose **Save** or **Save & Run**. Use the pencil to edit or delete a saved configuration.

For package scripts and saved commands in shells such as zsh and Bash, Relay checks the working directory up to the project root for Node.js settings. If it finds an `.nvmrc` and nvm is installed, Relay runs `nvm use` first. If nvm can’t select that version, the run stops and the terminal shows the error.

If `package.json` pins npm, pnpm, or Yarn with `packageManager` (for example, `"pnpm@9.15.0"`), Relay uses Corepack for that manager when available. This also works for direct calls such as `PORT=4000 pnpm run dev` in saved commands. Relay leaves global shims unchanged. Without nvm or Corepack, Relay uses the tools on your path.

To **assign a shortcut**, click the keyboard icon beside a configuration or package script, press a combination such as **⌃⌘R**, then choose **Save changes**. The shortcut appears in the dropdown. Click it to record a replacement, or press Delete while recording to clear it. Escape cancels recording.

Relay stores commands, run shortcuts, and the last selection locally per project. Keep secrets out of saved commands. Opening a project never starts a configuration.

Press **⌘R** to run the selection, or use a configuration’s shortcut to select and run it directly. Relay saves your edits first. Each configuration gets its own terminal tab, so a server can keep running while you test. Running an active configuration shows its output. Running it after it exits reuses the same tab.

Press **⌘.** to stop the selected run and keep its output. If it’s still running, press again to force it to stop. Hiding the terminal with **⌘7** leaves runs active. Closing a run tab stops its process.

### Run tests

Choose **Run → New configuration…**. Set **Working directory** to the folder containing your package or Cypress configuration. Leave it blank for the project root. Choose a preset to fill in the name and command.

| Preset | What it runs |
| --- | --- |
| Yarn test | Your package’s `yarn test` script |
| Jest | The local Jest suite |
| Cypress run | Cypress tests in headless mode |
| Cypress open | The interactive Cypress app |

Install the tools in your project first. You can edit the command to add flags such as `--watch`. Choose **Save & Run**, then use **⌘R** to rerun the suite and **⌘.** to stop it.

**Env file** is optional. Browse or type an absolute path or a path relative to the working directory. Relay saves the path locally and reads the file again before each run.

- For a `.env` file, put one literal `KEY=value` per line. Quote values containing `#`. Relay passes the keys unchanged to the process. Use [Cypress environment variables](https://docs.cypress.io/app/guides/environment-variables) such as `CYPRESS_BASE_URL=http://localhost:3000` for Cypress settings.
- For a separate Cypress JSON file, Relay prefixes each top-level key with `CYPRESS_`. For example, `{"host":"staging"}` sets `CYPRESS_host=staging`. If you already use the standard `cypress.env.json` in your Cypress project, leave **Env file** blank and Cypress will load it.

### Read test results

Relay opens **Tests** in the run tab for Jest and headless Cypress, including simple package scripts that invoke them directly. **Cypress open**, other test runners, compound shell commands and commands with explicit reporter flags keep their own output.

Click **Failed**, **Passed** or **Skipped** to filter the list. **All** restores the full list. Expand a file to see individual tests and durations. Select a test to see its assertion and stack trace, then click the source path to jump to the reported line. Choose **Output** to use the terminal without interrupting the run.

**Settings → Terminal → Test results panel** is on by default. Turn it off and save to show terminal output in all tabs. New runs will use the original command without Relay’s reporter. After turning it back on, rerun any tests started in terminal-only mode to collect results.

After a failure, **Rerun failed** filters Jest by test names and files. **Rerun failed specs** runs the affected Cypress spec files, including passing tests in those files. **⌘R** always starts the saved command again once the current run exits.

## Connect an agent

In **Settings → Sessions → Enabled agents**, choose **Both** (the default), **Codex**, or **Claude Code**. This applies to every project. With one agent enabled, **New session** and **⌥⇧Return** start that agent directly. **⌘5** also skips the picker when opening a split without a session.

Relay hides the other agent’s history, shortcuts, and notifications. Its running terminals stay alive. Re-enable the agent to see its conversations again, including pins and archived sessions.

Use the same CLI you would run from a terminal. Each agent handles its own sign-in, project trust, and command permissions.

| Agent | How Relay finds the executable | Path override |
| --- | --- | --- |
| Codex | The CLI inside ChatGPT for macOS, then `codex` on your path | `RELAY_CODEX` |
| Claude Code | `claude` on your path | `RELAY_CLAUDE` |

If a CLI works in Terminal but Relay cannot find it, launch the executable directly with the path override. Pass a path to the executable, without flags.

```sh
RELAY_CODEX="$(command -v codex)" dist/Relay.app/Contents/MacOS/Relay "/path/to/project"
```

1. Open a file with **⌘P**. Press **⌥⇧Return** and choose an agent if prompted. The terminal starts in the project folder.
2. Press **⌘5** to see the file and session together. Use the paperclip in the session header to attach the current file. In the source editor, Relay also includes the line number. Check the prompt before pressing Return.
3. Use **⌘1** to switch sessions, **⌘7** for a local shell, or **⌘4** to [review the working tree](git.md).

If the CLI fails to start, fix the reported problem and choose **Retry**. If the terminal starts and then exits, choose **Reopen** in the session. Relay adds a session to history once the agent records it.

### Read replies as Markdown

With **Settings → Sessions → Markdown in agent terminals** enabled, Claude Code opens with a multiline composer. Press **Return** to send and **Shift-Return** to add a line. Each open Claude session keeps its own draft in memory. Relay turns off CLI prompt suggestions for Claude processes launched in Markdown mode so predictions cannot be mistaken for an existing draft. Your saved Claude settings stay unchanged.

Click **+** to choose files, drag files onto the composer, or paste a screenshot or files copied in Finder with **⌘V**. Click a file chip to remove it. Relay sends local `@` file references with your prompt. Pasted images use temporary files that Relay keeps available until you leave the project or quit. Claude may ask to read files outside the project.

The strip above the prompt shows live activity. Click it for the running terminal, including tool output. **Stop** or **Escape** interrupts the current turn. When **Review request** appears, click it to inspect and answer Claude’s own permission prompt or question. If the strip says **Check terminal**, open it to handle startup, sign-in or a pending terminal draft. Relay only sends to a recognized empty Claude prompt.

The ring beside the model shows the percentage of Claude’s current session limit used. Hover to see how much is left and weekly usage when available. A dash means Claude hasn’t reported a session limit. While the composer is visible and idle in the active window, Relay checks `/usage` in a separate Claude process every five minutes and after a turn finishes, with at least 30 seconds between automatic checks.

The model button shows the session’s selected model, or **Model** until Relay can identify it. While idle, click the model name or usage ring to open Claude’s interactive menu without resizing a split or losing your draft. Typing `/model` or `/usage` also works. Use the arrow keys to navigate, **Return** to select, or **Escape** to cancel.

Click the terminal icon in the header for the full CLI or the book to return to Markdown. Codex keeps its terminal below the conversation and expands it for requests, errors, short panes or missing replies.

Drag across blocks or messages and press **⌘C** to copy the selected Markdown. Relay separates messages with a blank line. To copy a whole saved message, hover over it and click the copy icon below it.

While Codex or Claude Code is replying, Relay previews the text it can identify in the live terminal. The preview updates in chunks as the CLI draws them. You can select text in this preview. When the CLI saves the reply, Relay replaces the preview with the original Markdown and shows the copy button on hover. If Relay can't identify a reply, it waits for the log.

The conversation shows up to 200 recent messages from the last 8 MiB of the local session log. Images and HTML appear as text. Use the full terminal for older history or CLI features the conversation omits.

Sessions keep running as you navigate. They share the same files, branch, and Git index. To work on independent changes, use separate checkouts or worktrees. Switching projects or quitting Relay ends the running terminals.

## Follow a turn

The Sessions list and session header show the latest status reported by Codex or Claude Code. Hover over the row for the status in words.

| Indicator | Meaning |
| --- | --- |
| Spinning arc | The agent is working, including thinking and using tools. Reduce Motion keeps the arc still. |
| Amber dot | The agent is waiting for input. |
| Green dot | The agent finished its turn and you haven’t seen the result yet. |
| Red dot | The agent reported an error. |

If a turn finishes or reports an error while you’re away from its latest output, Relay plays a short chime and marks the Sessions toolbar button with a purple dot. You’ll hear the chime even if another result is already unread. To keep just the dot, turn off **Settings → Sessions → Completion sound**.

When the latest output is visible in the active window, including in a split pane, the green dot disappears. A red dot becomes a red ring once you’ve seen the error. Relay saves the last result and its read state per project.

Live status requires a CLI that sends [program status reports](https://www.superlogical.com/rex/docs/build/program-status) to a terminal opened in Relay. Sessions running elsewhere and older CLIs may have no indicator. Relay only records an explicit finish or error. Stopping a session or reaching an idle prompt alone does not count as finishing.

## Organize sessions in folders

In **Sessions → Recent**, click the folder with a plus sign, enter a name, and press **Return**. Drag chats onto the folder or right-click a chat and choose **Move to folder…**. You can also create a folder from that menu. Each chat can belong to one folder or stay ungrouped.

Click a folder to collapse or expand it. Pinned chats appear first within their folder. **Search Sessions** accepts folder names and finds chats even when the folder is collapsed. Archived chats keep their folder and appear under **Archived**.

Right-click a chat and choose **Remove from folder** to ungroup it. Right-click a folder to rename or remove it. Removing a folder keeps all its chats. Relay saves folders per project, without creating directories or changing the agent’s history.

## Find an earlier conversation

Right-click a session to rename, pin, archive, or stop it. A green icon indicates a running process. Use **Archived** to find conversations you archived in Relay.

Opening a terminal leaves the session list unchanged. A new conversation appears in the list and search when Relay finds your first message in the Codex thread index or Claude Code project log for the current folder.

Relay saves each project's session list under `~/Library/Application Support/Relay` and restores it after restarts and updates. It keeps IDs, titles (which may include the first line of your prompt), timestamps, agent names, and paths to local logs. A missing or incomplete scan leaves previously listed sessions in place.

Relay reads messages from the original logs and resumes recorded sessions through the corresponding CLI. If you delete a conversation in the CLI, its title may remain in Relay even though the CLI can no longer resume it. The Codex index format can change between CLI versions. For new Codex sessions, Relay requests the thread ID in the terminal title and matches it to a unique index entry. If the CLI omits the ID or the match is ambiguous, opening the history entry may start a separate terminal.

Relay stores preferences, recent paths, layout, connection details, and session labels under `~/Library/Application Support/Relay`. Renaming or archiving a session in Relay leaves the provider's records intact.

## Edit and preview files

- **⌘2** shows the project tree. Use **⌘P** for a path, **⌘E** for recent files, sessions, and tables, or **⇧⌘F** for text across the project.
- To browse Git metadata, enable **Settings → Project → Show .git folder**. [See the project tree with Git metadata visible](screenshots/icons.png). Relay keeps it hidden by default and excludes it from project search.
- Folder badges identify roles such as source code, tests, and dependencies. A folder with three dots is an unrecognized hidden folder. File symbols and folder badges each use one accent color. Adjust them under **Settings → Appearance → File icons**. Toggle **Settings → Project → File and folder icons** to hide or show tree icons.
- Markdown and SVG open in preview. Choose **Raw** to edit the source and **Preview** to check your changes. In a narrow editor, open **…** for **Edit source**, **Show preview**, and **Reveal in Project**. Find and Go to Line switch to source.
- Raster images show the first frame over a checkerboard where transparent. SVG previews support embedded images and skip external file references.

Relay saves about a second after you stop typing, when the editor loses focus, or when you switch apps. **⌘S** saves all files immediately. Relay also saves before starting a session, changing projects, closing an editor, or quitting normally.

If an agent changes a file with no unsaved edits, Relay reloads it. If you also have unsaved edits, choose **Save draft as…** to keep your version in a new file, or copy your draft before reloading. If the original is gone, you can recreate it or confirm **Discard draft and close…**. Retry the interrupted action after recovery.

The editor reads UTF-8 files up to 5 MB. File search respects ignore rules and indexes up to 100,000 files. Content search skips files over 2 MB and returns up to 100 matching lines.

## Write in Markdown

Drag across text to select it in the rendered preview, even across blocks. **⌘C** copies the original Markdown, including formatting and line breaks.

Click a paragraph, heading, or list item to edit it in place. Inline Markdown marks appear while you edit the block. **Raw** shows the entire source, and **Preview** returns to the document. Both views use the same file and autosave rules.

If a file starts with YAML front matter between two `---` lines or TOML front matter between two `+++` lines, click **Metadata** to edit the fields. Relay keeps the delimiters in the source.

- Type `/` at the start of an empty block and filter by name, such as `/todo` or `/code`. Use the arrows and Return to choose a block type.
- Press Return to start another block and Shift-Return for a line break. Return continues a list. Press it again on an empty item to leave the list.
- Hover beside a block and click **+** to add one below. Drag the six-dot handle to reorder blocks, or click it to change the type, duplicate, or delete.
- Select text in the active block for bold, italics, strikethrough, or inline code. **⌘B** and **⌘I** apply bold and italics while editing a block.
- Click a checkbox to complete or reopen a task. For nested lists and tables, use **Raw** for precise control over the Markdown.

## Set up code navigation

Tree-sitter highlights code in the editor and Git diffs independently of language servers. Opening a supported file starts the corresponding server on demand.

| Files | Server | Local setup |
| --- | --- | --- |
| JavaScript, TypeScript, JSX, TSX | Bundled TypeScript language server | Install Node.js 20+ and the project's dependencies |
| Rust | rust-analyzer | `rustup component add rust-analyzer` |
| Python | Pyright | `brew install pyright` |
| Java | Eclipse JDT LS | `brew install jdtls` |

Hover over a symbol or press **⌘I** for its signature and documentation. Pin an open tooltip with **⌘I**, scroll with the arrow or page keys, and dismiss with Escape. Use **⌘B** or **⌘-click** to jump to a definition, **⌥F7** to find usages, and **⌘⌥←** to go back.

Relay reveals project files automatically. For dependency or generated folders such as `node_modules`, click the target icon to reveal the current file. JavaScript and TypeScript also support automatic completions and inline diagnostics.

### JSX and TSX colors

In the Graphite preset, native elements such as `<button>` are gold and components such as `<Button>` are teal. Relay highlights a component in purple when its defining file starts with a `"use client"` directive. Customize all three colors under **Appearance → Syntax**.

The active editor checks definitions in the background using the TypeScript server. After a pause in typing, Relay checks new or changed imports. Saved changes to a component's directive appear within a few seconds. Unresolved imports, Git diffs, and editors with the server disabled keep the basic syntax colors.
