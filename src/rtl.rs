//! Reading direction. The game gives mods no direction flag, so this asks the language's own name
//! (`language.name`, "العربية") and takes its first letter's direction, as Unicode's paragraph
//! rule does: no list of languages to keep.
use mod_api::ClientHost;

/// Whether the player's language reads right to left.
pub fn right_to_left(host: &dyn ClientHost) -> bool {
    host.translate("language.name").is_some_and(|name| starts_rtl(&name))
}

/// The direction of the first letter: true for the right-to-left scripts' blocks.
pub fn starts_rtl(text: &str) -> bool {
    text.chars().find(|c| c.is_alphabetic()).is_some_and(|c| {
        matches!(c as u32,
            0x0590..=0x08FF      // Hebrew, Arabic, Syriac, Thaana, NKo, Samaritan, Mandaic
            | 0xFB1D..=0xFDFF    // Hebrew and Arabic presentation forms A
            | 0xFE70..=0xFEFF    // Arabic presentation forms B
            | 0x10800..=0x10FFF  // historic right-to-left scripts
            | 0x1E800..=0x1EFFF) // Mende Kikakui, Adlam, Arabic mathematical
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn arabic_and_hebrew_read_right_to_left() {
        assert!(super::starts_rtl("العربية"));
        assert!(super::starts_rtl("עברית"));
        assert!(super::starts_rtl("فارسی"));
        assert!(!super::starts_rtl("English"));
        assert!(!super::starts_rtl("Français"));
        assert!(!super::starts_rtl("日本語"));
        assert!(super::starts_rtl("12 العربية"), "the first letter, not the first character");
        assert!(!super::starts_rtl(""));
    }
}
