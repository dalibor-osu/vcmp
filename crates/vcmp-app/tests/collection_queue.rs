//! The menus for a collection as a whole (artist and playlist cards, label rows, the
//! artist, playlist and label pages): every track of it into the queue or the
//! favourites, in its page's order, asking first above 500 tracks and before
//! emptying the Favourites playlist. Folders are in `folders.rs`.

mod common;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;

use common::{Song, add};
use slint::{ComponentHandle, Model};
use tempfile::TempDir;
use vcmp_app::library_view::LibraryView;
use vcmp_app::player_service::{PlayerControl, PlayerService};
use vcmp_app::{
    AppWindow, Collection, CollectionKind, Confirmation, Favourites, PlayerState, QueueAt,
};
use vcmp_library::{Library, TrackId};
use vcmp_playback::Command;

#[derive(Clone, Default)]
struct Recorder(Rc<RefCell<Vec<Command>>>);

impl PlayerControl for Recorder {
    fn send(&self, command: Command) {
        self.0.borrow_mut().push(command);
    }
}

struct App {
    _dir: TempDir,
    music: PathBuf,
    window: AppWindow,
    library: Rc<Library>,
    _view: Rc<LibraryView>,
    _service: Rc<PlayerService>,
    sent: Recorder,
}

/// A window over `songs` (file name and tags), of which those in `missing` were
/// scanned and then deleted; `prepare` makes playlists, labels and favourites.
fn start(songs: &[(String, Song)], missing: &[&str], prepare: impl FnOnce(&Library)) -> App {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().unwrap();
    let music = dunce::canonicalize(dir.path()).unwrap().join("music");
    for (name, song) in songs {
        add(&music, name, *song);
    }
    let mut library = Library::open(
        &dir.path().join("library.sqlite3"),
        &dir.path().join("cache"),
    )
    .unwrap();
    library.add_source(&music, true).unwrap();
    library.scan(&AtomicBool::new(false), |_| {}).unwrap();
    if !missing.is_empty() {
        for name in missing {
            std::fs::remove_file(music.join(name)).unwrap();
        }
        library.scan(&AtomicBool::new(false), |_| {}).unwrap();
    }
    prepare(&library);
    let library = Rc::new(library);
    let window = vcmp_app::create_window().unwrap();
    window.show().unwrap();
    let view = LibraryView::connect(&window, library.clone()).unwrap();
    let sent = Recorder::default();
    let service = PlayerService::connect(
        &window,
        library.clone(),
        view.clone(),
        Box::new(sent.clone()),
        None,
    );
    // The saved volume, shuffle and repeat, sent at start.
    sent.0.borrow_mut().clear();
    App {
        _dir: dir,
        music,
        window,
        library,
        _view: view,
        _service: service,
        sent,
    }
}

/// "Band": the album "Record" (tracks 2 and 1 in file order) and an appearance on
/// "Mix", whose album artist is "Various", next to a track by "Other" there.
fn band() -> Vec<(String, Song<'static>)> {
    vec![
        (
            "b.flac".into(),
            Song {
                track: 2,
                ..Song::new("Closing", "Band", "Record")
            },
        ),
        (
            "a.flac".into(),
            Song {
                track: 1,
                ..Song::new("Opening", "Band", "Record")
            },
        ),
        (
            "m1.flac".into(),
            Song {
                track: 1,
                album_artist: Some("Various"),
                ..Song::new("Guest", "Band", "Mix")
            },
        ),
        (
            "m2.flac".into(),
            Song {
                track: 2,
                album_artist: Some("Various"),
                ..Song::new("Someone else", "Other", "Mix")
            },
        ),
    ]
}

impl App {
    fn state(&self) -> PlayerState<'_> {
        self.window.global::<PlayerState>()
    }

    fn question(&self) -> Confirmation<'_> {
        self.window.global::<Confirmation>()
    }

    fn path(&self, name: &str) -> String {
        self.music.join(name).to_string_lossy().into_owned()
    }

    fn paths(&self, names: &[&str]) -> Vec<String> {
        names.iter().map(|name| self.path(name)).collect()
    }

    fn id(&self, name: &str) -> TrackId {
        self.library
            .track_id_for_path(&self.music.join(name))
            .unwrap()
            .unwrap()
    }

    fn artist(&self, name: &str) -> i32 {
        let artists = self.library.artists().unwrap();
        artists.iter().find(|a| a.name == name).unwrap().id.0 as i32
    }

    fn album(&self, title: &str) -> i32 {
        let albums = self.library.albums().unwrap();
        albums.iter().find(|a| a.title == title).unwrap().id.0 as i32
    }

    fn queue(&self, kind: CollectionKind, id: i32, at: QueueAt) {
        self.state()
            .invoke_queue_collection(Collection { kind, id }, at);
    }

    /// The tracks and origin of the one queue command sent since the last call.
    fn queued(&self) -> (Vec<String>, Option<String>) {
        let sent = std::mem::take(&mut *self.sent.0.borrow_mut());
        let [command] = &sent[..] else {
            panic!("one queue command was expected, not {sent:?}");
        };
        let (entries, origin) = match command {
            Command::PlayNext(entries) | Command::AddToQueue(entries) => (entries, None),
            Command::AddToEnd { entries, origin } => (entries, origin.clone()),
            other => panic!("a queue command was expected, not {other:?}"),
        };
        let paths = entries.iter().map(|e| e.track.id.to_string()).collect();
        (paths, origin)
    }

    fn liked(&self, names: &[&str]) -> Vec<bool> {
        let liked = self.library.liked_tracks().unwrap();
        names
            .iter()
            .map(|name| liked.contains(&self.id(name)))
            .collect()
    }
}

#[test]
fn an_artist_queues_their_albums_then_their_appearances_as_play_does() {
    let app = start(&band(), &[], |_| {});
    let band = app.artist("Band");
    app.queue(CollectionKind::Artist, band, QueueAt::Last);
    let (tracks, origin) = app.queued();
    assert_eq!(tracks, app.paths(&["a.flac", "b.flac", "m1.flac"]));
    assert_eq!(origin, Some(format!("artist:{band}")));

    // On the artist's own page the menu names no id: the open artist.
    let index = app
        .window
        .get_artists()
        .iter()
        .position(|tile| tile.id == band)
        .unwrap();
    app.window.invoke_artist_activated(index as i32);
    app.queue(CollectionKind::Artist, -1, QueueAt::Next);
    assert_eq!(app.queued().0, app.paths(&["a.flac", "b.flac", "m1.flac"]));
    app.window.invoke_play_artist(false);
    let sent = std::mem::take(&mut *app.sent.0.borrow_mut());
    let Some(Command::PlayContext { entries, .. }) = sent.first() else {
        panic!("{sent:?}");
    };
    let played: Vec<String> = entries.iter().map(|e| e.track.id.to_string()).collect();
    assert_eq!(
        played,
        app.paths(&["a.flac", "b.flac", "m1.flac"]),
        "the same as Play"
    );
}

#[test]
fn a_playlist_queues_its_entries_in_order_and_leaves_out_files_that_are_gone() {
    let mut playlist = None;
    let app = start(&band(), &["b.flac"], |library| {
        let id = library.create_playlist("Mine").unwrap();
        let track = |name: &str| {
            let dir = library.sources().unwrap()[0].path.clone();
            library.track_id_for_path(&dir.join(name)).unwrap().unwrap()
        };
        let tracks = [track("m2.flac"), track("b.flac"), track("a.flac")];
        library.add_to_playlist(id, &tracks).unwrap();
        playlist = Some(id);
    });
    let playlist = playlist.unwrap();
    app.queue(CollectionKind::Playlist, playlist.0 as i32, QueueAt::Last);
    let (tracks, origin) = app.queued();
    assert_eq!(tracks, app.paths(&["m2.flac", "a.flac"]));
    assert_eq!(origin, Some(format!("playlist:{}", playlist.0)));
}

#[test]
fn a_label_and_the_favourites_queue_as_their_pages_list_them() {
    let mut label = None;
    let app = start(&band(), &[], |library| {
        let dir = library.sources().unwrap()[0].path.clone();
        let track = |name: &str| library.track_id_for_path(&dir.join(name)).unwrap().unwrap();
        let id = library.create_label("Chill", "#3366aa").unwrap();
        library
            .add_label(id, &[track("m2.flac"), track("a.flac")])
            .unwrap();
        library.like(&[track("b.flac")]).unwrap();
        label = Some(id);
    });
    let label = label.unwrap();
    let page: Vec<String> = app
        .library
        .label_tracks(label)
        .unwrap()
        .iter()
        .map(|track| track.path.to_string_lossy().into_owned())
        .collect();
    app.queue(CollectionKind::Label, label.0 as i32, QueueAt::Last);
    let (tracks, origin) = app.queued();
    assert_eq!(tracks, page);
    assert_eq!(origin, Some(format!("label:{}", label.0)));

    app.queue(CollectionKind::Favourites, 0, QueueAt::Last);
    let (tracks, origin) = app.queued();
    assert_eq!(tracks, app.paths(&["b.flac"]));
    assert_eq!(origin.as_deref(), Some("favourites"));
}

#[test]
fn a_collection_menu_likes_every_track_or_takes_them_all_out() {
    let app = start(&band(), &[], |_| {});
    let band = Collection {
        kind: CollectionKind::Artist,
        id: app.artist("Band"),
    };
    let favourites = app.window.global::<Favourites>();
    favourites.invoke_prepare_collection(band.clone());
    assert!(!favourites.get_menu_removes());
    favourites.invoke_toggle_collection(band.clone());
    assert_eq!(
        app.liked(&["a.flac", "b.flac", "m1.flac", "m2.flac"]),
        [true, true, true, false]
    );
    favourites.invoke_prepare_collection(band.clone());
    assert!(favourites.get_menu_removes());
    favourites.invoke_toggle_collection(band);
    assert_eq!(app.liked(&["a.flac", "b.flac", "m1.flac"]), [false; 3]);
    assert!(!app.question().get_open(), "a few tracks never ask");
}

#[test]
fn emptying_the_favourites_playlist_always_asks_first() {
    let app = start(&band(), &[], |library| {
        let dir = library.sources().unwrap()[0].path.clone();
        let a = library
            .track_id_for_path(&dir.join("a.flac"))
            .unwrap()
            .unwrap();
        library.like(&[a]).unwrap();
    });
    let favourites = app.window.global::<Favourites>();
    let card = Collection {
        kind: CollectionKind::Favourites,
        id: 0,
    };
    favourites.invoke_toggle_collection(card.clone());
    assert!(app.question().get_open(), "one favourite asks too");
    app.question().invoke_answer(false);
    assert_eq!(app.liked(&["a.flac"]), [true], "Cancel keeps it");
    favourites.invoke_toggle_collection(card);
    app.question().invoke_answer(true);
    assert_eq!(app.liked(&["a.flac"]), [false]);
}

#[test]
fn more_than_500_tracks_ask_before_they_are_queued_or_liked() {
    let songs: Vec<(String, Song)> = (1..=501)
        .map(|track| {
            (
                format!("{track:03}.flac"),
                Song {
                    track,
                    ..Song::new("Part", "Band", "Box")
                },
            )
        })
        .collect();
    let app = start(&songs, &[], |_| {});
    let album = app.album("Box");

    for at in [QueueAt::Next, QueueAt::End, QueueAt::Last] {
        app.queue(CollectionKind::Album, album, at);
        assert!(app.question().get_open(), "{at:?} asks");
        assert!(app.sent.0.borrow().is_empty(), "nothing is queued yet");
        app.question().invoke_answer(false);
        assert!(app.sent.0.borrow().is_empty(), "Cancel queues nothing");
    }
    app.queue(CollectionKind::Album, album, QueueAt::End);
    app.question().invoke_answer(true);
    assert_eq!(app.queued().0.len(), 501);
    // An album card's own action asks the same way.
    app.state().invoke_queue_album(album, QueueAt::Next);
    assert!(app.question().get_open());
    app.question().invoke_answer(true);
    assert_eq!(app.queued().0.len(), 501);

    let favourites = app.window.global::<Favourites>();
    let box_set = Collection {
        kind: CollectionKind::Album,
        id: album,
    };
    favourites.invoke_toggle_collection(box_set.clone());
    assert!(app.question().get_open(), "liking 501 tracks asks");
    app.question().invoke_answer(false);
    assert_eq!(app.library.liked_tracks().unwrap().len(), 0);
    favourites.invoke_toggle_collection(box_set.clone());
    app.question().invoke_answer(true);
    assert_eq!(app.library.liked_tracks().unwrap().len(), 501);
    favourites.invoke_toggle_collection(box_set);
    assert!(app.question().get_open(), "unliking 501 tracks asks");
    app.question().invoke_answer(true);
    assert_eq!(app.library.liked_tracks().unwrap().len(), 0);
}
