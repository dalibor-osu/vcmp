//! VCMP's desktop front end: the Slint UI and the glue that feeds it from the core
//! crates.

pub mod agents;
pub mod albums;
pub mod artist_photos;
pub mod confirm;
pub mod cover_fetch;
pub mod days;
pub mod favourites;
pub mod folders;
pub mod icons;
pub mod labels;
pub mod lastfm_service;
pub mod library_check;
pub mod library_service;
pub mod library_view;
pub mod media_keys;
pub mod moving_pictures;
pub mod navigation;
pub mod origin;
pub mod player_service;
pub mod playlists;
pub mod preferences;
pub mod saved_queue;
pub mod selection;
pub mod settings_nav;
pub mod setup;
pub mod shortcuts;
pub mod tag_editor;
pub mod theme;
pub mod themes;
pub mod title_bar;
pub mod updates;
pub mod wheel;
pub mod worker;
pub mod zoom;

slint::include_modules!();

/// Creates the main window with the light theme and the icon art installed.
pub fn create_window() -> Result<AppWindow, slint::PlatformError> {
    let window = AppWindow::new()?;
    theme::install(&window);
    icons::install(&window);
    selection::install(&window);
    zoom::install(&window);
    title_bar::install(&window);
    moving_pictures::install(&window);
    settings_nav::install(&window);
    window.set_version(env!("CARGO_PKG_VERSION").into());
    Ok(window)
}
