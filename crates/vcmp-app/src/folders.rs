//! The folder browser: the music folders, and inside them the folders and files the
//! library holds. It is built from the library's tracks rather than read from the
//! disk, so it is instant and shows only music VCMP knows.
//!
//! Every folder shown is a place in the back and forward history
//! (`src/navigation.rs`): opening a folder, a step of the path, Backspace and Alt+Up
//! report the move, and the history shows a folder again through `open`. Going up
//! selects the folder the page came from.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use vcmp_library::{Library, Track};

use crate::library_view::format_duration;
use crate::{AppWindow, FolderRow, TrackRow};

pub struct FolderBrowser {
    window: slint::Weak<AppWindow>,
    library: Rc<Library>,
    // Every available track, once the page was shown.
    tracks: RefCell<Option<Vec<Track>>>,
    // The folder shown and the path down to it from its music folder (each step's
    // full path); empty for the list of music folders.
    path: RefCell<Vec<PathBuf>>,
    // What the page lists now.
    subfolders: RefCell<Vec<PathBuf>>,
    files: RefCell<Vec<Track>>,
    // The path last shown, to select the folder the page came from on going up.
    shown: RefCell<Vec<PathBuf>>,
    // Told when a library change moved the page up (see `on_corrected`).
    corrected: RefCell<Option<Box<dyn Fn()>>>,
}

impl FolderBrowser {
    pub fn connect(window: &AppWindow, library: Rc<Library>) -> Rc<Self> {
        let browser = Rc::new(Self {
            window: window.as_weak(),
            library,
            tracks: RefCell::default(),
            path: RefCell::default(),
            subfolders: RefCell::default(),
            files: RefCell::default(),
            shown: RefCell::default(),
            corrected: RefCell::default(),
        });
        let weak = Rc::downgrade(&browser);
        window.on_folders_needed(move || {
            let Some(browser) = weak.upgrade() else {
                return;
            };
            if browser.tracks.borrow().is_none() {
                browser.reload_tracks();
                browser.show();
            }
        });
        let weak = Rc::downgrade(&browser);
        window.on_open_folder(move |index| {
            let Some(browser) = weak.upgrade() else {
                return;
            };
            let folder = usize::try_from(index)
                .ok()
                .and_then(|index| browser.subfolders.borrow().get(index).cloned());
            if let Some(folder) = folder {
                browser.path.borrow_mut().push(folder);
                browser.show();
                browser.moved();
            }
        });
        let weak = Rc::downgrade(&browser);
        window.on_folder_go_to(move |index| {
            let Some(browser) = weak.upgrade() else {
                return;
            };
            browser
                .path
                .borrow_mut()
                .truncate((index + 1).max(0) as usize);
            // Before the page was first shown (the sidebar sends it to the top), the
            // tracks it needs come with its first showing.
            if browser.tracks.borrow().is_some() {
                browser.show();
            }
            browser.moved();
        });
        browser
    }

    /// Reads the tracks again after the library changed, once the page was shown.
    /// The folder shown stays, or its nearest folder that still holds tracks.
    pub fn reload(&self) {
        if self.tracks.borrow().is_none() {
            return;
        }
        self.reload_tracks();
        let before = self.path.borrow().len();
        self.fall_back();
        self.show();
        if self.path.borrow().len() != before
            && let Some(corrected) = &*self.corrected.borrow()
        {
            corrected();
        }
    }

    /// Shows `path` (each step's full path, from a music folder down; empty for the
    /// music folders), or its nearest folder that still holds tracks. The move is not
    /// reported: the history calls this to show a place it already is at.
    pub fn open(&self, path: Vec<PathBuf>) {
        if self.tracks.borrow().is_none() {
            self.reload_tracks();
        }
        *self.path.borrow_mut() = path;
        self.fall_back();
        self.show();
    }

    /// The path to the folder shown, each step's full path; empty for the list of
    /// music folders.
    pub fn path(&self) -> Vec<PathBuf> {
        self.path.borrow().clone()
    }

    /// Calls `corrected` whenever a library change moves the page up from a folder
    /// that lost its tracks. That is not a move of the user's, so the history puts
    /// the folder shown in place of the one it was at instead of remembering it.
    pub fn on_corrected(&self, corrected: impl Fn() + 'static) {
        *self.corrected.borrow_mut() = Some(Box::new(corrected));
    }

    /// Goes up from a folder that holds no tracks now to the nearest one that does.
    /// The music folder itself stays even when empty, as on the top level, unless it
    /// is no longer one of the music folders.
    fn fall_back(&self) {
        let tracks = self.tracks.borrow();
        let holds_tracks = |folder: &Path| {
            tracks
                .iter()
                .flatten()
                .any(|track| track.path.starts_with(folder))
        };
        let mut path = self.path.borrow_mut();
        while path.len() > 1 && !holds_tracks(path.last().expect("not empty")) {
            path.pop();
        }
        if let Some(music_folder) = path.first() {
            let sources = self.library.sources().unwrap_or_default();
            if !sources.iter().any(|source| &source.path == music_folder) {
                path.clear();
            }
        }
    }

    /// Reports a move to the history, as the window does for its pages.
    fn moved(&self) {
        if let Some(window) = self.window.upgrade() {
            window.invoke_navigated();
        }
    }

    /// The files of the folder shown, in the order listed.
    pub fn files(&self) -> Vec<Track> {
        self.files.borrow().clone()
    }

    /// Every track under the folder at row `index` of the list shown, subfolders
    /// included, in the order the browser lists them: each subfolder in turn, then
    /// the folder's own files. With the folder's path, for the queue's origin.
    pub fn tracks_under(&self, index: usize) -> Option<(PathBuf, Vec<Track>)> {
        let folder = self.subfolders.borrow().get(index).cloned()?;
        let tracks = self.tracks.borrow();
        let mut under: Vec<(ListingKey, Track)> = tracks
            .iter()
            .flatten()
            .filter_map(|track| {
                let inside = track.path.strip_prefix(&folder).ok()?;
                Some((listing_key(inside), track.clone()))
            })
            .collect();
        under.sort_by(|a, b| a.0.cmp(&b.0));
        Some((folder, under.into_iter().map(|(_, track)| track).collect()))
    }

    /// The folder shown, if it is not the list of music folders.
    pub fn folder(&self) -> Option<PathBuf> {
        self.path.borrow().last().cloned()
    }

    fn reload_tracks(&self) {
        let tracks = self.library.tracks().unwrap_or_else(|error| {
            log::error!("could not read the tracks: {error}");
            Vec::new()
        });
        *self.tracks.borrow_mut() = Some(tracks);
    }

    fn show(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let tracks = self.tracks.borrow();
        let tracks = tracks.as_deref().unwrap_or_default();
        let path = self.path.borrow();
        let (rows, subfolders, files) = match path.last() {
            None => self.music_folders(tracks),
            Some(folder) => contents(folder, tracks),
        };
        // Going up selects the folder on the way down to where the page was.
        let selected = {
            let shown = self.shown.borrow();
            match shown.get(path.len()) {
                Some(came_from) if shown.starts_with(&path[..]) => {
                    subfolders.iter().position(|folder| folder == came_from)
                }
                _ => None,
            }
        };
        *self.shown.borrow_mut() = path.clone();
        let crumbs: Vec<SharedString> = path.iter().map(|step| name(step).into()).collect();
        let file_rows: Vec<TrackRow> = files.iter().map(file_row).collect();
        window.set_folder_crumbs(ModelRc::new(VecModel::from(crumbs)));
        window.set_folder_rows(ModelRc::new(VecModel::from(rows)));
        window.set_folder_files(ModelRc::new(VecModel::from(file_rows)));
        window.set_folder_selected(selected.map_or(0, |index| index as i32));
        *self.subfolders.borrow_mut() = subfolders;
        *self.files.borrow_mut() = files;
    }

    /// The top level: each music folder with the tracks under it.
    fn music_folders(&self, tracks: &[Track]) -> (Vec<FolderRow>, Vec<PathBuf>, Vec<Track>) {
        let sources = self.library.sources().unwrap_or_else(|error| {
            log::error!("could not read the music folders: {error}");
            Vec::new()
        });
        let rows = sources
            .iter()
            .map(|source| FolderRow {
                name: name(&source.path).into(),
                track_count: tracks
                    .iter()
                    .filter(|track| track.path.starts_with(&source.path))
                    .count() as i32,
                missing: !source.path.is_dir(),
            })
            .collect();
        let paths = sources.into_iter().map(|source| source.path).collect();
        (rows, paths, Vec::new())
    }
}

/// A folder's subfolders that hold tracks (by name, with their track counts), and
/// the tracks right inside it (by file name).
fn contents(folder: &Path, tracks: &[Track]) -> (Vec<FolderRow>, Vec<PathBuf>, Vec<Track>) {
    let mut subfolders: BTreeMap<(String, PathBuf), i32> = BTreeMap::new();
    let mut files = Vec::new();
    for track in tracks {
        let Ok(inside) = track.path.strip_prefix(folder) else {
            continue;
        };
        let mut components = inside.components();
        let first = components.next();
        match (first, components.next()) {
            (Some(_), None) => files.push(track.clone()),
            (Some(first), Some(_)) => {
                let path = folder.join(first);
                let key = (name(&path).to_lowercase(), path);
                *subfolders.entry(key).or_default() += 1;
            }
            (None, _) => {}
        }
    }
    files.sort_by_cached_key(|track| name(&track.path).to_lowercase());
    let rows = subfolders
        .iter()
        .map(|((_, path), count)| FolderRow {
            name: name(path).into(),
            track_count: *count,
            missing: false,
        })
        .collect();
    let paths = subfolders.into_keys().map(|(_, path)| path).collect();
    (rows, paths, files)
}

/// Where a file inside a folder comes in the browser's listing, as a key to sort
/// by: folder by folder down its path, subfolders before files (the flag), each by
/// name with case ignored, then as written, as `contents` lists them.
type ListingKey = Vec<(bool, String, String)>;

fn listing_key(inside: &Path) -> ListingKey {
    let parts: Vec<String> = inside
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    let last = parts.len().saturating_sub(1);
    parts
        .into_iter()
        .enumerate()
        .map(|(at, part)| (at == last, part.to_lowercase(), part))
        .collect()
}

/// A file shows its file name first, since the browser is where badly tagged files
/// are found; the tags come second.
fn file_row(track: &Track) -> TrackRow {
    let artist = track.artist.as_deref().unwrap_or_default();
    let tags = if artist.is_empty() {
        track.title.clone()
    } else {
        format!("{} · {artist}", track.title)
    };
    TrackRow {
        title: name(&track.path).into(),
        artist: tags.into(),
        duration: format_duration(track.duration).into(),
        path: track.path.to_string_lossy().as_ref().into(),
        labels: crate::labels::chips(track.id),
        track_id: crate::favourites::row_id(track.id),
        liked: crate::favourites::liked(track.id),
        ..TrackRow::default()
    }
}

fn name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn track(path: &str) -> Track {
        Track {
            id: vcmp_library::TrackId(0),
            path: PathBuf::from(path),
            available: true,
            format: None,
            title: "t".into(),
            artist: None,
            artist_id: None,
            album: None,
            album_id: None,
            album_artist: None,
            track_number: None,
            disc_number: None,
            year: None,
            genre: None,
            duration: Duration::ZERO,
            added: std::time::UNIX_EPOCH,
        }
    }

    #[test]
    fn a_folder_lists_subfolders_with_counts_then_its_files() {
        let tracks = [
            track("/m/b/2.flac"),
            track("/m/A/x/1.flac"),
            track("/m/A/2.flac"),
            track("/m/z.mp3"),
            track("/m/a.mp3"),
            track("/other/3.flac"),
        ];
        let (rows, paths, files) = contents(Path::new("/m"), &tracks);
        let rows: Vec<(String, i32)> = rows
            .into_iter()
            .map(|row| (row.name.to_string(), row.track_count))
            .collect();
        assert_eq!(rows, [("A".to_string(), 2), ("b".to_string(), 1)]);
        assert_eq!(paths, [PathBuf::from("/m/A"), PathBuf::from("/m/b")]);
        let files: Vec<String> = files.iter().map(|t| name(&t.path)).collect();
        assert_eq!(files, ["a.mp3", "z.mp3"]);
    }
}
