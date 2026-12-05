//! The Folders page: music folders at the top, folders and files inside them, the
//! path back up, playing a folder, and following library changes.

mod common;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use common::{Song, add};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, mock_elapsed_time};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model, SharedString};
use vcmp_app::library_view::LibraryView;
use vcmp_app::player_service::{PlayerControl, PlayerService};
use vcmp_app::{AppWindow, Collection, CollectionKind, Favourites, Page, PlayerState, QueueAt};
use vcmp_library::Library;
use vcmp_playback::{Command, Event, QueueView};

#[derive(Clone, Default)]
struct Recorder(Rc<RefCell<Vec<Command>>>);

impl PlayerControl for Recorder {
    fn send(&self, command: Command) {
        self.0.borrow_mut().push(command);
    }
}

struct App {
    dir: tempfile::TempDir,
    music: PathBuf,
    window: AppWindow,
    view: Rc<LibraryView>,
    service: Rc<PlayerService>,
    sent: Recorder,
}

/// music/ holds one loose file, Band/Live/ and Band/Studio/ (two files there).
fn start() -> App {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().unwrap();
    let music = dunce::canonicalize(dir.path()).unwrap().join("music");
    add(&music, "loose.flac", Song::new("Loose", "Solo", "None"));
    add(
        &music.join("Band").join("Live"),
        "1.flac",
        Song::new("Live one", "Band", "Live"),
    );
    add(
        &music.join("Band").join("Studio"),
        "b.flac",
        Song::new("Second", "Band", "Studio"),
    );
    add(
        &music.join("Band").join("Studio"),
        "a.flac",
        Song::new("First", "Band", "Studio"),
    );
    let mut library = Library::open(
        &dir.path().join("library.sqlite3"),
        &dir.path().join("cache"),
    )
    .unwrap();
    library.add_source(&music, true).unwrap();
    library.scan(&AtomicBool::new(false), |_| {}).unwrap();
    let library = Rc::new(library);

    let window = vcmp_app::create_window().unwrap();
    let view = LibraryView::connect(&window, library.clone()).unwrap();
    let sent = Recorder::default();
    let service =
        PlayerService::connect(&window, library, view.clone(), Box::new(sent.clone()), None);
    window.show().unwrap();
    window.window().set_size(LogicalSize::new(1100.0, 1200.0));
    find(&window, AccessibleRole::Tab, "Folders").invoke_accessible_default_action();
    assert_eq!(window.get_current_page(), Page::Folders);
    // The page asks for its tracks from a change handler, which the event loop runs.
    mock_elapsed_time(Duration::ZERO);
    App {
        dir,
        music,
        window,
        view,
        service,
        sent,
    }
}

fn find(window: &AppWindow, role: AccessibleRole, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(window, label)
        .find(|element| element.accessible_role() == Some(role))
        .unwrap_or_else(|| panic!("no {role:?} labelled {label:?}"))
}

fn key(window: &AppWindow, key: Key) {
    let text: SharedString = key.into();
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

impl App {
    fn folders(&self) -> Vec<(String, i32)> {
        self.window
            .get_folder_rows()
            .iter()
            .map(|row| (row.name.to_string(), row.track_count))
            .collect()
    }

    fn files(&self) -> Vec<String> {
        self.window
            .get_folder_files()
            .iter()
            .map(|row| row.title.to_string())
            .collect()
    }

    fn crumbs(&self) -> Vec<String> {
        self.window
            .get_folder_crumbs()
            .iter()
            .map(|crumb| crumb.to_string())
            .collect()
    }

    fn open(&self, name: &str) {
        find(&self.window, AccessibleRole::ListItem, name).invoke_accessible_default_action();
    }
}

#[test]
fn folders_open_down_to_their_files_and_go_back_up() {
    let app = start();
    assert_eq!(
        app.folders(),
        [("music".to_string(), 4)],
        "the music folders first"
    );
    assert!(app.crumbs().is_empty());

    app.open("music");
    assert_eq!(app.folders(), [("Band".to_string(), 3)]);
    assert_eq!(app.files(), ["loose.flac"]);
    app.open("Band");
    app.open("Studio");
    assert_eq!(app.crumbs(), ["music", "Band", "Studio"]);
    assert!(app.folders().is_empty());
    assert_eq!(app.files(), ["a.flac", "b.flac"], "by file name");
    let row = app.window.get_folder_files().row_data(0).unwrap();
    assert_eq!(row.artist, "First · Band", "the tags come second");

    find(&app.window, AccessibleRole::Button, "Band").invoke_accessible_default_action();
    assert_eq!(app.crumbs(), ["music", "Band"]);
    // Backspace goes up from anywhere on the page: here, from the file list.
    app.open("Live");
    let in_files = |app: &App| {
        ElementHandle::find_by_accessible_label(&app.window, "1.flac, Live one · Band")
            .any(|row| row.accessible_item_selected() == Some(true))
    };
    assert!(
        (0..20).any(|_| {
            key(&app.window, Key::Tab);
            in_files(&app)
        }),
        "the files are a tab stop"
    );
    key(&app.window, Key::Backspace);
    assert_eq!(app.crumbs(), ["music", "Band"]);
    find(&app.window, AccessibleRole::Button, "Music folders").invoke_accessible_default_action();
    assert!(app.crumbs().is_empty());
}

#[test]
fn a_file_plays_its_folder_from_there() {
    let app = start();
    app.open("music");
    app.open("Band");
    app.open("Studio");
    find(
        &app.window,
        AccessibleRole::ListItem,
        "b.flac, Second · Band",
    )
    .invoke_accessible_default_action();
    let studio = app.music.join("Band").join("Studio");
    let played = app
        .sent
        .0
        .borrow()
        .iter()
        .find_map(|command| match command {
            Command::PlayContext {
                entries,
                origin,
                start,
                ..
            } => Some((
                entries
                    .iter()
                    .map(|entry| entry.track.id.to_string())
                    .collect::<Vec<_>>(),
                origin.clone(),
                *start,
            )),
            _ => None,
        });
    let path = |name: &str| studio.join(name).to_str().unwrap().to_string();
    assert_eq!(
        played,
        Some((
            vec![path("a.flac"), path("b.flac")],
            Some(format!("folder:{}", studio.to_str().unwrap())),
            Some(1)
        ))
    );

    app.service.handle_event(Event::QueueChanged(QueueView {
        origin: played.and_then(|played| played.1),
        ..QueueView::default()
    }));
    assert_eq!(
        app.window.global::<PlayerState>().get_queue_origin(),
        "Studio",
        "the queue names the folder"
    );
}

#[test]
fn a_folder_that_lost_its_files_gives_way_to_the_one_above() {
    let app = start();
    app.open("music");
    app.open("Band");
    app.open("Live");
    std::fs::remove_file(app.music.join("Band").join("Live").join("1.flac")).unwrap();
    let mut scanner = Library::open(
        &app.dir.path().join("library.sqlite3"),
        &app.dir.path().join("cache"),
    )
    .unwrap();
    scanner.scan(&AtomicBool::new(false), |_| {}).unwrap();
    app.view.reload();
    assert_eq!(app.crumbs(), ["music", "Band"]);
    assert_eq!(app.folders(), [("Studio".to_string(), 2)]);
}

impl App {
    /// The tracks and origin of the queue command sent last.
    fn queued(&self) -> (Vec<PathBuf>, Option<String>) {
        let sent = std::mem::take(&mut *self.sent.0.borrow_mut());
        let (entries, origin) = match sent.last() {
            Some(Command::PlayNext(entries) | Command::AddToQueue(entries)) => (entries, None),
            Some(Command::AddToEnd { entries, origin }) => (entries, origin.clone()),
            other => panic!("a queue command was expected, not {other:?}"),
        };
        let paths = entries
            .iter()
            .map(|entry| PathBuf::from(&*entry.track.id))
            .collect();
        (paths, origin)
    }

    fn queue_folder(&self, row: i32, at: QueueAt) {
        self.window.global::<PlayerState>().invoke_queue_collection(
            Collection {
                kind: CollectionKind::Folder,
                id: row,
            },
            at,
        );
    }
}

/// The Albums tab, then the Folders tab, with the history kept from the start.
fn with_history() -> (App, Rc<vcmp_app::navigation::History>) {
    let app = start();
    let history = vcmp_app::navigation::History::connect(&app.window, app.view.clone());
    tab(&app.window, "Albums");
    tab(&app.window, "Folders");
    (app, history)
}

fn tab(window: &AppWindow, label: &str) {
    find(window, AccessibleRole::Tab, label).invoke_accessible_default_action();
    settle();
}

/// Runs the change handlers through which the window reports a move.
fn settle() {
    mock_elapsed_time(Duration::ZERO);
}

impl App {
    fn back(&self) {
        self.window.invoke_go_back();
        settle();
    }

    fn forward(&self) {
        self.window.invoke_go_forward();
        settle();
    }

    /// The folder the list selects, by name.
    fn selected(&self) -> String {
        let index = self.window.get_folder_selected() as usize;
        self.folders()[index].0.clone()
    }
}

#[test]
fn a_folders_menu_queues_every_track_under_it_as_the_browser_lists_them() {
    let app = start();
    app.sent.0.borrow_mut().clear();
    assert_eq!(app.folders(), [("music".to_string(), 4)]);
    app.queue_folder(0, QueueAt::Last);
    let (tracks, origin) = app.queued();
    let band = app.music.join("Band");
    // Subfolders before the folder's own files, each by name.
    assert_eq!(
        tracks,
        [
            band.join("Live").join("1.flac"),
            band.join("Studio").join("a.flac"),
            band.join("Studio").join("b.flac"),
            app.music.join("loose.flac"),
        ]
    );
    assert_eq!(
        origin,
        Some(format!("folder:{}", app.music.to_string_lossy()))
    );

    app.open("music");
    assert_eq!(app.folders(), [("Band".to_string(), 3)]);
    app.queue_folder(0, QueueAt::Next);
    assert_eq!(app.queued().0.len(), 3, "as many as the row counts");
}

#[test]
fn a_folders_menu_likes_every_track_under_it() {
    let app = start();
    app.open("music");
    let band = Collection {
        kind: CollectionKind::Folder,
        id: 0,
    };
    let favourites = app.window.global::<Favourites>();
    favourites.invoke_prepare_collection(band.clone());
    assert!(!favourites.get_menu_removes());
    favourites.invoke_toggle_collection(band.clone());
    favourites.invoke_prepare_collection(band);
    assert!(favourites.get_menu_removes(), "all three are liked now");
}

#[test]
fn back_and_forward_go_through_the_folders_then_on_to_the_section_before() {
    let (app, _history) = with_history();
    app.open("music");
    app.open("Band");
    app.open("Studio");
    find(&app.window, AccessibleRole::Button, "Music folders").invoke_accessible_default_action();
    settle();
    assert!(app.crumbs().is_empty());

    app.back();
    assert_eq!(
        app.crumbs(),
        ["music", "Band", "Studio"],
        "a jump up the path is undone"
    );
    app.back();
    assert_eq!(app.crumbs(), ["music", "Band"]);
    assert_eq!(app.selected(), "Studio", "the folder came from");
    app.back();
    assert_eq!(app.crumbs(), ["music"]);
    assert_eq!(app.selected(), "Band");
    app.back();
    assert!(app.crumbs().is_empty());
    assert_eq!(app.selected(), "music");
    app.back();
    assert_eq!(
        app.window.get_current_page(),
        Page::Albums,
        "then the section before"
    );

    app.forward();
    assert_eq!(app.window.get_current_page(), Page::Folders);
    assert!(app.crumbs().is_empty());
    app.forward();
    app.forward();
    assert_eq!(app.crumbs(), ["music", "Band"]);

    // Going up the path is a move too: it drops what was ahead.
    find(&app.window, AccessibleRole::Button, "music").invoke_accessible_default_action();
    settle();
    assert_eq!(app.crumbs(), ["music"]);
    app.forward();
    assert_eq!(app.crumbs(), ["music"], "nothing ahead");
    app.back();
    assert_eq!(app.crumbs(), ["music", "Band"]);
}

#[test]
fn the_sidebar_opens_folders_at_the_top_and_back_returns_to_the_folder() {
    let (app, _history) = with_history();
    app.open("music");
    app.open("Band");
    tab(&app.window, "Albums");
    tab(&app.window, "Folders");
    assert!(
        app.crumbs().is_empty(),
        "the music folders, like the other grids"
    );

    app.back();
    assert_eq!(app.window.get_current_page(), Page::Albums);
    app.back();
    assert_eq!(app.window.get_current_page(), Page::Folders);
    assert_eq!(app.crumbs(), ["music", "Band"]);
}

#[test]
fn a_folder_gone_is_passed_over_by_back() {
    let (app, _history) = with_history();
    app.open("music");
    app.open("Band");
    app.open("Live");
    std::fs::remove_file(app.music.join("Band").join("Live").join("1.flac")).unwrap();
    let mut scanner = Library::open(
        &app.dir.path().join("library.sqlite3"),
        &app.dir.path().join("cache"),
    )
    .unwrap();
    scanner.scan(&AtomicBool::new(false), |_| {}).unwrap();
    app.view.reload();
    settle();
    assert_eq!(app.crumbs(), ["music", "Band"]);

    // The rescan moved the page; it is not a step to go back over.
    app.back();
    assert_eq!(app.crumbs(), ["music"], "every press moves");
    app.forward();
    assert_eq!(app.crumbs(), ["music", "Band"]);
    app.forward();
    assert_eq!(app.crumbs(), ["music", "Band"], "nothing ahead");
}

#[test]
fn a_remembered_folder_that_is_gone_shows_its_nearest_parent() {
    let (app, _history) = with_history();
    app.open("music");
    app.open("Band");
    app.open("Live");
    tab(&app.window, "Albums");
    std::fs::remove_file(app.music.join("Band").join("Live").join("1.flac")).unwrap();
    let mut scanner = Library::open(
        &app.dir.path().join("library.sqlite3"),
        &app.dir.path().join("cache"),
    )
    .unwrap();
    scanner.scan(&AtomicBool::new(false), |_| {}).unwrap();
    app.view.reload();
    settle();

    app.back();
    assert_eq!(app.window.get_current_page(), Page::Folders);
    assert_eq!(app.crumbs(), ["music", "Band"]);
}
