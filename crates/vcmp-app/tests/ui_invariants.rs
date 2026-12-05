//! Source checks for the rules in ui/theme.slint and the localization policy: colours
//! and durations come only from the Theme global, and user-visible text goes through
//! `@tr()`. Also a Slint 1.18.1 workaround every wrapped text needs, and no scroll
//! bars.

use std::fs;
use std::path::{Path, PathBuf};

/// String literals that are not translatable text: the product name, the font family,
/// a URL, and the empty string (used in comparisons).
// Names, the font, a URL, the empty string, and the keys in the Ctrl+F and Ctrl+A
// shortcuts.
const ALLOWED_LITERALS: &[&str] = &[
    "\"VCMP\"",
    "\"Sora\"",
    "\"https://slint.dev\"",
    "\"https://fanart.tv\"",
    "\"https://fanart.tv/get-an-api-key/\"",
    "\"https://coverartarchive.org\"",
    "\"https://musicbrainz.org\"",
    "\"\"",
    "\"f\"",
    "\"F\"",
    "\"a\"",
    "\"A\"",
    // The zoom shortcuts' keys.
    "\"=\"",
    "\"+\"",
    "\"-\"",
    "\"0\"",
];

fn slint_sources() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("ui directory")
        .map(|entry| entry.expect("dir entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "slint"))
        .collect();
    files.sort();
    assert!(
        !files.is_empty(),
        "no .slint files found in {}",
        dir.display()
    );
    files
}

/// The line up to a `//` comment that is not inside a string literal.
fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut previous = '\0';
    for (index, c) in line.char_indices() {
        match c {
            '"' if previous != '\\' => in_string = !in_string,
            '/' if !in_string && previous == '/' => return &line[..index - 1],
            _ => {}
        }
        previous = c;
    }
    line
}

/// Code lines of a file, without `//` comments and import statements.
fn code_lines(path: &Path) -> Vec<(usize, String)> {
    let source = fs::read_to_string(path).expect("readable .slint file");
    source
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, strip_comment(line).trim().to_string()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with("import "))
        .collect()
}

fn is_theme_file(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == "theme.slint")
}

#[test]
fn no_colour_literals_in_ui() {
    let mut violations = Vec::new();
    for path in slint_sources() {
        for (number, line) in code_lines(&path) {
            let has_hex = line.char_indices().any(|(i, c)| {
                c == '#'
                    && line[i + 1..]
                        .chars()
                        .take_while(char::is_ascii_hexdigit)
                        .count()
                        >= 3
            });
            let has_function = ["rgb(", "rgba(", "hsv(", "oklch(", "Colors."]
                .iter()
                .any(|f| line.contains(f));
            if has_hex || has_function {
                violations.push(format!("{}:{number}: {line}", path.display()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "colours must come from Theme.colors:\n{}",
        violations.join("\n")
    );
}

#[test]
fn durations_only_in_theme() {
    let mut violations = Vec::new();
    for path in slint_sources()
        .into_iter()
        .filter(|path| !is_theme_file(path))
    {
        for (number, line) in code_lines(&path) {
            let has_duration = line
                .split(|c: char| !c.is_ascii_alphanumeric())
                .any(|word| {
                    word.len() > 2
                        && word.ends_with("ms")
                        && word[..word.len() - 2].chars().all(|c| c.is_ascii_digit())
                });
            if has_duration {
                violations.push(format!("{}:{number}: {line}", path.display()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "durations must come from Theme:\n{}",
        violations.join("\n")
    );
}

/// Nothing scrolls in the std-widgets `ScrollView`, which draws its bar over the
/// content and widens it on hover; `ScrollArea` (components.slint) scrolls without
/// one (docs/ui.md, "No scroll bars anywhere").
#[test]
fn no_scroll_bars() {
    let mut violations = Vec::new();
    for path in slint_sources() {
        let source = fs::read_to_string(&path).expect("readable .slint file");
        for (index, line) in source.lines().enumerate() {
            let code = strip_comment(line);
            let mut words = code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'));
            if words.any(|word| word == "ScrollView") {
                violations.push(format!("{}:{}: {}", path.display(), index + 1, code.trim()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "scroll in a ScrollArea, not a ScrollView:\n{}",
        violations.join("\n")
    );
}

/// Corner radii are `Theme` tokens, or worked out from the element's own size (half
/// of it for round shapes: icon buttons, tracks, knobs, drop lines); never a bare
/// pixel value.
#[test]
fn radii_come_from_theme_or_the_shape() {
    let mut violations = Vec::new();
    for path in slint_sources()
        .into_iter()
        .filter(|path| !is_theme_file(path))
    {
        for (number, line) in code_lines(&path) {
            let Some((name, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim().trim_end_matches(';');
            let bare = value
                .strip_suffix("px")
                .is_some_and(|number| number.parse::<f32>().is_ok());
            if name.trim().ends_with("radius") && bare {
                violations.push(format!("{}:{number}: {line}", path.display()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "radii must come from Theme or the element's size:\n{}",
        violations.join("\n")
    );
}

/// Removes every `@tr(...)` call, including plural forms such as
/// `@tr("{n} track" | "{n} tracks" % count)`, and every `@image-url(...)` (a file
/// name), leaving the rest of the line.
fn without_tr_calls(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    loop {
        let next = ["@tr(", "@image-url("]
            .iter()
            .filter_map(|call| rest.find(call).map(|start| (start, call.len())))
            .min();
        let Some((start, opening)) = next else { break };
        out.push_str(&rest[..start]);
        let call = &rest[start + opening..];
        let (mut depth, mut in_string, mut previous, mut end) = (1, false, '\0', call.len());
        for (index, c) in call.char_indices() {
            match c {
                '"' if previous != '\\' => in_string = !in_string,
                '(' if !in_string => depth += 1,
                ')' if !in_string => {
                    depth -= 1;
                    if depth == 0 {
                        end = index + 1;
                        break;
                    }
                }
                _ => {}
            }
            previous = c;
        }
        rest = &call[end..];
    }
    out.push_str(rest);
    out
}

/// Removes string literals that are SVG path data (icon shapes such as
/// "M 7 4 L 20 12 Z"): drawing commands and numbers, not text.
fn without_path_data(line: &str) -> String {
    let is_path_data = |text: &str| {
        text.starts_with('M')
            && text
                .chars()
                .all(|c| "MLHVCQZmlhvcqz0123456789 .,-".contains(c))
    };
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find('"') {
        let Some(length) = rest[start + 1..].find('"') else {
            break;
        };
        let literal = &rest[start..start + length + 2];
        out.push_str(&rest[..start]);
        if !is_path_data(&literal[1..literal.len() - 1]) {
            out.push_str(literal);
        }
        rest = &rest[start + length + 2..];
    }
    out.push_str(rest);
    out
}

#[test]
fn text_is_translatable() {
    let mut violations = Vec::new();
    for path in slint_sources() {
        for (number, line) in code_lines(&path) {
            let mut remaining = without_path_data(&without_tr_calls(&line));
            for literal in ALLOWED_LITERALS {
                remaining = remaining.replace(literal, "");
            }
            if remaining.contains('"') {
                violations.push(format!("{}:{number}: {line}", path.display()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "user-visible text must use @tr():\n{}",
        violations.join("\n")
    );
}

/// Slint 1.18.1 measures the height of an element an `if` creates at its single-line
/// width, so a wrapped text there, or in a layout there, lost its last lines
/// (slint-ui/slint#13655, fixed after 1.18.1). A wrapped text's own preferred height
/// follows its real width, so every wrapped text asks for at least that, unless it
/// sets its height outright. Drop this rule once Slint is past the fix.
#[test]
fn wrapped_text_asks_for_its_own_height() {
    let mut missing = Vec::new();
    for path in slint_sources() {
        let source = fs::read_to_string(&path).expect("read source");
        let lines: Vec<&str> = source.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let code = strip_comment(line).trim();
            if !code.starts_with("wrap:") || !code.contains("word-wrap") {
                continue;
            }
            // The element: from its opening line, at one indent less, to its close.
            let indent = line.len() - line.trim_start().len();
            let Some(open) = (0..index).rev().find(|&i| {
                let other = lines[i];
                other.len() - other.trim_start().len() + 4 == indent
                    && other.trim_end().ends_with('{')
            }) else {
                continue;
            };
            let mut depth = 0i32;
            let mut sized = false;
            for other in &lines[open..] {
                let code = strip_comment(other).trim();
                if code.starts_with("min-height: self.preferred-height")
                    || code.starts_with("height:")
                {
                    sized = true;
                }
                depth += other.matches('{').count() as i32 - other.matches('}').count() as i32;
                if depth == 0 {
                    break;
                }
            }
            if !sized {
                missing.push(format!("{}:{}", path.display(), index + 1));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "wrapped texts without `min-height: self.preferred-height;`:\n{}",
        missing.join("\n")
    );
}

/// Every menu for tracks or a whole collection (one that plays them next or adds
/// them to a playlist) has the favourites entry, the keyboard's way to like where no heart is
/// drawn (or a heart is no tab stop).
#[test]
fn every_track_and_album_menu_offers_favourites() {
    let mut menus = 0;
    let mut missing = Vec::new();
    for path in slint_sources() {
        let lines = code_lines(&path);
        for (start, (number, line)) in lines.iter().enumerate() {
            if !line.contains("ContextMenuArea {") {
                continue;
            }
            let mut depth = 0i32;
            let mut block = String::new();
            for (_, other) in &lines[start..] {
                block.push_str(other);
                block.push('\n');
                depth += other.matches('{').count() as i32 - other.matches('}').count() as i32;
                if depth == 0 {
                    break;
                }
            }
            if !block.contains("@tr(\"Play next\")") && !block.contains("@tr(\"Add to playlist\")")
            {
                continue;
            }
            menus += 1;
            if !block.contains("Favourites.entry(") {
                missing.push(format!("{}:{number}", path.display()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "track or album menus without the favourites entry:\n{}",
        missing.join("\n")
    );
    // The track lists, the songs table, the queue, now playing, the album page, the
    // two card grids, the folder and label lists, and the artist, playlist and label
    // pages: a sign the search above still finds them.
    assert!(menus >= 12, "found only {menus} track and collection menus");
}

/// The Library check only finds; it never writes, moves or removes a music file
/// itself. Its glue reaches files only through the file manager, the tag editor and
/// the cover picker (each of which the user drives), so it must not touch the file
/// system or the library's writing calls.
#[test]
fn the_library_check_changes_no_file() {
    let sources = [
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/library_check.rs"),
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../vcmp-library/src/check.rs"),
    ];
    let forbidden = [
        "std::fs",
        "fs::",
        "File::",
        "remove_file",
        "remove_dir",
        "rename(",
        "write_tags",
        "accept_change_set",
        "set_fetched_cover",
        "OpenOptions",
    ];
    let mut found = Vec::new();
    for path in &sources {
        let text = fs::read_to_string(path).expect("source file");
        for (number, line) in text.lines().enumerate() {
            let code = strip_comment(line);
            for word in forbidden {
                if code.contains(word) {
                    found.push(format!("{}:{}: {word}", path.display(), number + 1));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "the Library check reaches for the file system:\n{}",
        found.join("\n")
    );
}

/// Settings' search knows every block the page shows: each entry of `SettingsPage`'s
/// list has one block that shows through `root.shows` with its place, and no block
/// shows through a place the list doesn't have. Otherwise a row added later would
/// show in its section but never be found, or show for the wrong entry.
#[test]
fn every_settings_block_can_be_found() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/pages.slint");
    let lines = code_lines(&path);
    let entries = lines
        .iter()
        .filter(|(_, line)| line.trim_start().starts_with("{ section: SettingsSection."))
        .count();
    assert!(entries >= 20, "found only {entries} entries in the list");

    let mut places = Vec::new();
    for (_, line) in &lines {
        let mut rest = line.as_str();
        while let Some(start) = rest.find("root.shows(") {
            let after = &rest[start + "root.shows(".len()..];
            let end = after.find(')').expect("closing parenthesis");
            places.push(after[..end].trim().parse::<usize>().expect("a number"));
            rest = &after[end..];
        }
    }
    places.sort_unstable();
    let expected: Vec<usize> = (0..entries).collect();
    assert_eq!(
        places, expected,
        "each of the {entries} entries needs exactly one block"
    );
}
