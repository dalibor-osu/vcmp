# Folder navigation history

Status: agreed
Date: 2026-12-05
Area: vcmp-app (navigation history, folder browser, Folders page)

## Context of the change

VCMP keeps a browser-like history of the places the window showed
(`crates/vcmp-app/src/navigation.rs`, described in docs/ui.md, "Back and forward").
The mouse's back and forward buttons (caught in the winit hook,
`crates/vcmp-app/src/shortcuts.rs`) and Alt+Left / Alt+Right call `go-back` and
`go-forward`, which walk that history. The window calls `navigated` whenever the
section or the page open in it changes, and the history records the place it left.

A place (`Place`) is a section on its grid, an album, artist, artist's album,
playlist or label page, a section of Settings, or the Library check. The Folders
page has no place of its own: every folder in it is the same
`Place::Section(Page::Folders)`.

The folder browser (`crates/vcmp-app/src/folders.rs`) keeps its own path from a
music folder down to the folder shown. Opening a subfolder, clicking a step of the
path above the lists, and Backspace or Alt+Up (docs/ui.md, "Folders page") change
that path, but none of them calls `navigated`. After a library change, `reload`
keeps the folder shown, or its nearest parent that still holds tracks.

The result, reported in GitHub issue #123: in Folders, the mouse back button leaves
the section (back to Albums, for example) instead of going back a folder, whatever
depth the user browsed to. Inside Folders only Backspace and the path go up.

## User request

In the Folders section, pressing the mouse's back button returns to the previous
section (for example Albums) instead of going one level back in the folder. The
back button should move back through the folders first (GitHub issue #123).

The issue, written by the owner, adds what to check and when the work is done:

- A folder that no longer exists after a rescan needs a fallback (its nearest
  existing parent, or the top).
- The history keeps at most 100 places, and deep folder browsing fills it faster.
- Done when the mouse's back and forward buttons and Alt+Left / Alt+Right move
  through folders and then on to the previous section, a test in `navigation.rs`
  covers folder places, docs/ui.md describes it, and docs/manual-testing.md gets a
  step for the physical mouse buttons.

## Decisions

### In Folders, what should the mouse back button (and Alt+Left) do?

| Option | What it means |
|---|---|
| Browser history (Recommended) | Each folder shown is its own place in the history: back returns to the folder shown before (usually the parent, but after a breadcrumb jump it returns to where you were), forward works, and once past the first folder back continues to the previous section. Consistent with every other page; costs dropping `Copy` from `Place`. |
| Back = one folder up | Inside a folder, back always goes to the parent until the top level, then leaves the section as today. Matches Backspace exactly and is a small change, but forward can't return into the folder and a breadcrumb jump can't be undone. |
| Up, but remembered | Back goes one folder up while inside a folder, and that step is recorded so forward goes back down again; a breadcrumb jump still goes up level by level on back. Predictable "up", but forward and back no longer mirror each other after jumps. |

**Answer: Browser history (Recommended)**

### What should the Folders entry in the sidebar open, now that each folder becomes its own place in the history? Today it reopens the last folder shown, but every other sidebar entry (Albums, Artists, Playlists, Labels) goes back to the section's grid.

| Option | What it means |
|---|---|
| Top level (Recommended) | The sidebar opens the list of music folders, as the other entries open their grids; the last folder is still one mouse-back away. A behaviour change for anyone used to returning to their folder. |
| Keep last folder | As today: the sidebar reopens the folder last shown. No change for users, but Folders stays the one entry that does not go to its top, and the top-level place needs its own reset when back restores it. |
| Last, then top | The sidebar reopens the last folder; clicking it again while already in Folders goes to the top level. Both are reachable from the sidebar, at the cost of a second click and a rule found by accident. |

**Answer: Top level (Recommended)**

### When back or forward reaches a folder that no longer holds any tracks (removed, renamed, or its music folder taken out since), what should it show?

| Option | What it means |
|---|---|
| Nearest parent (Recommended) | Show its nearest parent that still holds tracks (the top level if none), the same rule the page already uses after a rescan. Always lands somewhere close; one press may then look like it went "up" instead of to the remembered folder. |
| Skip it | Drop the stale place and keep going to the next one in that direction. Never shows a substitute, but one press can jump several steps or out of Folders unexpectedly. |
| Top level | Show the list of music folders. Simplest and obvious, but throws away how deep the user was. |

**Answer: Nearest parent (Recommended)**

### The history keeps at most 100 places behind, shared by every page. Folder browsing adds one place per folder opened. What limit should it have?

| Option | What it means |
|---|---|
| Keep 100 (Recommended) | No change: 100 steps back is far beyond what anyone presses through, and the oldest places drop off first as today. |
| Raise it | Keep more (say 500), since a place with a path still costs only a few hundred bytes. Deep browsing then never pushes out older section visits, for a number nobody will reach. |

**Answer: Keep 100 (Recommended)**

### When the Folders page goes up to a parent (mouse back, Backspace, Alt+Up or a step of the path), where should the list stand? Today it always starts at the top, with the first folder selected.

| Option | What it means |
|---|---|
| Folder came from (Recommended) | Select the subfolder just left and scroll it into view, as file managers do, so browsing sibling albums is back, down, back, down. Small extra state in the page; applies to every way of going up. |
| Top, as today | Keep the current behaviour: the list starts at the top. Nothing to build, but in a long folder the user has to find their place again after every back. |
| Later change | Leave it as today in this change and record it as a follow-up, keeping this fix to the history alone. |

**Answer: Folder came from (Recommended)**

### Back reaches a folder that is gone, and its nearest parent (the decided fallback) is the very folder already shown, so the press would change nothing on screen. What should happen?

| Option | What it means |
|---|---|
| Continue (Recommended) | Treat that place as used up and go on to the next one in the same direction, so every press visibly moves. Slightly more logic in the history; the press may land one step further than expected. |
| Land there | Keep the rule plain: the press lands on the parent even though that is where the user already is. Simpler, but a press that does nothing looks like a bug. |

**Answer: Continue (Recommended)**

## High-level plan

**1. Folders become places.** The history learns a folder place, and the window
reports every change of the folder shown the way it reports every other page
change: opening a subfolder, a step of the path, Backspace and Alt+Up all count as
moving, so each folder shown is remembered and moving somewhere new drops what was
ahead. The list of music folders stays the place `Section(Folders)`. Going back or
forward to a folder place opens that folder in the browser. Depends on nothing.

**2. The sidebar opens Folders at its top.** The Folders entry (and showing the
section from the history) opens the list of music folders, as the other entries
open their grids. The folder left behind stays one back away. Belongs with step 1:
without it, restoring `Section(Folders)` would leave the last folder showing and
the history would see no change.

**3. Gone folders.** A folder place whose folder no longer holds tracks shows its
nearest parent that still does, or the top level, the rule the page already uses
after a rescan. When that parent is the folder already shown, the press goes on to
the next place in the same direction, so every press visibly moves. A rescan that
moves the page up corrects the current place instead of recording a new one.
Depends on step 1.

**4. The list stands on the folder came from.** Whenever the page goes up to an
ancestor (back, Backspace, Alt+Up, a step of the path), the subfolder on the way
to the folder just left is selected and scrolled into view; going down still starts
at the top. Independent of the history, but tested together with step 1.

**5. Tests and documentation.** Headless tests cover moving down and up through
folders with back and forward, then on to the previous section; a breadcrumb jump
undone by back; the sidebar opening the top level; a gone folder giving way to its
parent, or being passed over when that parent is already shown; and the selection
on going up. The issue asks for the test in
`navigation.rs`; the existing headless Folders tests live in
`crates/vcmp-app/tests/folders.rs`, and the implementation picks whichever reaches
the window. docs/ui.md ("Back and forward" and "Folders page") describes folder
places, the sidebar entry and the selection; docs/manual-testing.md extends its
mouse-button step to folders. Comes last.

## Architecture decisions

- **A folder place holds the whole path the browser keeps**, from the music folder
  down (each step's full path), not only the folder. Rebuilding the steps from the
  folder alone is ambiguous when one music folder sits inside another, and the
  browser already keeps exactly this list.
- **`Place` stops being `Copy`.** It becomes `Clone` and holds the path. Interning
  paths to keep `Copy` saves nothing worth having at 100 places and adds a table
  that must be kept in step with rescans.
- **The top level is `Section(Page::Folders)`**, not a folder place with an empty
  path. It keeps the "a section on its grid" meaning every other section has, and
  matches the sidebar decision.
- **The folder browser stays the owner of its path.** The history asks it for the
  folder shown and tells it which folder to show; it does not reach into the page.
  The browser reports changes through the same `navigated` path as every other page,
  so no way of moving around has to know about the history.
- **A correction is not a move.** When a rescan moves the page to a parent, or a
  restored folder turns out to be gone, the history replaces the place it is at
  instead of pushing the old one behind. `History::show` already does this for
  pages that are gone; the rescan case needs the same rule, or the gone folder
  lands on the back stack and the next back appears to do nothing.
- **One shared limit of 100 places**, unchanged; folder places count like any
  other.
- **The selection on going up lives in the page**, keyed on the folder just left,
  so it applies to every way of going up and not only to the history.

## Weaknesses and risks

- **Back past a gone folder can land further than expected.** When the folder
  behind was removed and its nearest parent is already shown, the press goes on to
  the next place, which may be another section. Likely only right after deleting
  files in the folder being browsed; the cost is one press forward. A test covers
  the rule so it does not regress into a press that does nothing.
- **Sidebar behaviour changes for existing users.** People used to the Folders
  entry reopening their folder now land on the top level. Mouse back returns them
  to it, and the change matches every other entry; still, it is a visible change
  to note in the release notes.
- **Deep browsing pushes out older places sooner.** Opening 100 folders in a row
  forgets the section visited before them. Unlikely to matter (nobody presses back
  100 times) and accepted with the limit decision.
- **Feedback loops between the history and the browser.** Showing a folder from
  the history makes the browser report a change, which the history must treat as
  "already here". The existing design handles this for every page (a `navigated`
  that finds the window where the history is changes nothing); folder places must
  compare equal by path for it to hold.
- **The physical mouse buttons are not covered by tests.** The headless backend
  can call `go-back` but not press a mouse's back button; the manual-testing step
  covers it on each platform.

## Out of scope

- Remembering the scroll position of every place in the history (album grid,
  songs table, folders). Only the selection on going up in Folders is part of this
  change.
- Keeping the folder shown across restarts; the app still starts on the top level
  when it opens on Folders.
- A history for Search queries or Settings searches, which are not places today.
- Any change to Backspace, Alt+Up or the path above the lists beyond their now
  being recorded in the history and selecting the folder came from.
- Showing the history (a list of places behind or ahead) anywhere in the UI.
