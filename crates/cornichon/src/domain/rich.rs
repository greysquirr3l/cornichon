//! Rich text: HTML or plain text as styled lines that wrap without losing
//! their styling.
//!
//! Chat services, issue trackers and mail all hand out a small, predictable
//! subset of HTML: paragraphs, breaks, inline emphasis, links, code,
//! quotes and lists. [`parse`] turns that into [`RichLine`]s of [`Seg`]ments
//! carrying [`Marks`]; [`wrap`] breaks a line to a width in terminal cells
//! and keeps the marks — a link that wraps is still a link on the next row,
//! and a mention never splits from its highlight.
//!
//! The marks are palette-free; the
//! [`rich` adapter](crate::adapters::ratatui::rich) turns them into styles.
//!
//! ```
//! use cornichon::domain::rich::{parse, wrap};
//!
//! let lines = parse("<p>ship it <b>today</b></p>", true);
//! let rows: Vec<_> = lines.iter().flat_map(|line| wrap(line, 8)).collect();
//! assert_eq!(rows.len(), 2);
//! assert!(rows.last().and_then(|row| row.first()).is_some_and(|seg| seg.marks.bold));
//! ```

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Inline styling, independent of any palette.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Marks {
    /// `<b>`, `<strong>`, headings.
    pub bold: bool,
    /// `<i>`, `<em>`.
    pub italic: bool,
    /// `<u>`, `<ins>`, and links.
    pub underline: bool,
    /// `<s>`, `<strike>`, `<del>`.
    pub strike: bool,
    /// `<code>` and everything inside `<pre>`.
    pub code: bool,
    /// Inside `<a>`, or a bare URL.
    pub link: bool,
    /// `<at>` (Microsoft Teams) or `<mention>`.
    pub mention: bool,
}

/// A run of text with one set of marks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seg {
    /// The text.
    pub text: String,
    /// How it is styled.
    pub marks: Marks,
    /// Where a link goes, when it is one.
    pub href: Option<String>,
}

impl Seg {
    /// Unstyled text.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            marks: Marks::default(),
            href: None,
        }
    }

    /// Its width in terminal cells.
    pub fn width(&self) -> usize {
        self.text.width()
    }
}

/// What a line is, which decides how it wraps and how it is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Ordinary text: wraps on words, whitespace collapsed.
    #[default]
    Text,
    /// Preformatted: whitespace kept, wrapped by character.
    Code,
    /// Inside a blockquote.
    Quote,
    /// A list item.
    Bullet,
}

/// One logical line, before wrapping.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RichLine {
    /// What kind of line it is.
    pub kind: Kind,
    /// Its runs of text.
    pub segs: Vec<Seg>,
}

impl RichLine {
    /// A line of one unstyled run.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            kind: Kind::Text,
            segs: vec![Seg::plain(text)],
        }
    }

    fn is_blank(&self) -> bool {
        self.segs.iter().all(|s| s.text.trim().is_empty())
    }

    /// The line's text with the marks dropped.
    pub fn text(&self) -> String {
        self.segs.iter().map(|s| s.text.as_str()).collect()
    }
}

/// Parse a body. `html` says whether it is HTML or plain text; plain text
/// still has its URLs marked as links.
pub fn parse(body: &str, html: bool) -> Vec<RichLine> {
    let lines = if html {
        parse_html(body)
    } else {
        body.split('\n')
            .map(|line| RichLine {
                kind: Kind::Text,
                segs: linkify(line, Marks::default()),
            })
            .collect()
    };
    tidy(lines)
}

/// Every link in the lines, in order, without consecutive repeats.
pub fn links(lines: &[RichLine]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for seg in lines.iter().flat_map(|l| &l.segs) {
        if let Some(href) = &seg.href
            && out.last() != Some(href)
        {
            out.push(href.clone());
        }
    }
    out
}

/// Drop leading and trailing blank lines and squeeze runs of them to one.
fn tidy(lines: Vec<RichLine>) -> Vec<RichLine> {
    let mut out: Vec<RichLine> = Vec::new();
    for line in lines {
        if line.is_blank() && line.kind != Kind::Code {
            if out.last().is_none_or(RichLine::is_blank) {
                continue;
            }
            out.push(RichLine::default());
        } else {
            out.push(line);
        }
    }
    while out.last().is_some_and(RichLine::is_blank) {
        out.pop();
    }
    out
}

/// Split plain text into segments, marking anything that looks like a URL.
fn linkify(text: &str, marks: Marks) -> Vec<Seg> {
    let mut segs: Vec<Seg> = Vec::new();
    let mut plain = String::new();
    for (i, word) in text.split(' ').enumerate() {
        if i > 0 {
            plain.push(' ');
        }
        let url = word.trim_end_matches(['.', ',', ')', ';', ':', '!', '?']);
        if !marks.code && (url.starts_with("https://") || url.starts_with("http://")) {
            if !plain.is_empty() {
                segs.push(Seg {
                    text: std::mem::take(&mut plain),
                    marks,
                    href: None,
                });
            }
            segs.push(Seg {
                text: url.to_string(),
                marks: Marks {
                    link: true,
                    underline: true,
                    ..marks
                },
                href: Some(url.to_string()),
            });
            plain.push_str(word.get(url.len()..).unwrap_or_default());
        } else {
            plain.push_str(word);
        }
    }
    if !plain.is_empty() {
        segs.push(Seg {
            text: plain,
            marks,
            href: None,
        });
    }
    segs
}

/// The value of attribute `name` in a raw tag, quoted either way.
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(found) = lower.get(from..).and_then(|rest| rest.find(name)) {
        let at = from + found;
        from = at + name.len();
        let boundary = at == 0
            || lower
                .get(..at)
                .and_then(|before| before.chars().next_back())
                .is_some_and(char::is_whitespace);
        let Some(rest) = tag.get(at + name.len()..).map(str::trim_start) else {
            continue;
        };
        let Some(value) = rest.strip_prefix('=').map(str::trim_start) else {
            continue;
        };
        if !boundary {
            continue;
        }
        return match value.chars().next() {
            Some(quote @ ('"' | '\'')) => {
                let inner = value.get(1..)?;
                inner
                    .find(quote)
                    .and_then(|end| inner.get(..end))
                    .map(decode_entities)
            }
            Some(_) => {
                let end = value.find(char::is_whitespace).unwrap_or(value.len());
                value.get(..end).map(decode_entities)
            }
            None => None,
        };
    }
    None
}

/// The character an entity body (between `&` and `;`) stands for.
fn entity(body: &str) -> Option<char> {
    match body {
        "nbsp" => Some(' '),
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => body.strip_prefix('#').and_then(|num| {
            num.strip_prefix(['x', 'X'])
                .map_or_else(|| num.parse().ok(), |hex| u32::from_str_radix(hex, 16).ok())
                .and_then(char::from_u32)
        }),
    }
}

/// Decode the common named entities and numeric ones. Anything else is
/// left as it was.
///
/// ```
/// use cornichon::domain::rich::decode_entities;
///
/// assert_eq!(decode_entities("it&#39;s &amp; &x;"), "it's & &x;");
/// ```
pub fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('&') {
        out.push_str(rest.get(..start).unwrap_or_default());
        let tail = rest.get(start..).unwrap_or_default();
        let decoded = tail
            .find(';')
            .filter(|end| *end <= 10)
            .and_then(|end| tail.get(1..end).and_then(entity).map(|ch| (ch, end)));
        if let Some((ch, end)) = decoded {
            out.push(ch);
            rest = tail.get(end + 1..).unwrap_or_default();
        } else {
            out.push('&');
            rest = tail.get(1..).unwrap_or_default();
        }
    }
    out.push_str(rest);
    out
}

/// Nesting depths of the tags that change marks.
#[derive(Default)]
struct Depths {
    bold: u32,
    italic: u32,
    underline: u32,
    strike: u32,
    code: u32,
    mention: u32,
    pre: u32,
    quote: u32,
    /// Inside a tag whose text is not shown.
    hidden: u32,
}

/// The parser's running state.
#[derive(Default)]
struct Builder {
    lines: Vec<RichLine>,
    current: RichLine,
    depth: Depths,
    href: Option<String>,
}

/// A tag, taken apart.
struct Tag<'a> {
    name: String,
    body: &'a str,
    closing: bool,
    self_closing: bool,
}

impl<'a> Tag<'a> {
    fn parse(raw: &'a str) -> Self {
        let closing = raw.starts_with('/');
        let body = raw.trim_start_matches('/');
        let name = body
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        Self {
            name,
            body,
            closing,
            self_closing: raw.ends_with('/'),
        }
    }

    /// Open or close one level of `depth`.
    const fn step(&self, depth: &mut u32) {
        if self.closing {
            *depth = depth.saturating_sub(1);
        } else if !self.self_closing {
            *depth += 1;
        }
    }
}

impl Builder {
    const fn marks(&self) -> Marks {
        Marks {
            bold: self.depth.bold > 0,
            italic: self.depth.italic > 0,
            underline: self.depth.underline > 0 || self.href.is_some(),
            strike: self.depth.strike > 0,
            code: self.depth.code > 0 || self.depth.pre > 0,
            link: self.href.is_some(),
            mention: self.depth.mention > 0,
        }
    }

    const fn line_kind(&self) -> Kind {
        if self.depth.pre > 0 {
            Kind::Code
        } else if self.depth.quote > 0 {
            Kind::Quote
        } else {
            Kind::Text
        }
    }

    /// End the current line.
    fn newline(&mut self) {
        let kind = if self.current.kind == Kind::Bullet {
            Kind::Bullet
        } else {
            self.line_kind()
        };
        let mut line = std::mem::take(&mut self.current);
        line.kind = kind;
        self.lines.push(line);
        self.current.kind = self.line_kind();
    }

    /// End the current line only when it has something on it.
    fn break_if_open(&mut self) {
        if !self.current.segs.is_empty() {
            self.newline();
        }
    }

    fn push_text(&mut self, text: &str) {
        if self.depth.hidden > 0 || text.is_empty() {
            return;
        }
        let marks = self.marks();
        if self.depth.pre > 0 {
            // Preformatted text keeps its own line breaks.
            for (i, part) in text.split('\n').enumerate() {
                if i > 0 {
                    self.newline();
                }
                if !part.is_empty() {
                    self.push_seg(Seg {
                        text: part.to_string(),
                        marks,
                        href: None,
                    });
                }
            }
            return;
        }
        // Outside <pre>, a line break in the source is only whitespace.
        let text = text.replace(['\n', '\r', '\t'], " ");
        if let Some(href) = &self.href {
            let seg = Seg {
                text,
                marks,
                href: Some(href.clone()),
            };
            self.push_seg(seg);
        } else {
            for seg in linkify(&text, marks) {
                self.push_seg(seg);
            }
        }
    }

    fn push_seg(&mut self, seg: Seg) {
        push_merged(&mut self.current.segs, seg);
    }

    fn tag(&mut self, raw: &str) {
        let tag = Tag::parse(raw);
        match tag.name.as_str() {
            "b" | "strong" => tag.step(&mut self.depth.bold),
            "i" | "em" => tag.step(&mut self.depth.italic),
            "u" | "ins" => tag.step(&mut self.depth.underline),
            "s" | "strike" | "del" => tag.step(&mut self.depth.strike),
            "code" => tag.step(&mut self.depth.code),
            "at" | "mention" => tag.step(&mut self.depth.mention),
            "style" | "script" | "head" | "attachment" | "systemeventmessage" => {
                tag.step(&mut self.depth.hidden);
            }
            "pre" | "blockquote" => self.block(&tag),
            "a" => {
                self.href = if tag.closing {
                    None
                } else {
                    attr(tag.body, "href").filter(|h| !h.is_empty())
                };
            }
            "br" => self.newline(),
            "p" | "div" | "tr" | "table" | "ul" | "ol" => self.break_if_open(),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.break_if_open();
                tag.step(&mut self.depth.bold);
            }
            "li" => {
                self.break_if_open();
                if !tag.closing {
                    self.current.kind = Kind::Bullet;
                }
            }
            "td" | "th" if tag.closing => self.push_text("  "),
            "img" if !tag.closing => self.image(&tag),
            "emoji" => self.emoji(&tag),
            _ => {}
        }
    }

    /// `<pre>` and `<blockquote>`: a block that starts on its own line.
    fn block(&mut self, tag: &Tag<'_>) {
        self.break_if_open();
        if tag.name == "pre" {
            tag.step(&mut self.depth.pre);
        } else {
            tag.step(&mut self.depth.quote);
        }
        self.current.kind = self.line_kind();
    }

    /// An image says what it is, using its alt text when the alt text is a
    /// real description rather than a generic label.
    fn image(&mut self, tag: &Tag<'_>) {
        let alt = attr(tag.body, "alt").filter(|a| {
            let a = a.trim().to_ascii_lowercase();
            !a.is_empty() && !matches!(a.as_str(), "image" | "img" | "picture" | "photo")
        });
        let label = alt.map_or_else(|| "[image]".to_string(), |a| format!("[image: {a}]"));
        let marks = Marks {
            italic: true,
            ..self.marks()
        };
        self.push_seg(Seg {
            text: label,
            marks,
            href: None,
        });
    }

    /// Teams' `<emoji alt="🙂">🙂</emoji>`: show the alt, hide the body,
    /// which repeats it.
    fn emoji(&mut self, tag: &Tag<'_>) {
        if tag.closing {
            self.depth.hidden = self.depth.hidden.saturating_sub(1);
            return;
        }
        if let Some(alt) = attr(tag.body, "alt") {
            self.push_text(&alt);
        }
        if !tag.self_closing {
            self.depth.hidden += 1;
        }
    }
}

fn parse_html(html: &str) -> Vec<RichLine> {
    let mut builder = Builder::default();
    let mut text = String::new();
    let mut chars = html.chars();
    while let Some(ch) = chars.next() {
        if ch != '<' {
            text.push(ch);
            continue;
        }
        builder.push_text(&decode_entities(&std::mem::take(&mut text)));
        let mut tag = String::new();
        for c in chars.by_ref() {
            if c == '>' {
                break;
            }
            tag.push(c);
        }
        if !tag.starts_with('!') {
            builder.tag(tag.trim());
        }
    }
    builder.push_text(&decode_entities(&text));
    builder.break_if_open();
    builder.lines
}

/// A word: pieces that may change marks mid-word, and the marks of the
/// space before it.
struct Word {
    pieces: Vec<Seg>,
    space: Marks,
    width: usize,
}

/// Split a line into words, collapsing whitespace.
fn words(line: &RichLine) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut pending_space: Option<Marks> = None;
    let mut open = false;
    for seg in &line.segs {
        for ch in seg.text.chars() {
            if ch.is_whitespace() {
                if pending_space.is_none() {
                    pending_space = Some(seg.marks);
                }
                open = false;
                continue;
            }
            if !open {
                words.push(Word {
                    pieces: Vec::new(),
                    space: pending_space.take().unwrap_or_default(),
                    width: 0,
                });
                open = true;
            }
            if let Some(word) = words.last_mut() {
                push_merged(
                    &mut word.pieces,
                    Seg {
                        text: ch.to_string(),
                        marks: seg.marks,
                        href: seg.href.clone(),
                    },
                );
                word.width += ch.width().unwrap_or(0);
            }
        }
    }
    words
}

/// Wrap one line to `width` cells. Text, quotes and bullets wrap on words
/// with whitespace collapsed; code keeps its spacing and wraps by
/// character. Every row is at most `width` cells wide.
pub fn wrap(line: &RichLine, width: usize) -> Vec<Vec<Seg>> {
    let width = width.max(1);
    if line.kind == Kind::Code {
        return wrap_chars(&line.segs, width);
    }

    let mut rows: Vec<Vec<Seg>> = Vec::new();
    let mut row: Vec<Seg> = Vec::new();
    let mut used = 0;
    for word in words(line) {
        if used > 0 && used + 1 + word.width <= width {
            push_merged(
                &mut row,
                Seg {
                    text: " ".to_string(),
                    marks: word.space,
                    href: None,
                },
            );
            used += 1;
        } else if used > 0 {
            rows.push(std::mem::take(&mut row));
            used = 0;
        }
        if word.width <= width - used {
            used += word.width;
            for piece in word.pieces {
                push_merged(&mut row, piece);
            }
            continue;
        }
        // Wider than a whole line: break it by character.
        for piece in wrap_chars(&word.pieces, width) {
            if used > 0 {
                rows.push(std::mem::take(&mut row));
            }
            used = row_width(&piece);
            row = piece;
        }
    }
    rows.push(row);
    rows
}

/// Break segments into rows of at most `width` cells by character.
fn wrap_chars(segs: &[Seg], width: usize) -> Vec<Vec<Seg>> {
    let mut rows: Vec<Vec<Seg>> = Vec::new();
    let mut row: Vec<Seg> = Vec::new();
    let mut used = 0;
    for seg in segs {
        for ch in seg.text.chars() {
            let ch = if ch == '\t' { ' ' } else { ch };
            let w = ch.width().unwrap_or(0);
            if used > 0 && used + w > width {
                rows.push(std::mem::take(&mut row));
                used = 0;
            }
            push_merged(
                &mut row,
                Seg {
                    text: ch.to_string(),
                    marks: seg.marks,
                    href: seg.href.clone(),
                },
            );
            used += w;
        }
    }
    rows.push(row);
    rows
}

/// Append, joining onto the last segment when the styling matches.
fn push_merged(row: &mut Vec<Seg>, seg: Seg) {
    match row.last_mut() {
        Some(last) if last.marks == seg.marks && last.href == seg.href => {
            last.text.push_str(&seg.text);
        }
        _ => row.push(seg),
    }
}

/// The width of a wrapped row in cells.
pub fn row_width(row: &[Seg]) -> usize {
    row.iter().map(Seg::width).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(lines: &[RichLine]) -> Vec<String> {
        lines.iter().map(RichLine::text).collect()
    }

    fn rows_text(rows: &[Vec<Seg>]) -> Vec<String> {
        rows.iter()
            .map(|r| r.iter().map(|s| s.text.as_str()).collect())
            .collect()
    }

    fn marked(lines: &[RichLine], text: &str) -> Marks {
        lines
            .iter()
            .flat_map(|l| &l.segs)
            .find(|s| s.text.contains(text))
            .map(|s| s.marks)
            .unwrap_or_default()
    }

    #[test]
    fn paragraphs_and_breaks_become_lines() {
        let lines = parse("<p>one</p><p>two<br>three</p><p>&nbsp;</p>", true);
        assert_eq!(texts(&lines), ["one", "two", "three"]);
    }

    #[test]
    fn emphasis_is_kept_as_marks() {
        let lines = parse("<p>a <b>bold</b> and <i>slanted</i> <s>gone</s></p>", true);
        assert!(marked(&lines, "bold").bold);
        assert!(marked(&lines, "slanted").italic);
        assert!(marked(&lines, "gone").strike);
        assert!(!marked(&lines, "a ").bold);
    }

    #[test]
    fn mentions_and_links_are_marked() {
        let lines = parse(
            r#"<p>hey <at id="0">Ada Lovelace</at>, see <a href="https://example.com/x">this</a></p>"#,
            true,
        );
        assert!(marked(&lines, "Ada Lovelace").mention);
        let link = marked(&lines, "this");
        assert!(link.link && link.underline);
        assert_eq!(links(&lines), ["https://example.com/x"]);
    }

    #[test]
    fn bare_urls_become_links() {
        let lines = parse("go to https://example.com/a. now", false);
        assert_eq!(links(&lines), ["https://example.com/a"]);
        assert_eq!(texts(&lines), ["go to https://example.com/a. now"]);
    }

    #[test]
    fn emoji_tags_show_their_alt() {
        let lines = parse(
            r#"<p>nice <emoji id="smile" alt="🙂" title="Smile">🙂</emoji> work</p>"#,
            true,
        );
        assert_eq!(texts(&lines), ["nice 🙂 work"]);
    }

    #[test]
    fn code_blocks_keep_their_spacing() {
        let lines = parse("<pre><code>fn main() {\n    x();\n}</code></pre>", true);
        assert_eq!(texts(&lines), ["fn main() {", "    x();", "}"]);
        assert!(lines.iter().all(|l| l.kind == Kind::Code));
    }

    #[test]
    fn quotes_and_lists_are_kinds() {
        let lines = parse(
            "<blockquote>quoted</blockquote><ul><li>one</li><li>two</li></ul>",
            true,
        );
        let kinds: Vec<Kind> = lines.iter().map(|l| l.kind).collect();
        assert_eq!(kinds, [Kind::Quote, Kind::Bullet, Kind::Bullet]);
    }

    #[test]
    fn images_say_what_they_are() {
        let cases = [
            (r#"<img src="x" alt="diagram">"#, "[image: diagram]"),
            (r#"<img src="x">"#, "[image]"),
            (r#"<img src="x" alt="image">"#, "[image]"),
        ];
        for (html, expected) in cases {
            assert_eq!(texts(&parse(html, true)), [expected]);
        }
    }

    #[test]
    fn hidden_tags_are_hidden() {
        let lines = parse(
            r#"<style>p{}</style><p>see<attachment id="a"></attachment></p>"#,
            true,
        );
        assert_eq!(texts(&lines), ["see"]);
    }

    #[test]
    fn wrapping_keeps_marks_across_rows() {
        let line = RichLine {
            kind: Kind::Text,
            segs: vec![
                Seg::plain("aa "),
                Seg {
                    text: "bbbb cccc".into(),
                    marks: Marks {
                        bold: true,
                        ..Marks::default()
                    },
                    href: None,
                },
            ],
        };
        let rows = wrap(&line, 7);
        assert_eq!(rows_text(&rows), ["aa bbbb", "cccc"]);
        assert!(
            rows.get(1)
                .and_then(|r| r.first())
                .is_some_and(|s| s.marks.bold)
        );
    }

    #[test]
    fn a_word_wider_than_the_line_is_split() {
        let rows = wrap(&RichLine::plain("ab abcdefgh cd"), 3);
        assert_eq!(rows_text(&rows), ["ab", "abc", "def", "gh", "cd"]);
        assert!(rows.iter().all(|r| row_width(r) <= 3));
    }

    #[test]
    fn code_wraps_by_character_and_keeps_spaces() {
        let line = RichLine {
            kind: Kind::Code,
            segs: vec![Seg::plain("a   b")],
        };
        assert_eq!(rows_text(&wrap(&line, 3)), ["a  ", " b"]);
    }

    #[test]
    fn attributes_are_read_with_either_quote() {
        assert_eq!(attr(r#"a href="x y""#, "href").as_deref(), Some("x y"));
        assert_eq!(attr("a href='z'", "href").as_deref(), Some("z"));
        assert_eq!(attr("a href=bare next", "href").as_deref(), Some("bare"));
        assert_eq!(
            attr("img data-alt='no' alt='yes'", "alt").as_deref(),
            Some("yes")
        );
        assert_eq!(attr("img", "alt"), None);
    }

    #[test]
    fn malformed_input_never_panics() {
        for input in [
            "<",
            "&",
            "&#xZZ;",
            "<a href=",
            "<<>>",
            "&#99999999999;",
            "<p",
            "é&é",
        ] {
            let lines = parse(input, true);
            for line in &lines {
                let _ = wrap(line, 1);
            }
        }
    }
}
