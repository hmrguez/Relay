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

## Review by group

Review groups are off by default. Turn on **Settings → Review Groups → Enable review groups** and save. Choose **Groups** above the Commit change list or between **Files** and **Discussion** on a pull request. Files opens first. Relay remembers your choice separately for each project and each kind of review. Group analysis starts when you choose Groups or reopen a remembered Groups view.

You can also select **Groups** in a Git log entry or **Review comparison in Groups** in the branch comparison file picker. A commit compares with its first parent, or an empty tree for the initial commit. The branch option compares a pinned commit with saved, tracked working files. **Refresh** resolves the branch again. The close icon beside Refresh closes this separate queue.

- **J** and **K** or the difference arrows step through groups. **Return** opens the selected group. Use the same keys to move through its edits. Navigation stops at each end. **Escape** returns to the overview, then to Files.
- Select a changed line to follow its edit in the sidebar. The gutter marks the selected range. **−L** identifies a line on the old side. PR line numbers still open the comment box.
- A group shows its edit count or the line number of a single edit. Amber marks higher-priority changes. Hover a row for the full path and reason. Use the magnifying glass to search by symbol, path or reason.
- In the footer, the file count shows how many files you’ve opened. Click it to list edits in the current file in source order. The branch icon takes you to related edits such as a changed caller, a JSX prop or a matching cache tag. Once the outline is ready, the list icon in the Files diff also opens the current file’s edits.
- Check an edit explicitly and click again to undo. Click the checked count in the footer to list remaining work. Opening a group never checks it. These session checks are independent of staging, commit selection, PR Viewed, comments and approval.
- Local review compares saved files with a fixed HEAD. When files change, use **Refresh** to replace the outline. Relay conservatively reopens changed files and affected checks. Switching projects, changing analysis rules or loading a different PR revision resets the relevant queue.

TypeScript and TSX rules use syntax and explicit imports in the comparison to connect changed declarations and calls. Next.js and React hints flag likely routes, boundaries, mutations, effects and failure paths. These are inspection prompts. Dynamic imports, missing configuration, indirect calls and ambiguous bindings may remain unresolved. Other languages keep their line edits. **Unconnected changes** collects edits without a verified flow. Binary, unavailable and over-limit files have explicit entries.

### Compare a refactor

When a selected edit has a likely origin, choose **Origin** in the diff header. Relay displays the two blocks with their original line numbers. Hover either filename for its path and the match details. Click a filename to jump to its edit when available, or use the back arrow to resume the diff. Use the real PR diff to add a comment.

The matcher considers declarations, statement runs and JSX in changed TypeScript and TSX files. Shared token sequences can suggest a move even when the code changed. An intact source can suggest a copy. Check the surrounding calls, bindings, hooks and runtime boundaries. A match does not establish equivalent behavior. Ambiguous destinations remain expanded. Matching and repeated-edit detection have a separate 4 MB combined source limit for retained syntax trees. Larger reviews keep the remaining edits in the queue.

### Review repetitions

**Settings → Review Groups → Automatically compress repetitions** is off by default. When enabled, it initially collapses only verified horizontal spacing changes in simple declarations. You can independently enable receiver changes and forwarded props. Receiver matching requires a matching constructor change, method and arguments. Prop matching checks simple wrappers between resolved callers and consumers. Reordered arguments, parameters, object keys and JSX attributes stay expanded. Choose a minimum of three or more matching sites per group.

Each collapsed set has one example. Hover the **+** count to preview the affected sites and click it to expand the set. Star an edit to keep it visible when collapsing the set again. The expand-all icon restores every stop. Search, file lists, unchecked edits and the source diff always include the individual edits. Checking the example checks just that edit.

Open **Settings → Review Groups** to adjust the rules, navigation, check retention and file or source size limits. Turn off **Enable review groups** and save to hide all Groups views, discard their queues and skip group analysis for future reviews. Local changes, pull requests, history and branch comparisons have separate switches. The analysis runs locally without executing project code. PRs may require GitHub reads for changed files, package manifests and TypeScript configuration at the two revisions.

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

For example, if you staged a configuration file earlier and now want to commit only a bug fix, check just the files for the fix. Relay verifies checked files and commits them through a temporary index, leaving unrelated files staged. If a checked file changes, review it and select it again. If a selected file has both staged and unstaged changes, resolve the partial staging first. Use the terminal for a hunk-by-hunk commit.

Enter a message and press **⌘Return** in the message field. Press **⇧⌘K** to review the push confirmation. Relay uses your installed Git, identity, hooks, and upstream configuration. Use **⌘7** for conflicts or interactive authentication.

If **Commit and Push** creates a local commit but the push fails, the Git console shows the error. After resolving it, choose **Retry Push** to push without committing again. Relay checks that the branch and commit still match before retrying.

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
