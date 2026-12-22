# Review and commit changes

[Relay](../README.md) · [Workspace](workspace.md) · [Shortcuts](shortcuts.md) · [Data tools](data.md)

## Read the diff

Press **⌘4** or **⇧⌘R**. Relay opens the Commit panel and shows the first changed file. Select a file to compare the working copy with `HEAD`. The count beside **Commit** includes tracked and untracked changes, even when some files are below the fold. Drag the divider above the message editor to resize it. Double-click to restore automatic sizing.

![Relay comparing two revisions of the sample departure board, with three files checked for commit](screenshots/review.png)

- Narrow panes open in unified view. The layout button switches between split and unified views and keeps your choice as you resize the pane. A ↔ in the revision bar means you can scroll horizontally. Both revisions use the editor's syntax highlighting.
- Use **Next Difference** and **Previous Difference** in the toolbar to move between edits in the current file.
- Click a wavy divider to read the lines between edits. Use the paired chevrons to expand or collapse all unchanged lines.
- Scroll with the arrow keys, Page Up, Page Down, Home, and End. Escape returns from the diff.
- Use the open-file arrow to edit the source or jump to a definition.

## Choose what goes into a commit

Use the checkbox to include a file in this commit. The plus and minus controls change what Git has staged.

| Control | Effect |
| --- | --- |
| Checkbox | Selects the whole file for this commit |
| Plus or minus on hover | Stages or unstages the file in Git |
| Rollback | After confirmation, discards staged and unstaged edits to the displayed tracked file |

For example, if you staged a configuration file earlier and now want to commit only a bug fix, check just the files for the fix. Relay uses `git commit --only` to leave the unrelated file staged. If a selected file has both staged and unstaged changes, resolve the partial staging first. Use the terminal for a hunk-by-hunk commit.

Enter a message and press **⌘Return** in the message field. Press **⇧⌘K** to review the push confirmation. Relay uses your installed Git, identity, hooks, and upstream configuration. Use **⌘7** for conflicts or interactive authentication.

## Explore history

Click the commit timeline icon (two connected dots beside three lines) or press **⌘6** to open **Git Log**. Select a commit, then a filename to compare it with its first parent. Right-click a branch or commit for additional actions. Text and hash searches filter loaded results. Use **Load Older Commits** to go beyond the first 500.

To see the history of a particular function, select its lines in the editor and press **⌃.** or right-click. History uses committed line numbers, which can differ from the current buffer. **Console** shows Git output and selected-line blame.

## Switch or compare branches

Click the fork icon beside the branch name in the toolbar. Type to filter branches, tags, and actions, including entries in the collapsed **Local** section.

- Use ↑ and ↓ to select a row. Use ← and → to move between **Update**, **Push**, and **Fetch**.
- Press → or Return on a branch to open its menu. Press ← or Escape to go back.
- When creating or renaming a branch, enter the name and press Return to apply it immediately. **Checkout** also switches directly to a local branch or starts tracking a remote branch. Detached checkouts still ask for confirmation.
- **Compare** shows commits unique to either side. **Show Diff with Working Tree** lists tracked files that differ from the selected ref.

Pull uses fast-forward only. Worktrees require an absolute path and open at a detached revision. Local branch deletion uses Git's merged-branch check.
