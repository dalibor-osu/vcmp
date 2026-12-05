//! Back and forward through the places the window showed, as a browser does: the
//! mouse's back and forward buttons (caught in `src/shortcuts.rs`) and Alt+Left and
//! Alt+Right. A place is a section on its grid, or the album, artist, playlist or
//! label page open in it, a folder open in Folders, a section of Settings, or the
//! Library check open in place of Settings.
//!
//! The window calls `navigated` whenever the section or the page open in it changes,
//! however that came about (the sidebar, a card, a back button, Escape, a link in the
//! player bar), so every way of moving around is remembered without each knowing
//! about the history. Going back or forward shows the place again through the same
//! ways a click would; the `navigated` calls that follow find the window where the
//! history already is, and change nothing.
//!
//! A place that cannot be shown as it was (an album removed, a folder that lost its
//! tracks) leaves the window where it ended up. When that is where the window
//! already was, the press goes on to the next place, so every press moves.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use slint::ComponentHandle;
use vcmp_library::{AlbumId, ArtistId, LabelId};

use crate::library_view::LibraryView;
use crate::playlists::PlaylistKey;
use crate::{AppWindow, LibraryCheck, Page, SettingsNav, SettingsSection};

/// The most places kept behind.
const LIMIT: usize = 100;

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// A section on its grid (or its only view).
    Section(Page),
    Album(AlbumId),
    Artist(ArtistId),
    /// An album opened from an artist's page.
    ArtistAlbum(ArtistId, AlbumId),
    /// A playlist's page, or the favourites'.
    Playlist(PlaylistKey),
    Label(LabelId),
    /// A folder open in Folders: the path down to it from its music folder, each
    /// step's full path (one music folder may sit inside another). The list of
    /// music folders is `Section(Page::Folders)`.
    Folder(Vec<PathBuf>),
    /// Settings, on one of its sections.
    Settings(SettingsSection),
    /// The Library check, opened from Settings.
    LibraryCheck,
}

pub struct History {
    window: slint::Weak<AppWindow>,
    view: Rc<LibraryView>,
    here: RefCell<Place>,
    back: RefCell<Vec<Place>>,
    forward: RefCell<Vec<Place>>,
}

impl History {
    /// Keeps the history of `window`. Keep it alive as long as the window.
    pub fn connect(window: &AppWindow, view: Rc<LibraryView>) -> Rc<Self> {
        let history = Rc::new(Self {
            window: window.as_weak(),
            view,
            here: RefCell::new(Place::Section(window.get_current_page())),
            back: RefCell::default(),
            forward: RefCell::default(),
        });
        let weak = Rc::downgrade(&history);
        window.on_navigated(move || {
            if let Some(history) = weak.upgrade() {
                history.navigated();
            }
        });
        // A library change that moved Folders up from a folder that lost its tracks
        // corrects the place rather than leaving one behind.
        let weak = Rc::downgrade(&history);
        history.view.folders().on_corrected(move || {
            if let Some(history) = weak.upgrade() {
                history.correct();
            }
        });
        let weak = Rc::downgrade(&history);
        window.on_go_back(move || {
            if let Some(history) = weak.upgrade() {
                history.back();
            }
        });
        let weak = Rc::downgrade(&history);
        window.on_go_forward(move || {
            if let Some(history) = weak.upgrade() {
                history.forward();
            }
        });
        history
    }

    /// Where the window is now.
    pub fn here(&self) -> Option<Place> {
        let window = self.window.upgrade()?;
        let page = window.get_current_page();
        let place = match page {
            Page::Albums if window.get_album_open() => Place::Album(self.view.shown_album()?.id),
            Page::Artists if window.get_artist_album_open() => Place::ArtistAlbum(
                self.view.shown_artist_entry()?.id,
                self.view.shown_album()?.id,
            ),
            Page::Artists if window.get_artist_open() => {
                Place::Artist(self.view.shown_artist_entry()?.id)
            }
            Page::Playlists if window.get_playlist_open() => {
                Place::Playlist(self.view.playlists().shown()?.key)
            }
            Page::Labels if window.get_label_open() => Place::Label(self.view.labels().shown()?.id),
            Page::Folders => {
                let path = self.view.folders().path();
                if path.is_empty() {
                    Place::Section(Page::Folders)
                } else {
                    Place::Folder(path)
                }
            }
            Page::Settings if window.global::<LibraryCheck>().get_open() => Place::LibraryCheck,
            Page::Settings => Place::Settings(window.global::<SettingsNav>().get_section()),
            other => Place::Section(other),
        };
        Some(place)
    }

    /// The window moved: the place it left goes behind, and nothing is ahead.
    fn navigated(&self) {
        let Some(now) = self.here() else {
            return;
        };
        let left = self.here.replace(now.clone());
        if left != now {
            let mut back = self.back.borrow_mut();
            back.push(left);
            if back.len() > LIMIT {
                back.remove(0);
            }
            self.forward.borrow_mut().clear();
        }
    }

    /// Where the window is, after something other than the user moved it.
    fn correct(&self) {
        if let Some(now) = self.here() {
            *self.here.borrow_mut() = now;
        }
    }

    /// Shows the place before this one.
    pub fn back(&self) {
        self.step(&self.back, &self.forward);
    }

    /// Shows the place gone back from.
    pub fn forward(&self) {
        self.step(&self.forward, &self.back);
    }

    /// Shows the next place `from`, and keeps the one left `to` go the other way.
    /// A place that ends up where the window already is (a folder gone, whose
    /// nearest parent is the folder shown) is passed over.
    fn step(&self, from: &RefCell<Vec<Place>>, to: &RefCell<Vec<Place>>) {
        let left = self.here.borrow().clone();
        loop {
            let Some(place) = from.borrow_mut().pop() else {
                return;
            };
            *self.here.borrow_mut() = place.clone();
            self.show(place);
            if *self.here.borrow() != left {
                to.borrow_mut().push(left);
                return;
            }
        }
    }

    fn show(&self, place: Place) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        window.set_opened_from_search(false);
        match place {
            Place::Section(page) => window.invoke_show_section(page),
            Place::Album(album) => {
                window.invoke_show_section(Page::Albums);
                self.view.open_album_by_id(album);
            }
            Place::Artist(artist) => {
                window.invoke_show_section(Page::Artists);
                self.view.open_artist_by_id(artist);
            }
            Place::ArtistAlbum(artist, album) => {
                window.invoke_show_section(Page::Artists);
                self.view.open_artist_by_id(artist);
                self.view.open_artist_album_by_id(album);
            }
            Place::Playlist(playlist) => {
                window.invoke_show_section(Page::Playlists);
                self.view.playlists().open(playlist);
            }
            Place::Label(label) => {
                window.invoke_show_section(Page::Labels);
                self.view.labels().open(label);
            }
            // Not through `show-section`, which sends Folders to its top: the page
            // goes straight to the folder, so going up selects the one it came from.
            Place::Folder(path) => {
                self.view.folders().open(path);
                window.set_section(Page::Folders);
            }
            Place::Settings(settings_section) => {
                window.global::<SettingsNav>().invoke_show(settings_section);
                window.invoke_show_section(Page::Settings);
            }
            Place::LibraryCheck => {
                window
                    .global::<SettingsNav>()
                    .invoke_show(SettingsSection::Library);
                window.invoke_show_section(Page::Settings);
                self.view.check().open();
            }
        }
        // A page that is gone (an album removed meanwhile) leaves the window where
        // it ended up; that is where the history is now.
        if let Some(now) = self.here() {
            *self.here.borrow_mut() = now;
        }
    }
}
