# Queue actions on every collection menu

Status: agreed
Date: 2026-12-05
Area: vcmp-app (UI menus in `ui/`, queue glue in `src/player_service.rs`), vcmp-library
(reading a collection's tracks by id or path); depends on the queue action of #120

## Context of the change

The queue is a context (the album, playlist or list that was started) plus a manual
Up next list that plays before the rest of the context (docs/playback.md, "Up next").
"Play next" puts tracks at the front of Up next and "Add to queue" appends them.

Today these two actions exist on:

- album cards: the Albums page, album results in search, an artist page's albums
  (`AlbumGrid` / `CardGrid` with `album-menu`, `ui/album-grid.slint`). They queue
  every available track of the album in album order (`PlayerService::queue_album`);
- track rows on album, artist, playlist and label pages, Songs, and the files in
  Folders (`TrackList`), and the queue panel.

Every other collection has no way into the queue except opening it and selecting
its tracks:

| Surface | Menu today |
|---|---|
| Subfolder rows in Folders (`FolderLine`, `ui/folders-page.slint`) | none |
| Artist cards (Artists page, search results) | none |
| Artist page header (`ui/artist-page.slint`) | photo actions only |
| Playlist cards (Playlists page, search results) | none |
| Playlist page header (`ui/playlist-page.slint`) | rename, picture, export, delete |
| Label rows on the Labels page (`LabelLine`, `ui/label-page.slint`; rows, not cards) | none |
| Label page header (`LabelView`) | no menu at all; Play and Shuffle buttons |
| Album page header (`AlbumView`, `ui/album-page.slint`) | favourites, add to playlist, labels, edit tags |

How the pages play these collections today, for reference:

- an artist's Play plays their albums, then their "Appears on" tracks
  (`play_artist`, `artist.tracks`);
- a folder's play plays only the folder's own files, not its subfolders
  (`play_folder`), while a folder row's track count includes its subfolders;
- a playlist plays its available entries in playlist order; a label its tracks in
  the label page's order.

The existing per-page queue functions (`queue_playlist_track`, `queue_label_track`,
`queue_artist_appearance`) read the page that is open; cards and rows elsewhere
have no such open page.

Issue #120 ("Add to end of queue") is brainstormed in parallel on
`feature/queue-end` (docs/specs/2026-12-05-add-to-end-of-queue.md there). It adds a
third action, labelled "Add to end of queue", that puts tracks after the context's
remaining tracks.

## User request

From issue #121, reported by a user: every right-click menu on a collection
(folder, artist, album, playlist, label and so on) should offer adding it to the
queue.

The issue lists the menus that lack the actions: subfolder rows in Folders, artist
cards and the artist page menu, playlist cards and the playlist page menu, label
cards and the label page header, and the album page header if it has no such menu
yet. It proposes Play next and Add to queue on each, and the "Add to end of queue"
action from the queue-order issue if that lands. A folder queues every track under
it, recursively, in path order (the order the folder browser lists files); an
artist queues all their albums in the order the artist page shows them, track order
kept inside each album; a playlist queues its entries in playlist order; a label its
tracks in the label page's order. Every menu opens with the Menu key and works by
keyboard, and every new string goes through `@tr()`.

Done when all those menus offer the queue actions, UI tests cover at least the
folder and artist cases, and docs/ui.md and docs/playback.md ("Up next") list where
the actions are.

The owner asked for this to be brainstormed into a spec before any code, and noted
that #120 is brainstormed in parallel.

## Decisions

### Issue #120 (a third action, "Add to end of queue") is being brainstormed in a parallel session. How should this spec (#121, queue actions on every collection menu) relate to it?

| Option | What it means |
|---|---|
| Independent (Recommended) | #121 adds Play next + Add to queue only; #120 adds its action to every queue menu, these new ones included. Ships alone, but whichever lands second touches the other's menus. |
| Include #120's item | This spec also places Add to end of queue in the new menus. Menus are designed once, but #121 then waits on #120's queue semantics. |
| Wait for #120 | Build #121 only after #120 is merged, so every menu gets all three at once. Simplest menus, slowest delivery. |

**Answer: Include #120's item**

### Which surfaces should get the queue actions? (The issue lists the first option's set.)

| Option | What it means |
|---|---|
| Issue + sidebar (Recommended) | Issue list plus sidebar playlist and label links, which are the quickest way to reach a playlist. Every collection everywhere gets them, but adds menus to the sidebar. |
| Issue's list only | Folder rows, artist cards and page, playlist cards and page, label rows and page, album page header. Search result cards are included since they reuse the same grids. |
| Cards and rows only | Grids and lists get menus; page headers (artist, playlist, label, album) don't, since their tracks can be queued from the list below. Smaller, but leaves the header menus inconsistent. |

**Answer: Issue's list only** - search result cards included, as the option said.

### What should queuing a folder (subfolder row in Folders) put into the queue? Today a folder's Play plays only its own files, while the row's track count includes subfolders.

| Option | What it means |
|---|---|
| Recursive (Recommended) | Every track under it, subfolders included, in the browser's path order, as the issue proposes; matches the count on the row. Differs from what Play does on the folder's page. |
| Own files only | Only the folder's own files, like its Play. Consistent with Play, but a folder of album subfolders queues nothing, and the count shown is misleading. |

**Answer: Recursive**

### What should queuing an artist (artist card or artist page menu) put into the queue? The artist page's Play plays their albums, then their "Appears on" tracks.

| Option | What it means |
|---|---|
| Same as Play (Recommended) | Their albums in page order, then the Appears on tracks. One rule for the artist everywhere; includes guest tracks on compilations. |
| Albums only | Only their albums, in page order, as the issue words it. Leaves out appearances, so it differs from Play and from the track count on the card. |

**Answer: Same as Play**

### A top-level music folder or a large artist can put thousands of tracks into Up next (which is saved with the queue). How should large collections be handled?

| Option | What it means |
|---|---|
| No limit (Recommended) | Queue everything, as the issue implies. Simple and predictable; a slip on a whole music folder floods Up next, undone with the queue panel's clear. |
| Confirm above N | Ask before queuing more than a set number of tracks (e.g. 500). Protects against slips; adds a dialog and a threshold to tune. |
| No action on roots | Top-level music folders get no queue actions; everything else has no limit. Avoids the biggest case only; large artists still go through. |

**Answer: Confirm above N**

### Above how many tracks should queuing a collection ask for confirmation first?

| Option | What it means |
|---|---|
| 500 (Recommended) | Far above any album or box set's disc; a large artist or a whole folder asks. Rarely seen in normal use. |
| 200 | Catches big artists and multi-album folders too. Safer, but the dialog shows up more often, e.g. for prolific artists. |
| 1000 | Only truly huge sets (a music folder root, a whole-library label) ask. Fewest dialogs; a 700-track artist goes straight in. |

**Answer: 500**

### Which queue actions does that confirmation apply to?

| Option | What it means |
|---|---|
| New collection menus (Recommended) | Only the menus this spec adds (folders, artists, playlists, labels, album header). Album cards and track selections stay as they are; an album never gets near the limit anyway. |
| Every queue action | Also a large selection in Songs or a track list (Ctrl+A on Songs). Uniform rule; touches existing behaviour and its tests. |

**Answer: Every queue action**

### The label page has no header menu today (only Play and Shuffle). How should it get the queue actions?

| Option | What it means |
|---|---|
| More button (Recommended) | The same "more" icon button and menu the playlist and artist pages have, with the queue actions in it. Consistent with the other pages; adds one control to the header. |
| Buttons in the header | Visible Play next / Add to queue buttons beside Play and Shuffle. Easier to find, but no other page has them, and three actions crowd the header. |

**Answer: More button**

### A UI invariant test requires every menu that has "Play next" to also offer the favourites entry (add/remove all its tracks from Favourites). The new folder, artist, playlist and label menus would trip it. What should they do?

| Option | What it means |
|---|---|
| Narrow the rule (Recommended) | The new collection menus get queue actions only; the test's rule applies to track and album menus only. Keeps "like every track of an artist" from being one slip away. |
| Add favourites too | Every new menu also gets "Add to/Remove from Favourites" for all its tracks. Keeps the rule as is, but makes mass liking (a whole folder or artist) one click. |

**Answer: Add favourites too**

### With favourites on every new menu: on the Favourites playlist (its card and its page), the entry would read "Remove from Favourites" and unlike every favourite at once (and, with Last.fm loves on, unlove them there). What should that menu do?

| Option | What it means |
|---|---|
| Hide it there (Recommended) | The Favourites playlist's menus have no favourites entry; tracks are still unliked one by one from its list. No one-click wipe of all favourites. |
| Keep it, confirm | Offer it, but always ask first ("Remove all N favourites?"). Allows clearing favourites deliberately; one more dialog to build. |
| Keep it as is | Same as every other menu, no dialog. Consistent, but one slip unlikes the whole list, locally and on Last.fm. |

**Answer: Keep it, confirm**

### Should the favourites entry on large collections (more than 500 tracks) ask for confirmation, like the queue actions do?

| Option | What it means |
|---|---|
| Yes, same rule (Recommended) | Liking or unliking more than 500 tracks at once asks first, with the same threshold and dialog as queuing. Guards against mass changes that also reach Last.fm. |
| No | Favourites change at once whatever the size, as on album menus today. Simpler; a big artist or folder is liked or unliked in one click. |

**Answer: Yes, same rule**

## High-level plan

### What each collection queues

| Collection | Tracks, in this order |
|---|---|
| Folder (any row in Folders, music folders at the top included) | Every track under it, recursively, in the order the browser lists them: each subfolder in turn (by name, as listed), then the folder's own files (by file name, as listed) |
| Artist | The same list the artist page's Play plays: their albums in page order with each album's track order, then their "Appears on" tracks |
| Playlist (Favourites included) | Its entries in playlist order |
| Label | Its tracks in the label page's order |
| Album (page header) | Every track in album order, as an album card does today |

Tracks whose file is gone are left out, as every queue action does today.

### Menus

Each surface below offers, at the top of its menu, Play next, Add to queue and the
action #120 adds ("Add to end of queue", with #120's semantics), then the
favourites entry (Add to Favourites, or Remove from Favourites when every track is
liked already), then what the menu has today.

| Surface | Change |
|---|---|
| Folder rows in Folders | New menu (right click, Menu key, Shift+F10) |
| Artist cards (Artists page, search results) | New menu |
| Artist page header | Queue and favourites entries added before the photo actions |
| Playlist cards (Playlists page, search results) | New menu |
| Playlist page header | Queue and favourites entries added before rename and the rest |
| Label rows on the Labels page | New menu |
| Label page header | New "more" icon button with a menu, as on the playlist and artist pages |
| Album page header | Queue entries added; its favourites entry exists already |

A collection with nothing to queue (no available tracks, or a music folder that is
not connected) shows no queue or favourites entries.

### Confirmation for large sets

- Every queue action that would add more than 500 tracks asks first, naming how
  many: the new menus, and also large selections in track lists and Songs.
  Play next, Add to queue and #120's action all count.
- The favourites entry on a collection menu asks first when it would like or unlike
  more than 500 tracks.
- On the Favourites playlist (card and page) the favourites entry reads "Remove
  from Favourites" and always asks first, whatever the count, since it unlikes
  every favourite (and unloves them on Last.fm when loves are on).
- The question uses the existing confirmation dialog.

### Phases

**Resolving a collection to tracks** comes first and depends on nothing: any
collection's tracks can be read by its id or path, in the orders above, without its
page being open.

**Queue and favourites with confirmation** builds on it: one path takes those
tracks and an action (Play next, Add to queue, #120's action, the favourites
toggle), applies the 500-track and Favourites-playlist checks, and asks before
acting. The existing track-list and Songs queue actions go through the same check.
It also needs #120's action to exist.

**Menus** come after that: every surface in the table above, each operable by
keyboard.

**Tests and docs** close the change: UI tests for at least the folder and artist
cases, the threshold and the Favourites-playlist question; the UI and playback docs
list where the actions are; manual steps cover what the headless tests can't show
(each menu opening at the pointer and by the Menu key).

## Architecture decisions

- **Collections are resolved by id or path in the app's Rust glue, not from the
  open page.** Today's `queue_playlist_track`, `queue_label_track` and
  `queue_artist_appearance` read the page that is open; cards and rows need the
  same tracks while another page is shown. `queue_album(AlbumId, ...)` already works
  this way and is the model. The artist order is built by the same code that builds
  the artist page's Play list, and the folder order by the same code that lists the
  folder browser, so the menu and the page never disagree.
- **Folders are resolved from the tracks the library knows**, filtered by path
  prefix, as the folder browser already does (`src/folders.rs`), not by reading the
  disk. A folder therefore queues exactly the tracks its row counts.
- **The confirmation lives in Rust, after the tracks are resolved.** Only then is
  the number of available tracks known (counts on cards include missing files and
  appearances). The resolved tracks are held while the dialog is open and sent on
  yes; nothing changes on no or Escape. The threshold (500) is one named constant,
  used by queue and favourites alike, with a test on each side of it.
- **The grids get a menu per kind of card.** `AlbumGrid` and `CardGrid` have one
  `album-menu` switch tied to the album-only `prepare-album` calls; artist and
  playlist cards need their own menus, opened the same way (right click, Menu key,
  Shift+F10) and preparing their favourites state the same way.
- **The favourites invariant stays as it is.** `every_track_and_album_menu_offers_favourites`
  in `tests/ui_invariants.rs` keeps requiring the favourites entry in any menu with
  Play next; the new menus meet it, and its minimum menu count rises.
- **Origin is unchanged.** Tracks taken from Up next report no origin to the play
  history, as today. #120's action carries an origin; its spec asks that a
  collection menu give the collection's own (`folder:<path>`, `artist:<id>`, ...),
  as Play on that page does, so resolving a collection also yields its origin.
- **#120 owns its action.** This change places it in the new menus but defines
  neither its label nor its queue behaviour; both come from #120's spec
  (docs/specs/2026-12-05-add-to-end-of-queue.md on `feature/queue-end`).

## Weaknesses and risks

- **Dependency on #120.** The menus include #120's action, so this change can't
  finish before #120's queue behaviour exists. If #120 is delayed, renamed or
  dropped, the menus change with it. Likely enough to plan for: build #121 after
  #120 merges, or build phases 1-2 and the menus without the third item and add it
  when #120 lands. Which of the two is a sequencing choice left to implementation.
- **Mass favourites in one click.** Below 500 tracks, a slip on an artist or folder
  likes or unlikes up to 500 tracks with no question, and with Last.fm loves on,
  each becomes a love or unlove request. Undoing means the same entry again (it
  flips back only if all were liked). Chosen deliberately to keep the invariant; the
  500 check bounds the worst case.
- **Threshold feel.** 500 is a guess; a prolific artist may ask every time, and a
  499-track folder never does. Cheap to change later since it is one constant.
- **Queue actions on a selection now may ask.** Ctrl+A on Songs then Add to queue
  used to act at once; above 500 it now asks. Existing tests of those actions with
  large selections may need the dialog answered.
- **Merge overlap with #120.** Both changes edit the app's path that sends tracks
  to Up next (#120 adds its action there, #121 the 500-track check). Expect a
  conflict in that glue whichever merges second; small, but certain.
- **Large Up next.** Queuing a music folder root (after confirming) puts thousands
  of entries into Up next, which the saved queue persists. The queue panel shows
  only 100 ahead, so this is a size, not a rendering, question; not measured yet.
- **Folder order versus "path order".** The issue says path order; the browser
  lists subfolders before a folder's own files, case-insensitively. The spec follows
  the browser, so a folder's loose files play after its subfolders.
- **Open question: favourites on large track selections.** The 500 check on the
  favourites entry is decided for collection menus only; whether Add to Favourites
  on a large track selection (Ctrl+A on Songs) should also ask was not discussed and
  stays as today.

## Out of scope

- Menus on the sidebar's playlist and label links (offered, not chosen).
- Other entries on the new card and row menus beyond queue and favourites (rename,
  delete, labels, add to playlist on artist or folder menus).
- The current folder itself (the breadcrumb or page heading in Folders); only
  folder rows get the menu.
- The MCP agent playback tools: agents have no dialog, so the 500-track
  confirmation does not apply to them, and they get no new collection tools here.
- How #120's action behaves (shuffle, repeat, saved queue, queue panel): #120's
  spec.
