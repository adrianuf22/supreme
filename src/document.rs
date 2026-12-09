use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::cursors::{Multi, Sel};
use crate::highlight;

/// One open buffer: a file on disk or an untitled scratch buffer.
pub struct Document {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub text: String,
    saved_hash: u64,
    /// Cursor position, 1-based, as shown in the status bar.
    pub line: usize,
    pub column: usize,
    /// True until the editor has placed the cursor at the start.
    pub fresh: bool,
    /// Cursor as a char index into the text.
    pub cursor: usize,
    pub language: highlight::Language,
    /// A language set by hand with "Set Syntax", if any.
    pub forced: Option<String>,
    /// When to guess the language again after an edit (debounced).
    pub detect_due: Option<Instant>,
    pub highlight: highlight::Cache,
    /// Extra cursors (Ctrl+D, Ctrl+Alt+Up/Down); None with a single cursor.
    pub multi: Option<Multi>,
    /// A selection to apply to the editor next frame, then scroll to.
    pub select: Option<Sel>,
    pub scroll: bool,
    /// The word Ctrl+D selected from a bare caret: the next Ctrl+D then
    /// matches whole words only.
    pub word_sel: Option<Sel>,
}

impl Document {
    pub fn untitled(id: u64) -> Self {
        Self {
            id,
            path: None,
            text: String::new(),
            saved_hash: hash(""),
            line: 1,
            column: 1,
            fresh: true,
            cursor: 0,
            language: highlight::Language::plain(),
            forced: None,
            detect_due: None,
            highlight: highlight::Cache::default(),
            multi: None,
            select: None,
            scroll: false,
            word_sel: None,
        }
    }

    /// A new, empty buffer for a file that does not exist yet.
    pub fn new_at(id: u64, path: &Path) -> Self {
        Self { path: Some(path.to_path_buf()), ..Self::untitled(id) }
    }

    pub fn open(id: u64, path: &Path) -> io::Result<Self> {
        let bytes = fs::read(path)?;
        let text = String::from_utf8(bytes).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "not a UTF-8 text file")
        })?;
        Ok(Self { path: Some(path.to_path_buf()), saved_hash: hash(&text), text, ..Self::untitled(id) })
    }

    pub fn name(&self) -> String {
        match &self.path {
            Some(p) => p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.display().to_string()),
            None => "untitled".into(),
        }
    }

    pub fn text_hash(&self) -> u64 {
        hash(&self.text)
    }

    pub fn is_dirty(&self) -> bool {
        hash(&self.text) != self.saved_hash
    }

    /// Writes to the document's path. Fails if the document has no path yet.
    pub fn save(&mut self) -> io::Result<()> {
        let path = self
            .path
            .clone()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no path"))?;
        self.save_as(&path)
    }

    pub fn save_as(&mut self, path: &Path) -> io::Result<()> {
        fs::write(path, &self.text)?;
        self.path = Some(path.to_path_buf());
        self.saved_hash = hash(&self.text);
        Ok(())
    }

    /// Updates line/column from a char index into the text.
    pub fn set_cursor(&mut self, char_index: usize) {
        self.cursor = char_index;
        let (line, column) = line_column(&self.text, char_index);
        self.line = line;
        self.column = column;
    }
}

fn hash(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// 1-based line and column for a char index (not byte index).
pub fn line_column(text: &str, char_index: usize) -> (usize, usize) {
    let mut line = 1;
    let mut column = 1;
    for c in text.chars().take(char_index) {
        if c == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_column_counts_chars() {
        let t = "ab\ncdé\nf";
        assert_eq!(line_column(t, 0), (1, 1));
        assert_eq!(line_column(t, 2), (1, 3));
        assert_eq!(line_column(t, 3), (2, 1));
        assert_eq!(line_column(t, 6), (2, 4));
        assert_eq!(line_column(t, 7), (3, 1));
        assert_eq!(line_column(t, 100), (3, 2));
    }

    #[test]
    fn dirty_tracks_content_not_edits() {
        let mut d = Document::untitled(1);
        assert!(!d.is_dirty());
        d.text.push('x');
        assert!(d.is_dirty());
        d.text.pop();
        assert!(!d.is_dirty());
    }

    #[test]
    fn open_save_roundtrip() {
        let dir = std::env::temp_dir().join(format!("supreme-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.txt");
        fs::write(&path, "hello").unwrap();

        let mut d = Document::open(1, &path).unwrap();
        assert_eq!(d.name(), "a.txt");
        d.text.push_str(" world");
        assert!(d.is_dirty());
        d.save().unwrap();
        assert!(!d.is_dirty());
        assert_eq!(fs::read_to_string(&path).unwrap(), "hello world");

        fs::write(dir.join("bin"), [0xff, 0xfe, 0x00]).unwrap();
        assert!(Document::open(2, &dir.join("bin")).is_err());

        let mut u = Document::untitled(3);
        assert!(u.save().is_err());
        fs::remove_dir_all(&dir).unwrap();
    }
}
