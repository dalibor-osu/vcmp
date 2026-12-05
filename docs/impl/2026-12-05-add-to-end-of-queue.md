# Add to end of queue: implementation notes

Spec: [2026-12-05-add-to-end-of-queue.md](../specs/2026-12-05-add-to-end-of-queue.md).
Issue #120.

## What was built

- **Queue** (`crates/vcmp-playback/src/queue.rs`). A third list, `later`, of
  `LaterEntry` (a `QueueEntry` and an optional origin), and `QueueSlot::Later` for
  the current track and history.
  - `at_context_end(position)` decides where Later plays: no context track left, a
    repeat cycle starting there (`cycle_starts`, or the end of `order`), or under
    true shuffle a multiple of the context's length after `pass_start`.
  - `pass_start` is an `i64`, so that compaction can move it below 0 and keep the
    pass boundaries exact.
  - `view()` splits the context into `upcoming` (before Later, at most 100, the rest
    counted in `upcoming_more`) and `then` (after Later). `skip_to` counts over Up
    next, `upcoming`, Later and `then`.
- **Engine commands.** `AddToEnd { entries, origin }`, `RemoveFromLater`,
  `MoveInLater` and `ClearLater`. `Restore` now carries a `Box<PlaybackSnapshot>`,
  since the larger snapshot made `Command` too big for clippy's
  `large_enum_variant`.
- **App.**
  - The UI's queue callbacks take a `QueueAt` (`next`, `end`, `last`) in place of
    the `next` bool.
  - "Add to end of queue" is on album cards, album page tracks, `TrackList` (Songs,
    Folders files, search, artist, playlist and label pages) and the queue panel's
    context rows.
  - `PlayerService::send_to_queue` sends the page's origin key with it.
  - The panel gets `PlayerState.later` (`LaterRow`, with a heading flag per run of
    one origin), `then` and `upcoming-more`.
  - Saved queues are version 2; version 1 still loads.
- **MCP.**
  - `queue_tracks` takes `at: last`, with the origin `agent:<name>`.
  - `get_now_playing` lists `later` with positions after every upcoming track, and
    counts `upcoming_more` into `more_upcoming`.
  - `edit_queue` can remove and move Later entries and clear them (`clear_later`).
  - `Control::Remove` and `Control::Move` take panel positions, and the app works
    out which part they are in.

## How to test

- `cargo test -p vcmp-playback --lib queue::` covers Later with every shuffle and
  repeat mode, origins, editing, previous, skip to, the view, snapshots and
  compaction.
- `cargo test -p vcmp-app --test player -- end_of_queue add_to_end` covers the album
  card action and the panel.
- `cargo test -p vcmp-app --test agents` and `cargo test -p vcmp-mcp --test server`
  cover the agent tools.
- `saved_queue` unit tests check the version-1 load.
- docs/manual-testing.md, "Add to end of queue", lists what only a person can check.

## Left

- #121 adds the action to the collection menus it creates (folders, artists,
  playlists, labels, album page header, search cards).
- A Later entry added from Favourites has no `from` in `get_now_playing`, since
  MCP's `Context` has no favourites kind. The play history and the panel name it.
