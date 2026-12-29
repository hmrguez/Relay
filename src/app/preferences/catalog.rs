use super::*;

pub use super::section::Section;
pub use super::setting::Setting;

// Declare typed runtime fields, their persisted defaults and UI metadata together.
// Only the settings UI needs to treat switches and numeric steps uniformly.
macro_rules! catalog {
    ($($section:ident $group:literal {
        $($field:ident : $ty:ident = $default:literal $(, $unit:literal $steps:expr)?
            => $label:literal, $help:literal;)+
    })+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Serialize)]
        pub struct Behavior {
            $($(pub $field: $ty,)+)+
        }
        impl Default for Behavior {
            fn default() -> Self {
                Self { $($($field: $default,)+)+ }
            }
        }
        impl<'de> Deserialize<'de> for Behavior {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let mut fields = serde_json::Value::deserialize(d)?;
                let mut result = Self::default();
                $($(if let Some(value) = fields.get_mut(stringify!($field))
                    && let Ok(v) = serde_json::from_value::<$ty>(value.take())
                    $(&& $steps.contains(&v))?
                {
                    result.$field = v;
                })+)+
                Ok(result)
            }
        }
        pub const SETTINGS: &[Setting] = &[
            // Keep the original three top-level JSON keys, including the inverted switch.
            Setting { requires_groups: false, section: Section::General, group: "Startup", label: "Terminal on startup",
                help: "Start a local shell when opening a project.",
                get: |p| p.open_shell as u16, set: |p,v| p.open_shell = v != 0,
                default: 0, values: &[], choices: &[], unit: "" },
            Setting { requires_groups: false, section: Section::General, group: "Interaction", label: "Double Shift",
                help: "Press Shift twice to search for a file.",
                get: |p| !p.disable_double_shift as u16, set: |p,v| p.disable_double_shift = v == 0,
                default: 1, values: &[], choices: &[], unit: "" },
            Setting { requires_groups: false, section: Section::General, group: "Interaction", label: "Reduce motion",
                help: "Skip animations for panels, menus and folders.",
                get: |p| p.reduce_motion as u16, set: |p,v| p.reduce_motion = v != 0,
                default: 0, values: &[], choices: &[], unit: "" },
            Setting { requires_groups: false, section: Section::Sessions, group: "Agents", label: "Enabled agents",
                help: "Choose one agent to start sessions directly. The other agent’s sessions stay hidden and keep running.",
                get: |p| match p.only_agent { None => 0, Some(Agent::Codex) => 1, Some(Agent::Claude) => 2 },
                set: |p,v| p.only_agent = match v { 1 => Some(Agent::Codex), 2 => Some(Agent::Claude), _ => None },
                default: 0, values: &[0, 1, 2], choices: &["Both", "Codex", "Claude Code"], unit: "" },
            $($(Setting {
                requires_groups: catalog!(@requires_groups $section $field),
                section: Section::$section, group: $group, label: $label, help: $help,
                get: |p| p.behavior.$field as u16,
                set: |p, value| p.behavior.$field = catalog!(@value $ty value),
                default: $default as u16,
                choices: &[], values: catalog!(@steps $($steps)?), unit: concat!($($unit)?),
            },)+)+
        ];
    };
    (@requires_groups Groups review_groups) => { false };
    (@requires_groups Groups $field:ident) => { true };
    (@requires_groups $section:ident $field:ident) => { false };
    (@value bool $v:ident) => { $v != 0 };
    (@value u16 $v:ident) => { $v };
    (@steps) => { &[] };
    (@steps $steps:expr) => { &$steps };
}

catalog! {
    General "Startup" {
        restore_file: bool = true => "Reopen last file", "Restore the last available file when opening a project.";
        expand_src: bool = true => "Expand src", "Open the top-level src folder in the project tree on startup.";
    }
    General "Interaction" {
        shift_ms: u16 = 380, " ms" [250, 300, 380, 450, 600, 800] => "Double Shift interval", "Maximum time between the two key presses.";
        status_seconds: u16 = 6, " s" [2, 4, 6, 8, 10, 15, 30] => "Status messages", "How long temporary messages stay visible.";
        home_keys: bool = true => "Welcome shortcuts", "Show key combinations beside actions on the welcome screen.";
    }
    General "Updates" {
        automatic_updates: bool = false => "Automatic updates", "Check daily and install new GitHub releases when Relay quits. Requires a signed release.";
    }
    Layout "Side panels" {
        sidebar_width: u16 = 268, " pt" [230, 250, 268, 300, 340, 380, 420] => "Left sidebar", "Default width for Project, Sessions and Commit.";
        data_width: u16 = 295, " pt" [230, 260, 295, 340, 380, 420] => "Data sidebar", "Default width for connections and tables.";
    }
    Layout "Bottom panels" {
        shell_height: u16 = 247, " pt" [150, 200, 247, 300, 360, 420, 500] => "Terminal height", "Default height for local shells and run configurations.";
        git_height: u16 = 320, " pt" [180, 240, 280, 320, 360, 420, 500] => "Git height", "Default height for the log and Git console.";
        query_percent: u16 = 35, "%" [20, 25, 30, 35, 40, 50, 60, 70] => "SQL editor height", "Initial share of the workspace above query results.";
    }
    Editor "Text" {
        font_size: u16 = 13, " pt" [10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22] => "Font size", "Text size in source files and the SQL console.";
        leading: u16 = 9, " pt" [4, 6, 8, 9, 10, 12, 14] => "Line spacing", "Extra height per line, added to the font size.";
        line_numbers: bool = true => "Line numbers", "Show the line number gutter in source files and SQL.";
        soft_wrap: bool = false => "Soft wrap", "Wrap long lines to fit the editor without changing the file.";
    }
    Editor "Code insight" {
        hover_docs: bool = true => "Documentation on hover", "Show symbol details under the pointer. Quick Documentation stays available.";
        hover_ms: u16 = 220, " ms" [100, 150, 220, 350, 500, 750, 1000] => "Hover delay", "Wait before requesting documentation from the language server.";
        doc_width: u16 = 518, " pt" [360, 420, 480, 518, 580, 640, 720] => "Documentation width", "Width of hover and pinned documentation cards.";
        diagnostic_count: bool = true => "Diagnostic count", "Show the number of reported problems in the editor header.";
    }
    Saving "Automatic saves" {
        idle_save: bool = true => "Save when idle", "Automatically save after you stop typing.";
        idle_ms: u16 = 1000, " ms" [200, 400, 600, 1000, 1500, 2000, 3000, 5000] => "Autosave delay", "Restart this timer after each edit.";
        blur_save: bool = true => "Save on editor blur", "Save a file when focus leaves its editor.";
        inactive_save: bool = true => "Save on app switch", "Save pending edits when the Relay window loses focus.";
    }
    Saving "External changes" {
        reload_seconds: u16 = 1, " s" [1, 2, 3, 5, 10] => "Check for file changes", "Reload clean files changed on disk. Unsaved edits are always protected.";
    }
    Preview "When opening files" {
        wrap_markdown: bool = true => "Wrap Markdown preview", "Wrap text and code in the formatted Markdown editor.";
        markdown_preview: bool = true => "Markdown preview", "Open Markdown in the formatted editor. Jumping to a line still shows source.";
        svg_preview: bool = true => "SVG preview", "Render vector images first. Use Raw to edit the XML.";
    }
    Preview "Images" {
        checkerboard: bool = true => "Transparency grid", "Show a checkerboard behind transparent pixels.";
        grid_size: u16 = 16, " pt" [4, 8, 12, 16, 20, 24, 32] => "Grid size", "Width of each square in the transparency grid.";
        image_padding: u16 = 24, " pt" [0, 8, 16, 24, 32, 48, 64] => "Image margin", "Space around raster images and SVG previews.";
    }
    Project "Navigation" {
        auto_reveal: bool = true => "Reveal opened files", "Follow the active file in Project. You can always reveal it manually.";
        refresh_seconds: u16 = 5, " s" [2, 3, 5, 10, 15, 30, 60] => "Background refresh", "Check the project tree, visible Git views and session history while active.";
    }
    Project "Tree" {
        tree_height: u16 = 29, " pt" [22, 24, 26, 29, 32, 36, 40] => "Tree row height", "Adjust spacing between files and folders.";
        tree_indent: u16 = 15, " pt" [8, 10, 12, 15, 18, 20, 24] => "Folder indentation", "Horizontal offset for each level of nesting.";
        show_git_folder: bool = false => "Show .git folder", "Include Git metadata in the project tree. Project search still skips it.";
        tree_icons: bool = true => "File and folder icons", "Show type icons next to names in Project.";
        dim_excluded: bool = true => "Dim excluded items", "Mute files and folders excluded from indexing.";
    }
    Search "Project text" {
        match_case: bool = false => "Match case", "Distinguish uppercase and lowercase letters in project text searches.";
        search_ms: u16 = 180, " ms" [0, 100, 180, 250, 350, 500, 750] => "Search delay", "Wait after typing before scanning project files.";
        search_limit: u16 = 100, "" [25, 50, 100, 200, 500, 1000] => "Result limit", "Maximum matching lines to return per text search.";
        snippet_length: u16 = 150, "" [60, 100, 150, 200, 300, 500] => "Snippet length", "Maximum characters shown from each matching line.";
        search_mb: u16 = 2, " MB" [1, 2, 3, 4, 5] => "Maximum file size", "Skip larger files in project text searches.";
    }
    Sessions "Agents" {
        agent_markdown: bool = true => "Markdown in agent terminals", "Use the Claude composer and show formatted agent messages. Turn off to use the full terminal.";
    }
    Sessions "Session list" {
        session_time: bool = true => "Session age", "Show time since the last update beside each conversation.";
        session_height: u16 = 32, " pt" [26, 28, 30, 32, 36, 40, 44] => "Session row height", "Adjust spacing in Recent and Archived.";
    }
    Sessions "Notifications" {
        unread_badge: bool = true => "Unread badge", "Mark the Sessions toolbar button when a result is unread.";
        completion_sound: bool = true => "Completion sound", "Play a short chime when a turn finishes or fails while you’re away from the latest output.";
    }
    Sessions "Split view" {
        split_percent: u16 = 46, "%" [25, 30, 35, 40, 46, 50, 55, 60, 65, 70] => "Session width", "Default share of a side-by-side editor and session.";
        stack_percent: u16 = 50, "%" [25, 30, 35, 40, 45, 50, 55, 60, 65, 70] => "Stacked height", "Default share when the session sits below the editor.";
        stack_session: bool = false => "Always stack", "Keep the session below the editor even in wide windows.";
    }
    Terminal "Text and cursor" {
        terminal_size: u16 = 13, " pt" [10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22] => "Terminal font size", "Text size in shells, run output and agent sessions.";
        terminal_leading: u16 = 5, " pt" [3, 4, 5, 6, 7, 8, 10] => "Terminal line spacing", "Extra space between rows of terminal text.";
        inactive_cursor: bool = true => "Inactive cursor", "Keep the cursor outline when a terminal loses focus.";
    }
    Terminal "Shell tabs" {
        login_shell: bool = true => "Login shell", "Start new local shells with the login flag to load your profile.";
        tab_width: u16 = 150, " pt" [80, 100, 120, 150, 180, 220, 260] => "Tab title width", "Maximum space for a terminal or run name.";
    }
    Terminal "Testing" {
        test_results: bool = true => "Test results panel", "Show individual Jest and Cypress results. Turn off to run commands with terminal output only.";
    }
    Git "Code review" {
        wrap_diff: bool = false => "Wrap diff lines", "Wrap long lines in both unified and side-by-side diffs.";
        unified_width: u16 = 640, " pt" [0, 480, 560, 640, 720, 840, 960, 1200, 1600] => "Unified diff threshold", "Switch to a single column below this width. Zero keeps split view.";
        expand_diff: bool = false => "Show unchanged lines", "Start with the full file instead of folding unchanged regions.";
    }
    Git "Commit log" {
        log_branches: bool = true => "Branch panel", "Show the branch list by default in the Git log.";
        log_graph: bool = true => "Commit graph", "Draw branch and merge lines beside commit subjects.";
        log_author: bool = true => "Author column", "Show commit authors in the log.";
        log_date: bool = true => "Date column", "Show commit dates when the panel has room.";
    }
    Groups "Availability" {
        review_groups: bool = false => "Enable review groups", "Show Groups in reviews. When off, Relay skips all group analysis.";
        group_local: bool = true => "Local changes", "Show Groups in the Commit panel. Analyze saved files, including untracked files.";
        group_pulls: bool = true => "Pull requests", "Show Groups in PR reviews. Missing revision contents may be fetched from GitHub.";
        group_history: bool = true => "Commit history", "Review a commit against its first parent from the Git log.";
        group_branches: bool = true => "Branch comparisons", "Review the tracked working tree against a selected branch.";
        group_remember: bool = true => "Remember review view", "Reopen Files or Groups per project, separately for Commit and pull requests.";
    }
    Groups "Static rules" {
        group_syntax: bool = true => "TypeScript and TSX", "Split additions and deletions at syntax boundaries and organize edits by symbol.";
        group_links: bool = true => "Trace calls and imports", "Connect resolved callers, components and tests across changed files on both sides.";
        group_next: bool = true => "Next.js conventions", "Show route paths and flag server, client, redirect and cache changes.";
        group_react: bool = true => "React effects and forms", "Flag effect, key, callback and form target changes.";
        group_risk: bool = true => "Prioritize sensitive edits", "Lead with guards, writes and runtime boundaries. Turn off to order by path and line.";
    }
    Groups "Advanced refactor matching" {
        group_origins: bool = true => "Compare with origin", "Look for moved or renamed TypeScript declarations. Show a read-only comparison with the previous block.";
        group_fragments: bool = true => "Component splits and extractions", "Include statement runs and JSX subtrees when matching origins.";
        group_similar: bool = true => "Moves with edits", "Use rare token sequences to find possible origins and highlight remaining differences.";
        group_copies: bool = true => "Possible copies", "Include unchanged original blocks in files touched by this review.";
    }
    Groups "Repeated edits" {
        group_spacing: bool = true => "Match horizontal spacing", "Verify identical syntax, tokens and line endings for standalone declarations.";
        group_receivers: bool = true => "Match dependency injection", "Check constructor wiring, receivers, method names and arguments.";
        group_props: bool = true => "Match prop forwarding", "Identify simple wrappers along resolved component chains. Requires tracing calls and imports.";
        group_order: bool = true => "Highlight reordered items", "Show parameter, argument, object and JSX permutations. Keep every site expanded.";
        group_minimum: u16 = 3, " sites" [3, 4, 5, 8, 10, 20] => "Minimum repetitions", "Require this many distinct matching edits in one group.";
    }
    Groups "Automatic compression" {
        group_compress: bool = false => "Automatically compress repetitions", "Show one example per matching set in Groups. Keep the full diff and every individual check.";
        compress_spacing: bool = true => "Collapse spacing changes", "Only combine verified horizontal spacing edits.";
        compress_receivers: bool = false => "Collapse receiver changes", "Only combine identical wired calls. Review the constructor and exceptions separately.";
        compress_props: bool = false => "Collapse forwarded props", "Only combine exact intermediate forwards. Keep the source and consumer visible.";
    }
    Groups "Navigation" {
        group_gutter: bool = true => "Highlight active edit", "Mark the selected range in the diff gutter.";
        group_keys: bool = true => "Group navigation keys", "Use J and K to step, Return to inspect and Escape to go back in Groups.";
        group_resume: bool = true => "Retain verified checks", "Keep session checks for unchanged files and linked evidence after refresh.";
    }
    Groups "Analysis limits" {
        group_files: u16 = 300, " files" [25, 50, 100, 150, 300, 500, 1000] => "Files per review", "Keep files beyond the limit visible as unprocessed entries.";
        group_mb: u16 = 32, " MB" [4, 8, 16, 32, 64, 128] => "Source size per review", "Limit combined before and after text retained for group analysis.";
    }
    Data "Table browser" {
        page_size: u16 = 100, "" [25, 50, 100, 200] => "Rows per page", "Default page size when opening a database table.";
        filter_ms: u16 = 240, " ms" [100, 150, 240, 350, 500, 750, 1000] => "Filter delay", "Wait after typing before updating table results.";
    }
    Data "Results" {
        result_height: u16 = 29, " pt" [22, 24, 26, 29, 32, 36, 40] => "Result row height", "Spacing for table rows and SQL query results.";
        striped_rows: bool = false => "Alternating rows", "Shade every other row to make wide results easier to follow.";
    }
}
