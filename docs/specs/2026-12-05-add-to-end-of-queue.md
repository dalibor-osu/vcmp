# Add to end of queue

Status: agreed
Date: 2026-12-05
Area: vcmp-playback (`Queue`, engine commands, snapshot), vcmp-app (track and album
menus, queue panel, saved queue, play history), vcmp-mcp (agent queue tool)

## Context of the change

GitHub issue #120. The play queue (`crates/vcmp-playback/src/queue.rs`,
[docs/playback.md, "Queue"](../playback.md#queue)) has two parts:

- the **context**: the album, playlist or list that was started. It has one
  `origin` key ("album:42"), and a play `order` that holds shuffle and the repeat
  cycles;
- **Up next**: a manual list that always plays before the context continues.

"Play next" puts tracks at the front of Up next and "Add to queue" appends them to
it (`Command::PlayNext`, `Command::AddToQueue`). Both are sent from the menus of:
album cards (`album-grid.slint`), album page tracks, Songs and Folders rows, and
queue panel rows. MCP's `queue_tracks` sends them as `at: next | end`.

There is no way to say "after what is playing now", which is what the report asks
for.

Related pieces this change touches:

- the play history logs each play with `NowPlaying.origin`; Up next tracks log NULL
  ([docs/library.md, "Play history"](../library.md#play-history));
- the queue is saved across restarts as versioned JSON (`crates/vcmp-app/src/saved_queue.rs`);
- the queue panel shows "Next in queue" (Up next, editable) and then "Next from
  <origin>", up to `QueueView::LIMIT` (100) tracks ahead;
- the MCP tools `get_now_playing` and `edit_queue` address entries by the panel's
  positions ([docs/mcp.md](../mcp.md)).

Sibling issue #121, which has its own spec, adds the queue actions to every
collection menu (folders, artists, playlists, labels) and names this action as one of
them.

## User request

A user reported that when they play an album and want to add another one to the
queue, it is added right after the song that is playing instead of at the end of the
queue. They asked for this to change, or for an "add last" option.

The owner's issue explains that this is the designed behaviour, and proposes a third
action, "Add to end of queue" (or "Play last"), that adds tracks after the context's
remaining tracks while Play next and Add to queue stay as they are. The issue lists
what has to be decided first:

- where the tracks live in `Queue`;
- shuffle, including what "the end" means under True shuffle;
- Repeat All;
- the origin reported to the play history;
- the saved queue;
- how the queue panel shows the added part, and whether it can be reordered and
  removed like Up next;
- whether the MCP agent playback tools get the action.

The issue counts it done when:

- every menu that offers Play next and Add to queue (album cards, album page tracks,
  Songs, Folders files, queue panel) also offers the new action;
- queue tests cover it with shuffle and repeat on and off;
- docs/playback.md describes the new semantics.

The owner asked for a spec agreed through brainstorming before any code.

## Decisions

### What should change: add a third action that appends after the current context's remaining tracks, or change what "Add to queue" itself does?

| Option | What it means |
|---|---|
| Third action (Recommended) | Keep Play next and Add to queue as they are, add a new item; menus grow by one, no existing behaviour changes |
| Redefine Add to queue | Add to queue goes after the context, Play next stays the only way into Up next; menus stay short, but an ordered Up next can no longer be built by appending |
| Setting for Add to queue | A Settings option picks where Add to queue puts tracks; no new menu item, but the same click means different things on different setups |

**Answer: Third action**

### What should the new action be called in menus (if a new action is added)?

| Option | What it means |
|---|---|
| Add to end of queue (Recommended) | Reads as the sibling of Add to queue and says where the tracks go; the longest label in the menu |
| Play last | Short and pairs with Play next; less obvious that it comes after the album that is playing |
| Play after current album | Most precise when an album plays, but wrong-sounding when a playlist, label or Songs is the context |

**Answer: Add to end of queue**

### Where do "Add to end of queue" tracks live in the queue? Today the queue is Up next (always first) plus one context (album/playlist/list) with a single origin and its own shuffle/repeat order.

| Option | What it means |
|---|---|
| Separate Later list (Recommended) | A third part after the context, plays once the context ends; each batch keeps its own origin and gets its own panel section, but True shuffle and repeat never end the context, so 'the end' needs defining |
| Extend the context | Tracks join the context itself; shuffle and repeat include them for free, but the context has one origin, so album B's plays are logged as album A and shown under 'Next from A' |
| Chain of contexts | Each added batch becomes its own context with its own origin, order and shuffle, played when the previous one ends; most faithful, biggest change to Queue, snapshot and panel |

**Answer: Separate Later list**

### With Repeat All (or Repeat One, where Next wraps the same way) the context never ends. When does the Later list play?

| Option | What it means |
|---|---|
| After this cycle (Recommended) | At the end of the cycle playing, Later plays once and is used up, then the context starts its next cycle; Later is reachable, but repeat no longer means 'only this album' |
| Waits for repeat off | Later plays only when the context truly ends; simplest rule, but with repeat on the added tracks never play and the panel must say why |
| Repeats with context | The repeating cycle becomes context + Later, played again each time; nothing is used up, but Later then behaves like part of the album |

**Answer: After this cycle**

### True shuffle draws picks forever, so the context never ends. When does the Later list play?

| Option | What it means |
|---|---|
| After one pass (Recommended) | A pass is as many picks as the context holds (as get_now_playing already lists one); Later plays after it, then picks continue; reachable, but the point is arbitrary |
| Waits for shuffle change | Later plays only once True shuffle is off and the context ends; never plays otherwise, the panel must say why |
| Right after Up next | Under True shuffle there is no end, so Later plays straight after Up next; the added tracks play soon, but 'end of queue' then means nothing |

**Answer: After one pass**

### Is the Later list itself shuffled when shuffle is on?

| Option | What it means |
|---|---|
| Kept in order (Recommended) | Shuffle applies to the context only, as for Up next; an added album plays in album order |
| Shuffled too | Later follows the shuffle mode as a group of its own; matches 'shuffle is on', but an added album no longer plays in order |

**Answer: Kept in order**

### Which origin do tracks from the Later list report to the play history? Today a context's tracks report its key ("album:42") and Up next tracks report none (NULL).

| Option | What it means |
|---|---|
| The batch's own origin (Recommended) | Album B added to the end logs 'album:B', as if B had been played; needs each Later batch to carry its origin (album card, artist, playlist...), track menus give a weaker one |
| None, like Up next | Later tracks log NULL as Up next does; nothing new to carry, but the history loses where they came from |
| The context's origin | Logged as the album that was playing; simplest to read later, but wrong: album B's plays count as album A's |

**Answer: The batch's own origin**

### When the user starts a new context (presses Play on another album, playlist, Songs...), what happens to the Later list?

| Option | What it means |
|---|---|
| Kept (Recommended) | Later survives and plays after the new context, as Up next survives today; keeps the 'play this later' intent, but stale additions can linger until cleared |
| Cleared | Later belongs to the context it was added after and goes with it; no leftovers, but a quick Play elsewhere silently throws the added albums away |

**Answer: Kept**

### Once the context and the Later list have both played out and the player stopped, what does Play do? Today it starts the context over.

| Option | What it means |
|---|---|
| Restart the context (Recommended) | Unchanged: the original context starts over, Later is used up; simple, though the last thing heard was the Later list, not the context |
| Replay the last batch | The last Later batch becomes the context and starts over; matches what was heard last, but contexts then change without the user choosing one |
| Nothing | Play does nothing until something new is chosen; no surprise replay, but a change from today's behaviour for every queue |

**Answer: Restart the context**

### How does the queue panel show the Later list? It appears where it plays: after the context's remaining tracks (or after the cycle/pass playing, when repeat or True shuffle is on).

| Option | What it means |
|---|---|
| Heading per batch (Recommended) | Each batch under its own heading, e.g. 'Then from <album>', in the style of 'Next from <album>'; shows where each part came from, more headings when many single tracks were added |
| One section | A single 'At the end of the queue' section listing every Later track; tidy, but the origin of each part is not shown |

**Answer: Heading per batch**

### Can the Later list be edited in the panel?

| Option | What it means |
|---|---|
| Like Up next (Recommended) | Rows get Remove from queue, Move up and Move down within the Later list, plus the existing Play, Play next and Add to queue; consistent, more menu work |
| Remove only | Rows can be removed but not reordered; less to build, but fixing the order means removing and re-adding |
| Read-only | Shown but not editable, like the context's own tracks; least work, but a wrong addition can only be skipped |

**Answer: Like Up next**

### The panel's Clear button today clears Up next. What about the Later list?

| Option | What it means |
|---|---|
| Its own Clear (Recommended) | Later gets a Clear button of its own and Up next's Clear stays as it is; no surprise loss, one more button |
| One Clear for both | The existing Clear empties Up next and Later together; one button, but it now throws away more than it used to |

**Answer: Its own Clear**

### MCP's queue_tracks already has `at: next | end`, where `end` means the end of Up next. How do agents get Add to end of queue?

| Option | What it means |
|---|---|
| New value `last` (Recommended) | `at: next \| end \| last`, `end` keeps its meaning and stays the default; existing agents behave the same, the tool description explains the three places |
| Redefine `end` | `end` becomes after the context and a new `up_next` value takes the old meaning; reads more naturally, but silently changes what existing agents do |
| Not for agents yet | Only the window gets the action in this change; less to build and test, agents catch up later |

**Answer: New value `last`**

### Do agents see and edit the Later list (get_now_playing, edit_queue)?

| Option | What it means |
|---|---|
| See and edit (Recommended) | get_now_playing lists Later batches with their origins where they play; edit_queue can skip to, remove and move Later entries and clear Later, as the panel can |
| See only | get_now_playing lists Later, edit_queue stays Up next only; agents can't undo a wrong addition |

**Answer: See and edit**

### The queue panel lays out at most 100 tracks ahead, so behind a long context (Songs, a big playlist, Repeat All laid out several cycles) the Later list would fall outside it. Is Later always shown?

| Option | What it means |
|---|---|
| Always shown (Recommended) | The context part stops at the limit with a line like '120 more from <origin>', then the Later batches follow; additions are always visible and editable, the panel gets one more row type |
| Only within 100 | Later appears only if it falls inside the 100 tracks ahead; nothing new to build, but after adding to a long context the tracks seem to vanish |

**Answer: Always shown**

## High-level plan

**Queue semantics.** The playback crate's queue gains a third part, the Later
list. It plays once the context ends, at the end of the cycle playing under repeat,
or after a pass under True shuffle. Previous, skip to, the next-track lookahead, the
view and the snapshot all take it into account, and the engine gets a matching
command. Queue tests cover it with every shuffle mode and every repeat mode. This
phase depends on nothing, and every other phase depends on it.

**App actions and persistence.** Every menu that offers Play next and Add to queue
gets "Add to end of queue". The menus are album cards, album page tracks, the shared
track list (Songs, Folders, artist, playlist and label pages) and queue panel rows.
The action sends the tracks with the origin of the place it was chosen from. The
play history logs that origin, and the saved queue keeps Later across restarts.
Depends on the queue phase.

**Queue panel.** Later batches appear where they play, each under its own heading.
The context part stops at the 100-track window with a count line, so Later is always
visible. Later rows can be removed and moved, and Later has its own Clear. The panel
stays keyboard operable and translatable. Depends on the queue phase and can run
beside the app phase.

**Agents.** The MCP queue tool gains the new place. The now-playing tool lists Later,
and the queue-editing tool can change Later. Depends on the queue and app phases.

**Documentation.** The playback, UI, MCP and library documentation and the manual
test list change in the same changes as the behaviour.

**Coordination with #121.** The owner decided that #121 puts "Add to end of queue",
with this spec's label and semantics, into the collection menus it adds:
- subfolder rows in Folders;
- artist cards and the artist page header;
- playlist cards and the playlist page header;
- label rows and the label page;
- the album page header;
- search result cards.

This change covers only the menus that already offer Play next and Add to queue.

## Architecture decisions

**Later is a third part of `Queue`, not part of the context.** It plays after the
context and keeps its own origins. The context's one origin, order and
`cycle_starts` stay untouched.
- Extending the context would have logged album B's plays as album A's, and put them
  under "Next from A".
- A chain of contexts would have given every batch its own order and shuffle state,
  far more than in-order playback needs.

**The origin is stored per entry, not per batch.** Each Later entry is a
`QueueEntry` plus an optional origin.
- The panel draws a heading over each run of adjacent entries with the same origin.
- Removing or moving an entry needs no batch bookkeeping, and a moved entry keeps
  its own origin.
- Consequence: two separate additions from the same place, one after the other,
  share one heading. That reads as intended.
- `QueueEntry` itself stays unchanged, since the context and Up next carry no
  per-entry origin.

**Play order.** Up next always comes first. Then:

| Situation | Later plays |
|---|---|
| Repeat off, shuffle off or Less repeats | when the context has no track left |
| Repeat All or Repeat One | at the end of the cycle playing (the first cycle boundary ahead of the cursor), then the context starts its next cycle |
| True shuffle | after the pass playing, then picks continue |
| No context | straight after Up next, as Add to queue would |

- **True-shuffle passes.** A pass is as many picks as the context holds. Passes
  count from the moment the context started, or True shuffle was turned on, and
  start again after Later has played. If Later is empty at a boundary, nothing
  happens there.
- **Each Later track plays once.** It leaves the list when it becomes current.
  Later is kept in the order it was added: shuffle never applies to it, and repeat
  never replays it. Repeat One still replays a Later track when it ends, as it
  replays any current track.

**Lifetime.**
- A new context keeps Later, as it keeps Up next.
- Previous returns a track that came from Later to the front of Later, with its
  origin, mirroring the Up next rule.
- After everything has played out, Play restarts the context as today. Later is
  empty by then.

**Origins sent by the menus.** The action sends the key that Play would use in the
same place (`album:<id>`, `songs`, `folder:<path>`, ...). A queue panel row sends
its own origin: the context's for a context row, none for an Up next row, its own
for a Later row. Agents send `agent:<name>`. `NowPlaying.origin` reports the Later entry's origin, and Up next tracks still report
none.

**View and positions.** The queue view lists, in play order:
1. Up next;
2. the context tracks up to where Later plays, at most `QueueView::LIMIT`, with a
   count of the rest;
3. Later, in full;
4. when the context goes on (repeat, True shuffle), further context tracks, up to
   what remains of the limit.

When Later is empty, the view is today's view. Positions for skip to, the panel and
`edit_queue` count the listed entries in that order:
- the hidden context tracks have no position;
- skipping to a Later entry drops them, without history, as skip to drops entries
  today.

**Saved queue.** The snapshot carries the Later entries with their origins, the slots
of the current and history tracks that came from Later, and the True-shuffle pass
count.
- A queue saved before this change must load, with an empty Later list. The current
  decoder rejects any other version, so a version bump must keep reading version 1.
- An older VCMP opening a newer snapshot fails to restore it, as it does today for
  an unknown version.

**MCP.**
- `queue_tracks` gains `at: last`. `end` keeps meaning the end of Up next and stays
  the default, so existing agents behave as before.
- `get_now_playing` lists Later as its own part, with origins.
- `edit_queue`'s remove, move and clear apply to Later the same way they apply to Up
  next. A move stays within the part the entry is in.

**Invariants the queue tests enforce.**
- Up next always plays before Later.
- No Later track plays before the context's end, cycle boundary or pass boundary.
- Each Later track plays exactly once.
- Later survives a new context.
- Previous returns a Later track to the front of Later.
- A snapshot round-trips with Later present, and a version-1 snapshot loads.

## Weaknesses and risks

| Risk | Likelihood | Cost | What reduces it |
|---|---|---|---|
| Behind a long context (Songs with thousands of tracks, a True-shuffle pass of a big playlist), the end is far away, so Later takes a long time to play | Likely for large contexts | The action looks like it does nothing | The panel always shows Later and how many tracks come first, and skip to on a Later entry gets there. Revisit if reported |
| The True-shuffle pass boundary is a rule users can't see | Medium | Later starts at a moment that looks random | The panel shows Later exactly where it will play, as true-shuffle picks are already fixed one ahead |
| Repeat All no longer means only this album once something is added to the end | Low: the user asked for it | Confusion if someone expects repeat to ignore Later | docs/playback.md states the rule |
| `edit_queue` and skip-to positions after the context shift, because Later sits between cycles | Low | An agent that cached positions acts on the wrong entry | Agents are told to read positions from `get_now_playing`, which is current |
| A very large Later list (an artist or an agent's 500 tracks, several times) makes the panel slow, since Later is shown in full | Medium once #121 adds artist and folder menus | Panel lag | Measure with a few thousand Later entries. If needed, cap Later rows the same way as the context, with a count |
| Three queue items make every menu longer | Certain | Slightly slower menu scanning | Accepted with the decision for a third action |
| Downgrading VCMP after saving a queue with Later | Rare | The saved queue is not restored once | Same as any saved-queue version change today |
| #121 and #122 (album shuffle, also being brainstormed) change the same menus and shuffle rules | Medium | Merge conflicts, or a cycle definition that disagrees with this spec | The shared label is noted for #121. #122's spec should say what a cycle is under its mode, so "end of the cycle" stays defined |

Left open on purpose:
- the exact panel wording ("Then from <origin>", "N more from <origin>", the
  heading for entries with no origin);
- the name of the engine command.

Both are settled in the implementation, under the docs/ui.md rules.

## Out of scope

- Changing what Play next and Add to queue do.
- The collection menus that #121 adds (subfolders, artists, playlists, labels, the
  album page header, search result cards). That change adds this action to them,
  as the owner decided.
- Shuffling the Later list, or repeating it with the context.
- A setting that changes where Add to queue puts tracks.
- Moving entries between Up next, Later and the context, and drag and drop
  reordering.
- Saving the Later list as a playlist, and a keyboard shortcut for the action.
