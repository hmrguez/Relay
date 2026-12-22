# Review and commit changes

[Relay](../README.md) · [Workspace](workspace.md) · [Shortcuts](shortcuts.md) · [Data tools](data.md)

## Read the diff

Press **⌘4** or **⇧⌘R**. Relay opens the Commit panel and shows the first changed file. Select a file to compare the working copy with `HEAD`. The count beside **Commit** includes tracked and untracked changes, even when some files are below the fold. Drag the divider above the message editor to resize it. Double-click to restore automatic sizing.

![Relay comparing two revisions of the sample departure board, with three files checked for commit](screenshots/review.png)

- Narrow panes open in unified view. The layout button switches between split and unified views and keeps your choice as you resize the pane. A ↔ in the revision bar means you can scroll horizontally. Both revisions use the editor's syntax highlighting.
- In both layouts, a stronger background marks removed and added words within edited lines. Entirely added or removed lines keep their usual line shading.
- Move between differences with the toolbar arrows. Click a wavy divider to reveal hidden lines, or use the paired chevrons to expand or collapse all unchanged lines.
- Scroll with the arrow keys, Page Up, Page Down, Home, and End. Escape returns from the diff.
- Use the open-file arrow to edit the source or jump to a definition.

## Review GitHub pull requests

Install [GitHub CLI](https://cli.github.com/) and run `gh auth login` for github.com. Open **Git → Pull Requests** (⇧⌘P). Relay uses the current project’s GitHub repository. The refresh button reloads the list or the open review on demand.

- Choose **All**, **Mine**, **Assigned**, or **Requested**. Filter loaded results by title, author, branch or number. Use ↑ and ↓ and press Return to open a PR.
- A chip such as **1 / 4** marks a PR’s position in a stack, starting with the PR closest to the base branch. Use the chevrons beside the chip to review the previous or next PR. GitHub stacks work across filters. Relay also recognizes unambiguous branch chains among loaded PRs.
- Use **J** and **K** to move between differences, including across files. Use **[** and **]** to switch files. Check off viewed files locally for this review. Escape returns to the list.
- Open **Discussion** for the description, reviews, comments and inline threads. Relay renders Markdown in a read-only preview. Select text to copy it, or use the copy button on a code block. Click a thread’s location to jump to the line or click a comment icon in the diff to read its thread. Outdated comments remain available in Discussion.

Click a changed line number or the **+** that appears beside it on hover to open a floating comment box. **Done**, **⌘Return**, Escape, and clicking outside all keep your draft locally. **Discard** removes it.

Filled speech bubbles appear beside the line numbers. Click an amber bubble to edit a pending comment or a link-colored bubble to read a thread and reply without leaving the diff. **Post reply** sends the reply immediately.

Choose **Review & submit…** from the comment box or **Review…** from the file list to check pending comments and add a summary. For someone else’s PR, select **Comment**, **Approve**, or **Request changes**. Only **Submit review** sends the summary and pending comments to GitHub.

Drafts and viewed checkmarks are local to the current project session. Switching projects or quitting Relay clears them. If a push changes the head, Relay blocks submission of old line comments until you remove them and review the new diff.

Relay compares the merge base with the PR head, using local Git objects when available. It reads missing file contents through `gh` without switching branches or touching local edits.

## Choose what goes into a commit

| Control | Effect |
| --- | --- |
| Checkbox | Selects the whole file for this commit |
| Plus or minus on hover | Stages or unstages the file in Git |
| Rollback | After confirmation, discards staged and unstaged edits to the displayed tracked file |

For example, if you staged a configuration file earlier and now want to commit only a bug fix, check just the files for the fix. Relay uses `git commit --only` to leave the unrelated file staged. If a selected file has both staged and unstaged changes, resolve the partial staging first. Use the terminal for a hunk-by-hunk commit.

Enter a message and press **⌘Return** in the message field. Press **⇧⌘K** to review the push confirmation. Relay uses your installed Git, identity, hooks, and upstream configuration. Use **⌘7** for conflicts or interactive authentication.

## Explore history

Click the commit timeline icon (two connected dots beside three lines) or press **⌘6** to open **Git Log**. Select a commit, then a filename to compare it with its first parent. Right-click a branch or commit for additional actions. Text and hash searches filter loaded results. Use **Load Older Commits** to go beyond the first 500.

For a file or selection, right-click in the editor or press **⌃.**. History uses committed line numbers, which can differ from the current buffer. **Console** shows Git output and selected-line blame.

## Switch or compare branches

Click the fork icon beside the branch name in the toolbar. Type to filter branches, tags, and actions, including entries in the collapsed **Local** section.

- Use ↑ and ↓ to select a row. Use ← and → to move between **Update**, **Push**, and **Fetch**.
- Press → or Return on a branch to open its menu. Press ← or Escape to go back.
- When creating or renaming a branch, enter the name and press Return to apply it immediately. **Checkout** also switches directly to a local branch or starts tracking a remote branch. Detached checkouts still ask for confirmation.
- **Compare** shows commits unique to either side. **Show Diff with Working Tree** lists tracked files that differ from the selected ref.

Pull uses fast-forward only. Worktrees require an absolute path and open at a detached revision. Local branch deletion uses Git's merged-branch check.
