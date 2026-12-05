//! A collection as a whole (an album, artist, playlist, label or folder), for the
//! menus that queue or like all of it: its tracks in its page's order, read by id
//! or path so a card or row works while another page is open.

use std::collections::HashSet;
use std::rc::Rc;

use slint::ComponentHandle;
use vcmp_library::{AlbumId, ArtistId, LabelId, PlaylistId, Track, TrackId};

use super::LibraryView;
use crate::confirm::{self, BIG_CHANGE};
use crate::favourites::{self, Hearts};
use crate::origin::Origin;
use crate::playlists::PlaylistKey;
use crate::{AppWindow, Collection, CollectionKind, Favourites};

/// Every track of a collection, in its page's order (files that are gone
/// included), and the origin its page's Play gives.
pub struct CollectionTracks {
    pub tracks: Vec<Track>,
    pub origin: Origin,
}

impl LibraryView {
    /// The tracks of `collection` now; `None` when it is gone or can't be read.
    pub fn collection_tracks(&self, collection: &Collection) -> Option<CollectionTracks> {
        let id = i64::from(collection.id);
        let (tracks, origin) = match collection.kind {
            CollectionKind::Album => {
                let album = AlbumId(id);
                (self.library.album_tracks(album).ok()?, Origin::Album(album))
            }
            CollectionKind::Artist => {
                let artist = if collection.id < 0 {
                    self.artist.borrow().as_ref()?.artist.id
                } else {
                    ArtistId(id)
                };
                (self.artist_tracks(artist)?, Origin::Artist(artist))
            }
            CollectionKind::Playlist => {
                let playlist = if collection.id < 0 {
                    match self.playlists.shown()?.key {
                        PlaylistKey::Playlist(playlist) => playlist,
                        PlaylistKey::Favourites => return self.favourites_tracks(),
                    }
                } else {
                    PlaylistId(id)
                };
                let entries = self.library.playlist_entries(playlist).ok()?;
                let tracks = entries.into_iter().map(|entry| entry.track).collect();
                (tracks, Origin::Playlist(playlist))
            }
            CollectionKind::Favourites => return self.favourites_tracks(),
            CollectionKind::Label => {
                let label = if collection.id < 0 {
                    self.labels.shown()?.id
                } else {
                    LabelId(id)
                };
                (self.library.label_tracks(label).ok()?, Origin::Label(label))
            }
            CollectionKind::Folder => {
                let index = usize::try_from(collection.id).ok()?;
                let (folder, tracks) = self.folders.tracks_under(index)?;
                (tracks, Origin::Folder(folder))
            }
        };
        Some(CollectionTracks { tracks, origin })
    }

    /// Everything by an artist, as their page plays it: their albums in its order,
    /// then the tracks they appear on elsewhere.
    fn artist_tracks(&self, artist: ArtistId) -> Option<Vec<Track>> {
        let mut tracks = Vec::new();
        for album in self.library.artist_albums(artist).ok()? {
            tracks.extend(self.library.album_tracks(album.id).ok()?);
        }
        tracks.extend(self.library.artist_appearances(artist).ok()?);
        Some(tracks)
    }

    /// The Favourites playlist, newest first as its page lists it.
    fn favourites_tracks(&self) -> Option<CollectionTracks> {
        let favourites = self.library.favourites().ok()?;
        Some(CollectionTracks {
            tracks: favourites.into_iter().map(|entry| entry.track).collect(),
            origin: Origin::Favourites,
        })
    }

    /// Answers the favourites entry of the collection menus.
    pub(super) fn connect_collection_favourites(self: &Rc<Self>, window: &AppWindow) {
        let state = window.global::<Favourites>();
        let weak = Rc::downgrade(self);
        state.on_prepare_collection(move |collection| {
            if let Some(view) = weak.upgrade() {
                let ids = view.collection_ids(&collection);
                view.hearts.prepare(&ids);
            }
        });
        let weak = Rc::downgrade(self);
        state.on_toggle_collection(move |collection| {
            if let Some(view) = weak.upgrade() {
                view.toggle_collection(&collection);
            }
        });
    }

    /// The collection's tracks by id, each once.
    fn collection_ids(&self, collection: &Collection) -> Vec<TrackId> {
        let Some(found) = self.collection_tracks(collection) else {
            return Vec::new();
        };
        let mut seen = HashSet::new();
        found
            .tracks
            .iter()
            .map(|track| track.id)
            .filter(|id| seen.insert(*id))
            .collect()
    }

    /// Likes every track of the collection, or takes them all out when all are
    /// liked. Changing more than [`BIG_CHANGE`] tracks asks first, and so does
    /// emptying the Favourites playlist.
    fn toggle_collection(&self, collection: &Collection) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let ids = self.collection_ids(collection);
        if ids.is_empty() {
            return;
        }
        let like = !favourites::all_liked(&ids);
        let changing = if like {
            ids.iter().filter(|id| !favourites::liked(**id)).count()
        } else {
            ids.len()
        };
        let empties_favourites = !like && self.is_favourites(collection);
        let hearts: Rc<Hearts> = self.hearts.clone();
        let change = move || hearts.set(&ids, like);
        let count = i32::try_from(changing).unwrap_or(i32::MAX);
        if empties_favourites {
            confirm::ask(
                &window,
                |ask| ask.invoke_ask_clear_favourites(count),
                change,
            );
        } else if changing > BIG_CHANGE {
            confirm::ask(
                &window,
                |ask| ask.invoke_ask_favourites(count, like),
                change,
            );
        } else {
            change();
        }
    }

    /// The collection is the Favourites playlist, from its card or its page.
    fn is_favourites(&self, collection: &Collection) -> bool {
        match collection.kind {
            CollectionKind::Favourites => true,
            CollectionKind::Playlist if collection.id < 0 => self
                .playlists
                .shown()
                .is_some_and(|open| open.key == PlaylistKey::Favourites),
            _ => false,
        }
    }
}
