# Queue actions on every collection menu: implementation notes

Spec: [2026-12-05-collection-queue-actions.md](../specs/2026-12-05-collection-queue-actions.md).
Issue #121, built on #120 (`feature/queue-end`, "Add to end of queue").

## What was built

- **A collection as a value.** `Collection` (a `CollectionKind` and an id) in
  `ui/player-state.slint`. Albums, artists, playlists and labels by library id,
  Favourites by kind alone, a folder by its row in the folder browser's list, and
  -1 for the collection open on its own page.
- **Reading its tracks.** `LibraryView::collection_tracks`
  (`src/library_view/collections.rs`) gives the tracks in the page's order and the
  origin Play gives that page:
  - an artist: `artist_albums`, each album's tracks, then `artist_appearances`, the
    same list the artist page plays;
  - a playlist: `playlist_entries`; Favourites: `favourites()`, newest first;
  - a label: `label_tracks`;
  - a folder: `FolderBrowser::tracks_under`, which sorts the tracks it holds by a
    key that lists subfolders before files and names with case ignored, as
    `contents` does.
- **Queue.** `PlayerState.queue-collection` → `PlayerService::queue_collection`,
  which leaves out files that are gone and goes through `send_to_queue` with the
  collection's origin key.
- **Favourites.** `Favourites.prepare-collection` and `toggle-collection`, answered
  in `LibraryView` (it holds the hearts and the browsers). They act on every track,
  each once. Album cards and the album page use them too, in place of the former
  `prepare-album` and `toggle-album`.
- **Asking first.** `src/confirm.rs` holds what a yes does and registers
  `Confirmation.answered`. The words are Slint functions on the `Confirmation`
  global (`ask-queue`, `ask-favourites`, `ask-clear-favourites`), so they stay in
  `@tr()`.
  - `send_to_queue` asks above `BIG_CHANGE` (500), so every UI queue action does:
    collection menus, album cards and pages, track selections, the Songs table. The
    agents' tools send their own commands and never ask.
  - `toggle_collection` asks above 500 tracks changing, and always before taking
    everything out of the Favourites playlist.
- **Menus.**
  - `AlbumGrid` and `CardGrid` get `collection-menu` for artist and playlist cards:
    one `ContextMenuArea`, whose label items show only with `album-menu`.
  - The folder list and the label list each get one menu in a `MenuHost`, opened
    for the row right-clicked or focused (`LabelLine` reports the Menu key and a
    right click).
  - The artist, playlist and album pages' More menus get the entries at the top;
    the label page gets a More button of its own.
  - Every place that can lead to the question checks `Confirmation.open` after its
    action and takes the focus back when `answers` goes up. Where the button sits
    under an `if`, the button watches `answers` itself, since an id inside an `if`
    can't be reached from outside it.
  - The queue panel's empty text names every menu that queues.

## How to test

```bash
cargo test -p vcmp-app --test collection_queue --test folders
```

`collection_queue.rs` covers artists (card and page, the same as Play),
playlists, labels, Favourites, the favourites entry, the 500-track question for
each queue action and for favourites, and the Favourites playlist's question.
`folders.rs` covers a folder's order and count, and its favourites entry. The menus
themselves, by pointer and keyboard, are in docs/manual-testing.md ("Queuing whole
collections").

## What is left

- No test opens the new menus by the Menu key or a right click, as no test in the
  suite opens any context menu; the tests call the menus' callbacks, and the
  menus themselves are checked by hand.
- Adding a large track selection to Favourites still doesn't ask (the spec's open
  question).
