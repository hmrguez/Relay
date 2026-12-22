<p align="center">
  <img src="Relay.svg" width="88" alt="">
</p>
<h1 align="center">Relay</h1>
<p align="center">A native macOS IDE for working with coding agents and reviewing their changes.</p>
<p align="center">
  <a href="#build-and-run">Build and run</a> ·
  <a href="docs/workspace.md">User guide</a> ·
  <a href="docs/shortcuts.md">Keyboard shortcuts</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

![Relay showing Codex and Claude Code sessions beside a TypeScript file with documentation for the function under the cursor](docs/screenshots/workspace.png)

Run **Codex** or **Claude Code** in your project, keep the relevant file beside the conversation, and review the resulting Git diff before you commit. Relay uses your local CLI tools, sign-in state, and Git configuration. The editor, terminal, and data tools also work without an agent.

## Install and update

On Apple Silicon, download the ZIP from [GitHub Releases](https://github.com/hmrguez/Relay/releases/latest), expand it and move Relay.app to Applications. Starting with **0.4.1**, releases are signed with Developer ID and notarized by Apple. Older copies need this one manual replacement.

Choose **Relay → Check for Updates…** to review and install the latest stable version. Automatic updates are off by default. To check daily and download updates in the background, enable **Settings → General → Automatic updates** and save changes. Relay can install the download when you quit.

## Build and run

You'll need macOS, Xcode with the Metal toolchain, a recent stable Rust toolchain, Node.js 20 or later, and npm.

```sh
git clone https://github.com/hmrguez/Relay.git
cd Relay
make run
```

The first build installs the pinned TypeScript tools, compiles the Rust app, and opens `dist/Relay.app`. Use `make build` to build without launching. For an optimized build or help with prerequisites, see [building Relay](CONTRIBUTING.md#build-locally).

## Try a change

1. Press **⌘O** to open a local Git repository. Press **⌘P** to find a file.
2. Press **⌥⇧Return** to choose an [installed agent](docs/workspace.md#connect-an-agent). Press **⌘5** to split the editor and session. The **+** button inserts the current path and line into your prompt.
3. Ask the agent for a small change, or edit the file yourself. Relay autosaves after about a second of inactivity.
4. Press **⌘4** to [review the working tree](docs/git.md#read-the-diff) against `HEAD`. Check the files you want to commit, enter a message, and press **⌘Return** in the message field.

> [!IMPORTANT]
> All sessions in a project share one checkout. The diff includes your edits, changes from every agent, and untracked files.

## Inside Relay

| [Review changes](docs/git.md) | [Explore data](docs/data.md) |
| --- | --- |
| [![Split diff showing new handling for delays and cancellations](docs/screenshots/review.png)](docs/screenshots/review.png) | [![SQLite table browser showing departures in the sample project](docs/screenshots/sqlite.png)](docs/screenshots/sqlite.png) |
| Compare revisions, stage files, and browse branch history. | Query SQLite or PostgreSQL and browse S3-compatible storage. |

The screenshots use Waypoint, a sample transit project with fictional sessions and data.

## Documentation

- [Workspace and sessions](docs/workspace.md) covers CLI setup, history, file previews, language servers, and autosave.
- [Keyboard shortcuts and settings](docs/shortcuts.md) covers navigation, pane layout, themes, and custom bindings.
- [Git review](docs/git.md) covers [choosing files for a commit](docs/git.md#choose-what-goes-into-a-commit), staging, rollback, and branch operations.
- [Data tools](docs/data.md) covers connections, credentials, query limits, and writes.

## Development

Relay is built in Rust with GPUI. Start with the [contributing guide](CONTRIBUTING.md) and [source map](ARCHITECTURE.md). To report a bug or suggest a feature, [open an issue](https://github.com/hmrguez/Relay/issues/new/choose).
