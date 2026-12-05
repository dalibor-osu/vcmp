# Album shuffle

Spec: docs/specs/2026-12-05-album-shuffle.md
Date: 2026-12-05
Status: implemented, waiting for the full test suite
Area: vcmp-playback (queue, shuffle, `Command::PlayContext`), vcmp-app (player
service, library view, saved queue, artist page, Albums and Artists pages, player bar,
queue panel), vcmp-mcp (playback state), docs

## What was done

- **Engine.** `ShuffleMode::Albums`: each cycle is `shuffle::albums`, which groups the
  context by its album key (the library album id), puts the albums in a plain random
  order (`Rng::shuffle`) and keeps each album's tracks in context order. Starting from
  a track, or turning the mode on mid-album, plays the rest of that album first
  (`Queue::extend_albums_after`). Repeat All draws a new permutation per cycle.
- **Per context.** `Command::PlayContext` has a `shuffle: Option<ShuffleMode>` field,
  applied through `Queue::set_context_with_shuffle` without reordering the context
  being replaced. The app always sends it: `Albums` from "Shuffle albums", and
  otherwise `PlayerService::saved_shuffle_mode` (the saved switch read from the
  settings, plus the Settings kind). Agents' plays send the saved mode too.
- **App.** `PlayerState.shuffle-albums(AlbumShuffle)` with `AlbumShuffle` `artist`,
  `albums` or `artists`:
  - `artist` plays the open artist's own album tracks, without "Appears on", with
    origin `artist:<id>`.
  - `albums` uses `LibraryView::shown_albums_tracks`: the library's tracks whose
    album the Albums grid shows. Origin `albums`.
  - `artists` uses `LibraryView::shown_artists_album_tracks`: the tracks of albums
    whose album artist the Artists grid shows. Origin `artists`.
  - The new origins have `QueueSource` values ("Next from shuffled albums", "Next from
    shuffled artists' albums") and no agent context.
- **Toggle.** `PlayerState.album-shuffle` follows `QueueView.shuffle`. The toggle is
  named "Shuffle albums" meanwhile. Changing the kind in Settings during album
  shuffle saves it without re-sending the mode.
- **Saved queue.** `albums` is a new value of its `shuffle` field; the version stays 1.
- **MCP.** `Status.album_shuffle` and `get_now_playing`'s `album_shuffle`.
  `shuffle_kind` stays the Settings kind, and `repeats` ignores a `true_random` kind
  while albums are shuffled. Agents have no way to start album shuffle.
- **Buttons.** "Shuffle albums" on the artist page (when they have albums of their
  own), in the Albums header (while the grid shows albums) and in the Artists header
  (while it shows artists).
- **Docs.** docs/playback.md (Shuffle, saved queue), docs/ui.md (artist page, page
  filters, player bar), docs/mcp.md, docs/manual-testing.md.

## How to test

**Automated coverage.** New tests:

- `queue::tests::album_shuffle_keeps_albums_whole_and_varies_their_order`,
  `album_shuffle_from_a_track_finishes_its_album_first` and
  `album_shuffle_turned_on_finishes_the_current_album`. Albums is also in
  `every_mode_combination_plays_what_it_promises` and `snapshots_round_trip`.
- `artists::shuffle_albums_plays_the_artists_own_albums_for_this_context_only` and
  `shuffle_albums_on_the_artists_page_plays_the_shown_artists_albums`.
- `player::album_shuffle_shows_on_and_the_toggle_leaves_it`.
- `saved_queue::tests::a_snapshot_comes_back_unchanged` (albums value).
- vcmp-mcp `server` (the `album_shuffle` field, and `repeats` during album shuffle).

The vcmp-playback queue tests were run here. At the owner's request the rest of the
suite was not, because other sessions are working in parallel; it runs later,
together with their work.

**Setup.** `VCMP_HOME=target/try cargo run -p vcmp-app` with a copied library of a
few artists, at least one with several albums.

**Steps.** These are the album shuffle item in docs/manual-testing.md:

1. Open an artist with several albums and press "Shuffle albums". The queue panel
   lists their albums one after another, each in track order, with no "Appears on"
   tracks. The shuffle toggle is on and is named "Shuffle albums".
2. Press it again: a different album order.
3. Turn the toggle off: play goes on in album order. Turn it on: tracks shuffle by
   the Settings kind.
4. Play any album normally: shuffle is as it was before step 1.
5. On the Albums page, type a filter and press "Shuffle albums": only those albums
   play, each whole. Do the same with a label picked.
6. On the Artists page, filter to two artists and press "Shuffle albums": their own
   albums only.
7. Quit during album shuffle and start again: the queue comes back in album shuffle.

## What is missing

- The full workspace test suite, clippy over the whole workspace, and the manual
  checks above.
- Same-artist albums are not kept apart, and the album that ends a cycle can start
  the next one under Repeat All. Both follow from the owner's choice of a plain
  permutation.
- The saved queue still writes the whole context at every track start. Shuffling the
  whole library makes that routine, and it was not measured here.
