---
name: Relay desktop
description: A native macOS workspace for agent sessions, code review and project data.
colors:
  accent: "#5e6ad2"
  on-accent: "#ffffff"
  link: "#9da6ff"
  frame: "#0b0b0d"
  bg: "#121212"
  line: "#212123"
  raised: "#1b1b1d"
  menu: "#222224"
  edge: "#363639"
  hover: "#252527"
  selected: "#323236"
  ink: "#e7e7e9"
  muted: "#a2a2a7"
  icon: "#ababaf"
  scrim: "#000000"
  success: "#64bf94"
  warning: "#eabb69"
  danger: "#f18a87"
  code: "#d7d8df"
  selection: "#343b68"
  added: "#193027"
  removed: "#392225"
  modified: "#202c42"
typography:
  title: {fontFamily: "system-ui", fontSize: "23px", fontWeight: 500, lineHeight: "32px"}
  project: {fontFamily: "system-ui", fontSize: "20px", fontWeight: 500, lineHeight: "28px"}
  heading: {fontFamily: "system-ui", fontSize: "13px", fontWeight: 600, lineHeight: "18px"}
  body: {fontFamily: "system-ui", fontSize: "13px", lineHeight: "18px"}
  label: {fontFamily: "system-ui", fontSize: "12px", lineHeight: "18px"}
  source: {fontFamily: "JetBrains Mono", fontSize: "13px", lineHeight: "22px"}
  terminal: {fontFamily: "JetBrains Mono", fontSize: "13px", lineHeight: "18px"}
rounded:
  keycap: "5px"
  control: "7px"
  group: "11px"
  panel: "12px"
  preferences: "13px"
spacing:
  inline: "5px"
  divider: "6px"
  margin: "7px"
  header: "12px"
  group: "15px"
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.control}"
    height: "30px"
    padding: "0px 14px"
  button:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    height: "29px"
    padding: "0px 10px"
  tool:
    textColor: "{colors.icon}"
    size: "28px"
  git-search:
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    height: "31px"
    padding: "0px 6px"
  tree-row-focused:
    backgroundColor: "{colors.selected}"
    rounded: "{rounded.control}"
    height: "29px"
  panel:
    backgroundColor: "{colors.bg}"
    rounded: "{rounded.panel}"
  header:
    height: "42px"
    padding: "0px 12px"
  keycap:
    textColor: "{colors.muted}"
    typography: "{typography.label}"
    rounded: "{rounded.keycap}"
    padding: "0px 5px"
  picker:
    backgroundColor: "{colors.menu}"
    rounded: "{rounded.panel}"
    width: "590px"
  picker-compact:
    backgroundColor: "{colors.menu}"
    rounded: "{rounded.panel}"
    width: "284px"
---

# Relay desktop

## Overview

**Creative North Star: "The review desk"**

Keep the prompt and the changes it produced in view together. Each working surface owns its navigation and actions so developers can rearrange the workspace without losing the controls they need.

Use a near-black frame, charcoal working surfaces and slightly raised menus in Graphite. Keep contrast low at boundaries and high on the code being reviewed.

**Key characteristics**

- Resizable panels with compact headers
- Small line icons with shortcut hints
- Live theme previews against real code styles

## Colors

The tokens above describe Graphite. In `src/palette.rs`, the same roles support Dusk, Grove, Paper and personal overrides. Token names map to Rust identifiers by uppercasing and replacing hyphens with underscores.

- **Indigo** marks primary actions. Lighter periwinkle marks links and focus.
- **Graphite** separates the frame, panels, controls and menus. Use muted text for supporting detail and ink for working labels.
- **Mint, amber and coral** signal success, warnings and errors. Git uses separate green, red and blue backgrounds under syntax highlighting.

**The selection rule.** Use `selected` for focused rows and `selection` for ranges of text. Reserve the strongest fills for selection, state and primary actions.

## Typography

Use the macOS system face at 13 points for controls and semibold pane headings. Set shortcut hints and secondary labels at 12. Give the project name and settings titles more room (20 and 23 points). JetBrains Mono at 13 points aligns source and diff rows on a 22-point rhythm and terminal rows on an 18-point rhythm. Menlo and Monaco are optional code faces. Use 14-point type and 22-point leading for documentation.

## Layout

Measurements use GPUI logical pixels, equivalent to macOS points. The title bar groups project and branch, pane controls, then search, prompting and preferences. With no recent file, lead with New session and Review changes. On return, restore the editor when a file is available.

Keep a 7-point inset along the sides and bottom. Show feedback only when needed. Maximizing a pane preserves the toolbar and saved layout. Start the sessions pane at 268 points and the data pane at 295. Keep tool headers 42 points high, project rows 29 points high and panels 6 points apart. Stack the session below the work when the center falls below 510 points, or 570 during review.

## Elevation & Depth

Keep panes flat with single-point dividers. Use the stronger control border and GPUI’s large shadow for floating menus and dialogs. A modal backdrop uses the scrim at 54% opacity. Panes and pickers rise 6 points while fading in over 155 ms. The Git menu fades in over 115 ms. Closing panels slide behind a shrinking clip for 145 ms. Project folders rotate the chevron and reveal or hide descendants over 150 ms. Reduce Motion skips these transitions and the entrances.

## Shapes

Clip panel contents to 12-point corners. Use smaller curves for controls (7 points) and keycaps (5 points). Circular toolbar targets frame 15-point line icons. Panel toggles ease from a circle to an 8-point corner radius over 150 ms and reverse on close. Reduce Motion makes this change immediate. Settings groups sit inside the dialog with slightly tighter corners (11 vs. 13 points).

## Components

- **Toolbar and buttons.** Number the central tools from left to right with ⌘1 through ⌘8. Show the action and available shortcut on hover. Use hover and pressed styles for pointer feedback. Reserve the link-colored button outline for keyboard focus. Use raised, bordered buttons for routine commands and an accent fill for Save changes.
- **Navigation.** Indent the project tree 15 points per level. Fit custom file glyphs in 16-point slots and use the same colors in search, Git and object lists. Use the hover fill for the open file and the selected fill for the keyboard cursor.
- **Search.** Give Git filters an outlined field. In a picker, integrate the field into the top row. Anchor compact menus to the triggering control. Keep the Git ref tree visible beside the selected branch’s action menu.
- **Settings.** Pair a searchable side index with grouped rows and right-aligned values. Keep padding inside each General row so the hover fill reaches both edges. Preview color changes before saving.
- **Dividers.** Keep the gap clear and show a resize cursor. Track the pointer immediately during resize and restore the default size on double-click.

## Do's and Don'ts

- Do keep shortcuts discoverable through tooltips and keycaps.
- Do check the theme preview against the editor background.
- Don't hard-code Graphite colors in new controls.
- Don't animate the pane size while dragging a divider.
