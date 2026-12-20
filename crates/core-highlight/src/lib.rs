#![forbid(unsafe_code)]

//! `core-highlight` — keyword highlighting engine with regex support.
//!
//! Applies ANSI true-color sequences around pattern matches in the terminal
//! byte stream. Rules are ordered by `sort_order`; the first matching rule wins
//! for any given text position (overlapping rules are ignored after the first).

pub mod error;
mod term;

pub use term::TermState;

use regex::{Regex, RegexBuilder};

/// Upper bound on a user-supplied pattern's source length. Anything longer is
/// rejected at compile time — guards against pathological patterns being fed
/// into the per-line, per-rule hot path.
const MAX_PATTERN_LEN: usize = 1024;

/// Compile-time memory ceiling for a single compiled rule (1 MiB). The `regex`
/// crate already guarantees linear-time matching (no catastrophic
/// backtracking), so this only bounds compilation memory for adversarial
/// patterns.
const REGEX_SIZE_LIMIT: usize = 1 << 20;

// ---------------------------------------------------------------------------
// Public types
// ---------------------------------------------------------------------------

/// A highlight rule as stored in the database.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HighlightRule {
    pub id: i64,
    pub name: String,
    pub pattern: String,
    pub is_regex: bool,
    pub fg_color: Option<String>, // "#RRGGBB" or None
    pub bg_color: Option<String>,
    pub bold: bool,
    pub underline: bool,
    pub enabled: bool,
    pub sort_order: i32,
}

// ---------------------------------------------------------------------------
// Compiling a pattern
// ---------------------------------------------------------------------------

/// Compile a rule's pattern exactly as the highlighter will: plain text is
/// escaped, a regular expression goes to the `regex` crate with the size
/// limits. The error is a message for the user.
pub fn compile(pattern: &str, is_regex: bool) -> Result<Regex, String> {
    if pattern.is_empty() {
        return Err("the pattern is empty".into());
    }
    if pattern.len() > MAX_PATTERN_LEN {
        return Err(format!(
            "the pattern is longer than {MAX_PATTERN_LEN} characters"
        ));
    }
    let source = if is_regex {
        pattern.to_string()
    } else {
        regex::escape(pattern)
    };
    RegexBuilder::new(&source)
        .size_limit(REGEX_SIZE_LIMIT)
        .dfa_size_limit(REGEX_SIZE_LIMIT)
        .build()
        .map_err(|e| {
            // A syntax error is several lines (the pattern, a caret, then
            // "error: <what>"); the form shows one line.
            let text = e.to_string();
            let last = text.lines().last().unwrap_or(&text).trim();
            last.strip_prefix("error: ").unwrap_or(last).to_string()
        })
}

/// Where `pattern` matches in `sample`, as `(start, end)` pairs counted in
/// UTF-16 code units — what a JavaScript string slices by. Empty matches are
/// left out. Used by the rule form's preview, so it shows what the terminal
/// will colour.
pub fn match_ranges(
    pattern: &str,
    is_regex: bool,
    sample: &str,
) -> Result<Vec<(usize, usize)>, String> {
    let regex = compile(pattern, is_regex)?;
    let utf16 = |byte: usize| sample[..byte].encode_utf16().count();
    Ok(regex
        .find_iter(sample)
        .filter(|m| !m.is_empty())
        .map(|m| (utf16(m.start()), utf16(m.end())))
        .collect())
}

// ---------------------------------------------------------------------------
// Highlighter
// ---------------------------------------------------------------------------

struct CompiledRule {
    rule: HighlightRule,
    regex: Regex,
}

pub struct Highlighter {
    rules: Vec<CompiledRule>,
}

impl Highlighter {
    /// Build a highlighter from a list of rules (typically loaded from the DB).
    /// Invalid regex patterns are silently skipped.
    pub fn new(rules: Vec<HighlightRule>) -> Self {
        let mut compiled: Vec<CompiledRule> = rules
            .into_iter()
            .filter(|r| r.enabled)
            .filter_map(|r| {
                compile(&r.pattern, r.is_regex)
                    .ok()
                    .map(|regex| CompiledRule { rule: r, regex })
            })
            .collect();
        compiled.sort_by_key(|c| c.rule.sort_order);
        Self { rules: compiled }
    }

    /// Apply highlighting to one chunk on its own, as if it were the start of
    /// a session's output. Sessions use [`Highlighter::apply_stream`].
    pub fn apply(&self, input: &[u8]) -> Vec<u8> {
        self.apply_stream(input, &mut TermState::default())
    }

    /// Apply highlighting to the next chunk of a session's output.
    ///
    /// Rules match the text alone: escape sequences already in the input
    /// (colours, cursor moves, erases, window titles…) are set aside first.
    /// The output is the input with only colour codes added around the
    /// matches: every other byte reaches xterm.js unchanged and in order, so
    /// a shell's redraw (a command recalled from history, a prompt) is never
    /// broken by a match next to or inside it.
    ///
    /// `term` follows the program's escape sequences from one chunk to the
    /// next. After a match, the colours and attributes the program had set
    /// (a background, bold, reverse video, an underline) are set again, so
    /// the rest of the line looks as the program drew it. While a full-screen
    /// program has the alternate screen (vim, less, htop, tmux), nothing is
    /// coloured: its screen is drawn as it sent it.
    pub fn apply_stream(&self, input: &[u8], term: &mut TermState) -> Vec<u8> {
        let text = String::from_utf8_lossy(input);
        let (clean, map, escapes) = strip_ansi_mapped(&text);
        let mut followed = 0usize; // escapes already passed to `term`
        let mut follow_until = |term: &mut TermState, offset: usize| {
            while let Some(&(s, e)) = escapes.get(followed) {
                if s >= offset {
                    break;
                }
                term.follow(text.get(s..e).unwrap_or(""));
                followed += 1;
            }
        };
        if self.rules.is_empty() {
            follow_until(term, text.len());
            return input.to_vec();
        }

        // Match line by line, so `^` is the start of a line and no match
        // runs on into the next one. Non-overlapping, sorted by start: the
        // first rule in sort_order wins where ranges overlap.
        let mut spans: Vec<(usize, usize, &CompiledRule)> = vec![];
        let mut line_start = 0usize;
        for line in clean.split_inclusive('\n') {
            let first = spans.len();
            for cr in &self.rules {
                for m in cr.regex.find_iter(line) {
                    let (s, e) = (line_start + m.start(), line_start + m.end());
                    let overlaps = spans[first..].iter().any(|(ms, me, _)| s < *me && e > *ms);
                    if !m.is_empty() && !overlaps {
                        spans.push((s, e, cr));
                    }
                }
            }
            spans[first..].sort_by_key(|(s, _, _)| *s);
            line_start += line.len();
        }

        // Copy the input, opening the rule's colour before each match and
        // after it resetting and setting the program's attributes again. An
        // escape sequence inside a match (the shell underlining part of a
        // path, a cursor move) is copied too, and the colour opened again
        // after it, in case it changed the colour. All slices use `.get(..)`:
        // offsets come from `map`, and a mistake there must never panic in
        // the output path.
        let mut out = String::with_capacity(text.len() + spans.len() * 32);
        let mut copied = 0usize; // bytes of `text` already in `out`
        for (start, end, cr) in spans {
            follow_until(term, map[start]);
            if term.alt_screen() {
                continue;
            }
            let open = build_open_code(&cr.rule);
            out.push_str(text.get(copied..map[start]).unwrap_or(""));
            out.push_str(&open);
            let mut run = map[start];
            for i in start..end - 1 {
                // A gap in the map between two text bytes is an escape
                // sequence. (Bytes of one character are always contiguous.)
                if map[i + 1] != map[i] + 1 {
                    out.push_str(text.get(run..map[i + 1]).unwrap_or(""));
                    out.push_str(&open);
                    run = map[i + 1];
                }
            }
            copied = map[end - 1] + 1;
            out.push_str(text.get(run..copied).unwrap_or(""));
            follow_until(term, copied);
            out.push_str("\x1b[0m");
            out.push_str(&term.sgr_sequence());
        }
        follow_until(term, text.len());
        out.push_str(text.get(copied..).unwrap_or(""));
        out.into_bytes()
    }
}

impl TermState {
    /// Follow a chunk of output that is shown without colouring: its escape
    /// sequences still change the program's attributes and screen.
    pub fn follow_output(&mut self, input: &[u8]) {
        let text = String::from_utf8_lossy(input);
        let (_, _, escapes) = strip_ansi_mapped(&text);
        for (s, e) in escapes {
            self.follow(text.get(s..e).unwrap_or(""));
        }
    }
}

// ---------------------------------------------------------------------------
// ANSI helpers
// ---------------------------------------------------------------------------

/// Set aside the escape sequences of `s`, returning its text together with a
/// map back into `s` and where each escape sequence is.
///
/// Recognised as escape sequences (ECMA-48, as xterm.js reads them):
/// - CSI `ESC [` … up to a final byte 0x40–0x7E (colours, cursor moves,
///   erases);
/// - OSC `ESC ]` … up to BEL or ST (`ESC \`): window titles, hyperlinks;
/// - DCS, SOS, PM and APC (`ESC P`, `ESC X`, `ESC ^`, `ESC _`) up to ST;
/// - `ESC` + intermediate bytes 0x20–0x2F + one final byte (`ESC ( B`);
/// - any other `ESC` + one character.
///
/// A sequence cut off at the end of `s` runs to the end. Control characters
/// such as CR, BS or BEL are one byte each and stay in the text.
///
/// `map` has `clean.len() + 1` entries: `map[i]` is the offset in `s` of the
/// i-th byte of `clean` (text is copied byte for byte, so the bytes of one
/// character map to consecutive offsets), and `map[clean.len()]` is
/// `s.len()`. `escapes` holds the `(start, end)` byte range of each escape
/// sequence in `s`, in order.
fn strip_ansi_mapped(s: &str) -> (String, Vec<usize>, Vec<(usize, usize)>) {
    let mut out = String::with_capacity(s.len());
    let mut map: Vec<usize> = Vec::with_capacity(s.len() + 1);
    let mut escapes: Vec<(usize, usize)> = vec![];
    let mut iter = s.char_indices().peekable();
    while let Some((off, c)) = iter.next() {
        if c != '\x1b' {
            map.extend(off..off + c.len_utf8());
            out.push(c);
            continue;
        }
        match iter.next() {
            None => {}
            // CSI: parameters and intermediates, then the final byte.
            Some((_, '[')) => {
                for (_, ch) in iter.by_ref() {
                    if ('\x40'..='\x7e').contains(&ch) {
                        break;
                    }
                }
            }
            // A string: OSC ends at BEL or ST, the others at ST only.
            Some((_, kind @ (']' | 'P' | 'X' | '^' | '_'))) => {
                while let Some((_, ch)) = iter.next() {
                    if ch == '\x07' && kind == ']' {
                        break;
                    }
                    if ch == '\u{9c}' {
                        break;
                    }
                    if ch == '\x1b' && matches!(iter.peek(), Some((_, '\\'))) {
                        iter.next();
                        break;
                    }
                }
            }
            // Intermediate bytes, then one final byte.
            Some((_, ' '..='/')) => {
                while matches!(iter.peek(), Some((_, ' '..='/'))) {
                    iter.next();
                }
                iter.next();
            }
            // Any other two-character sequence.
            Some(_) => {}
        }
        let end = iter.peek().map_or(s.len(), |&(next, _)| next);
        escapes.push((off, end));
    }
    map.push(s.len());
    (out, map, escapes)
}

/// Build the ANSI SGR open sequence for a rule's style.
fn build_open_code(rule: &HighlightRule) -> String {
    let mut params: Vec<String> = vec![];
    if rule.bold {
        params.push("1".into());
    }
    if rule.underline {
        params.push("4".into());
    }
    if let Some(fg) = &rule.fg_color {
        if let Some((r, g, b)) = parse_hex_color(fg) {
            params.push(format!("38;2;{r};{g};{b}"));
        }
    }
    if let Some(bg) = &rule.bg_color {
        if let Some((r, g, b)) = parse_hex_color(bg) {
            params.push(format!("48;2;{r};{g};{b}"));
        }
    }
    if params.is_empty() {
        return String::new();
    }
    format!("\x1b[{}m", params.join(";"))
}

fn parse_hex_color(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some((r, g, b))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(pattern: &str, fg: &str, id: i64) -> HighlightRule {
        HighlightRule {
            id,
            name: pattern.to_string(),
            pattern: pattern.to_string(),
            is_regex: true,
            fg_color: Some(fg.to_string()),
            bg_color: None,
            bold: false,
            underline: false,
            enabled: true,
            sort_order: id as i32,
        }
    }

    #[test]
    fn highlights_simple_match() {
        let h = Highlighter::new(vec![rule("error", "#ef4444", 1)]);
        let out = String::from_utf8(h.apply(b"this is an error here")).unwrap();
        assert!(out.contains("\x1b[38;2;239;68;68merror\x1b[0m"));
    }

    #[test]
    fn passthrough_when_no_rules() {
        let h = Highlighter::new(vec![]);
        let input = b"plain text";
        assert_eq!(h.apply(input), input);
    }

    #[test]
    fn strips_existing_ansi_before_matching() {
        let h = Highlighter::new(vec![rule("down", "#ef4444", 1)]);
        let out = String::from_utf8(h.apply(b"interface is \x1b[32mdown\x1b[0m")).unwrap();
        assert!(out.contains("down"));
    }

    #[test]
    fn preserves_server_ansi_outside_matches() {
        // The server colours "OK" green; our rule highlights "error". The green
        // run sits outside the match and must survive into the output.
        let h = Highlighter::new(vec![rule("error", "#ef4444", 1)]);
        let out = String::from_utf8(h.apply(b"status \x1b[32mOK\x1b[0m but error seen")).unwrap();
        assert!(
            out.contains("\x1b[32mOK\x1b[0m"),
            "server green lost: {out:?}"
        );
        assert!(out.contains("\x1b[38;2;239;68;68merror\x1b[0m"));
    }

    #[test]
    fn handles_multibyte_text_without_panicking() {
        // Accented / multibyte bytes around and inside matches must not break
        // byte-offset slicing.
        let h = Highlighter::new(vec![rule("café", "#ef4444", 1)]);
        let out = String::from_utf8(h.apply("añadir café ☕ aquí".as_bytes())).unwrap();
        assert!(out.contains("\x1b[38;2;239;68;68mcafé\x1b[0m"));
        assert!(out.contains("añadir"));
        assert!(out.contains("☕"));
    }

    #[test]
    fn rejects_oversized_pattern() {
        let mut r = rule("x", "#ffffff", 1);
        r.pattern = "a".repeat(MAX_PATTERN_LEN + 1);
        let h = Highlighter::new(vec![r]);
        // Oversized pattern is dropped → input passes through untouched.
        assert_eq!(h.apply(b"aaa"), b"aaa");
    }
    #[test]
    fn compile_accepts_inline_flags_and_reports_errors() {
        assert!(compile(r"(?i)\b(?:ok|up)\b", true).is_ok());
        assert_eq!(compile("(unclosed", true).unwrap_err(), "unclosed group");
        // The same text is fine as plain text.
        assert!(compile("(unclosed", false).is_ok());
        assert!(compile("", false).is_err());
        assert!(compile(&"a".repeat(MAX_PATTERN_LEN + 1), false).is_err());
    }

    /// The built-in "Unix path" rule (migration 026), which matches the paths
    /// a shell echoes back, inside its own redraw sequences.
    const PATH_RULE: &str = r"(?:^|\s)~?/[\w.@+-]+(?:/[\w.@+-]+)*/?";
    const TEAL: &str = "\x1b[38;2;94;234;212m";

    /// `s` without its SGR (colour) sequences: what is left is every byte
    /// that moves the cursor, erases, sets a title or is text.
    fn without_sgr(s: &str) -> String {
        Regex::new(r"\x1b\[[0-9;]*m")
            .unwrap()
            .replace_all(s, "")
            .into_owned()
    }

    fn apply_str(h: &Highlighter, input: &str) -> String {
        String::from_utf8(h.apply(input.as_bytes())).unwrap()
    }

    /// zsh (oh-my-zsh) names the window after the command it runs:
    /// `ESC ] 2 ; <command> BEL`. A rule matching inside the title used to
    /// drop the `ESC ]`, and the title was printed as text ("2;ls -G -l …").
    #[test]
    fn keeps_a_window_title_whole() {
        let h = Highlighter::new(vec![rule(PATH_RULE, "#5eead4", 1)]);
        for title in [
            "\x1b]2;ls -G -l ~/Library/Mobile\\ Documents/x\x07",
            "\x1b]2;ls -G -l ~/Library/Mobile\\ Documents/x\x1b\\",
        ] {
            let input = format!("{title}total 0\r\n");
            let out = apply_str(&h, &input);
            assert!(out.starts_with(title), "title broken: {out:?}");
            assert_eq!(out, input, "a title is not text to colour");
        }
    }

    /// Whatever the rules colour, every cursor move, erase and title of the
    /// input reaches the terminal, in its place. Dropping one leaves the
    /// shell's redraw half done: the recalled command shows up twice.
    #[test]
    fn never_drops_or_moves_a_control_sequence() {
        let h = Highlighter::new(vec![
            rule(PATH_RULE, "#5eead4", 1),
            rule(r"(?i)\b(?:ok|permit(?:ted)?)\b", "#4ade80", 2),
        ]);
        for input in [
            // An erase right before the first match, a move and an erase
            // right after it.
            "\x1b[K ~/a/b\x1b[3D\x1b[K ok\r\n",
            // zsh recalling a command from history: back to the start of the
            // line, reprint, erase what is left of the longer one, move back.
            "\r\x1b[0m\x1b[27m\x1b[24m\x1b[J~ > ls -l /tmp/a\x1b[K\x1b[13D",
            "\x08\x08\x08ls -l ~/Library/Mobile\\ Documents\x1b[K\x1b[24D",
            // A path underlined by zsh-syntax-highlighting.
            "ls /usr/\x1b[4mlocal\x1b[24m/bin\x08\x08 permitted",
            // A charset switch (`tput sgr0`) before a match.
            "\x1b(B\x1b[m ok \x1b[0K\r\n",
        ] {
            let out = apply_str(&h, input);
            assert_eq!(without_sgr(&out), without_sgr(input), "for {input:?}");
        }
    }

    /// The shell's own escapes inside a match are kept, and the rule's colour
    /// is set again after each of them, so the match stays coloured.
    #[test]
    fn keeps_escapes_inside_a_match_and_colours_on_after_them() {
        let h = Highlighter::new(vec![rule(PATH_RULE, "#5eead4", 1)]);
        let out = apply_str(&h, "ls /usr/\x1b[4mlocal\x1b[24m/bin\r\n");
        assert_eq!(
            out,
            format!("ls{TEAL} /usr/\x1b[4m{TEAL}local\x1b[24m{TEAL}/bin\x1b[0m\r\n")
        );
    }

    /// A charset switch is three bytes (`ESC ( B`): its last byte is not text.
    /// Strings (DCS, APC…) run to their terminator and are never coloured.
    #[test]
    fn skips_charset_switches_and_strings() {
        let h = Highlighter::new(vec![rule(r"\berror\b", "#ef4444", 1)]);
        assert_eq!(
            apply_str(&h, "\x1b(Berror"),
            "\x1b(B\x1b[38;2;239;68;68merror\x1b[0m"
        );
        let dcs = "\x1bP1$r error\x1b\\ fine";
        assert_eq!(apply_str(&h, dcs), dcs);
        let apc = "\x1b_Gerror;more\x1b\\";
        assert_eq!(apply_str(&h, apc), apc);
    }

    /// A title cut off at the end of what has arrived so far goes through as
    /// it is: the rest of it comes in the next chunk.
    #[test]
    fn passes_an_unfinished_title_through() {
        let h = Highlighter::new(vec![rule(PATH_RULE, "#5eead4", 1)]);
        let input = "\x1b]0;vim ~/notes/today";
        assert_eq!(apply_str(&h, input), input);
    }

    /// A pattern that can match nothing ("x*") colours nothing.
    #[test]
    fn an_empty_match_changes_nothing() {
        let h = Highlighter::new(vec![rule("x*", "#ef4444", 1)]);
        assert_eq!(apply_str(&h, "abc\r\n"), "abc\r\n");
        assert_eq!(apply_str(&h, "axxb"), "a\x1b[38;2;239;68;68mxx\x1b[0mb");
    }

    const RED: &str = "\x1b[38;2;239;68;68m";

    /// A match used to end with a full reset, so the program's background,
    /// bold and reverse video stopped at the first coloured word. They are
    /// set again after it.
    #[test]
    fn keeps_the_programs_attributes_after_a_match() {
        let h = Highlighter::new(vec![rule(r"\berror\b", "#ef4444", 1)]);
        let out = apply_str(&h, "\x1b[1;37;44m status error ok \x1b[0m\r\n");
        assert_eq!(
            out,
            format!("\x1b[1;37;44m status {RED}error\x1b[0m\x1b[1;37;44m ok \x1b[0m\r\n")
        );
        // A program that set nothing gets the plain reset it always got.
        assert_eq!(
            apply_str(&h, "an error here"),
            format!("an {RED}error\x1b[0m here")
        );
    }

    /// What the program set in one chunk still holds in the next.
    #[test]
    fn follows_the_attributes_from_one_chunk_to_the_next() {
        let h = Highlighter::new(vec![rule(r"\berror\b", "#ef4444", 1)]);
        let mut term = TermState::default();
        let mut feed =
            |s: &str| String::from_utf8(h.apply_stream(s.as_bytes(), &mut term)).unwrap();
        assert_eq!(feed("\x1b[7m reverse\r\n"), "\x1b[7m reverse\r\n");
        assert_eq!(
            feed("an error\x1b[27m and error\r\n"),
            format!("an {RED}error\x1b[0m\x1b[7m\x1b[27m and {RED}error\x1b[0m\r\n")
        );
    }

    /// An underline the shell set inside a match (zsh-syntax-highlighting
    /// underlines an existing path) goes on after the match.
    #[test]
    fn keeps_an_underline_that_runs_past_the_match() {
        let h = Highlighter::new(vec![rule(PATH_RULE, "#5eead4", 1)]);
        let out = apply_str(&h, "ls \x1b[4m~/Library/Mobile\\ Documents\x1b[24m\r\n");
        assert_eq!(
            out,
            format!("ls{TEAL} \x1b[4m{TEAL}~/Library/Mobile\x1b[0m\x1b[4m\\ Documents\x1b[24m\r\n")
        );
    }

    /// Full-screen programs (vim, less, htop, tmux) draw on the alternate
    /// screen; nothing there is coloured, in this chunk or the next ones.
    #[test]
    fn leaves_full_screen_programs_alone() {
        let h = Highlighter::new(vec![rule(r"\berror\b", "#ef4444", 1)]);
        let mut term = TermState::default();
        let mut feed =
            |s: &str| String::from_utf8(h.apply_stream(s.as_bytes(), &mut term)).unwrap();
        let screen = "\x1b[?1049h\x1b[H\x1b[2J error \x1b[7m error \x1b[27m";
        assert_eq!(feed(screen), screen);
        assert_eq!(feed("\x1b[5;1H error\r\n"), "\x1b[5;1H error\r\n");
        // Back on the normal screen, in the same chunk.
        assert_eq!(
            feed("error\x1b[?1049l error\r\n"),
            format!("error\x1b[?1049l {RED}error\x1b[0m\r\n")
        );
    }

    /// Output shown without colour still moves the state on.
    #[test]
    fn follow_output_keeps_the_state() {
        let h = Highlighter::new(vec![rule(r"\berror\b", "#ef4444", 1)]);
        let mut term = TermState::default();
        term.follow_output(b"\x1b[44m~ > typed");
        let out = String::from_utf8(h.apply_stream(b" an error\r\n", &mut term)).unwrap();
        assert_eq!(out, format!(" an {RED}error\x1b[0m\x1b[44m\r\n"));
        term.follow_output(b"\x1b[?1049h");
        assert!(term.alt_screen());
    }

    #[test]
    fn match_ranges_counts_utf16_units() {
        // "ñ" is 2 bytes but 1 UTF-16 unit; "😀" is 4 bytes and 2 units.
        let r = match_ranges("(?i)disable", true, "ñ😀 Disable, disable").unwrap();
        assert_eq!(r, vec![(4, 11), (13, 20)]);
        // Plain text is literal.
        assert_eq!(match_ranges("a.c", false, "abc a.c").unwrap(), vec![(4, 7)]);
        // An empty match is not a match.
        assert!(match_ranges("x*", true, "abc").unwrap().is_empty());
    }
}
