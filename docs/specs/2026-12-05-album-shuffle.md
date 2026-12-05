# Album shuffle

Status: agreed
Date: 2026-12-05
Area: vcmp-playback (queue, shuffle), vcmp-app (artist page, library-wide entry point,
player bar, saved queue), possibly vcmp-mcp and vcmp-integrations (shuffle state)

## Context of the change

Shuffle in VCMP works per track only.

- **Engine.** `crates/vcmp-playback/src/queue.rs` keeps a context (a flat list of
  `QueueEntry`: track, artist id, album id) and a play order. `ShuffleMode` is `Off`,
  `True` (independent random picks) or `LessRepeats` (one permutation per cycle that
  keeps the same artist and album apart; `crates/vcmp-playback/src/shuffle.rs`).
  docs/playback.md, "Shuffle", describes both.
- **Album grouping already exists.** `shuffle::Groups` interns each entry's album key.
  The app (`entry()` in `crates/vcmp-app/src/player_service.rs`) fills that key with
  the library's album id. The library keys an album by its MusicBrainz release ID, or
  by album artist plus title; tracks without an album tag go into their artist's
  "Unknown" album (docs/library.md, scan step 6).
- **App.** Shuffle is a persisted on/off switch (`playback.shuffle`) plus a kind chosen
  in Settings, Playback (`playback.shuffle_kind`: fewer repeats or true random);
  `shuffle_mode()` maps the pair to a `ShuffleMode`. Every page's Shuffle button turns
  the switch on and starts its context from a random track (`play_context`). The OS
  media controls (`Control::SetShuffle(bool)`) and the MCP server (`shuffle: bool`,
  `shuffle_kind`) see the same on/off plus kind.
- **Artist page.** Play and Shuffle play one context, `artist:<id>`: the artist's own
  albums, then their appearances on other artists' albums or on no album
  (docs/ui.md, "An artist's page").
- **Whole library.** No action plays the whole library shuffled. The Albums and
  Artists page headers hold a filter field (and on Albums, a Labels filter), with no
  play buttons (docs/ui.md, "Page filters"). The Songs page plays
  every song in its sort order from a clicked row (`play_songs`), so a context the
  size of the library already exists today.
- **Saved queue.** `crates/vcmp-app/src/saved_queue.rs` stores the queue snapshot as
  versioned JSON with its own `Shuffle` enum, written whenever a track starts.

There is no way to hear albums in random order with each album played through, which
is what issue dalibor-osu/vcmp#122 asks for.

## User request

A user asked for the option to shuffle albums, for the whole library and for a
particular artist: the albums are put one after another in random order, while the
songs inside each album keep their order (issue #122, originally in Czech: "moznost
shuffle albums na celou knihovnu a konkretniho artista (zachova poradi pisni v albu ale
nahodne je seradi za sebe)").

## Decisions

### What should album shuffle be in the playback engine: a real shuffle mode, a Settings kind, or just a pre-ordered context?

| Option | What it means |
|---|---|
| New Albums mode (Recommended) | A third ShuffleMode the 'Shuffle albums' actions start; Repeat All reshuffles album order each cycle and the toggle works with it. Needs engine, snapshot and saved-queue changes. |
| Third Settings kind | Settings' Shuffle choice gains 'Albums' beside fewer repeats / true random; every Shuffle button and the toggle then shuffle albums. No new buttons, but you can't have track and album shuffle side by side. |
| One-off ordered context | The app builds the context album-by-album at random and plays it with shuffle off. No engine change; Repeat All repeats the same album order and the toggle shows off. |

**Answer: New Albums mode.**

### How long does Albums mode last once a 'Shuffle albums' action starts it? Today shuffle is one persisted on/off switch plus a Settings kind (fewer repeats / true random).

| Option | What it means |
|---|---|
| This context only (Recommended) | Albums mode belongs to the context that started it; any newly played album, playlist or list drops back to the saved switch and kind. A later Shuffle on a playlist never groups by album by surprise. |
| Sticks until changed | Albums mode replaces the current shuffle until the user turns it off or picks track shuffle; later Shuffle buttons also shuffle albums. Fewer mode switches for album listeners, but surprising on playlists and labels. |

**Answer: This context only.**

### While albums are shuffled, what does the player bar's shuffle toggle show, and what happens when it is clicked off and then on again?

| Option | What it means |
|---|---|
| On; off, then Settings kind (Recommended) | Toggle shows on (with an 'albums' hint in its tooltip/label); off continues in context order; on again uses the Settings kind (track shuffle). Same rule for OS media controls and agents' shuffle on/off. |
| On; off, then albums again | Toggle remembers it was album shuffle for this context and turning it back on reshuffles albums. Keeps the mode, but the toggle then means different things per context. |
| Distinct look; off, Settings kind | Toggle gets its own album-shuffle icon state while albums are shuffled; otherwise as the first option. Clearer, but adds a new icon and visual state for DESIGN.md. |

**Answer: On; off, then Settings kind.**

### On an artist's page, which tracks does 'Shuffle albums' play? Today Play and Shuffle there play the artist's own albums, then their 'Appears on' tracks (on other artists' albums or no album).

| Option | What it means |
|---|---|
| Own albums only (Recommended) | Only albums credited to the artist are shuffled; 'Appears on' tracks are left out. Every group is a whole album, but a guest-only artist's button would play nothing (hidden or disabled there). |
| Appearances by album | Appearances join, grouped by the album they are on, so a compilation slot plays as a one- or few-track 'album' among the real ones. Nothing is lost, but short groups dilute the album feel. |
| Appearances as one block | Own albums shuffled, then all appearances together at the end in their listed order. Mirrors Play's layout, but the end of each cycle is always the same block. |

**Answer: Own albums only.**

### Where does the whole-library 'Shuffle albums' action live? Today no page has a play or shuffle button for the whole library; the Albums page header holds only its filter field.

| Option | What it means |
|---|---|
| Albums page header (Recommended) | A 'Shuffle albums' button beside the Albums filter; one obvious place, next to the grid it shuffles. Users who hide the Albums section from the sidebar lose it. |
| Albums and Artists headers | The same button on both pages (the issue mentions both). Easier to find, but two places to keep identical, and on Artists it isn't obvious it means every album. |
| Player bar / queue panel | A library-wide action reachable from any page, e.g. in the queue panel's menu. Always available, but hidden from people browsing albums. |

**Answer: Albums and Artists headers.**

### When the Albums filter has text in it, what does that button shuffle?

| Option | What it means |
|---|---|
| The filtered albums (Recommended) | Shuffles exactly the albums the grid shows; an empty filter means the whole library. Doubles as 'shuffle these albums' (e.g. a genre or decade typed into the filter). |
| Always the whole library | The filter only affects browsing; the button always shuffles every album. Predictable, but the grid and what plays can disagree. |

**Answer: The filtered albums.**

### What does 'Shuffle albums' in the Artists page header play? That page has its own filter and lists album artists by default, or everyone credited with 'All artists'.

| Option | What it means |
|---|---|
| Albums of shown artists (Recommended) | The albums of the artists the grid shows (filter applied), each artist's own albums only, as on an artist page. Consistent with the Albums button's 'what you see' rule. |
| Every album, ignore filter | Same as the Albums button with an empty filter: the whole library. Simple, but on a filtered Artists page what plays doesn't match the grid. |

**Answer: Albums of shown artists.**

### How random is the album order in each cycle? With the whole library, a plain shuffle often puts two albums by the same artist back to back.

| Option | What it means |
|---|---|
| Keep same artist apart (Recommended) | Like 'fewer repeats' for tracks: albums by the same album artist are kept out of adjacent slots where possible, including across cycles. Reuses the existing spreading code; no effect on a single artist's page. |
| Plain random permutation | Every album order equally likely. Simplest and easiest to test, but same-artist runs are common in big libraries. |

**Answer: Plain random permutation.**

### Do AI agents (MCP) and the OS media controls get album shuffle in this change?

| Option | What it means |
|---|---|
| Report only (Recommended) | They see shuffle as on while albums are shuffled, and agents' state names the album kind; starting album shuffle stays a UI action. Smallest change; an agent tool can come later. |
| Agents can start it | Also an MCP way to start album shuffle (e.g. a shuffle_albums option on play tools). Agents get parity now, but the MCP tool surface and docs/mcp.md grow. |

**Answer: Report only.**

### Correction: the Albums filter matches only album title and artist (not genre or year, as my earlier example said). With the Labels filter on (it keeps an album when any of its tracks has the label), what does 'Shuffle albums' play?

| Option | What it means |
|---|---|
| Every track of shown albums (Recommended) | Each album the grid shows plays whole; the label only picks which albums. Matches 'shuffle the albums I see'. |
| Only labelled tracks | Only the tracks carrying the picked labels, still grouped by album and in track order. Closer to 'shuffle my tagged music', but albums play partially. |
| Ignore filters entirely | Change the earlier answer: the Albums button always shuffles the whole library, whatever is typed or picked. |

**Answer: Every track of shown albums.** The earlier answer (the filtered albums)
stands after the correction.

## High-level plan

**1. The Albums shuffle mode in the engine.** `ShuffleMode` gains an `Albums` mode.
Each cycle plays the context's albums in a plain random permutation, and each album's
tracks in the order the context lists them. Repeat All starts a new permutation per
cycle. Repeat off stops after the cycle, and Repeat one works as it does today. Turning
the mode off continues in context order after the current track, as for the other
modes. The snapshot carries the mode, and so does the saved queue. Queue tests check
that every album stays contiguous and in context order within a cycle, and that the
album order varies. This phase depends on nothing else.

**2. The per-context lifetime and the toggle in the app.** A "Shuffle albums" action
starts its context in Albums mode without touching the saved shuffle switch or kind.
The next context played starts with the saved switch and kind again. While Albums mode
is on, the player bar's toggle shows on, and its accessible label and tooltip say that
albums are shuffled. Turning it off gives Off. Turning it on again gives the Settings
kind, and the switch is saved as it is today. A restored saved queue brings Albums
mode back for its own context. This phase depends on phase 1.

**3. The entry points.** Each is a "Shuffle albums" button, keyboard-operable, with
its string in `@tr()`:

- **Artist page**, beside Play and Shuffle: the artist's own albums. "Appears on" is
  left out, and an artist with no albums of their own has no usable button there.
- **Albums page header**, beside the filter: the albums the grid shows, with the typed
  filter and the Labels filter applied, each played whole. That is the whole library
  when no filter is set.
- **Artists page header**: the own albums of the artists the grid shows, with the
  filter and the "All artists" choice applied.

Every context is built album by album, each album's tracks in disc and track order,
the library's usual album order. This phase depends on phase 2.

**4. Reporting to the OS and agents.** The OS media controls report shuffle as on
while albums are shuffled. The MCP playback state names album shuffle, but agents
cannot start it, and setting shuffle on or off through either follows the toggle's
rule. This phase depends on phase 2.

**5. Documentation.** docs/playback.md ("Shuffle", the snapshot and saved queue),
docs/ui.md (the three buttons, the toggle's label) and docs/mcp.md (the reported
state) change with the code. docs/manual-testing.md gains a check of the toggle and
the OS media controls during album shuffle. This runs alongside each phase.

## Architecture decisions

- **Album shuffle is a `ShuffleMode`, not a pre-ordered context.** Repeat All
  reshuffles the album order, and the toggle, snapshot, OS media controls and agents
  all see a real shuffle state. A pre-ordered context would repeat one album order
  forever and show shuffle as off while playing randomly. The cost is a new variant
  in every exhaustive `match` on `ShuffleMode`, and in the saved queue's format.
- **The engine groups by the album key it already has.** `QueueEntry.album` already
  holds the library album id, and `shuffle::Groups` already interns it, so no new data
  crosses into vcmp-playback. An entry without an album key is a group of its own,
  as it is for "less repeats" today. Album identity stays the library's rule
  (MusicBrainz release ID, or album artist plus title, or the artist's Unknown album).
- **Order inside an album is the context's order.** The engine has no track numbers,
  so the app supplies each context sorted album by album, by disc and track. The
  engine takes each album's tracks in context order, even if they are not adjacent in
  the context, so an album is never split within a cycle.
- **The per-context lifetime lives in the app, not the engine.** The engine holds one
  current mode, as it does today. The app sends Albums together with the context that
  asked for it, and the saved switch and kind with every other context. Album shuffle
  therefore never writes `playback.shuffle` or `playback.shuffle_kind`, and Settings
  keeps offering only the two track kinds. The command that plays a context should
  carry the mode with it, so that no track can start in the wrong mode between two
  commands.
- **The saved queue gets an `albums` shuffle value.** A queue saved during album
  shuffle restores in album shuffle, with its context. The format's version stays 1,
  because older data still reads, but a build without the value cannot read a queue
  saved during album shuffle (see the risks).
- **"Report only" means output types only.** The OS media controls' state is a plain
  `shuffle: bool`, so the OS just sees shuffle on. Only the MCP state names album
  shuffle. Its `ShuffleKind` enum serves both as input (`set_playback_options`) and
  as output (the playback state), so album shuffle is reported through an output-only
  field or type. Adding an `Albums` variant to the shared enum would let agents set
  it. The inputs (`shuffle: bool`, `shuffle_kind`, `Control::SetShuffle(bool)`) gain
  no album value.
- **The restored queue's mode beats the saved switch.** At startup the app sends the
  saved switch and kind first and restores the saved queue after it, so a queue saved
  in album shuffle comes back in album shuffle. The toggle then has to follow the
  restored mode, not the saved switch.
- **Changing the kind in Settings during album shuffle** saves the kind and leaves
  album shuffle playing until the toggle or a new context ends it. Today changing the
  kind re-sends the mode whenever shuffle is on, which would end album shuffle. This
  rule follows from "this context only" and was not asked separately.
- **Tests enforce the invariant.** In every cycle each album is one contiguous run in
  context order. Over seeds the album order varies. Toggling off continues in context
  order. A new context drops back to the saved mode. A snapshot round-trips with
  Albums mode.

## Weaknesses and risks

| Risk | Likelihood | Cost | What reduces it |
|---|---|---|---|
| **Whole-library context size.** The Albums button with an empty filter sends tens of thousands of tracks. The saved queue writes the whole context as JSON at every track start, perhaps a few MB per write. This already happens with the Songs page's play, but album shuffle makes it routine | Medium | Disk writes and a short pause at each track start on slow disks | Measure the encode and write time with a large library before release; if it shows, save less often or only when the context changes. Not changed by this spec |
| **Same album twice in a row across cycles.** With a plain permutation, the album that ends one cycle can start the next under Repeat All. Same-artist albums also often sit side by side | Certain in small contexts, rare in large ones | An album heard twice in a row | The owner chose plain random; revisit (for example, never repeat the last album first) if users report it |
| **Older builds and the saved queue.** A build without the `albums` value fails to decode a queue saved during album shuffle, logs a warning and starts empty | Low (downgrades are rare) | The queue is lost once | Accepted; noted in the release notes if needed |
| **Unknown albums count as albums.** An artist's Unknown album (tracks with no album tag) is shuffled as one album, in the library's order for it, which may not be meaningful | Medium in untidy libraries | An odd "album" in the mix | Accepted; the library check already points at missing album tags |
| **What the filters can express.** The Albums filter matches album title and artist only (docs/ui.md, "Page filters"), not genre or year. Under a Labels filter the whole album plays, as decided, so tracks without the label play too. The context must come from exactly the grid's list, not a re-query, or the two can disagree | Medium | Users expecting genre filtering, or only labelled tracks | Build the context from the list the grid shows; filtering by genre or year is a separate change |
| **Guest-only artists.** On their page "Shuffle albums" has nothing to play | Certain for such artists | A dead button | Hide or disable it when the artist has no own albums; the exact choice is left to the UI work |
| **The toggle's hint is easy to miss.** The toggle looks the same for track and album shuffle; only its label and tooltip differ | Medium | Users unsure what kind of shuffle is on | The queue panel shows albums playing through, which makes it visible. A distinct icon state was offered and not chosen |

Open questions left on purpose:

- The name the queue panel shows for the two library-wide contexts, and their origin
  keys in the play history, are settled with the UI work, following the existing
  `artist:<id>` style.

## Out of scope

- Agents starting album shuffle, or an MCP tool for it (agents only see it).
- An "Albums" choice in Settings' Shuffle kind, and making album shuffle stick across
  contexts.
- Keeping same-artist albums apart in the album order.
- Album shuffle for playlists, labels, search results, the Songs page or folders.
- "Appears on" tracks in an artist's album shuffle.
- A distinct icon or visual state for the shuffle toggle.
- Changing how often or how much the saved queue writes.
- Filtering albums by genre or year, and playing only the labelled tracks of an album.
