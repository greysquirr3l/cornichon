//! `:shortcode:` emoji.
//!
//! Every emoji here is a single code point with emoji presentation, so it
//! is exactly two cells wide everywhere — a cursor placed after one never
//! disagrees with the terminal about where it is.

/// Shortcodes and their emoji, sorted by shortcode.
pub const SHORTCODES: &[(&str, &str)] = &[
    ("+1", "👍"),
    ("-1", "👎"),
    ("100", "💯"),
    ("angry", "😡"),
    ("beer", "🍺"),
    ("bug", "🐛"),
    ("check", "✅"),
    ("clap", "👏"),
    ("coffee", "☕"),
    ("cool", "😎"),
    ("cry", "😢"),
    ("eyes", "👀"),
    ("facepalm", "🤦"),
    ("fire", "🔥"),
    ("grin", "😁"),
    ("heart", "💖"),
    ("joy", "😂"),
    ("laughing", "😆"),
    ("lol", "😆"),
    ("muscle", "💪"),
    ("ok", "👌"),
    ("ok_hand", "👌"),
    ("party", "🥳"),
    ("pray", "🙏"),
    ("rocket", "🚀"),
    ("rofl", "🤣"),
    ("sad", "😢"),
    ("see_no_evil", "🙈"),
    ("ship", "🚢"),
    ("shrug", "🤷"),
    ("skull", "💀"),
    ("smile", "😄"),
    ("snake", "🐍"),
    ("sob", "😭"),
    ("sparkles", "✨"),
    ("sweat_smile", "😅"),
    ("tada", "🎉"),
    ("thinking", "🤔"),
    ("thumbsdown", "👎"),
    ("thumbsup", "👍"),
    ("wave", "👋"),
    ("wink", "😉"),
    ("x", "❌"),
    ("zap", "⚡"),
];

/// The emoji for a shortcode name, without its colons, case-insensitively.
///
/// ```
/// use cornichon::domain::emoji::shortcode;
///
/// assert_eq!(shortcode("Rocket"), Some("🚀"));
/// assert_eq!(shortcode("nope"), None);
/// ```
pub fn shortcode(name: &str) -> Option<&'static str> {
    SHORTCODES
        .iter()
        .find(|(code, _)| code.eq_ignore_ascii_case(name))
        .map(|(_, emoji)| *emoji)
}

#[cfg(test)]
mod tests {
    use unicode_width::UnicodeWidthChar;

    use super::*;

    #[test]
    fn every_emoji_is_one_double_width_character() {
        for (code, emoji) in SHORTCODES {
            let mut chars = emoji.chars();
            let first = chars.next();
            assert!(chars.next().is_none(), ":{code}: is more than one char");
            assert_eq!(first.and_then(UnicodeWidthChar::width), Some(2), ":{code}:");
        }
    }

    #[test]
    fn the_table_is_sorted_and_unique() {
        assert!(
            SHORTCODES
                .windows(2)
                .all(|w| { matches!((w.first(), w.get(1)), (Some(a), Some(b)) if a.0 < b.0) })
        );
    }
}
