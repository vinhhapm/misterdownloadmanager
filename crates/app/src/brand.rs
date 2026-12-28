//! This fork's name and credit. Vinh Download is a modified version of Mister Download Manager
//! (Ahmed Nefzaoui and contributors, GPL-3.0-or-later).
//!
//! The source texts and the 87 catalogs keep the original name, so changes from the original
//! project merge without conflicts and every translation still matches; the name is changed
//! here, as a text is looked up. The program's files, data folder, channel and browser helper
//! keep their names too: the browser extension and existing downloads go on working.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

pub const NAME: &str = "Vinh Download";
/// The original project's name, as the source texts and catalogs have it.
const ORIGINAL: &str = "Mister Download Manager";
/// Its short name, a word of its own ("MDM's", never "MDM_DATA_DIR").
const SHORT: &str = "MDM";

/// The credit under the name, in About.
pub const CREDIT: &str = "Created by VH";
/// The credit's picture.
pub const PICTURE: &[u8] = include_bytes!("../assets/vh.png");
/// The original project's credit, which its licence asks modified versions to keep.
pub const BASED_ON: &str = "Based on Mister Download Manager by Ahmed Nefzaoui";

/// Whether crash reports may go to the crash relay by themselves. The relay is the original
/// project's, for its own releases: this fork's crashes aren't its to sort out.
pub const CRASH_RELAY: bool = false;

/// `text` with this fork's name in place of the original's; None when it names neither.
pub fn renamed(text: &str) -> Option<String> {
    if !text.contains(ORIGINAL) && !text.contains(SHORT) {
        return None;
    }
    let full = text.replace(ORIGINAL, NAME);
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = String::with_capacity(full.len());
    let mut rest = full.as_str();
    while let Some(i) = rest.find(SHORT) {
        let after = &rest[i + SHORT.len()..];
        let alone = !rest[..i].chars().next_back().is_some_and(word)
            && !after.chars().next().is_some_and(word);
        out.push_str(&rest[..i]);
        out.push_str(if alone { NAME } else { SHORT });
        rest = after;
    }
    out.push_str(rest);
    (out != text).then_some(out)
}

/// [`renamed`] for a looked-up text: each renamed text is made once and kept for the program's
/// life, as the catalogs' own texts are (a few hundred short texts at most: the interface's).
pub fn shown(text: &str) -> &str {
    static MADE: Mutex<Option<HashMap<String, &'static str>>> = Mutex::new(None);
    if !text.contains(ORIGINAL) && !text.contains(SHORT) {
        return text;
    }
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    let made = made.get_or_insert_default();
    if let Some(&kept) = made.get(text) {
        return kept;
    }
    let Some(new) = renamed(text) else {
        return text;
    };
    let kept: &'static str = Box::leak(new.into_boxed_str());
    made.insert(text.to_owned(), kept);
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_changed_and_identifiers_are_not() {
        assert_eq!(
            shown("About Mister Download Manager"),
            "About Vinh Download"
        );
        assert_eq!(shown("Keep MDM's helpers"), "Keep Vinh Download's helpers");
        assert_eq!(shown("Set MDM_DATA_DIR"), "Set MDM_DATA_DIR");
        assert_eq!(shown("Resume"), "Resume");
        assert_eq!(renamed("Resume"), None);
    }

    #[test]
    fn the_picture_can_be_read() {
        let image = image::load_from_memory_with_format(PICTURE, image::ImageFormat::Png).unwrap();
        assert!(image.width() > 0 && image.height() > 0);
    }
}
