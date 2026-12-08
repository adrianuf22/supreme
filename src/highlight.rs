//! Syntax highlighting with syntect (Sublime Text's grammar format) and the
//! extra grammars from two-face (bat's set): 194 languages.
//!
//! - [`Syntaxes`] holds the grammars and the theme, and picks a language for a
//!   buffer from its file name or its first line.
//! - [`Cache`] keeps each line's parser state and coloured spans, so an edit
//!   re-highlights from the changed line down and stops as soon as a line
//!   starts in the same state as before (how Sublime stays fast). Work beyond a
//!   time budget continues on the next frame.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::str::FromStr;
use std::time::{Duration, Instant};

use eframe::egui::{text::LayoutJob, Color32, FontId, Stroke, TextFormat};
use syntect::highlighting::{
    Color, FontStyle, HighlightIterator, HighlightState, Highlighter, ScopeSelectors, Style,
    StyleModifier, Theme, ThemeItem, ThemeSettings,
};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet};

pub const PLAIN_TEXT: &str = "Plain Text";
/// Above this size a buffer is shown without colours.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;

/// How a buffer's language was chosen; shown in the status bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    FileName,
    FirstLine,
    /// Nothing matched: Plain Text.
    Nothing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Language {
    pub name: String,
    pub source: Source,
}

impl Language {
    pub fn plain() -> Self {
        Self { name: PLAIN_TEXT.into(), source: Source::Nothing }
    }

    pub fn is_plain(&self) -> bool {
        self.name == PLAIN_TEXT
    }

    /// Status bar text, e.g. "PHP · file name".
    pub fn label(&self) -> String {
        match self.source {
            Source::FileName => format!("{} · file name", self.name),
            Source::FirstLine => format!("{} · first line", self.name),
            Source::Nothing => self.name.clone(),
        }
    }
}

pub struct Syntaxes {
    pub set: SyntaxSet,
    pub theme: Theme,
}

impl Syntaxes {
    pub fn load() -> Self {
        Self { set: two_face::syntax::extra_newlines(), theme: supreme_night() }
    }

    /// Picks a language: by file name or extension, then by the first line.
    pub fn detect(&self, path: Option<&Path>, text: &str) -> Language {
        if let Some(s) = path.and_then(|p| self.by_path(p)) {
            return Language { name: s.name.clone(), source: Source::FileName };
        }
        if let Some(s) = self.by_first_line(text) {
            return Language { name: s.name.clone(), source: Source::FirstLine };
        }
        Language::plain()
    }

    /// Whole file name first (`Makefile`, `Dockerfile`), then each dotted
    /// suffix from the longest (`x.blade.php`: `blade.php`, then `php`).
    pub fn by_path(&self, path: &Path) -> Option<&SyntaxReference> {
        let name = path.file_name()?.to_str()?;
        let mut rest = name;
        loop {
            if !rest.is_empty() {
                if let Some(s) = self.set.find_syntax_by_extension(rest) {
                    return Some(s);
                }
            }
            match rest.find('.') {
                Some(i) => rest = &rest[i + 1..],
                None => return None,
            }
        }
    }

    pub fn by_first_line(&self, text: &str) -> Option<&SyntaxReference> {
        let first = text.lines().next()?;
        if first.trim().is_empty() {
            return None;
        }
        self.set.find_syntax_by_first_line(first)
    }

    pub fn foreground(&self) -> Color32 {
        self.theme.settings.foreground.map(to_color32).unwrap_or(Color32::LIGHT_GRAY)
    }
}

#[derive(Clone, PartialEq, Eq)]
struct State {
    parse: ParseState,
    highlight: HighlightState,
}

struct Line {
    hash: u64,
    /// Parser state at the start of the line.
    start: State,
    /// Coloured runs covering the line, as (style, byte length).
    spans: Vec<(Style, usize)>,
}

/// Highlighting of one buffer, kept between frames.
#[derive(Default)]
pub struct Cache {
    syntax: String,
    lines: Vec<Line>,
    /// `lines[..valid]` match the text last seen and are correct.
    valid: usize,
}

impl Cache {
    /// Brings the cache up to date with `text`, spending at most `budget`.
    /// Returns false if lines are left for the next call.
    pub fn update(&mut self, syntaxes: &Syntaxes, syntax: &str, text: &str, budget: Duration) -> bool {
        let Some(syntax_ref) = syntaxes.set.find_syntax_by_name(syntax) else {
            *self = Self::default();
            return true;
        };
        if self.syntax != syntax {
            *self = Self { syntax: syntax.to_owned(), ..Self::default() };
        }
        let new: Vec<&str> = text.split_inclusive('\n').collect();
        let hashes: Vec<u64> = new.iter().map(|l| hash(l)).collect();

        // Unchanged lines at the top (only trusted up to `valid`) and at the bottom.
        let old_len = self.lines.len();
        let mut top = 0;
        while top < self.valid.min(new.len()) && self.lines[top].hash == hashes[top] {
            top += 1;
        }
        let mut bottom = 0;
        while bottom < old_len - top
            && bottom < new.len() - top
            && self.lines[old_len - 1 - bottom].hash == hashes[new.len() - 1 - bottom]
        {
            bottom += 1;
        }
        // Lines from the old bottom whose old start state was correct, so they
        // can be reused once a recomputed line reaches the same state.
        let shift = new.len() as isize - old_len as isize;
        let old_valid = self.valid as isize;
        let trusted_bottom = |i: usize| (i as isize - shift) < old_valid;

        let tail = self.lines.split_off(old_len - bottom);
        self.lines.truncate(top);
        let middle = new.len() - top - bottom;
        self.lines.extend((0..middle).map(|k| Line {
            hash: hashes[top + k],
            start: State { parse: ParseState::new(syntax_ref), highlight: blank(syntaxes) },
            spans: Vec::new(),
        }));
        let reuse_from = self.lines.len();
        self.lines.extend(tail);
        let trusted: Vec<bool> = (0..new.len()).map(|i| i >= reuse_from && trusted_bottom(i)).collect();
        self.valid = top;

        let highlighter = Highlighter::new(&syntaxes.theme);
        let mut state = if top == 0 {
            State { parse: ParseState::new(syntax_ref), highlight: HighlightState::new(&highlighter, ScopeStack::new()) }
        } else {
            let prev = &self.lines[top - 1];
            let mut s = prev.start.clone();
            highlight_line(&mut s, new[top - 1], &syntaxes.set, &highlighter);
            s
        };

        let started = Instant::now();
        for i in top..new.len() {
            if trusted[i] && self.lines[i].start == state {
                self.valid = new.len();
                return true;
            }
            let start = state.clone();
            let spans = highlight_line(&mut state, new[i], &syntaxes.set, &highlighter);
            self.lines[i] = Line { hash: hashes[i], start, spans };
            self.valid = i + 1;
            if i % 32 == 31 && started.elapsed() > budget {
                return self.valid == new.len();
            }
        }
        true
    }

    /// The text as an egui layout: highlighted where the cache is valid for
    /// that line, plain `fg` elsewhere (until a later update catches up).
    pub fn layout(&self, text: &str, font: &FontId, fg: Color32) -> LayoutJob {
        let mut job = LayoutJob::default();
        job.wrap.max_width = f32::INFINITY;
        let plain = TextFormat::simple(font.clone(), fg);
        for (i, line) in text.split_inclusive('\n').enumerate() {
            match self.lines.get(i) {
                Some(cached) if cached.hash == hash(line) && !cached.spans.is_empty() => {
                    let mut at = 0;
                    for (style, len) in &cached.spans {
                        job.append(&line[at..at + len], 0.0, format(font, style));
                        at += len;
                    }
                }
                _ => job.append(line, 0.0, plain.clone()),
            }
        }
        job
    }
}

fn blank(syntaxes: &Syntaxes) -> HighlightState {
    HighlightState::new(&Highlighter::new(&syntaxes.theme), ScopeStack::new())
}

/// Parses one line from `state`, leaving `state` at the line's end.
fn highlight_line(state: &mut State, line: &str, set: &SyntaxSet, highlighter: &Highlighter) -> Vec<(Style, usize)> {
    let ops = state.parse.parse_line(line, set).unwrap_or_default();
    HighlightIterator::new(&mut state.highlight, &ops, line, highlighter)
        .map(|(style, piece)| (style, piece.len()))
        .filter(|(_, len)| *len > 0)
        .collect()
}

fn hash(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

fn to_color32(c: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

fn format(font: &FontId, style: &Style) -> TextFormat {
    let color = to_color32(style.foreground);
    let mut f = TextFormat::simple(font.clone(), color);
    f.italics = style.font_style.contains(FontStyle::ITALIC);
    if style.font_style.contains(FontStyle::UNDERLINE) {
        f.underline = Stroke::new(1.0, color);
    }
    f
}

/// The default theme, from the logo's colours: navy ground, bubble yellow
/// keywords, mint strings.
pub fn supreme_night() -> Theme {
    const FG: u32 = 0xdaddf0;
    const NAVY: u32 = 0x292a3d;
    const YELLOW: u32 = 0xffd27a;
    const MINT: u32 = 0x8ef0c8;
    const CORAL: u32 = 0xff8a8a;
    const PEACH: u32 = 0xffb38a;
    const BLUE: u32 = 0x9ecbff;
    const LILAC: u32 = 0xc3a6ff;
    const MUTED: u32 = 0x7d80a0;
    const OPERATOR: u32 = 0xb4b7d4;
    let plain = FontStyle::empty();
    let rules: &[(&str, u32, FontStyle)] = &[
        ("comment, punctuation.definition.comment", MUTED, FontStyle::ITALIC),
        ("string, string punctuation.definition.string, markup.raw, markup.inserted", MINT, plain),
        ("constant.character.escape, string.regexp", PEACH, plain),
        ("constant.numeric, constant.language, constant.character, support.constant", PEACH, plain),
        ("variable.language", PEACH, FontStyle::ITALIC),
        ("keyword, storage.modifier, storage.type.function, storage.type.class, storage.type.struct, storage.type.enum, storage.type.impl, storage.type.trait, storage.type.mod", YELLOW, plain),
        ("keyword.operator, punctuation.separator, punctuation.accessor", OPERATOR, plain),
        ("entity.name.function, support.function, variable.function, meta.function-call.identifier", BLUE, plain),
        ("entity.name.type, entity.name.class, entity.name.struct, entity.name.enum, entity.name.trait, support.type, support.class, storage.type, entity.other.inherited-class", LILAC, plain),
        ("entity.name.tag, markup.deleted", CORAL, plain),
        ("entity.other.attribute-name, support.type.property-name, meta.mapping.key string", PEACH, plain),
        ("markup.heading, markup.heading punctuation.definition.heading", YELLOW, plain),
        ("markup.italic", FG, FontStyle::ITALIC),
        ("markup.underline.link, string.other.link", BLUE, FontStyle::UNDERLINE),
        ("invalid", CORAL, FontStyle::UNDERLINE),
    ];
    let color = |hex: u32| Color { r: (hex >> 16) as u8, g: (hex >> 8) as u8, b: hex as u8, a: 0xff };
    Theme {
        name: Some("Supreme Night".into()),
        author: None,
        settings: ThemeSettings {
            foreground: Some(color(FG)),
            background: Some(color(NAVY)),
            caret: Some(color(YELLOW)),
            ..Default::default()
        },
        scopes: rules
            .iter()
            .map(|(selector, fg, font_style)| ThemeItem {
                scope: ScopeSelectors::from_str(selector).expect("valid built-in selector"),
                style: StyleModifier {
                    foreground: Some(color(*fg)),
                    background: None,
                    font_style: Some(*font_style),
                },
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn syntaxes() -> &'static Syntaxes {
        static S: OnceLock<Syntaxes> = OnceLock::new();
        S.get_or_init(Syntaxes::load)
    }

    const UNLIMITED: Duration = Duration::from_secs(3600);

    fn fresh(syntax: &str, text: &str) -> Vec<Vec<(Style, usize)>> {
        let mut c = Cache::default();
        assert!(c.update(syntaxes(), syntax, text, UNLIMITED));
        c.lines.into_iter().map(|l| l.spans).collect()
    }

    fn spans(c: &Cache) -> Vec<Vec<(Style, usize)>> {
        c.lines.iter().map(|l| l.spans.clone()).collect()
    }

    #[test]
    fn detects_by_file_name_and_first_line() {
        let s = syntaxes();
        let by = |p: &str, t: &str| s.detect(Some(&PathBuf::from(p)), t);
        assert_eq!(by("index.php", ""), Language { name: "PHP".into(), source: Source::FileName });
        assert_eq!(by("/x/app.TS", "").name, "TypeScript");
        assert_eq!(by("Dockerfile", "").name, "Dockerfile");
        assert_eq!(by("Cargo.toml", "").name, "TOML");
        assert_eq!(by("notes", "<?php echo 1;"), Language { name: "PHP".into(), source: Source::FirstLine });
        assert_eq!(s.detect(None, "#!/usr/bin/env node\nx()").name, "JavaScript");
        assert_eq!(s.detect(None, "#!/bin/bash\n").source, Source::FirstLine);
        assert_eq!(s.detect(None, "hello world"), Language::plain());
        assert_eq!(s.detect(None, ""), Language::plain());
        assert_eq!(by("weird.unknownext", "plain"), Language::plain());
    }

    #[test]
    fn colours_keywords_strings_and_comments_differently() {
        let lines = fresh("Rust", "// note\nfn main() { let s = \"hi\"; }\n");
        let colors: Vec<Color> = lines.iter().flatten().map(|(s, _)| s.foreground).collect();
        let distinct: std::collections::HashSet<(u8, u8, u8)> = colors.iter().map(|c| (c.r, c.g, c.b)).collect();
        assert!(distinct.len() >= 4, "{distinct:?}");
        // Spans cover each line exactly.
        assert_eq!(lines[0].iter().map(|s| s.1).sum::<usize>(), "// note\n".len());
    }

    /// After any edit, the incremental result must equal a fresh highlight.
    #[test]
    fn incremental_matches_fresh_after_edits() {
        let base = "fn a() {\n    let x = 1;\n}\n\nfn b() {\n    let y = \"two\";\n}\n// end\n";
        let edits: Vec<String> = vec![
            base.replace("let x = 1;", "let x = 10;"),             // edit in place
            base.replace("\n\n", "\n// added\n\n"),                // insert a line
            base.replace("fn b() {\n", ""),                        // delete a line
            format!("/*\n{base}"),                                 // open a comment: everything below changes
            base.to_owned(),                                       // and close it again (undo)
            format!("{base}fn c() {{}}\n"),                        // append at the end
            String::new(),                                         // clear
            base.to_owned(),                                       // paste back
        ];
        let mut c = Cache::default();
        assert!(c.update(syntaxes(), "Rust", base, UNLIMITED));
        for text in &edits {
            assert!(c.update(syntaxes(), "Rust", text, UNLIMITED));
            assert_eq!(spans(&c), fresh("Rust", text), "after edit to:\n{text}");
            assert_eq!(c.valid, text.split_inclusive('\n').count());
        }
    }

    #[test]
    fn a_small_budget_converges_over_several_calls() {
        let mut text = String::new();
        for i in 0..3000 {
            text.push_str(&format!("let v{i} = \"{i}\"; // n\n"));
        }
        let mut c = Cache::default();
        let mut calls = 0;
        while !c.update(syntaxes(), "Rust", &text, Duration::ZERO) {
            calls += 1;
            assert!(calls < 1000, "never finished");
        }
        assert!(calls > 1, "a zero budget should need several calls");
        assert_eq!(spans(&c), fresh("Rust", &text));
    }

    #[test]
    fn switching_syntax_starts_over() {
        let mut c = Cache::default();
        c.update(syntaxes(), "Rust", "let x = 1;\n", UNLIMITED);
        c.update(syntaxes(), "Python", "let x = 1;\n", UNLIMITED);
        assert_eq!(spans(&c), fresh("Python", "let x = 1;\n"));
        // Unknown names fall back to no highlighting.
        assert!(c.update(syntaxes(), "No Such Language", "x", UNLIMITED));
        assert!(c.lines.is_empty());
    }

    /// Timing on a 10,000-line file. Run with:
    /// cargo test --release -- --ignored --nocapture timing
    #[test]
    #[ignore]
    fn timing() {
        let unit = "/// Doc comment\npub fn item(x: u32) -> String {\n    let s = format!(\"{x}\");\n    s\n}\n\n";
        let text = unit.repeat(10_000 / 6);
        let mut c = Cache::default();
        let t = Instant::now();
        c.update(syntaxes(), "Rust", &text, UNLIMITED);
        println!("full highlight of {} lines: {:?}", text.lines().count(), t.elapsed());
        let edited = text.replacen("let s", "let st", 1);
        let t = Instant::now();
        c.update(syntaxes(), "Rust", &edited, UNLIMITED);
        println!("one keystroke near the top: {:?}", t.elapsed());
        let t = Instant::now();
        let _ = c.layout(&edited, &FontId::monospace(14.0), Color32::WHITE);
        println!("building the layout job: {:?}", t.elapsed());
    }
}
