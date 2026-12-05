# UI foundation

How VCMP's Slint UI is put together and why. Visual direction comes from
[DESIGN.md](DESIGN.md); this file records how the code applies it. Keep it in sync
with `crates/vcmp-app/ui/`.

Design Read: a desktop music player shell for music enthusiasts, in a calm pastel
language (inspired by Catppuccin) with one accent, pink unless the user picks
another, and no glow (the owner dropped
the neon on 2026-10-18), dial ENERGY 1 / RHYTHM 2 / MOTION 2 (the dials come from
DESIGN.md).

## Files

| File | Holds |
|---|---|
| `ui/theme.slint` | `ThemePalette` struct, `ThemeKind` and `ReduceMotion` enums, `Theme` global: the chosen theme's colours and kind, spacing, radii, type sizes, target height, content, column and dialog widths, the detail pages' cover size, the zoom, durations, drag scrolling |
| `ui/components.slint` | `FocusRing`, `MenuHost` (see "Menus over lists"), `ScrollArea` (every scrolling part but the album grid and the songs table, without a scroll bar), `EdgeScroll`, `NavItem`, `PlaylistLink`, `SegmentedChoice`, `Toggle`, `SettingRow`, `Button`, `IconButton`, `Dropdown`, `SearchField`, `TextField`, `ProgressBar`, `Modal` (the dialog frame of the tag editor, the pickers, the confirmation, the setup wizard and the import report) |
| `ui/setup.slint` | `Setup` global and `SetupWizard`: the first-run setup wizard (see "Setup wizard") |
| `src/setup.rs` | Whether the wizard opens at the start, and its `ui.setup_done` flag |
| `ui/setting-rows.slint` | `DiscordRow`, `LyricsOnlineRow`, `ZoomRow`, `MotionRow`: Settings rows the setup wizard shows too |
| `ui/themes.slint` | `Themes` global, `ThemeWords`, and `ThemeRow`, `AccentRow`, `ThemeFilesRow` (Settings' rows) with `ThemeRows` (the wizard's theme and accent): the theme tiles, the accent dots and the theme file buttons, notes and contrast warning (see "Themes") |
| `ui/settings-nav.slint` | `SettingsSection`, `SettingEntry` and the `SettingsNav` global: the section Settings shows, its search's query and results, and `open` for links into a section (see "Settings") |
| `src/settings_nav.rs` | Settings' search (every typed word in a block's title, section name or keywords) and `open`, which shows Settings on a section from the wizard or the photo picker |
| `ui/confirmation.slint` | `Confirmation` global and `ConfirmDialog`: the "are you sure?" before deleting a playlist, a label or the agents' backups, and before queuing or liking more than 500 tracks at once (see "Collection menus") |
| `ui/icons.slint` | The `Glyph` names, the `IconArt` global and `Icon` |
| `ui/pages.slint` | `SearchPage`, `AlbumsPage`, `ArtistsPage`, `PlaylistsPage`, `SongsPage`, `FoldersPage`, `SettingsPage` (its sections, list and search, the list of entries the search reads, and its last section, About, with the `AboutSlint` badge) |
| `ui/album-grid.slint` | `AlbumGrid` (cards created only for the rows in view; round for artists, track counts for playlists), `AlbumCard`, and `CardGrid` for a few cards inside a page |
| `ui/playlist-page.slint` | `PlaylistView`: one playlist's picture, name, actions and tracks |
| `ui/picture.slint` | `PictureFrame`, `PictureSlot`, the `MovingPictures` global and `MovingPicture`: a detail page's or the now playing view's picture, which plays an animation's frames while in sight |
| `src/moving_pictures.rs` | Decodes an animated picture's frames off the UI thread while it is in sight with motion allowed, and lets them go after |
| `ui/playlist-state.slint` | `Playlists` global: the playlist names every Add to playlist menu lists |
| `ui/playlist-import.slint` | `PlaylistImport` global, `UnmatchedEntry` and `PlaylistImportReport`: the dialog saying what an import of an M3U file left out |
| `src/playlists.rs` | `PlaylistBrowser`: the playlist grid and page, the sidebar list, and the edits behind them |
| `ui/artist-page.slint` | `ArtistView`: one artist's picture, albums and appearances |
| `ui/songs-page.slint` | `SongTable`: every track with sortable columns that the header menu shows and hides, only the rows in view created; `SongDates`, the Last played and Added texts |
| `src/days.rs` | Local calendar days (`DayStamp`) for the songs table's Last played and Added columns |
| `ui/folders-page.slint` | `FolderBrowser`: the path back up, the folders and the files of one folder |
| `src/folders.rs` | `FolderBrowser`: the folder tree built from the library's tracks |
| `ui/album-page.slint` | `AlbumView`: one album's cover, details and tracks by disc; `TrackList`, the track list every page shares, and its `TrackSelection` global |
| `ui/selection.slint` | `SelectionChange`: how a track list's selection changes |
| `ui/columns.slint` | `ColumnWidths` global (the saved column shares), `SongColumns` (the songs table's columns that show) and `ColumnEdge`, the resizable edge between two column headings |
| `src/selection.rs` | Applies selection changes to a list's rows, and picks the rows a menu acts on |
| `ui/cover-picker.slint` | `CoverSearch` global and `CoverPicker`: "Find cover online" and the covers to pick from, for the album page's album or any album by id (`find-album`) |
| `src/cover_fetch.rs` | `CoverFetch`: runs the cover search, stores the picked cover and shows it everywhere |
| `ui/photo-picker.slint` | `PhotoSearch` global and `PhotoPicker`: an artist's photo, found online or from a file |
| `src/artist_photos.rs` | `ArtistPhotos`: runs the photo search, keeps the chosen photo and shows it on the page and the cards |
| `ui/tag-editor.slint` | `TagEditorState` global and `TagEditorView`: one track's or an album's tags and cover, and the list of changes before writing several files |
| `src/tag_editor.rs` | `TagEditor`: fills the editor, works out what changed, lists it before writing several files, writes it in the background and refreshes the views |
| `src/albums.rs` | `CoverGrid`: a card grid's model with background picture loading, used by `AlbumBrowser` (the album grid), the artist and playlist grids, an artist's albums and search |
| `src/library_view.rs` | Connects the library to the album and artist grids, search and the songs table, and opens album and artist pages; owns the folder and playlist browsers |
| `ui/library-state.slint` | `LibraryState` global: music folders, scan progress and results |
| `ui/library-settings.slint` | The music folders in Settings' Library section, shown in the setup wizard too |
| `src/library_service.rs` | `LibraryService`: folders, background scans, automatic updates |
| `ui/player-state.slint` | `PlayerState` global: the current track, position, volume, shuffle, repeat, lyrics |
| `ui/player-bar.slint` | `PlayerBar`, its play button and the `Slider` |
| `ui/now-playing.slint` | `NowPlayingView`: the playing track's large cover and details over the pages, or its lyrics |
| `ui/lyrics.slint` | `LyricsView`: synced lyrics following the line playing, or plain lyrics, in the now playing view |
| `ui/queue-panel.slint` | `QueuePanel`: the track playing, Up next and what follows |
| `ui/icons/*.svg` | The control icons, painted in `currentColor` |
| `src/icons.rs` | `IconArt`: writes the tint into an icon's SVG and keeps the result |
| `src/player_service.rs` | `PlayerService`: commands to the playback engine, its events into `PlayerState` |
| `src/player_service/lyrics.rs` | The playing track's lyrics: read off the UI thread, LRCLIB asked through the cache, the line playing timed from the positions |
| `src/saved_queue.rs` | The queue kept across restarts, as versioned JSON in the settings |
| `ui/lastfm-state.slint` | `LastfmState` global: whether the build has Last.fm, the account, connecting, what went wrong, "Love on Last.fm" and the import of loved tracks |
| `ui/lastfm-settings.slint` | `LastfmRow`: the Last.fm setting and its Connect, Cancel or Disconnect button; `LastfmLoveRow` and `LastfmImportRow`, shown while an account is connected |
| `src/lastfm_service.rs` | `LastfmService`: the Last.fm rows, the account, plays into the scrobble queue, hearts into the love queue, and the import's progress and result |
| `ui/app-window.slint` | `AppWindow`: sidebar, current-page marker, content area |
| `ui/sidebar-sections.slint` | `SidebarSections` global (which library sections the sidebar shows) and `SidebarRows`, their switches in Settings' Appearance |
| `ui/updates.slint` | `UpdateState` global, `UpdateLink`, the sidebar's update note, `UpdateDialog`, and `UpdateCheckRow` and `PrereleaseRow`, in Settings' General section (the wizard shows the first) |
| `ui/agents.slint` | `AgentState` global, the rows of Settings' AI agents section (`AgentsSwitchRow`, `AgentsConnection`, `AgentsPlaybackRow`, `AgentsPortRow`, `AgentsChangesRow`, `AgentsBackupsRow`), `ChangeHistory` (the dialog listing the changes by agents), the sidebar's review note and `ChangeReview`, the dialog that reviews a change, with `ChangeTable` for each file's changes |
| `src/agents.rs` | `AgentService`: the switch and the MCP server (`vcmp-mcp`), the history, the review (accepting writes in the background like the tag editor), undo, the backups, and the upkeep at start and daily; `AppChanges` brings agents' requests from the server's thread; `AppPlayback` (`src/player_service/agent_playback.rs`) brings their playback requests to `PlayerService` |
| `src/updates.rs` | The update switches, saved in the settings, the newer release found, the update dialog's install, and the start-up arguments of a hand-over |
| `ui/labels.slint` | `Labels` global, `LabelEntry`, `LabelDot`, `LabelChip(s)`, `LabelFilter` (the Songs and Albums pages' label filter), `LabelEditor` (the dialog that makes or edits a label, with the palette and the custom colour picker) and the labels list in Settings' Library section |
| `ui/label-page.slint` | `LabelsPage`: the Labels section's list, and `LabelView`, one label's tracks with Play and Shuffle |
| `src/labels.rs` | `LabelBrowser`: labels behind the `Labels` global: the menus' choices and toggles, the dialog, the filters, the label page, the chips rows show, the colour picker's images |
| `ui/favourites.slint` | `Favourites` global (the fixed name, the menus' entry and the hearts' callbacks) and `FavouritesPicture`, the heart the Favourites playlist shows for a picture |
| `src/favourites.rs` | `Hearts`: the liked set rows read, the one path that likes and unlikes, and the update of every heart on screen |
| `ui/library-check.slint` | `LibraryCheck` global and `LibraryCheckPage`: duplicates, missing tags and missing covers, opened from Settings (see "Library check") |
| `src/library_check.rs` | `CheckPage`: fills the page from the library's checks, hands its actions to the player, the tag editor, the cover picker and the file manager, and stores "Not duplicates" |
| `src/theme/mod.rs` | The built-in themes, the accents and the labels' colours, plus their contrast tests; `apply` hands a palette to the `Theme` global |
| `src/theme/contrast.rs` | The WCAG AA check: the pairs a palette must keep apart, used by the tests and the Settings warning |
| `src/theme/file.rs` | Theme files: reading, writing and listing the themes folder |
| `src/themes.rs` | `Themes`: the chosen theme in `ui.theme`, the first start's pick, the themes folder, and the `Themes` global |
| `src/zoom.rs` | The zoom: its steps, and the window's scale factor as the system's times the zoom |

## Rules enforced by tests

| Rule | Test |
|---|---|
| No colour literals in `.slint` files; every colour comes from `Theme.colors` | `tests/ui_invariants.rs` |
| Durations only in `theme.slint`, so reduced motion turns all motion off in one place | `tests/ui_invariants.rs` |
| Every user-visible string goes through `@tr()` (exceptions: "VCMP", "Sora", the slint.dev URL) | `tests/ui_invariants.rs` |
| Every text pairing reaches 4.5:1 and every control boundary 3:1, on every built-in theme with every accent it offers; label dots reach 3:1 on every built-in theme | `src/theme/mod.rs` |
| The theme and accent are restored; `light` and `dark` saved before themes keep their look; theme files load, or are listed with what is wrong; a chosen file that is gone falls back to the built-in theme of its kind | `tests/themes.rs`, `src/themes.rs`, `src/theme/file.rs` |
| Every wrapped text sets `min-height: self.preferred-height` (or its height outright). Slint 1.18.1 measures an element an `if` creates at its single-line width, so a wrapped text there lost its last lines ([slint-ui/slint#13655](https://github.com/slint-ui/slint/issues/13655), fixed after 1.18.1); a text's own preferred height follows its real width. Drop the rule once Slint is past the fix | `tests/ui_invariants.rs` |
| Clicking, keyboard-only use, theme choice and reduced motion (the user's choice against the system's) behave as designed; nothing leaves a 780 px wide window | `tests/ui_behaviour.rs` |
| No std-widgets `ScrollView`: every scrolling part is a `ScrollArea`, which draws no scroll bar; the queue and Settings show none, and the queue's rows and Clear end inside the panel | `tests/ui_invariants.rs`, `tests/player.rs` |
| Every track or collection menu (one with Play next or Add to playlist) has the favourites entry | `tests/ui_invariants.rs` |
| Every block of Settings has one entry in the list its search reads, and every entry one block | `tests/ui_invariants.rs` |
| Each section of Settings shows its own rows; the search shows what it finds across sections; a narrow page has the sections' dropdown; the wizard's link opens AI agents | `tests/settings.rs` |

## Palettes

Four built-in themes ([spec](specs/2026-11-05-custom-themes.md)): VCMP's own pastel
palettes, inspired by Catppuccin, with red for errors. Light and Dark are the two
palettes VCMP had before themes, unchanged. The dark ones differ in depth and in
temperature: Dark is cool blue-grey, Darker warm brown-grey and deeper, Midnight
neutral and close to black. The accent is chosen apart from the theme.

| Token | Light | Dark | Darker | Midnight | Use |
|---|---|---|---|---|---|
| base | `#eff1f5` | `#1e1e2e` | `#1c1917` | `#0e0e10` | Content background |
| mantle | `#e6e9ef` | `#181825` | `#151311` | `#08080a` | Sidebar |
| surface | `#ccd0da` | `#313244` | `#2f2a26` | `#232327` | Hover, selected item, control track |
| outline | `#7c7f93` | `#6c7086` | `#736a63` | `#65656d` | Control boundaries |
| text | `#4c4f69` | `#cdd6f4` | `#e8ded5` | `#e2e2e8` | Text |
| text-muted | `#5c5f77` | `#a6adc8` | `#b5aaa0` | `#a3a3ad` | Descriptions, only on base or mantle |
| accent | the accent | the accent | the accent | the accent | Current page, selected option, switched-on state |
| on-accent | `#eff1f5` | `#11111b` | `#0f0d0c` | `#08080a` | Text and marks on accent |
| error | `#d20f39` | `#f38ba8` | `#f38ba8` | `#f38ba8` | What is wrong, as text on base only |
| scrim | `#4c4f69` at 45 % | `#11111b` at 70 % | `#0f0d0c` at 70 % | `#08080a` at 70 % | Dims the sidebar and pages behind a dialog |

The accents are the label hues, in their order; pink is the default. On the dark
themes an accent is the label's pastel. On Light it is the same hue darkened by hand
until it reaches 4.5:1 on `surface`, the hardest of the three backgrounds; yellow is
brown by then, so Light doesn't offer it, and a yellow accent shows as pink there
(the choice is kept for the dark themes).

| Accent | Light | Dark themes |
|---|---|---|
| pink | `#a1197d` | `#f5c2e7` |
| mauve | `#6f13e7` | `#cba6f7` |
| red | `#ae0c2f` | `#f38ba8` |
| peach | `#983801` | `#fab387` |
| yellow | (none) | `#f9e2af` |
| green | `#28641b` | `#a6e3a1` |
| teal | `#0f6166` | `#94e2d5` |
| sky | `#025d81` | `#89dceb` |
| blue | `#094bcf` | `#89b4fa` |
| lavender | `#1034fc` | `#b4befe` |

Paler greys fail contrast on the light backgrounds, so the light theme's muted text
and outlines are the darker `#5c5f77` and `#7c7f93`. Even `#5c5f77` is 4.05:1 on the
light surface, so a row filled for hover or selection turns its secondary text to
`text`. The light red is 4.80:1 on base but 4.46:1 on mantle, so errors are written
on base only. Nothing is drawn on the scrim; a dialog's card is base, with a surface
border, so the dialog's text keeps base's contrast.

## Themes

- **One theme at a time.** `src/themes.rs` resolves the choice to one palette and a
  kind and hands both to the `Theme` global (`theme::apply`). The kind sets
  `Theme.dark`, which picks the label colours and the Windows caption buttons, and
  `Palette.color-scheme`, so the std widgets and the system title bar follow the
  theme and no longer the OS.
- **Saved** as JSON in `ui.theme`: `{"theme":"darker","accent":"teal"}`, or
  `{"theme":"file:dusk","kind":"dark","accent":"pink"}` for a theme file. The kind
  lets the built-in theme of that kind stand in when the file is gone; the accent
  stays saved while a file is chosen, for going back to a built-in theme. Before
  themes the value was `light`, `dark` or `system`: `light` and `dark` are the
  built-in themes of the same name.
- **The first start** (nothing saved, the old `system`, or a value VCMP can't read)
  shows Light and waits for the OS's scheme, which Slint reports once the window
  exists (`Theme.system-scheme-known`, watched by `AppWindow`). The pick is then
  saved and stays; a choice made before that wins. A system that never reports a
  scheme keeps Light, and is asked again at the next start.
- **Theme files** are TOML files in the `themes` folder next to the library
  database (`<data dir>/themes/`, or `$VCMP_HOME/themes/`), read at start and on
  Reload, never watched:

  ```toml
  name = "Dusk"
  kind = "dark"            # or "light"

  [colors]
  base = "#1e1e2e"
  mantle = "#181825"
  surface = "#313244"
  outline = "#6c7086"
  text = "#cdd6f4"
  text-muted = "#a6adc8"
  accent = "#f5c2e7"
  on-accent = "#11111b"
  error = "#f38ba8"
  scrim = "#11111bb3"      # #rrggbbaa: translucent
  ```

  Every colour of the palette is required; keys VCMP doesn't know are ignored. A
  colour added to the palette later gets a default derived from the others, so
  older files keep loading. A file that can't be used is listed under the buttons
  with what is wrong (`ThemeWords.problem`) and not offered.
- **Settings** shows the tiles (built-in themes, then theme files by file name),
  the accent dots (not on a theme file, which brings its own accent), and Open
  themes folder, Save as theme file (the current built-in theme with its accent, as
  `<id>-copy.toml`, a number added if taken) and Reload. A chosen file that fails
  WCAG AA still applies, and the pairs below AA are listed with their contrast
  (`theme/contrast.rs`, the same check the tests use). A chosen file that is gone
  or broken shows the built-in theme of its kind, with a note naming the file.
- **The setup wizard** shows the built-in themes and the accent only.
- Without a library database the choice lasts for the session; the first start's
  pick doesn't run.

## Design decisions

| Decision | Reason |
|---|---|
| Palettes live in Rust, not in Slint | One source for the UI and the contrast tests; future custom themes only swap values |
| Pink marks what is active (page, option, switch) | Gives the accent a job, so it stays an accent rather than decoration |
| No glow | The owner dropped the neon (2026-10-18). The page marker's glow, the one neon touch, barely showed in the light theme |
| Red only for errors, with words | The owner's choice (2026-10-18): pink means active, so a wrong value marked in pink read as selected. The red label is bold and the sentence under the form names the field, so the colour never carries the message alone |
| Sora for everything, two weights (400, 600) | The owner's choice; two weights carry hierarchy without a second family at ENERGY 1 |
| Type scale 12 / 14 / 16 / 20 / 26 px, and 34 px for the track in the now playing view (42 px when the view is wider than 1800 px) and for the title of an album, artist or playlist page | Small steps suit a calm UI; the page title is the one large element per screen, and the now playing view's and a detail page's titles take its place there, a step larger next to the large cover. A detail page's artist line is 20 px and its counts 14 px, so the header reads at a glance beside its cover (the owner's request, 2026-10-28) |
| Now playing and lyrics cover the pages, not the player bar | The bar already holds every control, so the views need none of their own and the controls stay where people know them |
| Now playing and lyrics are two views, one at a time, each with its own button in the player bar; nothing is remembered between them | The owner's choices (2026-11-19, [spec](specs/2026-11-19-visual-ux-improvements.md)), replacing the lyrics toggle inside now playing (2026-11-07): each button opens its view, closes it, or switches from the other, and Escape closes whichever is open. The lyrics view keeps the small cover and the names above the lines, stays open on a track without lyrics and says so, and the Lyrics button is disabled for such a track unless the view is open. The line playing is in the accent, whose job is "what plays now" |
| Titles, artists and albums of the playing track are links, underlined on hover | People expect to go from what plays to where it comes from; the underline marks a link without adding colour |
| Spacing scale 4 / 8 / 12 / 16 / 24 / 40 px | Bigger gaps separate sections, small ones group a label with its description |
| Radii 2 / 8 / 12 px; round (half the element's size) for icon-only buttons, the play button, progress and slider tracks, the slider knob and drop lines; the switch is a pill | Circles and round-ended tracks are what those controls are; everything else uses the three radii. `tests/ui_invariants.rs` refuses a radius written in bare pixels |
| Content column capped at 720 px, except track lists and the songs table | Keeps a setting's label and its control within one glance on wide windows. Track lists span the page: the owner found half a wide window left empty beside them unfinished (2026-10-18) |
| Settings in a column in the middle of the page, 60 % of its width, from 720 to 960 px (`Theme.column-max-width`), with its list of sections beside it | The owner's request (2026-10-20): the column at the left of a wide window, with the right side blank, looked weird. 960 px still keeps a setting's label and its control within reach |
| About is the last section of Settings, not a page of its own | The owner's request (2026-11-19, issue #107). It keeps the version, the update link, the licences, the credits and the `AboutSlint` badge the Slint licence asks for |
| Sidebar plus content area | Agreed in the spec; it holds only the pages that exist (Search, Albums, Artists, Playlists, Labels, Songs, Folders, Settings), then the playlists and labels by name |
| The sidebar's sections in three groups: Search; Albums to Folders; Settings | The owner's request (2026-10-18): Search and the app's own page are not views of the library. A gap with a faint line sets the groups apart, the order stays; the page marker adds the gaps above its section |
| The library's sections can be hidden from the sidebar, each with a switch in Settings' Appearance; Search and Settings always show | The owner's request (2026-11-19, issue #107). The sidebar is driven by which sections show (`SidebarSections`) and the window tracks the section shown by its page (`AppWindow.section`), not by a place in a list, so hiding moves nothing else. A hidden Playlists or Labels takes its list below the sections with it. Links into a hidden section still open its pages, with no section marked. The window opens on the first section shown, Search if none is. Saved as `ui.sidebar_hidden`, the names of the hidden ones, so a section added later shows |
| A sidebar section always opens on its grid | The owner's request (2026-10-18): the album, artist or playlist last open is not where someone choosing Albums means to go |
| A click selects a track; the play button in the number's place, a double-click or Enter plays | The owner's request (2026-10-18), as in Spotify and MusicBee: a stray click no longer starts music, and the button keeps playing one click away |
| Column widths as shares, dragged at the edge between headings | The owner's request (2026-10-18). Shares fit any window width; one setting serves every track list, another the songs table |
| Folder browser built from the library, files listed by file name | Instant, and it shows the music VCMP knows; the file name comes first because the browser is where badly tagged files are found |
| Songs table without a track-number column, missing values sorted last | Numbers only mean something within an album, which the Album column already orders; untagged files at the top would hide the library behind them |
| Search first in the sidebar, the app opening on Albums | Search is the way into every other page, as in most players; Albums is still what people come to see |
| Artists in round frames, albums in rounded squares | The shape tells the two grids apart at a glance, as people know it from other players |
| An artist's picture is their photo, or without one their newest album's cover | A grid of identical initials said nothing; the cover is theirs and recognisable. Credit-only artists without a photo keep the initial |
| Album artists by default, everyone behind a switch | The owner's choice: 391 of 532 artists in their library are only credited on others' albums, and would crowd the grid |
| Chevron on the album page's back button | Shows the direction of the action; it's the one arrow in the UI |
| Accent-filled button only for "Add music folder…" on the empty library pages (Albums, Artists, Songs, Folders) | The single action those empty screens exist for; every other button is outlined. Not yet true: Play, the tag editor's save buttons and the review's Write button are filled too, which audit 001 (finding 5) leaves open with the accent's jobs (finding 3) |
| Scan progress at the bottom of the sidebar | Albums appear during a long first scan; progress stays visible on any page |
| No scroll bars anywhere | The owner's decision (2026-10-30, issue #67). The std-widgets `ScrollView` drew its bar over the content and widened it on hover: in the queue it covered the durations, the remove buttons and Clear, on a light grey track that matched nothing else in VCMP. The album grid and the Songs page already scrolled without one. The wheel, the touchpad and the keyboard (the focus brings what it reaches into view) scroll every part; `ScrollArea` in `components.slint` is the std `ScrollView` without its bars, so nothing needs theming |
| The sidebar's sections and playlists scroll as one, above its foot | Up to eight sections and any number of playlists don't fit a short window. Scrolling them together keeps one scroll in the sidebar, and the scan status and update note stay in view below. The keyboard scrolls the focused entry into view; the page marker scrolls with its section |
| A newer VCMP is a muted link at the foot of the sidebar, and a link in Settings' About section | The sidebar is on screen on every page, so the note is seen without opening anything; small, muted and in a corner, it doesn't compete with the navigation or interrupt listening. A dialog or toast would interrupt, a badge would be a second accent, and a note only in Settings would go unseen. A running scan takes its place, as the scan's progress matters now and the note waits |
| Accent on the play button, the playback progress and the playing track | All three mark what is playing now; the volume fill is muted because it is a setting |
| Track numbers and durations muted, titles in text colour | The title is what people scan for; numbers support it |
| One list of themes, no light/dark switch; the first start picks Light or Dark from the OS once | The owner's decision (2026-10-20, kept 2026-11-05): VCMP offers themes rather than a mode. Following the OS later is gone; the first start still matches it |
| Theme tiles that show each theme's colours, accent dots below | A theme is seen before it is picked. The tiles wrap into rows, so many theme files still fit |
| Motion: marker slide, page fade, control transitions (120 / 220 ms) | MOTION 2: transitions show where the selection went; nothing of the UI's own loops |
| An animated picture (GIF, WebP, APNG) plays on the album, artist and playlist pages and in the now playing view; grids, lists, search, the sidebar, the player bar and the queue show its first frame. Awaiting the owner's review (DESIGN.md) | The owner asked for animated pictures (issue #56). The animation is the owner's own content, not UI motion, so it plays where the picture is the subject and the page holds one; a grid of moving covers would compete for attention and cost CPU and memory with every card. Reduced motion (the OS's or Settings') shows the first frame, and is the way to stop it |
| Reduce motion is System, On or Off, defaulting to System | Built like the theme choice once was. People who need less motion set it once in the OS for every app; On and Off still decide for VCMP alone, either way |
| An album's and an artist's other actions in a More menu ("…") beside Play and Shuffle | The owner's request (2026-10-28): the buttons under the cover (Add to playlist…, Edit tags…, the photo's) were distracting and seldom used. The playlist page already worked this way, so the three detail pages now share it. The album's menu holds Find cover online (or Find another cover and Remove cover for a cover fetched online), Add to playlist and Edit tags…; the artist's Find photo online, Choose photo… and Remove photo |
| The cover or picture of an album, artist or playlist page as large as the page allows, from 128 to 280 px (`Theme.detail-cover-size`) | The owner's request (2026-10-28): the room the buttons under it took goes to the cover. It shrinks first in a narrow window, so the title and the Play, Shuffle and More buttons keep about 240 px beside it down to a 720 px window |
| The cover picker is a dialog in the middle of the window, over the dimmed sidebar and pages | The owner's request (2026-10-20): a form or a few covers at the top left of a full-window overlay left most of a wide window empty. One dialog pattern (`Modal`) for the tag editor and both pickers; the page stays in sight behind the scrim, and the player bar stays usable. The pickers' card is 960 px wide (`Theme.dialog-wide-width`), room for five covers in a row, and as tall as the window allows from the start, so it doesn't grow as covers arrive |
| The artist photo picker is the cover picker's twin | The same pattern as an album's "Find cover online", so one way of working covers both. The fanart.tv credit stays under the photo, as its terms ask |
| The tag editor is the same kind of dialog, not a separate window | One dialog pattern again, 720 px wide (`Theme.dialog-width`) and as tall as the form. A second window would need its own focus, theme and close handling on three platforms, for a form that is used now and then |
| A dialog keeps the keyboard: Tab and Shift+Tab go round its controls | The page behind is in sight but not in use. A focus that moved to it would be hidden behind the scrim, and Escape would no longer reach the dialog |
| Every "are you sure?" is one dialog (`ConfirmDialog`), 480 px wide (`Theme.dialog-narrow-width`): the question, what the answer means, a button naming the action ("Delete playlist", "Delete label", "Delete backups") and Cancel, with the focus on Cancel | The owner's request (issue #66): the question put under Play and Shuffle pushed the page down and looked out of place beside the header. One component asks before deleting a playlist, a label or the agents' backups, so any later question looks and acts the same. It holds a sentence or two, so it is narrower than the tag editor. The action's button stays outlined like every delete; the focus starts on Cancel, so an Enter pressed by accident keeps everything. Escape and a click beside it cancel, as there is nothing typed to lose. Closing puts the focus back on the button that asked, while it is still there: after a delete the row or the page may be gone. The page that asks calls `Confirmation.ask` and watches `Confirmation.answers`, since Slint can't hand a callback to a global |
| A click beside a picker closes it; beside the tag editor it does nothing | A picker holds nothing to lose. The tag editor holds typed values, so only Cancel and Escape close it |
| The tag editor's buttons stay at the foot of the dialog while the form scrolls | Save and Cancel are in view in a short window however far the form is scrolled, and so is the sentence saying why nothing was written |
| An album's differing values show as empty fields saying "Several values" | Writing only the fields the user changed is the safe default for a batch: a field left alone can't flatten twelve track numbers into one |
| A save to several files first lists its changes in the form's place, with the focus on Back | The spec asks for no bulk tag writes without a preview. The list shows exactly what goes into every file, and starts at the top even in a scrolled editor. Back has the focus, as Cancel does before deleting a playlist, so an Enter pressed twice goes back instead of rewriting an album |
| A click on a cover picks it, with no separate confirm button | The picker exists for this one choice; Cancel and Escape are the way out |
| Last.fm connects in the browser while the row waits, with Cancel | Last.fm's desktop sign-in happens on last.fm; asking every few seconds spares an "I've allowed it" button |
| One Last.fm button whose text follows the state (Connect…, Cancel, Disconnect) | The focus stays on it while the state changes under it |
| AI agents are a section of Settings, off by default | The owner's decision (MCP spec, 2026-10-19): the server runs only while VCMP is open and the switch is on. Its connection (address, token, port, the Claude Code command and the Claude Desktop entry for `vcmp mcp`) shows only while it is on, and so does "Let AI agents control playback", a second switch, off by default (labels spec, 2026-10-28), so an agent can't start music unasked. The Claude Desktop entry carries the path of the VCMP that runs, and its `VCMP_HOME` when set, so the relay reads the same library |
| Values to copy are read-only fields with a Copy button | The token and command are too long to read out; a field shows they are text, selects like text, and Copy needs no clipboard library (`TextField.copy-all`). A long value scrolls inside its field, which clips it |
| A waiting change is a note at the foot of the sidebar, above the update note | The owner chose a notice that doesn't interrupt (spec, "Notice, review when ready"). The sidebar is on every page, like the update note; the note is in text colour, not muted, because it asks for a decision. A dialog that opens by itself would interrupt listening and typing |
| The review is a dialog like the tag editor's, focus on Decide later | The same `Modal` pattern. Three answers: write, reject, or leave it waiting; the focus starts on the one that changes nothing, so an Enter pressed by accident writes nothing. A click beside it does nothing, and Escape decides later |
| The review lists the changes by file: what every file gets first, once ("In all 12 files"), then each file with changes of its own under its title and file name, by path | The owner's request (2026-10-28): rows of values with counts were hard to follow back to the songs they touch. A change to a whole album still lists its shared values once, so the spec's risk (an owner who accepts what is too long to read) stays answered |
| The review's values in two columns, Before and After, of equal width beside the field's name | The columns line up from row to row and file to file, so the eye runs down one of them. A screen reader hears each value with its column ("After: 1979") |
| A change that only makes labels says so in the review, names them, and shows no table; its button counts the labels ("Make 4 labels"), and the list of changes calls it "New labels". The undo of a change of labels names the labels it deletes | Agents may set up the owner's labels before any track has them (issue #52). A table with no rows and "Change 0 tracks" would hide what is decided on: the names are the change |
| A new cover in the review is the picture itself, 64 px | The owner decides on what the cover looks like; "a new cover" in words gave nothing to decide on |
| Before in muted text, after in text colour | The new value is what the owner decides on; the old one is context |
| Writing tags is the filled button; deleting a playlist is not | Written tags can be undone for 30 days, so filling the button that writes them doesn't push a risk. A deleted playlist can't come back, so its button stays outlined, under the warning |
| Deleting a playlist warns that it can't be undone, whoever asks | The owner's decision (2026-10-20): the playlist page's own Delete question says it too |
| The changes by agents list newest first, with Review or Undo where they apply, in a dialog of their own opened from Settings (Show changes…) | The decision is about the latest change; older ones are history. An undo is itself a change, so it can be undone (it writes the agent's tags again). The owner's request (2026-10-28): a busy month of changes cluttered Settings, so the page keeps one row that counts them. A review opened from the dialog takes its place and gives it back when it closes; a click beside the dialog closes it, as it holds nothing to lose |
| Settings in sections (General, Library, Playback, Appearance, Online services, AI agents, then About), one shown at a time beside a list of them, with a search across all of them | The owner's choices (issue #108, `docs/specs/2026-11-19-settings-sections.md`): there was too much on one page. The list stays put while the section scrolls; a page narrower than the list plus 480 px (`Theme.settings-section-min-width`) has a dropdown above the section instead. The section shown is remembered across restarts and is a place in back and forward. The search shows the rows it finds themselves, working, under their sections' names |
| Zoom in Settings, from 80 to 200 %, with Ctrl+= and Ctrl+- (Ctrl+0 for 100 %) | The owner's request (2026-10-28): on a large 2K monitor VCMP looked small. It scales the whole window on top of the system's own scale, so every size in `theme.slint` grows together and the layout rules still hold. Buttons on either side of the value step it, as zooming goes a step at a time; the shortcuts are the ones browsers use |
| Small marks for the playing track: lossless (a waveform) and Last.fm (signal arcs, with a tick once the play counts), centred in the room between the start of the position row and the shuffle button | The owner's request (2026-10-28), moved into the transport buttons' row on 2026-11-19 (issue #107) so they keep their place whatever the title, and centred in the room left of the buttons on 2026-12-05. Each has a place of its own, so neither moves when the other is hidden, and they show only where the centred buttons leave them room (windows from about 930 px wide). Muted and 14 px, so they inform without competing with the title; the scrobbled mark turns to text colour and changes shape, so the state never rests on colour. Their name shows above them under the pointer and is what a screen reader hears. The Last.fm mark shows only while an account is connected, and only for plays Last.fm would count (an artist, and longer than 30 s) |
| The wheel over the volume slider changes the volume, 5 % a notch; over the position slider it scrolls the page | The owner's request (2026-10-28). Turning the wheel to set the volume is what people expect of a player; seeking by wheel would happen by accident while scrolling. The volume is saved once the wheel rests (`Theme.wheel-commit-delay`), not on every step |
| On Windows no system title bar: VCMP's own minimise, maximise and close buttons in the top right corner (`ui/window-frame.slint`, `src/title_bar.rs`), 46 × 32 px as Windows' own. The window drags by a 16 px strip along its top and by the sidebar down to its first section. The frame's border is `surface` and Windows' dark frame follows the theme | The owner's choice (issue #55, 2026-10-30): Windows painted its bar in the accent colour, a pink strip over the dark theme, on a row of its own. The window keeps Windows' styles and only gives the title bar's room to the app, so Windows still snaps, maximises on a double-click of a drag area, opens the window menu on Alt+Space or a right-click, and resizes at the edges. The maximise button answers Windows as its own (`HTMAXBUTTON`), so Windows 11 shows Snap layouts over it. Top right is where Windows users look for the buttons, and the page headers start 40 px down, so the 32 px buttons cover nothing. The strip is 16 px because detail pages, dialogs and the now playing view put controls from 16 or 24 px down; the now playing view's menu moves below the buttons. **The placement, sizes and hover are awaiting the owner's review** (DESIGN.md) |

## Album grid

The grid creates cards only for the rows in view plus one, places them by index,
and reuses them while scrolling. It reports the range in view through
`visible-range-changed`. `AlbumBrowser` responds:

- It queues covers for that range first, then one screen below, then one above.
- Background threads decode each cached 400 px thumbnail and shrink it to the tile's
  pixel size.
- Covers more than three screens away are released, so memory stays flat however
  long the library is.

While the queue panel slides beside the page, the album, artist and playlist grids
(`AlbumGrid`) don't look for a new number of columns each frame. They know the
page's two widths at rest, the queue closed and open (`slide-room` and the
window's `queue-out`), lay the cards out for both, and place each card at the mix
of its two places and sizes, as far between them as the panel is, so the cards
glide to their new rows and columns along with the slide. The layout headed for is
the one the keys, scrolling into view and the content's height use. Scrolled down,
the first album in view keeps its place on screen: when the panel sets off, the
layout left is moved by an offset so nothing jumps at the start, and the scroll
position is set for the layout headed for so the album ends where it started. The
offset goes into the scroll position once the panel is at rest; a panel turned back
halfway keeps the anchor it had. While it slides, the grid makes the cards in view
in either layout, with a row to spare. On an artist's page the albums (`CardGrid`)
glide the same way, without a scroll position to keep: the page around them
scrolls, and the grid's height is the mix of its two heights. Search's grids and
the pickers' still lay out each frame.

An animated cover shows its first frame here: the grid draws the same 400 px
thumbnail as for any cover, so animated pictures add nothing to its cost (see
[Animated pictures](#animated-pictures)).

A card under the pointer sits on a `surface` fill reaching into the gap around it,
as hovered rows do, and its muted second line turns to `text` on it. The fill
reaches `space-s` past the card and the focus ring 3 px, so a `CardGrid` inside a
`ScrollArea` takes its side margins from padding inside the scrolling part: a
`ScrollArea` clips at its own edges, and a grid flush with them loses the fill's
left side (`tests/search.rs` checks the Search and artist pages).

An album card's menu (a right click, or the Menu key or Shift+F10 on the current
card) opens on the Albums page, an artist's albums and Search's albums. It starts
with Play next, Add to queue and Add to end of queue, which put every track of the
album into the queue (`PlayerState.queue-album`, `PlayerService::queue_album`, a
`QueueAt`): at the front of Up next, at its end, or into the Later list after the
context ([playback.md](playback.md#queue)), in the album page's order
(`Library::album_tracks`), leaving out tracks whose file is gone, as the track menus
do. With Up next empty the first two give the same queue. Below them come the
labels for every track (see [Labels](#labels)).

## Collection menus

Every collection has a menu for all of its tracks (issue #121, the
[spec](specs/2026-12-05-collection-queue-actions.md)): Play next, Add to queue and
Add to end of queue, then the favourites entry, at the top of the menu.

| Where | Opens with | Tracks, in this order |
|---|---|---|
| Album cards (Albums, an artist's albums, Search) | Right click; Menu key or Shift+F10 on the current card | The album's, as its page lists them; labels follow (see "Album grid") |
| The album page's More menu | The three dots beside Shuffle | The same |
| Artist cards (Artists, Search) and the artist page's More menu | As album cards; the three dots on the page | Everything by the artist, as Play plays it: their albums' tracks, then "Appears on" |
| Playlist cards (Playlists with Favourites, Search) and the playlist page's More menu | As album cards; the three dots | The entries in playlist order; Favourites newest first |
| Label rows on the Labels page and the label page's More menu | Right click; Menu key or Shift+F10 on the row; the three dots | The label page's order |
| Folder rows on the Folders page, the music folders at the top included | Right click; Menu key or Shift+F10 on the current folder | Every track under it: each subfolder in turn, then the folder's own files, each by name as the browser lists them |

- **One path.** Cards and rows name a `Collection` (a kind and the library id, the
  folder's row, or -1 on the collection's own page) to `PlayerState.queue-collection`
  and `Favourites.prepare-collection` / `toggle-collection`.
  `LibraryView::collection_tracks` (`src/library_view/collections.rs`) reads the
  tracks by id, so a card works while another page is open; a folder's come from
  the tracks the folder browser holds (`FolderBrowser::tracks_under`). The album
  card and page queue through their own `queue-album`, and like through the
  collection callbacks too.
- Files that are gone are left out of the queue; the favourites entry acts on every
  track, as an album's does. A label with no tracks, a music folder that is not
  connected, and a page without tracks show no entries.
- Add to end of queue gives the Later entries the key Play gives that page:
  `artist:<id>`, `playlist:<id>`, `favourites`, `label:<id>`, `folder:<path>`.
- **Asking first.** Any queue action that would add more than 500 tracks
  (`confirm::BIG_CHANGE`) asks in the confirmation dialog, naming how many: these
  menus, album cards, and selections in track lists and the Songs table. The
  favourites entry of a collection menu asks before liking or unliking more than
  500, and on the Favourites playlist (card or page), where it reads Remove from
  Favourites, it always asks. Rust asks (`src/confirm.rs`) through
  `Confirmation.ask-queue`, `ask-favourites` and `ask-clear-favourites`, so the
  words stay in `@tr()`, and learns the answer from `Confirmation.answered`. The
  question opens before the action returns, so the menu that led there checks
  `Confirmation.open` straight after it and takes the focus back when `answers`
  goes up. Agents' queue tools never ask.

Covers are uploaded as RGBA. With RGB images the GPU renderer converts every cover
on every frame, which doubled the grid's render time.

Measured with `examples/grid_benchmark.rs`: 5,000 synthetic albums, a 1256x1388
window, Radeon RX 7800 XT (Mesa), femtovg renderer, scrolling top to bottom.

| | RGB covers | RGBA covers |
|---|---|---|
| Render time p50 / p95 / max | 10.8 / 12.8 / 21.9 ms | 5.1 / 7.7 / 11.4 ms |
| Frames missing two refreshes | 0 | 0 |
| Covers on screen after opening | 0.1 s | 0.1 s |
| Covers kept in memory at the end | 165 | 165 |
| Process memory after scrolling | 234 MiB | 250 MiB |

Without text labels a frame took 6.2 ms (with RGB covers), so text is about 4.5 ms
of the RGB frame. Rounded clipping of the covers made no measurable difference.

```bash
cargo run --release -p vcmp-app --example grid_benchmark -- 5000 120
```

Release builds are what these numbers describe. A debug build with unoptimised
dependencies rendered a grid frame in 46 ms and decoded a cover in 58 ms, which made
scrolling stutter; with the dependencies optimised in debug builds too (see
`Cargo.toml`) it is 6.8 ms and 3.7 ms. Today's release run: 0.8 ms p50, 7.9 ms p95.

The album page, measured with `examples/album_page_benchmark.rs` on a real library's
longest album (116 tracks): it opens in 33 ms and renders in 0.7 ms p50 (release),
1.4 ms (debug).

## Album page

Choosing an album shows `AlbumView` in place of the grid. The grid stays alive, so
its scroll position and current card survive.

- **Unknown albums:** the library puts tracks without an album tag into an
  "Unknown" album of their artist, and those naming no artist into one Unknown
  album by "Unknown artist", last in the grid (see `docs/library.md`). Their card
  and page say "Unknown" (and "Unknown artist"), words of the UI rather than tags,
  with a question mark in place of a cover, and offer no "Find cover online".
  Editing the album tag of their tracks moves them to a real album, and the page
  follows.

- **Getting back:** the back button, Escape, or the Albums sidebar entry. Focus
  returns to the album's card. The sidebar entry opens the grid from any section,
  not the album last open (the same for Artists and Playlists).
- **A renamed album:** when its title or album artist changes (the tag editor, or
  another program and the watcher), the page follows its tracks to the album most
  of them now make up (`LibraryView::reload`). It says the album is gone only when
  its tracks are.
- **Discs:** a "Disc n" heading appears above each disc only when the album has
  more than one.
- **Track artist:** shown only where it differs from the album artist, as on a
  compilation.
- **The More menu** ("More for …", beside Play and Shuffle) holds the album's other
  actions: Find cover online, Add to playlist (with New playlist and every
  playlist) and Edit tags…. It opens below the button, from a click or Enter.
- **Find cover online:** an album without artwork has this item in its More menu.
  Nothing is sent anywhere before it is chosen. An album showing a cover fetched
  this way has "Find another cover" (the same picker) and "Remove cover" there
  instead; removing goes back to no cover and lets the automatic Discord lookup run
  again.
  - It opens the cover picker (`CoverPicker`), a dialog over the sidebar and pages, and
    `CoverFetch` asks `vcmp-integrations::musicbrainz::CoverPicker` for covers. That
    sends the album title and artist to musicbrainz.org, at one request a second
    (shared with the Discord lookup), and fetches 250 px previews from the Cover
    Art Archive. A release the files are tagged with comes first, then the matching
    releases, their release groups when a release has no art, and the matching
    release groups: at most 8 covers, each image once, from at most 12 image
    requests.
  - Covers appear as they arrive, each with its release title, year and country
    (a worldwide release names none). The picker's sentence says whether it is
    still looking, found nothing, could not reach the services (with Search
    again), or broke off after finding some.
  - Choosing a cover (a click, or Enter on the current one) downloads it at up to
    1200 px and stores it as the album's artwork (`Library::set_fetched_cover`, see
    [docs/library.md](library.md#covers-fetched-online)). The picker closes, and
    the album page, the grids and, while the album plays, the player bar, the now
    playing view, the media widget and the queue panel show it at once. Discord
    shows the picked cover too. A failed download keeps the picker open with a
    sentence, so another cover can be picked.
  - Keyboard: the focus starts on Cancel and moves to the first cover when it
    arrives; the covers are one tab stop (`CardGrid`: arrows, Home/End, Enter).
    Tab and Shift+Tab stay in the picker. Escape, Cancel or a click beside the
    dialog closes the picker and stops the search, and the focus returns to the
    album page's back button. Both pages that show albums hold an album page, so
    only the one shown takes the focus back.

The Albums page fades in through a `FadeCurtain`, created each time the page is
shown, because the page itself stays alive while hidden. The Albums, Artists and
Playlists pages hold one more curtain per view they switch between (the grid, an
album, an artist, a playlist), so opening a page or going back to the grid fades
the new view in too.

## Artists page

- **The grid** lists album artists by default (138 in the owner's library). The
  "All artists" choice adds everyone credited on a track (532), saved as
  `ui.artists_all`. A card says how many albums an artist has, or how many tracks
  for an artist with no albums of their own. Its picture is the artist's photo, or
  without one the cover of their newest album; pictures load in the background like
  album covers (`CoverGrid`).
- **An artist's page** (`ArtistView`) shows their picture, name and counts, Play,
  Shuffle and the More menu (everything by them into the queue or the favourites,
  see "Collection menus", then the photo's actions), their albums as a small grid (`CardGrid`, one tab stop with arrow
  keys), and "Appears on": tracks credited to them on other artists' albums or on
  no album, each with its album name.
  - Play and Shuffle play their albums' tracks, then the appearances, as one
    context (`artist:<id>`, named in the queue panel). "Shuffle albums", shown when
    they have albums of their own, plays only those albums in random order, each
    played through (see album shuffle under the player bar). A click or Enter on an
    appearance plays that list from there; its menu offers Play now, Play next and
    Add to queue.
  - An album chosen there opens on the Artists page, and its back button names the
    artist. Only one album page is open at a time: opening one closes the other
    page's.
  - An artist who leaves the library while their page is open stays on screen,
    marked as gone, until the user leaves.
- **The artist's photo:** in the More menu, "Find photo online", "Choose photo…"
  and, once there is one, "Remove photo".
  - "Find photo online" opens a picker, a dialog like the cover picker. The artist is looked up on MusicBrainz (by the ID the files are tagged
    with, then by name; only sure, same-name matches), and their photos come from
    fanart.tv, the best liked first, up to 8. Each shows the name MusicBrainz has
    and its disambiguation ("UK rock band"), so two artists of the same name can be
    told apart. A click or Enter picks one, which is downloaded in full; Escape,
    Cancel or a click beside the dialog closes. Nothing is sent until the button is used, and the button is
    there only in builds with VCMP's fanart.tv project key (`VCMP_FANARTTV_API_KEY`).
    When fanart.tv refuses a key, the picker says so apart from an unreachable
    service, and names the personal key when one was sent, with a link that opens
  Settings → Online services (closing the picker).
  - **The user's own key:** Settings → Online services takes a fanart.tv personal
    API key (only in builds with the project key). It is optional: fanart.tv's
    terms ask apps to let users give their own, which goes with VCMP's key on each
    request (`client_key`) and gets them new photos sooner. Enter or Save keeps it
    (trimmed), Escape puts the kept one back, Remove forgets it. It is kept in the
    library's settings (`integrations.fanart_personal_key`) and never written to
    the log: fanart.tv's error messages have both keys scrubbed.
  - **Credit:** a photo found on fanart.tv says "Photo from fanart.tv" under it, a
    link to the site; a file of the owner's says nothing. Settings' About section names fanart.tv,
    the Cover Art Archive and MusicBrainz as the sources of what VCMP finds online,
    with links, as fanart.tv's terms ask.
  - "Choose photo…" takes a JPEG, PNG, WebP or GIF file. One that can't be read says so
    under the picture. An animated one plays on the page (see
    [Animated pictures](#animated-pictures)).
  - The photo is kept by the library (see `docs/library.md`) and shows at once on
    the page, the artist cards and search.
- **Getting back:** the back buttons, Escape, or the Artists sidebar entry, which
  returns to the grid from anywhere on the page.

## Playlists page

- **In the sidebar:** Playlists comes after Artists. Below the sections, Favourites
  is listed first, always, then the playlists by name; each opens its page, and the
  open one is highlighted.
- **The grid** shows each playlist's picture, name and number of tracks, Favourites
  first (see [Favourites](#favourites)). Places in the grid and the sidebar count
  from Favourites; `Playlists.names`, which the Add to playlist menus list, holds
  the owner's playlists alone. New playlist makes "Playlist n" and opens it with the
  name field focused and selected, ready to be typed over. With no playlist of the
  owner's yet, the page says how to make one above the grid.
- **Import…** (spoken "Import playlist…"; the short text keeps it and New playlist
  beside the title on the narrowest page) opens the system's file dialog for `.m3u`
  and `.m3u8` files, in the folder of the last import while VCMP runs. The file
  becomes a new playlist named after it (how entries match is in
  `docs/library.md`, "Playlists"), which opens. When every entry matched, that is
  all. Otherwise a dialog (`PlaylistImportReport`) shows over it: "Imported as
  “name”", how many entries were left out, and each of them: its `#EXTINF` text
  ("Artist - Title") with the path as the file wrote it in a smaller, muted line
  below, or the path alone, in the text style, without one. When nothing matched, no playlist
  is made and the dialog over the grid says "No playlist was imported" and lists
  every entry; an empty file or one that can't be read says that instead. The
  focus starts on Close; Escape, Close or a click beside the card close it, and the
  focus goes to the new playlist's back button or back to Import…. While the focus
  is on Close, the arrows, Page Up, Page Down, Home and End scroll the list.
- **A playlist's page** (`PlaylistView`) shows its picture, name, number of tracks,
  minutes of the tracks that can play and how many files are not found, then
  Play, Shuffle and a More button (a right click on it does the same) with
  Rename, Choose picture…, Use album covers (after choosing a picture), Export… and
  Delete playlist….
  - **Rename** turns the name into a field: Enter or Save keeps it, Escape or Cancel
    leaves it. An empty name keeps the old one.
  - **Delete** asks first, in the confirmation dialog (`ConfirmDialog`), with the
    focus on Cancel; Escape, Cancel or a click beside it keep the playlist and put
    the focus back on the More button. The tracks stay in the library.
  - **Choose picture** opens the system's file dialog for images. A file that can't
    be read as a picture leaves the picture as it was and says so on the page. An
    animated GIF, WebP or PNG plays on the page (see
    [Animated pictures](#animated-pictures)); a picture made from album covers never
    moves.
  - **Export** opens the system's save dialog, in the folder of the last export
    (while VCMP runs) and with the playlist's name and `.m3u8` filled in; a name
    without `.m3u8` or `.m3u` gets `.m3u8`. The page then says where the file went,
    how many entries point at files that aren't there now, and how many were left
    out, or that the file could not be written. The note stays until another
    playlist opens. The file's format is in `docs/library.md`, "Playlists".
- **Entries** are numbered by position. One whose file is gone is dimmed and says
  "File not found" where the artist would be. Play, Shuffle and playing an entry
  (its play button, a double-click or Enter) play the entries that are there, as
  one context (`playlist:<id>`, named in the queue panel); playing a missing entry
  plays from the next one that is there.
- **Editing:** a playlist's `TrackList` adds Move up, Move down and Remove from
  playlist to its track menu, and Alt+Up, Alt+Down and Delete to its keys. A row
  can also be dragged: past 6 px of movement the press becomes a drag, an accent
  line shows where the row would land, and letting go moves it without playing it.
  The keyboard's current track follows a moved one.
  - Held near the top or bottom of the page (within 60 px, or a third of a short
    view), a drag scrolls the page, faster the closer the pointer is to the edge
    and fastest at or past it (about 750 px a second). `EdgeScroll`
    (`components.slint`) does this on a timer (`Theme.drag-scroll-tick`), since
    the pointer may be held still. The place the row would land is worked out from
    the pointer's window position each time the list moves under it. Reduced
    motion leaves it on: the pointer drives it, it is not an animation.
- **Adding:** every track menu (album, artist, search, folder and playlist lists,
  the songs table and the queue panel) has Add to playlist, with New playlist and
  every playlist by name. New playlist there makes "Playlist n" with the track,
  without leaving the page. The now playing view has the same in its "…" menu, for
  the track playing.
- **A whole album:** Add to playlist in the album page's More menu adds every
  track of the album; New playlist there names the playlist after the album.
- **Getting back:** the back button, Escape, or the Playlists sidebar entry. A
  playlist opened from search goes back to Search.

## Tag editor

- **Opening it:** "Edit tags…" in every track menu (album, artist, search, folder and
  playlist lists, and the songs table) edits that track, or every selected track
  (see [Selecting tracks](#selecting-tracks)). "Edit tags…" in an album page's More
  menu edits every track of the album at once. The heading names the album
  for tracks of one album, or counts the tracks of several.
- **The form:** the cover, with Choose image… (JPEG, PNG, GIF or WebP) and Remove
  cover, then
  Artist, Album, Album artist, Disc, Year and Genre, plus Title and Track for one
  track. The focus starts in the first field. The form fills a dialog in the middle
  of the window; in a short window it scrolls, and the buttons stay at the foot.
  An album without an album tag is "the Unknown album" in the subtitle, as its
  page calls it "Unknown".
- **What gets written:** only the fields the user changed. An emptied field removes
  its tag. For an album, a field whose value differs between tracks starts empty
  with "Several values" as its placeholder, and keeps each track's own value unless
  something is typed in it. The cover works the same way ("Several covers").
- **Saving:** Save or Enter in a field. A wrong value (a track number that isn't a
  whole number, a year outside 1 to 9999, a line break) writes nothing, turns the
  field's label bold in the error red, and says above the buttons, in red, which
  field is wrong. Escape or Cancel closes without writing. Saving with
  nothing changed closes, writing nothing.
- **Several files ask first:** when a save would write more than one file, the
  editor lists the changes in place of the form before anything is written (the
  `confirming` state, filled by `TagEditor::save`).
  - It says how many files, then each changed field under its form label, in form
    order, with the new value: "Removed" (muted) for an emptied field, and the new
    cover as a thumbnail. Fields not listed keep each file's own value.
  - "Write N files" writes. Back or Escape returns to the form with the typed values,
    the focus where the save came from (the field Enter was pressed in, or Save) and
    the scroll position it had. The focus starts on Back, so a second Enter goes back
    rather than writing.
  - One track still writes at once, and so does "Try again" for a single file. The
    list holds what this save changes, not an edit that waits for playback from an
    earlier save. A cover chosen while the list shows (the file chooser was still
    open) brings the form back.
- **Writing** runs on its own library connection in the background, through the
  library's verified copy-and-replace (see `docs/library.md`), with a progress bar.
  When every file was written the editor closes, and the library pages, the queue
  and the player bar show the new tags. Files that kept their old tags are listed
  with the reason; "Try again" writes only those.
- **The file the player has open** (`Event::Decoding`: the playing or paused track,
  or, in the last two seconds of a track, the one that follows) can't be replaced on
  Windows (`OPEN_FILES_LOCKED`). Its edit waits; the rest of an album is written at
  once.
  - The editor stays open in the `waiting` status: it names the file, says the new
    tags are written when playback stops or the next track starts, and offers only
    Close. Closing leaves the edit waiting.
  - When the engine reports that it let go of the file, the edit is written in the
    background. An editor still showing that wait closes once it is written, or lists
    the file if it failed, and "Try again" builds on the failed edit.
  - Opened again on a waiting track, the editor shows the waiting tags and the note,
    and saving adds the new changes to the waiting edit.
  - If the engine opened the file again before it could be replaced, the edit waits
    once more. Any other failure after the editor was closed is said in the player
    bar ("The new tags could not be written to …") while the next track plays.
  - When VCMP closes, `main` drops the player (which stops the engine and closes the
    file), then writes the edits still waiting.
  - On Linux and macOS the replace works on an open file, and the engine reads on
    from the old one, so every edit is written at once. Tests turn the waiting on
    with `TagEditor::set_open_files_locked`.

## Selecting tracks

Every track list (album, artist, search, folder and playlist pages) and the songs
table can select several tracks for the track menu.

- **Mouse:** a click selects that track alone; Ctrl+click (Cmd+click on macOS) adds
  or takes away a track; Shift+click selects the tracks from the last one clicked.
  Playing is separate: under the pointer the track number turns into a play button
  (a play cell starts each row of the songs table), and a click on it, or a
  double-click anywhere on the row, plays from that track. With Ctrl or Shift held,
  a click on the button selects instead. The playing track keeps its play mark in
  the accent. Assistive technology's default action on a row plays it.
- **Keyboard:** Shift with Up/Down, Home/End (and Page Up/Down in the songs table)
  selects as the current track moves; Ctrl+Space adds or takes away the current
  track; Ctrl+A selects all; Escape clears, and only a second Escape goes back. The
  window's Space shortcut leaves Ctrl+Space to the lists.
- **The menu** acts on every selected track when it opens on one of them, and says
  how many ("3 tracks selected"): Play next and Add to queue put them into Up next in
  list order, Add to playlist adds them all, Labels puts a label on them all or takes
  it off (see [Labels](#labels)), Edit tags… edits them together, and in a
  playlist Remove from playlist (or Delete) removes them. Play now and Move up/down
  are for one track and hide. A right click on a track outside the selection clears
  it first, so the menu acts on that track alone.
- **Look:** a selected row has the hover fill and a 3 px accent bar at its edge, so
  it reads apart from the row under the pointer. Selected rows next to each other
  read as one block: only its outer corners are rounded and the bar runs through
  it (each row knows whether its neighbours are selected; a disc heading between
  two rows parts them). A selected or hovered row's secondary text turns full
  strength, because muted text on that fill would fall under 4.5:1 in the light
  theme. Assistive technology hears each row as selectable and selected.
- **Where it lives:** each row model holds `selected`. Slint can't loop over rows,
  so `src/selection.rs` applies a toggle, range, all or none and returns the count;
  a new list (another album, a new sort or filter) starts with nothing selected. The
  queue and remove handlers take the list's model and the menu's row and act on the
  selected rows when that row is one of them; Add to playlist and Edit tags go
  through the `TrackSelection` and `SongSelection` globals by file path.

## Table columns

- **Resizing:** the edge between two column headings (`ColumnEdge`,
  `ui/columns.slint`) moves room from one column to the other: dragged, or with
  Left and Right while it has the focus (a fiftieth of the two columns' room per
  press). A double-click shares the room evenly. Each column keeps at least 64 px.
  The edge is a faint line that turns strong while pointed at, dragged or focused,
  with the resize cursor; assistive technology hears a slider named after the
  column before it, with its share in percent.
- **Widths** are shares of the room the resizable columns have together
  (`ColumnWidths`), so they fit any window. The text columns have no minimum width
  of their own (`min-width: 0`), so a column's width follows its share exactly and
  the rows line up under the headings. The drag is measured in window coordinates,
  as the edge moves with it.
- **One setting per kind of table:** every track list shares the title and the
  column beside it; the songs table has title, artist and album. They are saved in
  the library's settings when a drag or key press ends (`ui.track_columns`,
  `ui.song_columns`, numbers separated by spaces) and read at start
  (`src/preferences.rs`); anything else saved there is ignored.
- **Hiding (songs table only):** a right click on the headings, or the Menu key
  while one has the focus, opens a menu of checkable columns (`SongColumns`,
  `ui/columns.slint`): every column but Title. A hidden text column keeps its share
  for when it comes back; the edge after Title moves to the next text column shown,
  and the one between Artist and Album shows only while both do. The columns shown
  are saved by name (`ui.song_columns_shown`, e.g. `artist album year duration`);
  without that setting all show but Plays, Last played and Added.

## Search

- **The Search page** is first in the sidebar. Ctrl+F (Cmd+F on macOS) puts the
  focus in the filter of the page shown when it has one (the Albums and Artists
  grids, the Songs table), and opens Search with its field focused from anywhere
  else. The window's shortcut scope holds the focus at start, so the shortcut works
  before anything was clicked.
- **The field** (`SearchField`) searches 150 ms after typing pauses
  (`SEARCH_DELAY`): a one-letter search takes about 50 ms on a few thousand tracks.
  Escape or the clear button empties it.
- **Results:** up to 12 artists, 12 albums and 12 playlists as cards, and up to 50
  tracks with their artist and album. Playlists are found by their names. A search finds any part of a name, so Japanese titles
  without spaces are found by a word inside them (see `docs/library.md`). Without
  a search the page says what it finds; when nothing matches, it says so.
- **Opening a result:** an artist, album or playlist opens on its own page, and
  its back button (or Escape) returns to Search, where the results are still
  shown. Opening something from those pages' own grids goes back to the grid as
  before.
- **Tracks:** playing one (its play button, a double-click or Enter) plays the
  found tracks from there (the queue panel says "Next from your search"); the track
  menu offers Play now, Play next and Add to queue.
- **`TrackList`** is the track list on album, artist, folder and playlist pages and
  search: one tab stop, Up/Down, Home/End, Enter, and the Menu key or a right click
  for the track menu (Play now, Play next, Add to queue, Add to playlist). It spans
  the page, under a row of headings: #, the title (File on the folders page), the
  column beside it when the list has one (Artist on a compilation's album page,
  Album under "Appears on", Artist and album elsewhere, Title and artist for files)
  and Time, with a small gap between the line under them and the first row. See
  [Table columns](#table-columns).

## Back and forward

`src/navigation.rs` keeps a history like a browser's: the mouse's back and forward
buttons (caught in the winit hook, `src/shortcuts.rs`) and Alt+Left and Alt+Right
(the window's shortcut scope, not while typing) move through it. None of them, nor
Ctrl+F, acts while a dialog is open (`dialog-open` in `ui/app-window.slint`): they
would change the page behind the scrim.

- **A place** is a section on its grid, or the album, artist (or an artist's
  album), playlist or label page open in it, a folder open in Folders (with the
  path down to it from its music folder), a section of Settings, or the Library
  check open in place of Settings. A search in Settings is not a place.
- **Remembering:** the window calls `navigated` whenever the section or the page
  open in it changes, however that came about: the sidebar, a card, a back button,
  Escape, a link in the player bar. The folder browser reports its own moves
  (opening a folder, a step of the path, Backspace, Alt+Up). Moving somewhere new
  drops what was ahead, as a browser does; up to 100 places are kept behind,
  folders included ([spec](specs/2026-12-05-folder-navigation-history.md)).
- **Going back or forward** shows the place through the same openers a click uses
  (`show-section`, `open_album_by_id`, ...). The `navigated` calls that follow find
  the window where the history already is. A folder goes back straight to itself,
  not through `show-section`, which sends Folders to its top.
- **Gone places:** a page that is gone meanwhile (an album removed) leaves the
  window where it ended up, and a folder that lost its tracks shows its nearest
  parent that still has some. When that is where the window already was, the press
  goes on to the next place, so every press moves. A library change that moves
  Folders up corrects the current place rather than leaving the gone folder behind.

## Settings

Settings is split into seven sections ([spec](specs/2026-11-19-settings-sections.md), About from issue #107),
shown one at a time:

| Section | Rows |
|---|---|
| General | Setup (Run setup again), Check for updates, Include pre-releases |
| Library | Music folders, Update automatically, Library check, Play history, Labels |
| Playback | Shuffle, Output device |
| Appearance | Theme, Accent, Theme files, Zoom, Reduce motion, Sidebar (which library sections it shows) |
| Online services | Find lyrics online, Show on Discord, Last.fm (connect, love, import), the fanart.tv personal key |
| AI agents | The switch, how to connect, the playback switch, Port, Changes by agents, Backups for undo |
| About | The version, the update link, the licences, the credits and the `AboutSlint` badge |

- **Layout:** the title, then the search field and the list of sections (`NavItem`,
  the sidebar's own entries) at the left, beside the section, which scrolls on its
  own. When the page can't give the section `Theme.settings-section-min-width` beside
  the list, the search field and a dropdown of the sections sit above it instead.
- **The section shown** is `SettingsNav.section`: saved as `ui.settings_section`
  (`src/preferences.rs`) and restored at start, so the sidebar's Settings entry
  goes back to it; a name this VCMP doesn't know opens General. Each section is a
  place in back and forward (`Place::Settings`). Changing section scrolls to the top.
- **Search:** `SettingsPage` lists every block it shows as a `SettingEntry` (its
  section, title, a few keywords, and whether it is shown at all, such as Last.fm
  only in builds with the key), and each block shows through `root.shows(n)` with
  its place in that list (`tests/ui_invariants.rs` checks they match). Rust
  (`src/settings_nav.rs`) finds the blocks that hold every typed word in their
  title, their section's name or their keywords, ignoring case, as the page filters
  do. While the field holds text, the page shows the found blocks themselves,
  working, under their sections' names, or says nothing matches; no section is
  marked in the list. Choosing a section, Escape or the clear button ends the
  search. It runs again when the query changes and when a block appears or goes.
- **Links into a section:** `SettingsNav.open(section)` closes the setup wizard,
  the photo picker and the Library check and shows Settings on that section. The
  wizard's agents line opens AI agents, the photo picker's refused-key message opens
  Online services, and the Library check's back button returns to Library.

## Mouse wheel

A free-spinning or high-resolution wheel (Logitech's, for one) sends hundreds of
wheel events a second; Linux reports eight per notch for them. Slint handles each
one on its own, finding what is under the pointer and starting a scroll animation,
so a fast spin queued more work than a second held, above all in debug builds: the
window froze, then scrolled the whole way at once.

The winit hook hands mouse-wheel events (line deltas) to `WheelScroller`
(`src/wheel.rs`) instead. It adds them up, and a 16 ms timer scrolls a third of what
is left at the pointer, at least 2 px, so a flick glides to a stop in about a
quarter of a second; one scroll event a frame, however fast the wheel spins. With
reduced motion the whole distance goes at once. A touchpad's pixel deltas, with
their gesture phases, still go to Slint as they come, for its kinetic flicks.

## Page filters

The Albums, Artists and Songs pages each have a filter field beside their title
(`SearchField` in its compact form). A row stays when every typed word appears in
one of its names, ignoring case: an album's title or artist, an artist's name, a
song's title, artist or album. Albums and artists filter as you type; the songs
table, which can hold tens of thousands of rows, once typing pauses for 150 ms.
The page says when nothing matches, and Escape or the clear button empties the
field. Unlike Search, a filter only narrows the page it is on.

The Albums and Artists pages also have a "Shuffle albums" button after their title
while their grid shows anything (album shuffle, issue #122). On Albums it plays the
albums the grid shows, with the typed and the Labels filter applied, each album
whole (`albums`, "Next from shuffled albums"). On Artists it plays the own albums of
the artists the grid shows (`artists`, "Next from shuffled artists' albums"). The
tracks come from the library's track list, album by album in disc and track order.

While labels exist, the Songs and Albums pages also have a Labels button before the
field (see [Labels](#labels)).

## Songs page

- **The table** (`SongTable`) lists every available track: Title, Artist, Album,
  Year and Time, and on request Plays, Last played and Added (see
  [Play history](#play-history)). Like the album grid, it only creates the rows in
  view (a test checks that 5,000 songs create fewer than 60 rows).
- **Sorting:** a header sorts by its column; the same header again reverses the
  order. Ties keep album and track order, and missing artists, albums and years
  go last. Tracks never played follow the played ones in both directions of Plays
  and Last played, by title. The order is saved (`ui.songs_sort`), and starts by
  artist; hiding the column it follows goes back to Title.
- **Loading:** the tracks are read the first time the page is shown, not at
  startup, and again after library changes once they were loaded.
- **Keyboard:** the headers are buttons; the rows are one tab stop with Up/Down,
  Page Up/Down, Home/End and Enter. The Menu key or a right click opens
  the track menu. Rows are selected as in every track list (see
  [Selecting tracks](#selecting-tracks)).
- **Playing:** a row's play button, a double-click or Enter plays every song in the
  table's order from that one; the queue panel says "Next from all songs".
- **Columns:** the edges between the Title, Artist and Album headings resize those
  columns (see [Table columns](#table-columns)); Year, Time, Plays (56 px), Last
  played and Added (104 px each) keep their widths. While labels exist, a Labels
  column of 140 px before Year shows a track's first label and how many more it
  has. The header menu shows and hides every column but Title.
- **Play history columns:** Plays is the track's count (0 when never played). Last
  played and Added read "Today", "Yesterday", "2 days ago" to "6 days ago", then a
  date such as "7 Nov 2026" (empty for a track never played). The rows carry the
  local day and its date (`DayStamp`, from `src/days.rs`) and `SongDates` turns
  them into text through `@tr()` against `SongDates.today`, which a one-minute
  timer moves on after midnight (also soon after the computer wakes). A play that
  counts updates its rows in place; the order follows on the next sort, filter or
  library change.

## Folders page

- **The top level** lists the music folders with how many tracks are under each;
  one that is not there now (an unplugged drive) says "Not connected".
- **Inside a folder:** its subfolders that hold tracks, by name with their track
  counts, then its files by file name, each with its title and artist after it.
  The tree comes from the library's tracks (`src/folders.rs`), read the first time
  the page is shown and again after library changes; a folder that lost all its
  files gives way to the nearest one above that still has some.
- **Getting around:** the path above the lists ("Music folders › Hudba › …"), whose
  steps are buttons; Backspace or Alt+Up on the page goes up one folder. The
  folders are one tab stop (arrows, Enter opens), the files another (`TrackList`).
  Every folder shown is a place in the [back and forward](#back-and-forward)
  history, so the mouse's back button goes back through the folders before
  leaving the section. The Folders sidebar entry opens the list of music folders,
  as the other entries open their grids.
- **Going up** (back, Backspace, Alt+Up, a step of the path) selects the folder the
  page came from and scrolls it into view; going down starts at the top.
- **Playing:** a file plays its folder's files from that one; the queue panel names
  the folder.

## Now playing view

- **Opening:** two buttons in the player bar, next to the queue button, open the
  two views over the pages: Now playing (the cover) and Lyrics. Each opens its
  view, closes it when it is open, or switches straight to it from the other one;
  only one is open at a time (`PlayerState.overlay`: none, now playing or lyrics).
  The view (`NowPlayingView`, which is both) lies over the sidebar and pages and
  fades in and out (the window animates its opacity, and keeps the view, as the
  view it was, until it has faded); the player bar stays below it with the
  controls, and the queue panel can be open beside it. Escape, the close button
  (top left) or a click on the background closes either; the focus starts on the
  close button so Escape works at once. The window catches Escape itself while a
  view is open and no dialog is, since a click in the player bar takes the focus
  out of the view. The view decides once, when made, whether it is the lyrics, and
  then only on a change to the other view, so it keeps what it showed while it
  fades out.
- **Leading on:** as in the player bar, the title, the album and the cover lead to
  the album's page, and the artist to the artist's page; the view closes on the
  way. The next track is a button that skips to it.
- **Content:** the cover, at most 560 px (and 40 % of the view's width beside the
  text, half its height above it), well within the 1200 px it is decoded at, then
  the title, artist and album, and the next track as the queue stands. Beside each
  other in a wide window, stacked and centred in a narrow one. With the queue
  panel open in a wide window, the view narrows to leave it room, along with the
  panel's slide; the title's size eases when the view crosses 1800 px wide.
- **The large cover** is the full-size artwork, decoded off the UI thread at up to
  1200 px when a view opens (and for each new track while it is open). The bar's
  small cover stands in until then; a decode that arrives after the track changed
  is dropped.
- **An animated cover** plays here too, at up to 1200 px (see
  [Animated pictures](#animated-pictures)).
- **The lyrics view** ([spec](specs/2026-11-19-visual-ux-improvements.md), first
  built by [the lyrics spec](specs/2026-11-07-lyrics-in-now-playing.md)): the cover
  goes small (80 px) beside the title, artist and album, without the next track,
  and the lyrics take the rest of the view, at most 720 px wide, in wide and narrow
  windows alike. Nothing is remembered: the view opens only from its button (the
  `ui.lyrics_shown` an older VCMP saved is left in the database and ignored). A
  track without lyrics keeps the view open and says "No lyrics for this track";
  the bar's Lyrics button is then disabled unless the view is open, so it can
  always close it. Lyrics that arrive a moment after the track started (an LRCLIB
  answer) show when they land.
  - **Synced lyrics** (`LyricsView`, `ui/lyrics.slint`): one line per row, the line
    playing larger (`font-title` instead of `font-large`), bold and in the accent,
    the others muted; size and colour ease over the theme's medium duration, the
    line before easing back. The line playing is kept in the middle: the list
    slides there with an ease-out over the same duration (a 16 ms timer reading
    `animation-tick()`), or jumps with reduced motion on. A new line during a slide
    starts the slide again from where the list is; while the line playing grows or
    the one before shrinks, the slide aims at the line's new middle without
    starting over. A click on a line plays from its start. The lines are one tab
    stop: Up/Down, Page Up/Down (five lines), Home/End move the keyboard's line,
    Enter or Space plays from it.
  - **Plain lyrics** are one text that scrolls; Up/Down, Page Up/Down and Home/End
    scroll it from the keyboard.
  - **Where the line comes from:** `src/player_service/lyrics.rs` takes the
    engine's position (every 250 ms) and, between positions, the time since, and
    starts a timer for the moment the next line begins, so lines change on time
    rather than up to 250 ms late. A seek or pause starts again from the next
    position. Where the lyrics come from is in
    [docs/library.md](library.md#lyrics).

## Animated pictures

An album's cover, an artist's photo or a playlist's picture can be an animated GIF,
WebP or PNG (APNG). How they are kept is in
[docs/library.md](library.md#animated-pictures).

- **Where it plays:** the large picture of the album, artist and playlist pages, and
  the now playing view. Everywhere else shows the first frame, from the same cached
  still as before.
- **How:** `MovingPicture` (`ui/picture.slint`) shows its `still` at once, and once
  the frames arrive swaps them on a Slint `Timer` whose interval is each frame's
  delay. The timing is the file's own; a frame of 10 ms or less shows for 100 ms
  (`Theme.picture-frame-too-short`, `Theme.picture-frame-fallback`), as browsers
  do, since GIFs made for them count on it.
- **Only while in sight:** each picture tells `MovingPictures.wanted` when it comes
  into sight with motion allowed and when it stops being so (its page hidden, the
  now playing view over it, motion reduced). `src/moving_pictures.rs` then decodes
  the frames on a background thread, at the size the picture shows at (the detail
  pages' 280 px times the window's scale, or 1200 px for now playing), and lets
  them go when the picture leaves. Reopening the same page reuses frames still
  held; frames for a picture since replaced are dropped.
- **Reduced motion:** the picture shows its still, the first frame, and no frames
  are decoded at all. Turning motion back on decodes them and starts the animation.
- **The tag editor** shows a chosen animation's first frame as the cover. Saving
  writes that frame into the files as a PNG, which is what other players show, and
  VCMP keeps the animation.
- **Limits:** a file over 16 MiB is kept as a still. At most 1,000 frames are
  played, and an animation's frames take at most 64 MiB (larger ones are decoded
  smaller).

## Music folders and scanning

`LibraryState` is the UI's view of the folders and of scanning. `LibraryService`
keeps it current and implements its callbacks.

- **Folders:**
  - **Adding** opens the system folder picker (`rfd`: the desktop portal on Linux,
    native dialogs on Windows and macOS), then scans.
  - **Changing "Include subfolders"** rescans.
  - **Removing** needs no confirmation: tracks become unavailable, and re-adding the
    folder brings them back with playlists intact.
  - **Locked during a scan:** the subfolder switch and Remove can't be used while a
    scan runs, since the change would race it.
- **Scans:**
  - **Where they run:** a background thread with its own database connection.
  - **Progress:** reported to the UI thread at most every 100 ms.
  - **Albums appear as found:** the grid refreshes every 3 s while tags are read.
  - **One at a time:** a scan requested during another runs once it is done.
- **Automatic updates** (on by default): a scan at startup, plus a watcher that
  triggers one 2 s after the folders stop changing.
- **Where the status shows:**
  - Settings shows the phase and count while scanning, then the number of tracks.
  - Unreadable files can be expanded into a list with the reason for each.
  - While a scan runs, the bottom of the sidebar shows a progress bar on every page.
- **Errors** reach the UI as a kind plus the system's detail. Slint words the
  sentence, so it can be translated.

The Albums page tells apart why it is empty:
- the library could not be opened;
- a scan is running;
- there are no folders yet, with the one primary button in the UI, "Add music
  folder…", and under it why the last folder chosen could not be added (Settings
  and the setup wizard show the same until a folder is listed);
- the folders hold no tagged albums.

## Playback

- **The player bar** runs along the bottom of the window:
  - the current track with its cover: the title and the cover lead to its album's
    page, the artist to the artist's page (links, underlined on hover, and tab
    stops; the cover is for the pointer, the title the keyboard's way);
  - shuffle, previous, play/pause, next and repeat (off, all, one), centred over
    the position, and the heart in their row, halfway between the repeat button
    and where the total length starts below. Where that leaves the heart no room
    the buttons move left of the centre, and in the narrowest bar the heart sits at
    the bar's edge (`transport-x`, `heart-x`);
  - the position with a seek slider, and volume;
  - the speaker icon mutes and unmutes, coming back to the earlier volume. Moving the
    volume slider while muted unmutes at the new value. The mouse wheel over the
    volume slider changes it, 5 % a notch (a third of that each frame of a
    `WheelScroller` glide, which adds up the same), and the volume is saved once
    the wheel has rested for 400 ms;
  - in the transport buttons' row, centred between the start of the position row
    and the shuffle button, a mark for a lossless file (FLAC, WAV, AIFF or ALAC,
    from the library's `tracks.format`) and, while a Last.fm account is connected, a mark for a play
    Last.fm will count, which changes to a tick once it has (`PlayerState.scrobble`,
    set from the same `lastfm::Play` that hands the scrobble over). They are centred
    as a pair, so each keeps its own place when the other is hidden; they show where
    the buttons leave them room. Pointing at a mark shows its name above it;
  - lyrics, now playing and the queue, three switches. The lyrics and now playing
    buttons each open their view, close it, or switch to it from the other (see
    [Now playing view](#now-playing-view)). The lyrics button is disabled while
    the track has no lyrics and the lyrics view is closed, and each is in the accent
    while its view is open;
  - the sleep timer, a moon next to the queue button. Its menu offers "End of this
    track" and 15, 30, 45, 60 and 90 minutes, plus "Turn off sleep timer" while one
    is on. While it is on the moon is in the accent; while it counts down, the minutes
    left sit in the moon's hollow, and the button's label says them. When the time is
    up, the track playing then finishes and playback stops with the next track
    waiting (the engine's stop after the current track, [playback.md](playback.md#queue)).
    A timer that runs out while nothing plays just ends, and Stop, or playback
    stopping by itself, ends a running one. It counts in whole minutes on a Slint
    timer and isn't saved.
- **Width at 780 px** (at 100 % zoom), the window's smallest: the bar's three parts
  have fixed minimums: 132 px for the track (the 56 px cover and 68 px of title),
  288 px for the controls (the 240 px of transport buttons and the heart beside
  them) and 272 px for the buttons and volume (five 40 px buttons, 4 px apart, and
  a volume slider of at least 52 px). With its padding and gaps that is exactly
  780 px. The owner chose to raise the window's minimum from 720 px for the heart
  (2026-11-19, then before the title; it moved above the total length since); another
  button on the right needs room taken
  elsewhere (`smallest_window_keeps_everything_inside` checks it). The gaps can't
  depend on the window's width: the bar's minimum feeds the window's, so Slint sees
  a binding loop.
- **Seeking** moves the bar to the new position at once. Positions the engine sent
  before it took the seek are ignored for up to a second, so the bar doesn't jump
  back.
- **On the album page:**
  - Play starts the album; Shuffle turns shuffle on and starts it;
  - a track's play button (in its number's place under the pointer), a
    double-click, or Enter on it plays the album from there; a click selects it;
  - the track list is one tab stop (Up/Down, Home/End, Enter);
  - a track's menu (right click, or the Menu key on the current track) offers Play
    now, Play next (front of Up next), Add to queue (end of Up next) and Add to end
    of queue (the Later list, after the album or list being played). Every track
    menu sends the origin its page's Play would (`album:12`, `songs`,
    `folder:<path>`, ...), which tracks added to the end keep;
- **An album card's menu** offers the same three for the whole album (see
  [Album grid](#album-grid)).
  - the playing track gets a play mark and an accent title.
- **Space** plays and pauses everywhere except while typing in a text field, so
  controls are activated with Enter. Slint routes keys only to the focused element
  and drops the focus when that element is removed or hidden (the now playing
  view's close button, an album page's back button), after which keys reach
  nothing. So the app catches Space from the native window events before Slint
  routes them (`src/shortcuts.rs`, through Slint's winit hook), and the window's
  own key handler does the same where the hook cannot reach, as in tests. Whether
  a text field has the focus comes from Slint's `TextInputInterface`.
- **A click takes the focus off** whatever has it first (the same hook), so focus
  rings go away and Space works again after clicking anywhere. A click on a text
  field gives it the focus straight back, as fields take the focus when pressed,
  and a click on a row of a track list or the songs table gives it to the list, so
  Shift+Down, Ctrl+A, Delete, Enter and Escape carry on from the row clicked. The
  app's other controls never take focus on a click. While a dialog is open a click
  leaves the focus where it is in the dialog, so Escape still closes it and Tab
  stays inside it.
- **The now playing and lyrics views** hide the sidebar and pages under them once
  faded in, as the covering queue does, so Tab can't reach controls nobody sees.
- **The queue panel** slides in from the window's edge and back out when it closes
  (at once with reduced motion): the window animates how far out it is
  (`queue-out`) and keeps the panel until it is out. It opens from the queue button in the player bar, and stays open
  or closed across restarts (`ui.queue_open`). In a window at least 1000 px wide
  the page (and the now playing or lyrics view) narrows to make room for it, its
  width following the panel's place as it slides, so the page narrows and widens
  with it rather than jumping at the start (`queue-room`). Pages lay out again each
  frame of the slide, except the grids of albums, artists, playlists and an
  artist's albums, whose cards
  glide between their two layouts (see [Album grid](#album-grid)), and the now
  playing view's title, whose size eases. In a narrower one the panel covers the
  pages (and the now playing view) from the sidebar to the window's edge, so it
  never hides half a page's controls; the sidebar stays. Once it has slid in, the
  pages under it are hidden, so the keyboard can't reach controls nobody can see,
  and Escape closes it.
  - Each track shows its album's cover, decoded off the UI thread at 96 px and
    kept per album (up to 500), and filled into the rows when it arrives.
  - Tracks added to Up next can also be dragged to another place, like a
    playlist's rows, and the list scrolls the same way while a drag is held near
    its edge.
  - The track menu offers what applies: Play, then Remove, Move up and Move down
    for tracks added to Up next or to the end of the queue (moving within that
    list), Play next and Add to queue for those at the end, or Play next, Add to
    queue and Add to end of queue for the album's (or list's) own tracks, which stay
    in their place too. The engine can't take a track out of the album being played. It shows the track
  playing, Up next (with Clear, and a remove button per track), then "Next from" the
  album being played, at most 100 tracks ahead, as the engine reports them.
  - The tracks added to the end of the queue (the Later list) follow where they
    play, each run of one origin under "Then from <name>" ("Added to the end" when
    nothing names it), with a remove button per track and a Clear of their own on
    the first heading. Behind a long context, the context part stops at 100 tracks
    with "N more tracks", so the Later list is always shown. When the context goes
    on after it (repeat, true shuffle), its tracks follow under "Then from" the
    context.
  - Clicking a track, or Enter on it, plays it; the tracks before it are
    dropped, as the engine's `SkipTo` does.
  - The tracks are one tab stop: Up/Down and Home/End move, Delete removes from Up
    next or the Later list, Alt+Up/Alt+Down reorder within it, and the Menu key
    opens the track's menu. The
    remove buttons are not tab stops, since Delete does the same.
- **The queue comes back after a restart**, paused at the saved position: context,
  Up next, history, shuffle and repeat. `PlayerService` saves the engine's snapshot
  in the settings (`playback.queue`, `src/saved_queue.rs`) whenever a track starts
  and when the window closes, and restores it at start. The Later list comes back
  too (format version 2; a version 1 save loads with it empty). A save from an
  unknown version is ignored with a warning.
- **Settings → Playback → Output device** lists "System default" and the devices,
  listed off the UI thread each time Settings opens and when the list opens. Up and
  Down change the choice directly; a click or Enter opens the list. The
  choice is saved by name (`playback.output_device`) and used when the engine
  starts. A chosen device that is unplugged stays in the list, and the description
  names the device playing instead. On Linux with a sound server, the engine goes
  back to the chosen device when it returns; elsewhere it waits for another choice
  (see [docs/playback.md](playback.md#linux-pulseaudio-then-alsa)).
- **Settings → Playback** chooses how shuffle picks: "Fewer repeats" (the engine's
  less-repeats mode) or "Fully random". Volume, shuffle, repeat and the output
  device are saved in the library's settings.
- **Album shuffle** ("Shuffle albums" on an artist's page and the Albums and Artists
  pages) plays only its own context in the engine's albums mode, and never changes
  the saved switch or kind; every other context is sent with them
  (`PlayerService::saved_shuffle_mode`, which reads the switch from the settings,
  since the toggle shows on meanwhile). While it plays, `PlayerState.album-shuffle`
  is true, the shuffle toggle shows on and is named "Shuffle albums". Turning it off
  gives shuffle off; on again, the Settings kind. Changing the kind in Settings
  saves it and leaves the albums playing. A queue saved during album shuffle comes
  back in it. The OS media controls only see shuffle on.
- **`PlayerService`** sends `Command`s to the engine. A thread forwards the engine's
  `Event`s to the UI thread. Tests replace the engine with a recorder through the
  `PlayerControl` trait.
- **Problems:** a missing sound output, skipped tracks, tags that waited for the
  player but could not be written, and an engine that ended on an internal error
  (its event channel closed while the window runs) are shown in the bar.
- **Background jobs** (the scan, writing tags, writing an agent's change) catch a
  panic in the libraries they call (`src/worker.rs`) and report it as their error,
  so a malformed file can't leave the window waiting for good.
- **Discord Rich Presence** (`vcmp-integrations::discord`, on by default, switch
  under Settings → Online services):
  - shows "Listening to VCMP" with the track, artist and a progress bar while a track
    plays, and clears on pause or stop;
  - after a seek the progress bar is refreshed;
  - the album cover comes from the Cover Art Archive, which Discord fetches itself.
    Albums tagged with a MusicBrainz release ID use it directly. For the others,
    `vcmp-integrations::musicbrainz` looks the playing album up while Discord is
    running and the presence is on (it sends the album title and artist to
    musicbrainz.org). Each album is looked up once: the answer is kept in the library
    (`cover_lookups`), an album with no match is tried again after 30 days, and a
    failed request after 10 minutes. A cover picked with "Find cover online"
    replaces the lookup's answer. Albums without a cover show no picture until
    there is an app logo;
  - the client runs on its own thread and reconnects every 15 s while Discord is
    away; it tells `PlayerService` when Discord is reached or lost;
  - the application ID is built in (`APPLICATION_ID`) and can be replaced at build
    time with `VCMP_DISCORD_APPLICATION_ID`.
- **Last.fm scrobbling** (`vcmp-integrations::lastfm`, under Settings → Online services,
  only in builds made with VCMP's API key):
  - Connect… asks Last.fm for a token, opens Last.fm's page where the user allows
    VCMP, and asks every 3 s whether they have. Meanwhile the row says what to do
    and offers Cancel and "Open the Last.fm page again"; it names the error when
    the browser doesn't open. Connecting gives up after 15 minutes.
  - The session key goes into the OS keyring (service `io.github.dalibor-osu.vcmp`,
    entry `lastfm:<user>`), only the user name into the settings (`lastfm.user`).
    At start the scrobbler reads the key back; when it is missing or unreadable,
    the row asks to connect again.
  - A play counts by Last.fm's rules: the track is longer than 30 s and has played
    for half its length or 4 minutes, whichever comes first. `lastfm::Play` adds up
    the steps between the engine's positions while playing, so pauses and the part
    a seek jumps over add nothing (a step back, or of more than 2 s, is a jump). A
    repeated track is a new play; going back within a play does not scrobble it
    twice. Tracks without an artist tag are not scrobbled, but count for the play
    history (see [Play history](#play-history)).
  - Counted plays wait in the library's `scrobble_queue` and go out in batches of
    up to 50, so they survive a restart or a day offline. After a failure the
    scrobbler waits 30 s, then twice as long each time up to 30 minutes; a "now
    playing" update that goes through ends the wait. A play Last.fm refuses
    outright is found by sending one at a time and dropped, so it cannot hold up
    the rest. When Last.fm stops taking the key (access revoked on last.fm), the
    key is forgotten, the plays are kept and the row asks to connect again.
    Disconnecting forgets the key and the plays not sent, which the row says while
    any wait.
  - "Now playing" goes out each time a track starts or resumes, and is not retried.
    Nothing is sent or kept while no account is connected.
  - **Love on Last.fm** (a switch under the Last.fm row while an account is
    connected, off by default, saved as `lastfm.love`): while on, a track that gains
    a heart is loved on Last.fm (`track.love`) and one that loses it is unloved
    (`track.unlove`), from any heart or menu. `Hearts::set` tells `LastfmService`
    through `LoveSink`, only of the tracks whose heart changed. Tracks without an
    artist tag are not sent, as they are not scrobbled. Switching it on sends
    nothing for earlier hearts.
  - Loves wait in the library's `love_queue`, one entry per artist and title, so a
    heart given and taken away before it went out sends only the unlove. They go
    out one at a time after the plays, with the plays' backoff; one Last.fm refuses
    is dropped. Switching the switch off keeps the loves waiting, which still go
    out (they were given while it was on; the owner's choice, 2026-11-07). A revoked
    key keeps them; disconnecting drops them. The row says "N loves and unloves
    wait to be sent" on a line of its own while any wait.
  - **Import loved tracks from Last.fm** (a button under the switch): the
    scrobbler thread reads the account's loved tracks (`user.getLovedTracks`, a
    plain GET without a session key, 200 a page), one page each time round so
    plays and loves are not held up. A page that fails because Last.fm is busy or
    unreachable is tried three times. Once every page is in, the store likes every
    library track, available or not, whose artist and title match a loved track,
    ignoring case, accents and spacing (`lastfm::match_key`: compatibility
    decomposition, combining marks dropped, lowercase). Each like takes Last.fm's
    love date; a track liked already keeps its time. It only adds, sends no loves,
    and can run again. While it runs the row says "Reading your loved tracks, page
    X of Y…" and the button is disabled (the owner's choice, 2026-11-07); after, it
    says how many loved tracks are in Favourites now and how many matched no
    library track, or why it failed. `Hearts::refresh` then shows the new hearts.
  - Requests, the keyring and the scrobbler's own database connection live on the
    `vcmp-lastfm` thread; its reports come back to the UI thread. Tests replace it
    with a recorder (`LastfmWorker`) and the browser with another,
    `PlayerService` hands plays over through `ScrobbleSink`, and `Hearts` hands
    hearts over through `LoveSink`.
  - The API key and shared secret are compiled in from `VCMP_LASTFM_API_KEY` and
    `VCMP_LASTFM_SHARED_SECRET` (docs/development.md, "Integration keys"). Without
    both there is no row and nothing is sent.
- **OS media controls** (`vcmp-integrations::media_controls`, always on): MPRIS on
  Linux, System Media Transport Controls on Windows, Now Playing on macOS.
  - Media keys and the system's media widget play, pause, stop, skip, seek, set
    shuffle, repeat and volume, raise the window (un-minimise it) and quit VCMP.
    A desktop that turns media keys into MPRIS calls (GNOME, KDE, a window manager
    bound to `playerctl`) reaches VCMP whatever has the focus. One that binds
    nothing, such as a bare awesome or i3 setup, hands the keys to the focused
    window: there the winit hook (`src/shortcuts.rs`) plays and pauses, skips and
    stops itself. `playerctl` without `--player` picks the first player it lists,
    not the one playing; `playerctld` follows the one used last.
    `PlayerService::media_control` turns each request into what the player bar's
    own control does, so the bar and the saved settings follow.
  - The widget shows the title, artist, album, cover, length, position, volume,
    shuffle, repeat, and playing or paused. `PlayerService` sends the whole state
    on every engine event and volume change; the controls publish only what
    changed.
  - On Linux the bus name is `org.mpris.MediaPlayer2.vcmp`, the identity "VCMP" and
    the desktop entry `vcmp`, so the widget finds the icon once `vcmp.desktop` is
    installed. The cover is the cached thumbnail as a `file://` address.
  - Windows attaches the controls to the window by its `HWND` (Slint's
    `raw-window-handle-06` feature, Windows only), so `src/media_keys.rs` starts
    them from the event loop and waits up to 5 s for the window to exist.
  - The controls run on their own thread on Linux and Windows, so a stalled D-Bus or
    WinRT call never holds up the UI. macOS wants Now Playing touched from the main
    thread, so there they are updated in place.
  - The crate is [`playwire`](https://crates.io/crates/playwire), not `souvlaki`.
    souvlaki's last release (0.8.3, June 2025) still has the macOS cover crash fixed
    only on its main branch, and depends on windows 0.44, cocoa/objc 0.2 and zbus 3
    (or libdbus), all older than what VCMP already builds. playwire uses the
    windows 0.62, objc2 0.6 and zbus 5 already in the tree (no libdbus to install),
    and publishes `DesktopEntry`, shuffle, repeat and real capability flags, which
    souvlaki does not. It is young (first release August 2026) and has one
    maintainer; it was read through before adopting it, and only
    `media_controls.rs` names it, so it can be swapped.

The icons are simple shapes drawn on a 24-point grid (`ui/icons/*.svg`), not taken
from an icon set. Media controls are the one place in the UI where shapes read
faster than words. Every icon button still has a spoken label.

The colour is written into each SVG in Rust (`IconArt.paint`), and Slint draws the
result as a plain image, rasterized on the CPU (resvg) at the size it is shown. Both
ways of tinting inside Slint misdrew small glyphs with the GPU renderer:

- a filled `Path` loses pixels at the corner where its outline starts, which left a
  speck in the play and pause buttons; moving the start point only moved the flaw;
- `Image.colorize` paints the image into a texture before drawing it, and on the
  owner's GPU that step cut a block out of the next button. It did not happen on
  other machines, so it could not be caught by screenshot tests.

## Update check

- When VCMP starts, unless "Check for updates" (Settings, General) is off, a worker
  thread asks GitHub's REST API for the repository's ten newest releases
  (`vcmp_integrations::updates`). It takes the highest version among the published
  ones, skipping drafts, tags with a pre-release version like `2.0.0-beta.1`, tags
  that are no version, and releases flagged as pre-releases unless "Include
  pre-releases" is on, and compares it with the running
  version by semver precedence. The list is read rather than GitHub's "latest"
  release, because a fix for an older line published after a newer release would
  otherwise count as the newest.
- A newer version fills `UpdateState`, and the note "VCMP 1.2.0 is available" shows
  at the foot of the sidebar and under the version in Settings' About section.
  Activating it opens the update dialog (below). The page address is built from
  the tag, not taken from the answer.
- The request carries VCMP's User-Agent (its name and version). GitHub sees the IP
  address and nothing about the library; the setting's description says so.
- Network errors and answers other than 200 (offline, the rate limit, 404) are
  logged and show nothing.
- The switch is saved as `integrations.update_check` ("false" when off; absent
  means on). Turning it on checks at once, at most once per run; turning it off
  hides a note already shown.
- "Include pre-releases" (Settings only, not in the wizard) is saved as
  `integrations.update_prereleases` ("true" when on; absent means off). Flipping it
  forgets the release on show and checks again; a pre-release that arrives after it
  was turned off is dropped. It is disabled while the check is off.
- When the setup wizard opens at the start, the check waits until it closes
  (`updates::connect_held`), and runs then only if the switch is still on: nothing
  goes to GitHub before the user has seen the choice.

## Self-update

The spec: [2026-11-19-in-app-self-update.md](specs/2026-11-19-in-app-self-update.md).

- `vcmp_integrations::self_update::plan` decides, when a release is shown, whether
  this copy can install it. It can't on other systems than Windows and Linux on
  x86-64, in debug builds, without a key in `packaging/update-signing.pub`, when the
  release lacks this system's archive, `SHA256SUMS.txt` or its `.minisig`, or when
  the program's folder can't be written to. `UpdateState.blocker` says which, and
  the dialog explains it and offers the release page instead of the install.
- `UpdateDialog` (a `Modal`, in `dialog-open`) shows the version, "A pre-release"
  when it is one, what installing does or why it can't, a Release notes link, and
  two buttons. The focus starts on the second one (Not now, Close, Cancel), as in
  the confirmation dialog, so a stray Enter never restarts VCMP. While it downloads,
  a progress bar shows and Cancel is the only way out; Escape and the scrim don't
  close it then, nor while it restarts.
- "Install and restart" downloads the signature, the checksums and the archive on a
  worker thread, checks the signature, then the archive's SHA-256, unpacks the
  program and the licence texts, copies the old program to `vcmp.old(.exe)` and has
  the `self-replace` crate swap the new one in. A failure says whether the download,
  the check or the swap failed, with the system's message, and offers Try again.
- With the new program in place the event loop quits. `main` saves the queue as on
  any exit, drops the services and the window (closing the library, the MCP port,
  the media controls and Discord), and runs `HandOver::run`: it starts the new
  program with `--update-started <marker>` and waits up to 60 s for the marker
  file, which the new version writes once its event loop runs. Confirmed, the old
  program deletes the backup and exits. Otherwise it ends the new process, moves the
  backup back, and starts it with `--update-failed <version>`, which opens the
  dialog saying that version didn't start.
- The new version starts like any other: the queue comes back paused.

## Setup wizard

The first-run wizard ([spec](specs/2026-11-03-first-run-setup-wizard.md)):
`SetupWizard`, a `Modal` over the sidebar and pages, opened through the `Setup`
global. The player bar stays usable, as with the other dialogs.

- **When it opens** (`src/setup.rs`, run only by `main.rs`, so tests and examples
  never meet it): with the database open, no `ui.setup_done` and no music folder.
  The flag is written as the wizard shows, so quitting halfway counts as seen. A
  library that has a music folder gets the flag silently. Without a database, or
  with `VCMP_SETUP=skip` (which writes nothing), it doesn't open. After that only
  "Run setup again", the first row of Settings' General section, opens it.
- **Steps:** Welcome, Music folders (`LibrarySection` without its heading), Look
  (the built-in themes and the accent, without theme files; zoom; reduce motion), Online services (Show on Discord, Find lyrics online, Last.fm, the
  update check, the fanart.tv key, each only in builds that have it, and the AI
  agents switch), Done (the scan's state and where everything is). The rows are
  Settings' own components on the same globals, so every choice applies and saves
  at once, leaving early keeps it, and a rerun shows the current values. With
  agents on, a line points to Settings for the token and setup commands, with a
  link that closes the wizard and opens Settings → AI agents.
- **One size:** the card is as tall as `Theme.dialog-setup-height` allows, less in
  a shorter window, so it doesn't jump between steps. A step that doesn't fit
  scrolls above the buttons, with a line over them while it does.
- **Leaving:** Skip setup and Escape ask first through `Confirmation` ("Close the
  setup?"); Cancel stays on the step. On Done, Close and Escape close without
  asking. A click beside the card does nothing. The same rules apply to a rerun.
- **Focus:** it starts on Next; each step hands it to its first control as it
  opens (the folder step to Add folder…). Tab and Shift+Tab go round the dialog
  (see "Accessibility patterns"); Back is disabled on Welcome, so Tab skips it
  there. Closing a rerun puts the focus back on Run setup again….

## Accessibility patterns

- Every control is a `FocusScope` activated with Enter (arrows in `SegmentedChoice`);
  Space is play and pause everywhere but in text fields
  and an accent `FocusRing` drawn 3 px outside it. Mouse clicks do not move focus
  (`focus-on-click: false`).
- Rings show only in keyboard mode (`Theme.keyboard-navigation`), like
  `:focus-visible` on the web. It switches on when a key is pressed (the window
  sees every key first) or a control gains focus through Tab. It switches off when
  a control is clicked. So focus can move for keyboard users, as when an album
  opens, without leaving a ring in front of mouse users.
- The album grid is a single tab stop. Arrow keys, Home/End and Page Up/Down move
  the current card and scroll it into view; Enter opens it.
- Controls set `accessible-role`, `accessible-label`, the checked or selected state,
  and `accessible-action-default`. Tests find elements through these properties.
- Interactive targets are at least 40 px tall (`Theme.target-height`).
- **Zoom** (Settings → Appearance, or Ctrl+= and Ctrl+-, Ctrl+0 back to 100 %) goes
  in steps from 80 to 200 % and is saved as `ui.zoom`. Slint draws, lays out and
  maps the pointer by its window's scale factor, so `src/zoom.rs` hands the window
  the system's factor times the zoom (a `ScaleFactorChanged` event). The native
  window keeps its size in pixels, and the pages lay out in the logical size that
  leaves. Slint lays a window out again only on a resize, which a native window
  that keeps its pixels never sends, so a `Resized` event with that logical size
  follows; without it the pages kept their old size and the player bar fell below
  the window until it was resized by hand. Slint sets the system's factor when it makes the native window and when
  the system's changes (the window moved to another monitor); the winit hook then
  applies the zoom on top again. With `SLINT_SCALE_FACTOR` set, that is the
  system's factor.
- Reduced motion turns every duration in `theme.slint` to 0 ms. Under "System" (the
  default) it does what the operating system asks: Windows' "Animation effects",
  macOS' "Reduce motion", and on Linux the settings portal's `reduced-motion` key,
  or where the portal lacks it GNOME's `enable-animations` or KDE's animation speed
  set to "Instant" (`vcmp_integrations::reduce_motion`). VCMP asks at start, on a
  worker thread (`preferences::follow_system_motion`), and asks again whenever the
  system announces a change: the portal's `SettingChanged` signal, `WM_SETTINGCHANGE`
  (received by a hidden top-level window, since message-only windows miss
  broadcasts), or AppKit's accessibility display notification. Each answer that
  differs from the last sets `Theme.system-reduces-motion`. Until the first answer,
  and where the system has no such setting, motion stays on. "On" and "Off" override
  the system. Saved values are `system`, `on` and `off`; the older switch's `true`
  reads as On and `false` as System, because `false` was saved with every other
  appearance change, chosen or not.
- State is never shown by colour alone: the selected option is bold and filled, and
  the switch knob changes side.
- A dialog (`Modal`) keeps the focus: an empty `FocusScope` before and after its
  controls catches Tab past the last control and Shift+Tab before the first, and
  the dialog moves the focus to its other end (`focus-first`, `focus-last`). Only
  Tab goes round, so the player bar can't be reached by keyboard while a dialog is
  open; Space and the media keys still play and pause.

## Labels

The owner's own names for tracks ([labels spec](specs/2026-10-28-user-labels.md),
storage in [library.md](library.md#labels)). `LabelBrowser` (`src/labels.rs`, owned
by `LibraryView`) keeps the `Labels` global current.

- **A colour is only a dot** (`LabelDot`) beside the name, in the text colour (muted
  on rows until the row is hovered or selected, like their other secondary text). So
  any colour the owner picks leaves the name readable in every theme. The label
  palette is pastel (inspired by Catppuccin) on the dark themes, and darkened in the
  same hue on the light one until each colour reaches 3:1 on `surface`, the fill of a
  hovered row (`src/theme/mod.rs` tests it on every built-in theme). A theme file
  takes the label colours of its kind. A custom colour is drawn as it is.
- **Menus.** Every track menu (track lists, the songs table, the queue, the now
  playing "…" menu) has a Labels submenu: each label as a checkable item, and New
  label…. Album cards (the Albums grid, an artist's albums, search) have labels in
  their own menu, below Play next and Add to queue, for every track the album has
  now, and so does the album page's More
  menu (the three dots beside Shuffle), which asks for the album's labels when its
  button is pressed. Slint's menus have no mixed state, so a label only
  some chosen tracks hold reads "chill (on some)". Choosing a label puts it on all of
  them unless all hold it, which takes it off all. A menu asks for its choices just
  before it opens (`prepare-labels`, `prepare-path`, `prepare-album`): a right click
  through the list's `show-menu`, the Menu key (or Shift+F10) through the list's key
  handler, which then lets the key through to `ContextMenuArea`. The action works
  out its tracks again from the list's rows, so old choices can't act on other
  tracks.
- **Rows** show a track's labels after its title, the first two and then "+n"; the
  row's spoken label names them. Every row builder takes them from
  `labels::chips(track)`, which reads what `LabelBrowser` keeps for the UI thread,
  so no builder needs the browser. After any label change `LibraryView::labels_changed`
  builds the rows again without reading the albums or tracks.
- **Filters.** The Labels button opens a menu of every label to check; picked
  labels show as chips with a remove mark beside the button, and "Show every label"
  clears them. Songs keep the tracks holding every picked label; albums stay when
  one of their tracks does. The filters combine with the typed one and aren't saved.
- **The Labels section** sits after Playlists, and the labels are listed below the
  playlists in the sidebar, each with its dot. The section's page lists them with
  their counts and New label…; a label's page (`LabelView`) has its tracks in the
  library's order with the artist and album, Play and Shuffle. They play as a
  context of their own (`label:<id>`), named in the queue panel. A label deleted
  while its page is open says so until the user leaves.
- **The dialog** (`LabelEditor`, a `Modal`) takes the name and a colour: the palette
  as one tab stop (Left and Right choose, like `SegmentedChoice`), then Custom,
  which shows a picker: the shades of a hue to click or drag in, a strip of hues,
  and the colour as a hex code, which is the keyboard's way to pick one. Rust paints
  the strip and the shades (`Labels.hue-strip`, `Labels.shades`). What is wrong
  (no name, too long, taken, not a colour) shows in the error colour. Made from a
  menu, the new label goes on the menu's tracks.
- **Settings** (its Library section) lists every label with its dot and count, Edit… (the dialog) and
  Delete…, which asks first in the confirmation dialog, saying how many tracks lose
  it. Cancelled, the focus goes back to that Delete… button.

## Favourites

The tracks the owner liked ([favourites spec](specs/2026-11-04-favourites-and-lastfm-loves.md),
storage in [library.md](library.md#favourites)). `Hearts` (`src/favourites.rs`,
owned by `LibraryView`) answers the `Favourites` global.

- **One path.** Every heart and menu entry calls `Hearts::set`, which writes the
  database, reads the liked set again, and writes the liked flag of every row on
  screen that changed (track lists, the songs table, the queue), the player bar's
  heart, and the Favourites card and page. Rows are updated in place rather than
  rebuilt, so a heart answers at once even with the songs table loaded. The tracks
  whose heart changed go to the `LoveSink` (Last.fm, when "Love on Last.fm" is on).
  `Hearts::refresh` shows likes made elsewhere: the import of Last.fm loves.
- **Rows** (`TrackRow`, `SongRow`, `QueueRow`) carry the track's id and a liked
  flag; builders read `favourites::liked(track)` as they read labels' chips.
- **Hearts** sit in track lists (album, artist, playlist, label, search and folder
  pages), between the title and the time: shown under the pointer, and always
  while liked, filled in the accent. Like the play button in the number's place,
  the heart is part of the row (the row's click checks where the pointer is), so it
  is no tab stop; the row's spoken label adds "in Favourites". The player bar has a
  heart button between the cover and the title, a tab stop, within the track
  section's minimum. The Songs table, the queue and the now playing and lyrics
  views have no hearts.
- **Menus.** Every track menu (track lists, the songs table, the queue, the now
  playing "…" menu) and every collection menu (album, artist, playlist and label
  cards, rows and pages, folder rows; see "Collection menus") has "Add to
  Favourites", or "Remove from Favourites" when every track it acts on is liked;
  adding likes the rest and keeps the others' times. Menus for several tracks ask
  just before they open (`prepare-favourites`, `Favourites.prepare-collection`),
  like labels; the queue and now playing read the row's or the bar's flag.
- **The Favourites playlist** is the playlist page in a read-only mode
  (`PlaylistDetail.favourites`): a drawn heart for a picture (`FavouritesPicture`,
  the accent on `surface`), the fixed name, newest first, Play, Shuffle and Export…
  in its More menu, and no Rename, picture, Delete, Move or drag. Unliking a track
  takes it off the page at once, without asking. It plays as a context of its own
  (`favourites`, "Next from Favourites" in the queue panel). Empty, it says how to
  like a track.

## Library check

The finder for duplicates, missing tags and missing covers
([library check spec](specs/2026-11-07-library-check.md), the rules in
[library.md](library.md#library-check)). Settings' Library section shows a "Library
check" row under the music folders once there are folders; its "Check library…"
button opens the page in place of Settings (`LibraryCheck.open`), a place of its own
in the history, so Back returns to Settings' Library section. The page's back button
and Escape do the same, and the sidebar's Settings entry shows Settings.

- **Read when it opens.** `CheckPage` (owned by `LibraryView`) runs the three checks
  when the page opens and again on every library reload while it is open, so a tag
  edit, a found cover or a scan updates it. Nothing is cached between visits.
- **Tabs** (a `SegmentedChoice`): Duplicates, Missing tags and Missing covers, each
  with its count, and a line saying its rule. Each lists 100 groups or albums, and
  "Show more" adds 100 more, so a library missing thousands of years doesn't build
  thousands of rows at once.
- **Duplicates:** each group is headed by its title, artist and number of copies,
  with "Not duplicates". Each copy shows its album, format and length, and its path
  with the middle left out when long (the full path is its spoken description).
  Once a group is marked, a switch shows the hidden groups, each with "Show again".
- **Missing tags:** one block per album, headed by the album (Unknown for an
  Unknown album) and its artist, with "Edit tags…" for every track the block lists.
  Each track shows what it lacks as words ("No year"), not by colour.
- **Missing covers:** one row per album with "Find cover online", which opens the
  cover picker over the page (`CoverSearch.find-album`).
- **Actions on a track:** Play (a duplicate plays its group from that copy, with no
  context; a track missing tags plays its album from that track, "Next from" the
  album), "Edit tags…" (the tag editor for that track) and Show in the file manager
  (`vcmp_integrations::file_manager::reveal`: Explorer `/select` on Windows,
  `open -R` on macOS, the `FileManager1` D-Bus call on Linux, the folder where no
  file manager answers). The page never writes, moves or removes a file itself.

## Play history

The agreed decisions are in the
[play history spec](specs/2026-11-07-play-history.md); storage is in
[library.md](library.md#play-history).

- **What counts:** the Last.fm rule above, followed by `PlayerService` for every
  library track (one with a track id), artist tag or not, whether Last.fm is
  connected, disconnected or not built in. Files outside the library are never
  recorded. A play is recorded once, when the rule is met, with the moment it
  started; Last.fm then gets it too if the track has an artist. Each pass of
  Repeat One is its own play; Previous late in a track is a seek and stays the
  same play. The player bar's Last.fm mark is about Last.fm only.
- **Origin:** the engine's `NowPlaying.origin`, the key the app gave the context
  (`album:12`, `search`, ...), the key of where a track added to the end of the
  queue was added from, or none for a track taken from Up next.
- **Writing** is one insert on the UI thread per counted play; a failure is logged
  and the play is lost, never playback.
- **Showing:** the Songs page's Plays, Last played and Added columns, hidden until
  turned on from the header menu (see [Songs page](#songs-page)).
- **Clearing:** Settings, Library, "Clear play history..." asks first
  (`Confirmation`) and then deletes every play; the scrobbles waiting for Last.fm
  and the added dates stay.

## Menus over lists

The track lists (`TrackList`, `SongTable`), the queue panel and the card grids
(`AlbumGrid`, `CardGrid`) open their menu from one `ContextMenuArea` that holds the
rows: a row's right click calls the menu area's `show` at the pointer. Each menu
area sits in a `MenuHost` (`ui/components.slint`), which works around a Slint 1.18
bug (#69).

The bug: while a menu is open, Slint sends a pointer event outside the menu to the
parent of the item that opened it (so that a menu bar's other entries still
respond), in `WindowInner::process_mouse_input` (i-slint-core, `window.rs`). It
moves the event by that parent's place in the window, where it should move it
back by the place of the parent's own parent. The rows see the pointer shifted by
twice the parent's place, plus the parent's offset in its own parent. On the album
page that was about 400 px down, so hovering row 3 lit row 13, and a right click
there opened row 12's menu; on the Albums page the card two columns right and one
row down lit up. The shift depends only on where the list sits in the window: not
on X11 or Wayland, nor on the monitors, and the headless testing backend shows it
too. On Windows and macOS Slint shows these menus natively (muda), which takes
another path.

`MenuHost` cancels it: the element inside it, the menu area's parent, sits at minus
twice the host's place in the window, and the menu area moves back by the same
amount, so it covers the host as before. The geometry stays consistent, so the
host keeps working when Slint fixes the bug, and natively shown menus open where
they did. As the menu area is placed by hand, it no longer gives its size to the
layout: a host in a layout takes `min-`, `preferred-` and `max-` `width` and
`height` from the menu area, and a host outside one is given `width: 100%;
height: 100%;`. `tests/selection.rs`
(`a_right_click_beside_an_open_menu_reaches_the_row_under_the_pointer`) right-clicks
a track while another track's menu is open and checks which one it reached.

The other menus need no host. On the album, artist and playlist pages' More
buttons ("…"), the sleep timer and the label filter, the menu area's parent is a
small row of buttons, and a pointer shifted that far never lands on it. The now
playing view's More menu has a parent that fills the view, which starts at the
window's top left on Linux, so there is no shift to speak of.

## Known limits

- The first start's pick of Light or Dark waits for the OS's scheme. On a dark
  system the window may show Light for a moment before it turns dark, once.
- Theme files are read at start and on Reload only: an edit shows after Reload.
- An animated picture can be stopped only by reduced motion (Settings or the OS),
  not on the picture itself. A GIF meant to play once loops like any other.
- A label held by only some of the chosen tracks is marked by words in the menu
  ("on some"), not by a mixed check mark: Slint's `MenuItem` has none.
- Without scroll bars, a scrolling part doesn't show how long it is or where it is
  scrolled to, and a mouse without a wheel scrolls it only by dragging rows near
  its edge where that works (the queue and playlists) or by the keyboard.
- The custom colour picker's shades and hues work with the mouse only; the keyboard
  picks a custom colour by typing its hex code.
- The tag editor can't empty a field that differs between an album's tracks in one
  go: an empty "Several values" field keeps the values. Type a value, or edit the
  tracks one by one.
- The list of changes before writing several files shows the new values only, not
  the values they replace.
- A selection lives in one list: tracks from two pages (an album and a search) can't
  be selected together, and a selection goes when its list is rebuilt (another
  album, a new sort or filter, a library change).
- On Windows, an edit to the track the player has open waits until playback stops
  or moves on, also while it is paused. Pause doesn't let go of the file.
- The waiting and the release were tested on Linux, with the lock simulated
  (`set_open_files_locked`). On Windows they are built but not yet seen working.
- A play that started before its tags were edited is scrobbled to Last.fm with the
  tags it started with.
- On Windows, a change an agent asked for can't be accepted while the player has
  one of its files open: the review says which file and keeps the change waiting
  until playback moves on. The tag editor instead writes the rest and holds that
  one file back; a change set is accepted once, with a result per file, so it waits
  rather than leave one file for later. Tested on Linux with the lock simulated.
- A new kind of menu over a list needs its `ContextMenuArea` in a `MenuHost` (see
  "Menus over lists") until Slint fixes where it sends the pointer while a menu is
  open; without it, hover and right clicks land far from the pointer.
- The More menus are Slint's own, like the track menus, and Slint's testing backend
  can't reach their items: tests find the More button and run the item's action
  directly.
- Zoom was tested headless and against the window's scale factor; how it looks on
  a real high-resolution monitor, and on moving the window to another monitor, is
  in [manual-testing.md](manual-testing.md).
- VCMP's own minimise, maximise and close buttons were seen working on Windows 11
  (2026-10-30); Snap layouts, dragging, resizing at the edges and Windows 10 are not
  yet seen. A page scrolled under the 16 px drag strip can't be clicked there; the
  strip drags instead. The system's title bar shows for a moment at start, until
  the native window exists and it comes off.
- Taking the title bar off makes the client area taller, which Slint takes, but the
  OpenGL surface keeps its first height until the window really changes size: the UI
  was then drawn for the new height into the old one, pushed up past the window's
  top, until it was resized by hand. `window_frame.rs` therefore resizes the window
  by a pixel and back right after taking the title bar off. On Windows 10
  the window's top border line is missing: Windows 10 draws it as part of the title
  bar. The border's colour needs Windows 11. The caption buttons aren't in the Tab
  order; the keyboard reaches them through the window menu (Alt+Space), as with
  Windows' own. On macOS and Linux the system's title bar stays and follows the
  system's light or dark mode, not VCMP's theme.
- The buttons' subclassing (`window_frame.rs`) calls `GetWindowSubclass`, which only
  version 6 of the common controls exports. Every Windows executable therefore
  carries a manifest asking for it (`crates/vcmp-app/windows/`, linked by
  `build.rs`). Without it Windows loads version 5.82 and refuses to start VCMP
  (`0xC0000139`, an entry point not found), as every build from #58 to #64 did.

- The history (back and forward) remembers sections and the album, artist and
  playlist pages, not a folder opened on the Folders page or the search typed, and
  an album reached from search comes back as an Albums page.
- An artist's photo is keyed by their name: two different artists with the same
  name in one library share it.
- Photos found online were tried only against scripted answers; a real search needs
  a build with VCMP's fanart.tv key.
- The track menus are Slint's own, styled by the operating system's colour scheme
  like `AboutSlint` below, so they can look out of place when VCMP's theme differs
  from the OS.
- Tracks whose file path isn't valid Unicode can't be queued: the engine names
  tracks by a string path.
- The OS media controls were tried by hand on Linux (MPRIS) only; Windows and macOS
  are built and tested in CI but not yet seen working.
- Windows takes media widget covers only from the web, so there the widget shows
  the Cover Art Archive cover when one is known and none otherwise.
- The Windows media flyout may name VCMP "Unknown app": releases are archives, and
  only an installer (left for later) would register an AppUserModelID. On Linux the
  widget's icon needs a `vcmp.desktop`, which only the .deb and AppImage installers
  install.
- Raising the window from the media widget only un-minimises it: Wayland compositors
  don't let an app take focus without an activation token.
- The update check asks GitHub without signing in, so it finds nothing while the
  repository is private (GitHub answers 404).
- Self-update keeps no backup once the new version confirms its window: a version
  that crashes later has to be replaced by hand. A second VCMP running from the same
  folder keeps running the old program. The swap of an unsigned program can be
  stopped by antivirus software; the hand-over then puts the old one back. It runs once per start: a VCMP left
  open for days learns of a release at its next start.
- Last.fm's API was exercised through scripted answers; connecting a real account
  is still to be tried, and so are loving, unloving and the import. The page size
  of 200 loved tracks is a guess at what `user.getLovedTracks` allows.
- The import compares artist and title exactly once case, accents and spacing are
  set aside: "feat." credits, punctuation or "(Remastered)" in one but not the
  other make a track count as unmatched. The same song on two albums, or in two
  formats, is liked on both.
- On Linux the Last.fm key needs a Secret Service (GNOME Keyring, KWallet). Without
  one, an account stays connected until VCMP closes, and the row says so.
- VCMP doesn't watch for the network coming back: queued plays wait out the backoff,
  or go as soon as a "now playing" update gets through.

- The Slint attribution (`AboutSlint`) picks its logo from the operating system's
  colour scheme, not VCMP's theme, so it sits on the system palette's background. It
  can look out of place when VCMP's theme differs from the OS.
- Theme and reduced-motion choices are saved in the library database's settings
  (`src/preferences.rs`). If the database can't be opened, they last for the session.
- The operating system's reduce-motion setting was tried on Linux only: GNOME's key
  through the real portal (both portal methods), and following changes against a
  stand-in portal on a private bus. The Windows and macOS code and the KDE key are
  still to be tried on those systems: `cargo run -p vcmp-integrations --example
  reduce_motion` prints what VCMP reads and, except on macOS, each change.
- `examples/screenshots.rs` cannot force a window size under tiling window managers.
  Layout at the smallest window size is covered by a test instead.
- The Library check runs its queries on the UI thread when the page opens and after
  each library change while it is open; a very large library may pause the window
  for a moment then.
- The Library check lists 100 entries per tab and adds 100 more with "Show more"
  rather than creating only the rows in view, as the songs table does.
