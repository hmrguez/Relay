# Keyboard shortcuts and settings

[Relay](../README.md) · [Workspace](workspace.md) · [Git](git.md) · [Data tools](data.md)

These are the default bindings. Press **⇧⌘A** to find a command by name. Open **⌘,** to change its shortcut.

## Workspace

| Shortcut | Action |
| --- | --- |
| ⌘O | Open a project |
| ⌘1 / ⌘2 / ⌘3 | Agent Sessions, Project, Commit |
| ⌘4 / ⌘5 | Review changes, split editor and session |
| ⌘6 / ⌘7 / ⌘8 | Git Log, Terminal, Database |
| ⇧⌘M | Maximize or restore the focused pane |
| F6 / ⇧F6 | Focus the next or previous pane |
| Tab / ⇧Tab | Move between controls |
| ⌘N | When Sessions is visible, start a session with the only enabled agent or the last one used. Otherwise, create a file. |
| ⌥⇧Return | Choose an agent or start the only enabled agent directly |
| ⌥⌘R | Choose a [run configuration](workspace.md#run-configurations) |
| ⌘R / ⌘. | Run or stop the selected configuration |
| ⌘\\ | Toggle the editor and session split |
| ⌥F12 or ⌘ + backtick | Toggle the local shell |
| ⌘Q | Quit Relay |

The numbered keys follow toolbar order. Hover over a tool for its name and shortcut. Use F6 to leave the editor or terminal, where Tab stays available for indentation and completion.

To run a specific configuration or package script, press **⌥⌘R** and click the keyboard icon beside its name. Press your shortcut and choose **Save changes**. You can also search by name in **Settings → Shortcuts**. These bindings apply only to the current project. If a global command later takes the same key, Relay marks the project shortcut **In use** until you change one of the bindings.

## Editing and search

| Shortcut | Action |
| --- | --- |
| Double Shift, ⇧⌘O or ⌘P | Search files by path |
| ⌘E | Open recent files, sessions, and tables |
| ⌘F / ⇧⌘F | Find in the editor or across files |
| ⌘I | Show documentation at the caret or pin an open tooltip |
| ⌘B or ⌘-click | Go to definition |
| ⌥F7 | Find usages |
| ⌘L | Go to a line or line and column, such as `42:8` |
| ⌘⌥← / ⌘⌥→ | Navigate back or forward |
| ⌘[ / ⌘] | Navigate back or forward |
| ⌘S | Save all files |
| ⌘W | Hide the terminal panel when it has focus, otherwise close the current editor |

Use the arrow keys and Return in the Project tree and search results. Left collapses a folder or selects the parent. Right expands a folder or selects its first child. Mouse buttons 4 and 5 also navigate back and forward.

## Git and data

| Shortcut | Action |
| --- | --- |
| ⇧⌘R | Review changes |
| ⇧⌘P | Toggle GitHub pull requests |
| J / K | Next or previous difference across pull request files |
| [ / ] | Previous or next pull request file |
| ⌘K | Toggle the Commit panel |
| ⌘9 | Toggle Git Log |
| ⇧⌘K | Review the push confirmation |
| ⌃. or right-click in the editor | Show Git actions for the current file or selected lines |
| ⌃Return | Add a data source while Database is open |
| ⌘Return | Commit checked files from the message field or run SQL from the focused query editor |

## Arrange the workspace

Drag the gap between panels to resize them. Double-click a divider to restore its default. Relay saves pane dimensions per project, including SQL results, Git sections, and the agent split. When space gets tight, the agent moves below the file or diff.

Choose **View → Maximize or Restore Pane** or press **⇧⌘M** to fill the workspace with the focused pane. Repeat to restore the previous layout.

## Customize settings

Open the gear menu or press **⌘,**. Press **⌘F** to search by setting, description, command, or color. Return jumps to the first result. Tab between controls, use Return or Space to activate a button, and adjust numeric values with the arrow keys.

A dot in the sidebar marks sections with customized switches or numbers. Use the undo icon beside a number to restore its default, or **Reset section** to restore the switches and numbers on that page. Changes stay in the dialog until you choose **Save changes** or press **⌘Return**. Cancel, Escape, or **⌘W** discards the draft, including resets and color previews.

- **General** includes **Automatic updates**, which starts off. Signed releases can check daily and install updates when you quit. Use **Relay → Check for Updates…** at any time. General also controls the startup shell, reopening the last file, expanding `src`, Double Shift, motion, status message duration, and shortcut hints on the welcome screen.
- **Layout** sets default panel sizes. Saved dimensions take priority for each project. Double-click a divider to use the current default.
- **Editor** sets text size, line spacing, line numbers, and soft wrap for source files and SQL. You can also adjust hover documentation and the diagnostic count.
- **Saving** controls idle, editor blur, and app switch saves independently. The default idle delay is one second. Save All, closing a file or window, and operations that require saved files still save pending edits. External changes only reload into clean buffers.
- **Previews** controls whether Markdown and SVG open as previews or source. You can also adjust image margins and transparency grids.
- **Project** controls file reveal, background refresh, indentation, row height, icons, and excluded item styling.
- **Search** sets case sensitivity, delay, maximum file size, result count, and snippet length for project text searches.
- **Sessions** controls which agents are enabled, time labels, row height, the unread badge, the completion sound, and split orientation and proportions.
- **Terminal** sets type size, spacing, and cursor visibility for shells, run output, and agents. Login mode applies to new local shells. Tab title width affects the terminal panel.
- **Review Groups** controls [grouped review](git.md#review-by-group) in Commit, pull requests, history and branch comparisons. Disable **Enable review groups** to hide all four views and skip indexing. You can assign shortcuts to switch views, find review edits, toggle a check, expand or collapse a set, keep an edit separate and expand all sets.
- **Git** controls the width at which diffs switch to unified view, folding of unchanged lines, the branch panel, and commit log columns. You can still change the layout in the review toolbar.
- **Data** sets the default page size for newly opened tables, filter delay, result spacing, and alternating row shading. Connections still start read-only.
- **Appearance** offers Graphite, Dusk, Grove, and Paper. The editor and terminals use the bundled JetBrains Mono by default. You can switch to Menlo or Monaco. If a font is unavailable, Relay shows the font in use without changing your preference. Select a preset before customizing colors because switching presets clears the draft colors. Edit a hex value, move the sliders, or choose a suggested hue. The preview shows the changes as you go. Terminal settings cover the foreground, background, and 16 ANSI colors. Programs can still request explicit RGB or extended colors.
- **Languages** lets you switch language servers on or off across projects. JavaScript and TypeScript share one switch. Saving updates open files immediately and keeps syntax highlighting on.
- **Shortcuts** lets you select a command and press a new combination. Delete clears a binding. Escape stops recording. Edit numbered keys and alternate bindings separately. New File and New Session can share a context-dependent key, as can Run SQL and Commit. Relay flags other duplicates and reserves common text editing combinations. Use the undo icon for one binding. **Reset all** restores global defaults and clears this project’s run shortcuts.
