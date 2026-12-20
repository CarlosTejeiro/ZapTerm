//! What the terminal looks like to the program writing to it, as far as the
//! highlighter needs to know: the text attributes the program last set
//! (colours, bold, reverse…) and whether a full-screen program (vim, less,
//! htop, tmux) has switched to the alternate screen.
//!
//! The highlighter follows the program's escape sequences with this, so that
//! after colouring a match it can put back exactly what the program had set,
//! and leave full-screen programs alone.

/// The state of one session's output stream. Keep one per session and pass
/// it to every [`crate::Highlighter::apply_stream`] call, in order: the
/// attributes a program sets in one chunk still apply in the next.
#[derive(Debug, Clone, Default)]
pub struct TermState {
    sgr: Sgr,
    /// Attributes saved with the cursor (`ESC 7`, `CSI s`, mode 1048/1049).
    saved: Option<Sgr>,
    /// On the alternate screen (modes 47, 1047, 1049).
    alt_screen: bool,
}

/// The SGR attributes in effect, each kept as the parameters that set it.
#[derive(Debug, Clone, Default, PartialEq)]
struct Sgr {
    bold: bool,
    dim: bool,
    italic: bool,
    underline: Option<String>,
    blink: Option<String>,
    inverse: bool,
    hidden: bool,
    strike: bool,
    overline: bool,
    fg: Option<String>,
    bg: Option<String>,
    underline_colour: Option<String>,
}

impl TermState {
    /// True while a full-screen program has the alternate screen.
    pub fn alt_screen(&self) -> bool {
        self.alt_screen
    }

    /// The sequence that sets the program's current attributes again after
    /// a reset (`ESC [ 0 m`). Empty when it set none.
    pub fn sgr_sequence(&self) -> String {
        let s = &self.sgr;
        let mut params: Vec<&str> = vec![];
        for (on, p) in [(s.bold, "1"), (s.dim, "2"), (s.italic, "3")] {
            if on {
                params.push(p);
            }
        }
        params.extend(s.underline.as_deref());
        params.extend(s.blink.as_deref());
        for (on, p) in [
            (s.inverse, "7"),
            (s.hidden, "8"),
            (s.strike, "9"),
            (s.overline, "53"),
        ] {
            if on {
                params.push(p);
            }
        }
        params.extend(s.fg.as_deref());
        params.extend(s.bg.as_deref());
        params.extend(s.underline_colour.as_deref());
        if params.is_empty() {
            String::new()
        } else {
            format!("\x1b[{}m", params.join(";"))
        }
    }

    /// Follow one complete escape sequence (starting with `ESC`) the program
    /// wrote. Sequences that change neither the attributes nor the screen
    /// in use are ignored.
    pub fn follow(&mut self, seq: &str) {
        let Some(rest) = seq.strip_prefix('\x1b') else {
            return;
        };
        match rest {
            "7" => self.save(),
            "8" => self.restore(),
            // RIS: full reset.
            "c" => *self = TermState::default(),
            _ => {
                if let Some(body) = rest.strip_prefix('[') {
                    self.follow_csi(body);
                }
            }
        }
    }

    fn follow_csi(&mut self, body: &str) {
        let Some(last) = body.chars().last() else {
            return;
        };
        if !('\x40'..='\x7e').contains(&last) {
            return; // cut off: the rest never arrived
        }
        let head = &body[..body.len() - last.len_utf8()];
        // Intermediate bytes (0x20–0x2F) sit just before the final byte.
        let params_end = head
            .find(|c: char| (' '..='/').contains(&c))
            .unwrap_or(head.len());
        let (params, intermediates) = head.split_at(params_end);
        match (last, intermediates, params.strip_prefix('?')) {
            ('m', "", None) if !params.starts_with(['<', '=', '>']) => self.sgr.apply(params),
            // DECSET / DECRST.
            ('h' | 'l', "", Some(modes)) => {
                for mode in modes.split(';') {
                    self.set_mode(mode, last == 'h');
                }
            }
            ('s', "", None) if params.is_empty() => self.save(),
            ('u', "", None) if params.is_empty() => self.restore(),
            // DECSTR: soft reset.
            ('p', "!", None) => self.sgr = Sgr::default(),
            _ => {}
        }
    }

    fn set_mode(&mut self, mode: &str, on: bool) {
        match mode {
            "47" | "1047" => self.alt_screen = on,
            "1048" if on => self.save(),
            "1048" => self.restore(),
            "1049" if on => {
                self.save();
                self.alt_screen = true;
            }
            "1049" => {
                self.alt_screen = false;
                self.restore();
            }
            _ => {}
        }
    }

    fn save(&mut self) {
        self.saved = Some(self.sgr.clone());
    }

    fn restore(&mut self) {
        self.sgr = self.saved.clone().unwrap_or_default();
    }
}

impl Sgr {
    /// Apply the parameters of one `CSI … m`.
    fn apply(&mut self, params: &str) {
        let list: Vec<&str> = params.split(';').collect();
        let mut i = 0;
        while i < list.len() {
            let p = list[i];
            i += 1;
            // Sub-parameters (`4:3`, `38:2::255:0:0`) come as one parameter.
            if let Some((first, sub)) = p.split_once(':') {
                match first {
                    "4" if sub == "0" => self.underline = None,
                    "4" => self.underline = Some(p.to_string()),
                    "38" => self.fg = Some(p.to_string()),
                    "48" => self.bg = Some(p.to_string()),
                    "58" => self.underline_colour = Some(p.to_string()),
                    _ => {}
                }
                continue;
            }
            let n: u32 = if p.is_empty() {
                0
            } else {
                match p.parse() {
                    Ok(n) => n,
                    Err(_) => continue,
                }
            };
            match n {
                0 => *self = Sgr::default(),
                1 => self.bold = true,
                2 => self.dim = true,
                3 => self.italic = true,
                4 | 21 => self.underline = Some(n.to_string()),
                5 | 6 => self.blink = Some(n.to_string()),
                7 => self.inverse = true,
                8 => self.hidden = true,
                9 => self.strike = true,
                22 => {
                    self.bold = false;
                    self.dim = false;
                }
                23 => self.italic = false,
                24 => self.underline = None,
                25 => self.blink = None,
                27 => self.inverse = false,
                28 => self.hidden = false,
                29 => self.strike = false,
                30..=37 | 90..=97 => self.fg = Some(n.to_string()),
                39 => self.fg = None,
                40..=47 | 100..=107 => self.bg = Some(n.to_string()),
                49 => self.bg = None,
                53 => self.overline = true,
                55 => self.overline = false,
                59 => self.underline_colour = None,
                38 | 48 | 58 => {
                    // `5;N` (256 colours) or `2;R;G;B` (true colour).
                    let take = match list.get(i).copied() {
                        Some("5") => 2,
                        Some("2") => 4,
                        _ => continue,
                    };
                    if i + take > list.len() {
                        i = list.len();
                        continue;
                    }
                    let colour = format!("{n};{}", list[i..i + take].join(";"));
                    i += take;
                    match n {
                        38 => self.fg = Some(colour),
                        48 => self.bg = Some(colour),
                        _ => self.underline_colour = Some(colour),
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(seqs: &[&str]) -> TermState {
        let mut t = TermState::default();
        for s in seqs {
            t.follow(s);
        }
        t
    }

    #[test]
    fn follows_colours_and_attributes() {
        let t = after(&["\x1b[1;37;44m"]);
        assert_eq!(t.sgr_sequence(), "\x1b[1;37;44m");
        let t = after(&["\x1b[38;5;208m", "\x1b[48;2;1;2;3m", "\x1b[7m"]);
        assert_eq!(t.sgr_sequence(), "\x1b[7;38;5;208;48;2;1;2;3m");
        let t = after(&["\x1b[4:3m", "\x1b[38:2::10:20:30m"]);
        assert_eq!(t.sgr_sequence(), "\x1b[4:3;38:2::10:20:30m");
    }

    #[test]
    fn follows_resets() {
        assert_eq!(after(&["\x1b[1;31m", "\x1b[m"]).sgr_sequence(), "");
        assert_eq!(after(&["\x1b[1;31m", "\x1b[0m"]).sgr_sequence(), "");
        assert_eq!(
            after(&["\x1b[1;2;31;44m", "\x1b[22;39m"]).sgr_sequence(),
            "\x1b[44m"
        );
        assert_eq!(after(&["\x1b[4m", "\x1b[4:0m"]).sgr_sequence(), "");
        assert_eq!(after(&["\x1b[7m", "\x1b[!p"]).sgr_sequence(), "");
        assert_eq!(after(&["\x1b[7m", "\x1bc"]).sgr_sequence(), "");
    }

    #[test]
    fn ignores_what_is_not_sgr() {
        // xterm's modifyOtherKeys, a cursor move, a title.
        let t = after(&["\x1b[>4;1m", "\x1b[12;3H", "\x1b]0;x\x07", "\x1b[38;5m"]);
        assert_eq!(t.sgr_sequence(), "");
        assert!(!t.alt_screen());
    }

    #[test]
    fn follows_the_alternate_screen() {
        let mut t = after(&["\x1b[32m", "\x1b[?1049h"]);
        assert!(t.alt_screen());
        t.follow("\x1b[7m");
        t.follow("\x1b[?1049l");
        assert!(!t.alt_screen());
        // 1049 saved the attributes on the way in and restores them.
        assert_eq!(t.sgr_sequence(), "\x1b[32m");
        assert!(after(&["\x1b[?1;47h"]).alt_screen());
        assert!(!after(&["\x1b[?1047h", "\x1b[?1047l"]).alt_screen());
    }

    #[test]
    fn saves_and_restores_with_the_cursor() {
        let t = after(&["\x1b[31m", "\x1b7", "\x1b[44m", "\x1b8"]);
        assert_eq!(t.sgr_sequence(), "\x1b[31m");
        let t = after(&["\x1b[31m", "\x1b[s", "\x1b[0m", "\x1b[u"]);
        assert_eq!(t.sgr_sequence(), "\x1b[31m");
    }
}
