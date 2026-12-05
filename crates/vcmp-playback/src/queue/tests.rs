use super::*;
use crate::track::TrackRef;

fn track(name: &str) -> QueueEntry {
    QueueEntry::new(TrackRef::local(format!("/music/{name}")))
}

fn album(n: usize) -> Vec<QueueEntry> {
    (0..n).map(|i| track(&format!("t{i}"))).collect()
}

fn name(entry: Option<&QueueEntry>) -> Option<String> {
    entry.map(|e| e.track.id.trim_start_matches("/music/").to_owned())
}

fn names(entries: &[QueueEntry]) -> Vec<String> {
    entries.iter().map(|e| name(Some(e)).unwrap()).collect()
}

/// Plays tracks to their end until the queue runs out or `limit` tracks played.
fn play_out(queue: &mut Queue, limit: usize) -> Vec<String> {
    let mut played: Vec<String> = name(queue.current()).into_iter().collect();
    while played.len() < limit {
        match name(queue.advance(Advance::Ended)) {
            Some(n) => played.push(n),
            None => break,
        }
    }
    played
}

fn index(name: &str) -> usize {
    name.trim_start_matches('t').parse().unwrap()
}

const SHUFFLES: [ShuffleMode; 4] = [
    ShuffleMode::Off,
    ShuffleMode::True,
    ShuffleMode::LessRepeats,
    ShuffleMode::Albums,
];
const REPEATS: [RepeatMode; 3] = [RepeatMode::Off, RepeatMode::All, RepeatMode::One];

#[test]
fn context_plays_in_order_and_ends() {
    let mut queue = Queue::with_seed(1);
    assert_eq!(
        name(queue.set_context(album(3), None, None)).as_deref(),
        Some("t0")
    );
    assert_eq!(play_out(&mut queue, 10), ["t0", "t1", "t2"]);
    assert!(queue.current().is_none());
    assert!(queue.advance(Advance::Ended).is_none());
}

#[test]
fn starting_mid_context_continues_from_there() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(4), Some("album:1".into()), Some(2));
    assert_eq!(queue.origin(), Some("album:1"));
    assert_eq!(play_out(&mut queue, 10), ["t2", "t3"]);
    // An out-of-range start falls back to the beginning.
    queue.set_context(album(2), None, Some(9));
    assert_eq!(play_out(&mut queue, 10), ["t0", "t1"]);
}

#[test]
fn empty_context_has_nothing_to_play() {
    for shuffle in SHUFFLES {
        for repeat in REPEATS {
            let mut queue = Queue::with_seed(1);
            queue.set_shuffle(shuffle);
            queue.set_repeat(repeat);
            assert!(queue.set_context(Vec::new(), None, None).is_none());
            assert!(queue.advance(Advance::Skipped).is_none());
            assert!(queue.peek_next().is_none());
            assert!(queue.restart().is_none());
        }
    }
}

#[test]
fn every_mode_combination_plays_what_it_promises() {
    for n in 1..=5 {
        for shuffle in SHUFFLES {
            for repeat in REPEATS {
                for seed in 0..20 {
                    let mut queue = Queue::with_seed(seed);
                    queue.set_shuffle(shuffle);
                    queue.set_repeat(repeat);
                    queue.set_context(album(n), None, None);
                    let played = play_out(&mut queue, 4 * n);
                    let indices: Vec<usize> = played.iter().map(|p| index(p)).collect();
                    let what = format!("n={n} {shuffle:?} {repeat:?} seed={seed}: {played:?}");
                    match (shuffle, repeat) {
                        (_, RepeatMode::One) => {
                            assert!(indices.iter().all(|&i| i == indices[0]), "{what}");
                            assert_eq!(played.len(), 4 * n, "{what}");
                        }
                        (ShuffleMode::True, _) => {
                            assert_eq!(played.len(), 4 * n, "true shuffle never ends: {what}");
                        }
                        (ShuffleMode::Off, RepeatMode::Off) => {
                            assert_eq!(indices, (0..n).collect::<Vec<_>>(), "{what}");
                        }
                        (ShuffleMode::Off, RepeatMode::All) => {
                            let expected: Vec<usize> = (0..4 * n).map(|i| i % n).collect();
                            assert_eq!(indices, expected, "{what}");
                        }
                        (ShuffleMode::LessRepeats | ShuffleMode::Albums, RepeatMode::Off) => {
                            let mut sorted = indices.clone();
                            sorted.sort_unstable();
                            assert_eq!(sorted, (0..n).collect::<Vec<_>>(), "{what}");
                        }
                        (ShuffleMode::LessRepeats | ShuffleMode::Albums, RepeatMode::All) => {
                            assert_eq!(played.len(), 4 * n, "{what}");
                            for cycle in indices.chunks(n) {
                                let mut sorted = cycle.to_vec();
                                sorted.sort_unstable();
                                assert_eq!(sorted, (0..n).collect::<Vec<_>>(), "{what}");
                            }
                            // Album shuffle may start a cycle with the album that
                            // ended the one before.
                            if n > 1 && shuffle == ShuffleMode::LessRepeats {
                                // Unknown artists only match the same track, so a
                                // track never plays twice in a row across cycles.
                                assert!(indices.windows(2).all(|w| w[0] != w[1]), "{what}");
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn repeat_one_still_skips_and_wraps() {
    let mut queue = Queue::with_seed(1);
    queue.set_repeat(RepeatMode::One);
    queue.set_context(album(2), None, Some(1));
    assert_eq!(name(queue.advance(Advance::Ended)).as_deref(), Some("t1"));
    assert_eq!(name(queue.peek_next()).as_deref(), Some("t1"));
    assert_eq!(name(queue.advance(Advance::Skipped)).as_deref(), Some("t0"));
}

#[test]
fn true_shuffle_picks_independently() {
    let mut queue = Queue::with_seed(42);
    queue.set_shuffle(ShuffleMode::True);
    queue.set_context(album(4), None, None);
    let played = play_out(&mut queue, 40_000);
    let mut counts = [0usize; 4];
    for p in &played {
        counts[index(p)] += 1;
    }
    for count in counts {
        assert!((9_000..11_000).contains(&count), "{counts:?}");
    }
    // Independent picks repeat a track right away about a quarter of the time.
    let repeats = played.windows(2).filter(|w| w[0] == w[1]).count();
    assert!((8_000..12_000).contains(&repeats), "{repeats}");
}

#[test]
fn less_repeats_keeps_artists_apart() {
    let context: Vec<QueueEntry> = (0..12)
        .map(|i| track(&format!("t{i}")).with_artist(format!("artist {}", i % 3)))
        .collect();
    for seed in 0..50 {
        let mut queue = Queue::with_seed(seed);
        queue.set_shuffle(ShuffleMode::LessRepeats);
        queue.set_repeat(RepeatMode::All);
        queue.set_context(context.clone(), None, None);
        let played = play_out(&mut queue, 48);
        let artists: Vec<usize> = played.iter().map(|p| index(p) % 3).collect();
        assert!(
            artists.windows(2).all(|w| w[0] != w[1]),
            "seed {seed}: {played:?}"
        );
    }
}

/// Albums of 3, 1, 4 and 2 tracks, listed album by album: "a<album>-<track>".
fn albums_context() -> Vec<QueueEntry> {
    [3, 1, 4, 2]
        .iter()
        .enumerate()
        .flat_map(|(album, &tracks)| {
            (0..tracks).map(move |t| {
                track(&format!("a{album}-{t}"))
                    .with_artist("one artist")
                    .with_album(format!("album {album}"))
            })
        })
        .collect()
}

/// The album and track numbers of a name from [`albums_context`].
fn album_track(name: &str) -> (usize, usize) {
    let (album, track) = name.trim_start_matches('a').split_once('-').unwrap();
    (album.parse().unwrap(), track.parse().unwrap())
}

/// Splits played names into runs of one album, checking each run is that album's
/// tracks from `first` on, in order.
fn album_runs(played: &[String]) -> Vec<(usize, usize)> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut last: Option<(usize, usize)> = None;
    for name in played {
        let (album, track) = album_track(name);
        match last {
            Some((a, t)) if a == album && t + 1 == track => {}
            _ => runs.push((album, track)),
        }
        last = Some((album, track));
    }
    runs
}

#[test]
fn album_shuffle_keeps_albums_whole_and_varies_their_order() {
    let sizes = [3, 1, 4, 2];
    let mut orders = std::collections::HashSet::new();
    for seed in 0..50 {
        let mut queue = Queue::with_seed(seed);
        queue.set_repeat(RepeatMode::All);
        queue.set_context_with_shuffle(albums_context(), None, None, ShuffleMode::Albums);
        assert_eq!(queue.shuffle(), ShuffleMode::Albums);
        let played = play_out(&mut queue, 30);
        for (cycle, names) in played.chunks(10).enumerate() {
            let runs = album_runs(names);
            // A cycle is every album once, each from its first track to its last.
            let mut albums: Vec<usize> = runs.iter().map(|&(album, _)| album).collect();
            assert!(
                runs.iter().all(|&(_, first)| first == 0),
                "seed {seed}: {names:?}"
            );
            for (i, name) in names.iter().enumerate() {
                let (album, track) = album_track(name);
                let end = i + sizes[album] - track;
                assert!(end <= names.len(), "seed {seed}: {names:?}");
            }
            if cycle == 0 {
                orders.insert(albums.clone());
            }
            albums.sort_unstable();
            assert_eq!(albums, [0, 1, 2, 3], "seed {seed} cycle {cycle}: {names:?}");
        }
    }
    assert!(orders.len() > 10, "album orders vary: {orders:?}");
}

#[test]
fn album_shuffle_from_a_track_finishes_its_album_first() {
    for seed in 0..20 {
        let mut queue = Queue::with_seed(seed);
        // a2-1, the second track of the third album.
        queue.set_context_with_shuffle(albums_context(), None, Some(5), ShuffleMode::Albums);
        let played = play_out(&mut queue, 20);
        assert_eq!(played[..3], ["a2-1", "a2-2", "a2-3"], "seed {seed}");
        let runs = album_runs(&played[3..]);
        let mut albums: Vec<usize> = runs.iter().map(|&(album, _)| album).collect();
        albums.sort_unstable();
        assert_eq!(albums, [0, 1, 3], "seed {seed}: {played:?}");
        assert_eq!(played.len(), 9, "the cycle ends: {played:?}");
    }
}

#[test]
fn album_shuffle_turned_on_finishes_the_current_album() {
    let mut queue = Queue::with_seed(4);
    queue.set_context(albums_context(), None, Some(4));
    queue.set_shuffle(ShuffleMode::Albums);
    let played = play_out(&mut queue, 20);
    assert_eq!(played[..4], ["a2-0", "a2-1", "a2-2", "a2-3"]);
    assert_eq!(played.len(), 10, "{played:?}");
    // Turned off, play goes on in context order.
    queue.set_context_with_shuffle(albums_context(), None, Some(0), ShuffleMode::Albums);
    queue.set_shuffle(ShuffleMode::Off);
    assert_eq!(play_out(&mut queue, 20).len(), 10);
}

#[test]
fn up_next_plays_first_in_order_then_the_context_resumes() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(3), None, None);
    queue.add_to_queue([track("a"), track("b")]);
    queue.play_next([track("x"), track("y")]);
    assert_eq!(
        names(&queue.view().up_next),
        ["x", "y", "a", "b"],
        "play next goes in front, keeping its own order"
    );
    assert_eq!(
        play_out(&mut queue, 20),
        ["t0", "x", "y", "a", "b", "t1", "t2"]
    );
}

#[test]
fn only_the_contexts_own_tracks_carry_its_origin() {
    let mut queue = Queue::with_seed(1);
    assert_eq!(queue.current_origin(), None, "nothing plays");
    queue.set_context(album(2), Some("playlist:3".into()), None);
    queue.play_next([track("x")]);
    assert_eq!(queue.current_origin(), Some("playlist:3"));
    queue.advance(Advance::Ended);
    assert_eq!(name(queue.current()).as_deref(), Some("x"));
    assert_eq!(queue.current_origin(), None, "taken from Up next");
    queue.advance(Advance::Ended);
    assert_eq!(queue.current_origin(), Some("playlist:3"));
}

#[test]
fn up_next_survives_a_new_context() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(3), None, None);
    queue.add_to_queue([track("a")]);
    queue.set_context(vec![track("n0"), track("n1")], None, Some(1));
    assert_eq!(play_out(&mut queue, 20), ["n1", "a"]);
}

#[test]
fn up_next_can_be_edited() {
    let mut queue = Queue::with_seed(1);
    queue.add_to_queue([track("a"), track("b"), track("c"), track("d")]);
    assert_eq!(name(queue.remove_up_next(1).as_ref()).as_deref(), Some("b"));
    assert!(queue.remove_up_next(10).is_none());
    queue.move_up_next(0, 2);
    queue.move_up_next(0, 10);
    assert_eq!(names(&queue.view().up_next), ["c", "d", "a"]);
    queue.clear_up_next();
    assert_eq!(queue.up_next().len(), 0);
}

#[test]
fn up_next_alone_plays_without_a_context() {
    let mut queue = Queue::with_seed(1);
    queue.add_to_queue([track("a"), track("b")]);
    assert!(queue.current().is_none());
    assert_eq!(name(queue.advance(Advance::Skipped)).as_deref(), Some("a"));
    assert_eq!(play_out(&mut queue, 10), ["a", "b"]);
}

#[test]
fn previous_walks_back_through_mixed_history_and_forward_again() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(4), None, None);
    queue.advance(Advance::Ended); // t1
    queue.add_to_queue([track("a")]);
    queue.advance(Advance::Ended); // a
    queue.advance(Advance::Ended); // t2
    assert_eq!(name(queue.previous()).as_deref(), Some("a"));
    assert_eq!(name(queue.previous()).as_deref(), Some("t1"));
    assert_eq!(name(queue.previous()).as_deref(), Some("t0"));
    assert!(
        queue.previous().is_none(),
        "no history before the first track"
    );
    assert_eq!(name(queue.current()).as_deref(), Some("t0"));
    // "a" went back to Up next, which always plays first.
    assert_eq!(play_out(&mut queue, 20), ["t0", "a", "t1", "t2", "t3"]);
}

#[test]
fn previous_then_next_returns_to_the_same_track() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(4), None, None);
    queue.advance(Advance::Ended); // t1
    queue.add_to_queue([track("a")]);
    queue.advance(Advance::Ended); // a
    queue.advance(Advance::Ended); // t2
    assert_eq!(name(queue.previous()).as_deref(), Some("a"));
    assert_eq!(name(queue.advance(Advance::Skipped)).as_deref(), Some("t2"));
    assert_eq!(name(queue.previous()).as_deref(), Some("a"));
    assert_eq!(name(queue.previous()).as_deref(), Some("t1"));
    assert_eq!(name(queue.advance(Advance::Skipped)).as_deref(), Some("a"));
}

#[test]
fn previous_after_the_end_returns_to_the_last_track() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(2), None, None);
    play_out(&mut queue, 10);
    assert_eq!(name(queue.previous()).as_deref(), Some("t1"));
    assert!(queue.advance(Advance::Ended).is_none());
}

#[test]
fn previous_returns_to_shuffled_picks() {
    for shuffle in [ShuffleMode::True, ShuffleMode::LessRepeats] {
        let mut queue = Queue::with_seed(9);
        queue.set_shuffle(shuffle);
        queue.set_repeat(RepeatMode::All);
        queue.set_context(album(6), None, None);
        let forward = play_out(&mut queue, 15);
        let mut back = Vec::new();
        while let Some(entry) = queue.previous() {
            back.push(name(Some(entry)).unwrap());
        }
        back.reverse();
        assert_eq!(back, forward[..14], "{shuffle:?}");
        // Going forward again replays the same picks.
        let again = play_out(&mut queue, 15);
        assert_eq!(again, forward, "{shuffle:?}");
    }
}

#[test]
fn peek_next_always_matches_the_next_track() {
    let mut rng = Rng::with_seed(5);
    for seed in 0..200 {
        let mut queue = Queue::with_seed(seed);
        queue.set_context(album(rng.usize(0..6)), None, None);
        for _ in 0..30 {
            match rng.usize(0..9) {
                0 => queue.set_shuffle(SHUFFLES[rng.usize(0..3)]),
                1 => queue.set_repeat(REPEATS[rng.usize(0..3)]),
                2 => queue.add_to_queue([track("q")]),
                3 => queue.play_next([track("p")]),
                4 => {
                    queue.previous();
                }
                5 => {
                    queue.view();
                }
                6 => {
                    queue.skip_to(rng.usize(0..3));
                }
                _ => {}
            }
            let peeked = queue.peek_next().cloned();
            let next = queue.advance(Advance::Ended).cloned();
            assert_eq!(peeked, next, "seed {seed}");
        }
    }
}

#[test]
fn view_matches_what_plays() {
    for shuffle in SHUFFLES {
        let mut queue = Queue::with_seed(3);
        queue.set_shuffle(shuffle);
        queue.set_context(album(8), None, None);
        queue.add_to_queue([track("a")]);
        let view = queue.view();
        let mut expected: Vec<String> = name(view.current.as_ref()).into_iter().collect();
        expected.extend(names(&view.up_next));
        expected.extend(names(&view.upcoming));
        let played = play_out(&mut queue, expected.len());
        assert_eq!(played, expected, "{shuffle:?}");
    }
}

#[test]
fn view_is_limited() {
    let mut queue = Queue::with_seed(3);
    queue.set_shuffle(ShuffleMode::True);
    queue.set_context(album(3), None, None);
    assert_eq!(queue.view().upcoming.len(), QueueView::LIMIT);
}

#[test]
fn turning_repeat_off_drops_a_cycle_shown_ahead() {
    for shuffle in [ShuffleMode::Off, ShuffleMode::LessRepeats] {
        let mut queue = Queue::with_seed(3);
        queue.set_shuffle(shuffle);
        queue.set_repeat(RepeatMode::All);
        queue.set_context(album(3), None, None);
        assert_eq!(queue.view().upcoming.len(), QueueView::LIMIT);
        queue.set_repeat(RepeatMode::Off);
        assert_eq!(queue.view().upcoming.len(), 2, "{shuffle:?}");
        assert_eq!(play_out(&mut queue, 10).len(), 3, "{shuffle:?}");
    }
}

#[test]
fn turning_repeat_off_after_a_wrap_ends_the_cycle_playing() {
    for shuffle in [ShuffleMode::Off, ShuffleMode::LessRepeats] {
        let mut queue = Queue::with_seed(3);
        queue.set_shuffle(shuffle);
        queue.set_repeat(RepeatMode::All);
        queue.set_context(album(3), None, None);
        for _ in 0..4 {
            queue.view();
            queue.advance(Advance::Ended);
        }
        assert_eq!(queue.view().upcoming.len(), QueueView::LIMIT);
        queue.set_repeat(RepeatMode::Off);
        assert_eq!(queue.view().upcoming.len(), 1, "{shuffle:?}");
        assert_eq!(play_out(&mut queue, 10).len(), 2, "{shuffle:?}");
    }
}

#[test]
fn shuffle_off_continues_after_the_current_track() {
    let mut queue = Queue::with_seed(3);
    queue.set_shuffle(ShuffleMode::LessRepeats);
    queue.set_context(album(6), None, Some(3));
    queue.set_shuffle(ShuffleMode::Off);
    assert_eq!(play_out(&mut queue, 10), ["t3", "t4", "t5"]);
}

#[test]
fn shuffle_on_starts_a_cycle_without_the_current_track() {
    for seed in 0..20 {
        let mut queue = Queue::with_seed(seed);
        queue.set_context(album(6), None, Some(2));
        queue.set_shuffle(ShuffleMode::LessRepeats);
        let played = play_out(&mut queue, 10);
        let mut sorted: Vec<usize> = played.iter().map(|p| index(p)).collect();
        assert_eq!(sorted[0], 2);
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3, 4, 5], "seed {seed}: {played:?}");
    }
}

#[test]
fn skip_to_drops_the_entries_before_it() {
    let mut queue = Queue::with_seed(3);
    queue.set_context(album(5), None, None);
    queue.add_to_queue([track("a"), track("b")]);
    // Up next is a, b; upcoming is t1..t4. Index 3 is t2.
    assert_eq!(name(queue.skip_to(3)).as_deref(), Some("t2"));
    assert_eq!(
        name(queue.previous()).as_deref(),
        Some("t0"),
        "skipped entries are not history"
    );
    assert_eq!(play_out(&mut queue, 10), ["t0", "t2", "t3", "t4"]);
}

#[test]
fn restart_plays_the_context_again_after_the_end() {
    let mut queue = Queue::with_seed(3);
    queue.set_context(album(2), None, None);
    play_out(&mut queue, 10);
    assert_eq!(name(queue.restart()).as_deref(), Some("t0"));
    assert_eq!(play_out(&mut queue, 10), ["t0", "t1"]);
    // While something is current, restart changes nothing.
    queue.set_context(album(2), None, Some(1));
    assert_eq!(name(queue.restart()).as_deref(), Some("t1"));
}

#[test]
fn snapshots_round_trip() {
    let mut rng = Rng::with_seed(8);
    for seed in 0..100 {
        let mut queue = Queue::with_seed(seed);
        queue.set_shuffle(SHUFFLES[rng.usize(0..SHUFFLES.len())]);
        queue.set_repeat(REPEATS[rng.usize(0..3)]);
        queue.set_context(album(rng.usize(1..8)), Some("playlist:3".into()), None);
        queue.add_to_queue([track("a"), track("b")]);
        for _ in 0..rng.usize(0..6) {
            queue.advance(Advance::Skipped);
        }
        let snapshot = queue.snapshot();
        let mut restored = Queue::from_snapshot(snapshot.clone()).unwrap();
        assert_eq!(restored.snapshot(), snapshot);
        assert_eq!(restored.current(), queue.current());
        // What was already decided plays the same after a restore.
        let decided = 1 + snapshot.up_next.len() + snapshot.order.len() - snapshot.cursor;
        let before = play_out(&mut queue, decided);
        let after = play_out(&mut restored, decided);
        assert_eq!(after, before, "seed {seed}");
        assert_eq!(restored.previous(), queue.previous(), "seed {seed}");
    }
}

#[test]
fn invalid_snapshots_are_rejected() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(3), None, None);
    let good = queue.snapshot();
    let broken = [
        QueueSnapshot {
            order: vec![0, 5],
            ..good.clone()
        },
        QueueSnapshot {
            cursor: 9,
            ..good.clone()
        },
        QueueSnapshot {
            current: Some(QueueSlot::Context(2)),
            ..good.clone()
        },
        QueueSnapshot {
            history: vec![QueueSlot::Context(7)],
            ..good.clone()
        },
        QueueSnapshot {
            history: vec![QueueSlot::Context(2)],
            ..good.clone()
        },
    ];
    for snapshot in broken {
        assert_eq!(Queue::from_snapshot(snapshot).unwrap_err(), InvalidSnapshot);
    }
    assert!(Queue::from_snapshot(good).is_ok());
    assert!(Queue::from_snapshot(QueueSnapshot::default()).is_ok());
}

#[test]
fn endless_play_keeps_memory_bounded() {
    for shuffle in [
        ShuffleMode::True,
        ShuffleMode::LessRepeats,
        ShuffleMode::Off,
    ] {
        let mut queue = Queue::with_seed(2);
        queue.set_shuffle(shuffle);
        queue.set_repeat(RepeatMode::All);
        queue.set_context(album(10), None, None);
        for _ in 0..50_000 {
            queue.advance(Advance::Ended);
        }
        assert!(
            queue.order.len() < COMPACT_AFTER + 2 * HISTORY_LIMIT + 20,
            "{shuffle:?}"
        );
        assert!(queue.history.len() <= HISTORY_LIMIT);
        let current = queue.current().cloned();
        queue.previous();
        assert_eq!(
            queue.advance(Advance::Skipped).cloned(),
            current,
            "{shuffle:?}"
        );
    }
}

#[test]
fn drop_next_skips_what_would_play_next() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(4), None, None);
    queue.add_to_queue([track("a")]);
    assert!(queue.drop_next());
    assert_eq!(name(queue.peek_next()).as_deref(), Some("t1"));
    assert!(queue.drop_next());
    assert_eq!(
        name(queue.current()).as_deref(),
        Some("t0"),
        "the current track stays"
    );
    assert_eq!(play_out(&mut queue, 10), ["t0", "t2", "t3"]);
    assert!(!queue.drop_next(), "nothing left");
    queue.set_context(album(2), None, None);
    queue.set_repeat(RepeatMode::One);
    assert!(!queue.drop_next(), "repeat one has no other next track");
}

/// Plays `limit` tracks by skipping (so Repeat One moves on too), or fewer when the
/// queue runs out.
fn skip_out(queue: &mut Queue, limit: usize) -> Vec<String> {
    let mut played: Vec<String> = name(queue.current()).into_iter().collect();
    while played.len() < limit {
        match name(queue.advance(Advance::Skipped)) {
            Some(n) => played.push(n),
            None => break,
        }
    }
    played
}

#[test]
fn later_plays_after_the_context_ends() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(3), Some("album:1".into()), None);
    queue.add_to_end([track("a"), track("b")], Some("album:2".into()));
    assert_eq!(play_out(&mut queue, 20), ["t0", "t1", "t2", "a", "b"]);
    assert!(queue.current().is_none());
    assert_eq!(
        name(queue.restart()).as_deref(),
        Some("t0"),
        "play after the end starts the context over"
    );
}

#[test]
fn later_tracks_carry_their_own_origin() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(1), Some("album:1".into()), None);
    queue.add_to_end([track("a")], Some("album:2".into()));
    queue.add_to_end([track("b")], None);
    assert_eq!(queue.current_origin(), Some("album:1"));
    queue.advance(Advance::Ended);
    assert_eq!(name(queue.current()).as_deref(), Some("a"));
    assert_eq!(queue.current_origin(), Some("album:2"));
    queue.advance(Advance::Ended);
    assert_eq!(queue.current_origin(), None);
}

#[test]
fn up_next_plays_before_later() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(2), None, None);
    queue.add_to_end([track("a")], None);
    queue.add_to_queue([track("x")]);
    assert_eq!(play_out(&mut queue, 20), ["t0", "x", "t1", "a"]);
    // Up next added while Later plays still goes first.
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(1), None, None);
    queue.add_to_end([track("a"), track("b")], None);
    queue.advance(Advance::Ended);
    queue.play_next([track("x")]);
    assert_eq!(play_out(&mut queue, 20), ["a", "x", "b"]);
}

#[test]
fn later_alone_plays_without_a_context() {
    let mut queue = Queue::with_seed(1);
    queue.add_to_end([track("a"), track("b")], None);
    queue.add_to_queue([track("x")]);
    assert_eq!(name(queue.advance(Advance::Skipped)).as_deref(), Some("x"));
    assert_eq!(play_out(&mut queue, 10), ["x", "a", "b"]);
}

#[test]
fn every_later_track_plays_once_where_the_context_ends() {
    for shuffle in SHUFFLES {
        for repeat in REPEATS {
            let mut queue = Queue::with_seed(3);
            queue.set_shuffle(shuffle);
            queue.set_repeat(repeat);
            queue.set_context(album(3), None, None);
            queue.add_to_end([track("a"), track("b")], None);
            let played = skip_out(&mut queue, 12);
            let label = format!("{shuffle:?} {repeat:?}: {played:?}");
            // The context's first cycle (or true-shuffle pass) is three tracks long.
            assert_eq!(played[3..5], ["a", "b"], "{label}");
            assert_eq!(
                played.iter().filter(|n| n.starts_with('t')).count(),
                played.len() - 2,
                "{label}"
            );
            let ends = repeat == RepeatMode::Off && shuffle != ShuffleMode::True;
            assert_eq!(played.len(), if ends { 5 } else { 12 }, "{label}");
        }
    }
}

#[test]
fn later_waits_for_the_end_of_the_cycle_playing() {
    let mut queue = Queue::with_seed(1);
    queue.set_repeat(RepeatMode::All);
    queue.set_context(album(3), None, Some(1));
    queue.add_to_end([track("a")], None);
    assert_eq!(
        play_out(&mut queue, 8),
        ["t1", "t2", "a", "t0", "t1", "t2", "t0", "t1"]
    );
    // With a cycle laid out ahead, Later still comes at the first cycle's end.
    let mut queue = Queue::with_seed(1);
    queue.set_repeat(RepeatMode::All);
    queue.set_context(album(2), None, None);
    queue.view();
    queue.add_to_end([track("a")], None);
    assert_eq!(play_out(&mut queue, 5), ["t0", "t1", "a", "t0", "t1"]);
}

#[test]
fn later_keeps_its_order_when_shuffling() {
    let mut queue = Queue::with_seed(5);
    queue.set_shuffle(ShuffleMode::LessRepeats);
    queue.set_context(album(4), None, None);
    let later: Vec<QueueEntry> = (0..5).map(|i| track(&format!("l{i}"))).collect();
    queue.add_to_end(later, None);
    let played = play_out(&mut queue, 20);
    assert_eq!(played[4..], ["l0", "l1", "l2", "l3", "l4"]);
}

#[test]
fn true_shuffle_passes_count_from_when_it_was_turned_on() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(4), None, None);
    queue.advance(Advance::Ended);
    queue.set_shuffle(ShuffleMode::True);
    queue.add_to_end([track("a")], None);
    let played = play_out(&mut queue, 8);
    // The current track, then a pass of four picks.
    assert_eq!(played[5], "a", "{played:?}");
}

#[test]
fn true_shuffle_pass_boundaries_survive_compaction() {
    let mut queue = Queue::with_seed(4);
    queue.set_shuffle(ShuffleMode::True);
    queue.set_context(album(5), None, None);
    let mut played: Vec<String> = name(queue.current()).into_iter().collect();
    for _ in 0..9_001 {
        played.push(name(queue.advance(Advance::Ended)).unwrap());
    }
    assert!(queue.order.len() < 9_000, "compacted");
    queue.add_to_end([track("a")], None);
    while played.len() < 9_020 {
        played.push(name(queue.advance(Advance::Ended)).unwrap());
    }
    let at = played.iter().position(|n| n == "a").unwrap();
    assert_eq!(at % 5, 0, "a plays after a whole pass, at {at}");
}

#[test]
fn later_survives_a_new_context() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(3), None, None);
    queue.add_to_end([track("a")], None);
    queue.set_context(vec![track("n0"), track("n1")], None, None);
    assert_eq!(play_out(&mut queue, 20), ["n0", "n1", "a"]);
}

#[test]
fn later_can_be_edited() {
    let mut queue = Queue::with_seed(1);
    queue.add_to_end([track("a"), track("b"), track("c"), track("d")], None);
    let removed = queue.remove_later(1).map(|later| later.entry);
    assert_eq!(name(removed.as_ref()).as_deref(), Some("b"));
    assert!(queue.remove_later(10).is_none());
    queue.move_later(0, 2);
    queue.move_later(0, 10);
    let later: Vec<QueueEntry> = queue.later().map(|l| l.entry.clone()).collect();
    assert_eq!(names(&later), ["c", "d", "a"]);
    queue.clear_later();
    assert_eq!(queue.later().len(), 0);
}

#[test]
fn previous_returns_a_later_track_to_the_front_of_later() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(2), None, None);
    queue.add_to_end([track("a"), track("b")], Some("album:2".into()));
    play_out(&mut queue, 3);
    assert_eq!(name(queue.current()).as_deref(), Some("a"));
    assert_eq!(name(queue.previous()).as_deref(), Some("t1"));
    assert_eq!(queue.later().len(), 2);
    assert_eq!(
        queue.later().next().unwrap().origin.as_deref(),
        Some("album:2")
    );
    assert_eq!(play_out(&mut queue, 10), ["t1", "a", "b"]);
}

#[test]
fn peek_next_matches_the_next_track_with_later() {
    for shuffle in SHUFFLES {
        for repeat in REPEATS {
            let mut queue = Queue::with_seed(9);
            queue.set_shuffle(shuffle);
            queue.set_repeat(repeat);
            queue.set_context(album(3), None, None);
            queue.add_to_end([track("a"), track("b")], None);
            for step in 0..12 {
                let peeked = queue.peek_next().cloned();
                let next = queue.advance(Advance::Ended).cloned();
                assert_eq!(peeked, next, "{shuffle:?} {repeat:?} step {step}");
            }
        }
    }
}

#[test]
fn view_shows_later_where_it_plays() {
    let mut queue = Queue::with_seed(1);
    queue.set_repeat(RepeatMode::All);
    queue.set_context(album(3), Some("album:1".into()), None);
    queue.add_to_end([track("a")], Some("album:2".into()));
    let view = queue.view();
    assert_eq!(names(&view.upcoming), ["t1", "t2"]);
    assert_eq!(view.upcoming_more, 0);
    assert_eq!(view.later.len(), 1);
    assert_eq!(view.later[0].origin.as_deref(), Some("album:2"));
    assert_eq!(names(&view.then[..4]), ["t0", "t1", "t2", "t0"]);
    assert_eq!(view.upcoming.len() + view.then.len(), QueueView::LIMIT);

    // Behind a long context, the rest is counted and Later still listed.
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(150), None, None);
    queue.add_to_end([track("a"), track("b")], None);
    let view = queue.view();
    assert_eq!(view.upcoming.len(), QueueView::LIMIT);
    assert_eq!(view.upcoming_more, 49);
    assert_eq!(view.later.len(), 2);
    assert!(view.then.is_empty());

    // Without Later, the view is as it always was.
    queue.clear_later();
    let view = queue.view();
    assert_eq!(view.upcoming.len(), QueueView::LIMIT);
    assert_eq!(view.upcoming_more, 0);
    assert!(view.then.is_empty());
}

#[test]
fn skip_to_counts_later_after_the_listed_context() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(150), None, None);
    queue.add_to_queue([track("x")]);
    queue.add_to_end([track("a"), track("b")], None);
    // x, 100 listed context tracks, then a and b; the 49 unlisted ones go too.
    assert_eq!(
        name(queue.skip_to(1 + QueueView::LIMIT + 1)).as_deref(),
        Some("b")
    );
    assert!(queue.advance(Advance::Ended).is_none());

    let mut queue = Queue::with_seed(1);
    queue.set_repeat(RepeatMode::All);
    queue.set_context(album(3), None, None);
    queue.add_to_end([track("a")], None);
    // t1, t2, a, then t0 of the next cycle.
    assert_eq!(name(queue.skip_to(3)).as_deref(), Some("t0"));
    assert_eq!(queue.later().len(), 0);
    assert_eq!(name(queue.skip_to(1)).as_deref(), Some("t2"));
}

#[test]
fn drop_next_drops_a_later_track() {
    let mut queue = Queue::with_seed(1);
    queue.set_context(album(1), None, None);
    queue.add_to_end([track("a"), track("b")], None);
    assert!(queue.drop_next());
    assert_eq!(play_out(&mut queue, 10), ["t0", "b"]);
}

#[test]
fn snapshots_keep_later() {
    let mut queue = Queue::with_seed(1);
    queue.set_shuffle(ShuffleMode::True);
    queue.set_context(album(3), Some("album:1".into()), None);
    queue.add_to_end([track("a"), track("b"), track("c")], Some("album:2".into()));
    while name(queue.current()).as_deref() != Some("b") {
        queue.advance(Advance::Ended);
    }
    let snapshot = queue.snapshot();
    assert_eq!(snapshot.later.len(), 1);
    assert!(matches!(snapshot.current, Some(QueueSlot::Later(_))));
    let mut restored = Queue::from_snapshot(snapshot.clone()).unwrap();
    assert_eq!(restored.snapshot(), snapshot);
    assert_eq!(restored.current_origin(), Some("album:2"));
    assert_eq!(name(restored.advance(Advance::Ended)).as_deref(), Some("c"));
    assert_eq!(name(restored.previous()).as_deref(), Some("b"));
    let broken = QueueSnapshot {
        pass_start: 99,
        ..snapshot
    };
    assert_eq!(Queue::from_snapshot(broken).unwrap_err(), InvalidSnapshot);
}
