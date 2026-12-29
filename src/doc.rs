// Document model: text storage, line index, undo/redo, encodings and line operations.
use crate::lang::{tokenize, Lang};
use std::path::{Path, PathBuf};
use std::time::Instant;

pub const MAX_UNDO: usize = 1000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    Ansi,
    /// One of the legacy code pages from Encoding > Character sets (e.g. Windows-1251 = 1251).
    Codepage(u32),
}

impl Encoding {
    pub fn label(self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => "UTF-8-BOM",
            Encoding::Utf16Le => "UTF-16 LE BOM",
            Encoding::Utf16Be => "UTF-16 BE BOM",
            Encoding::Ansi => "ANSI",
            Encoding::Codepage(cp) => crate::charsets::label(cp),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eol {
    Crlf,
    Lf,
    Cr,
}

impl Eol {
    pub fn label(self) -> &'static str {
        match self {
            Eol::Crlf => "Windows (CR LF)",
            Eol::Lf => "Unix (LF)",
            Eol::Cr => "Macintosh (CR)",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Eol::Crlf => "CRLF",
            Eol::Lf => "LF",
            Eol::Cr => "CR",
        }
    }
    pub fn seq(self) -> &'static str {
        match self {
            Eol::Crlf => "\r\n",
            Eol::Lf => "\n",
            Eol::Cr => "\r",
        }
    }
}

#[derive(Clone)]
pub struct Edit {
    pub start: usize,
    pub old: String,
    pub new: String,
}

pub struct Document {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub untitled_no: usize,
    pub text: String,
    pub lines: Vec<u32>,
    pub encoding: Encoding,
    pub eol: Eol,
    pub lang: Lang,
    pub modified: bool,
    pub undo: Vec<Edit>,
    pub redo: Vec<Edit>,
    pub caret: usize,
    pub anchor: usize,
    pub scroll_y: f32,
    pub scroll_x: f32,
    pub read_only: bool,
    pub bookmarks: Vec<u32>,
    pub large: bool,
    pub load_ms: f64,
    pub file_bytes: u64,
    pub line_rev: u64,
    pub wrap_prefix: Vec<u32>,
    pub wrap_cols: usize,
    pub block_states: Vec<u8>,
    pub marks: Vec<(usize, usize)>,
    pub cur_mark: Option<usize>,
    pub pinned: bool,
    /// Tab colour index (0..5) set from Window > Apply Color n.
    pub tab_color: Option<u8>,
    /// Search styles: (start byte, end byte, style index 0..4 = 1st..5th style, 5 = find mark).
    pub styles: Vec<(usize, usize, u8)>,
    /// Header lines whose block is currently folded (hidden).
    pub collapsed: Vec<u32>,
    /// Explicitly hidden line ranges (View > Hide Lines), inclusive line numbers.
    pub hidden: Vec<(u32, u32)>,
    /// Approximate positions edited since load / Clear Change History (for Search > Change History).
    pub change_marks: Vec<usize>,
}

/// Parses a decimal with the given separator for the "Sort lines as decimals" commands.
fn parse_decimal(s: &str, sep: char) -> f64 {
    let t = s.trim().replace(sep, ".");
    t.parse::<f64>().unwrap_or(0.0)
}

fn cp1252_char(b: u8) -> char {
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{02C6}', '\u{2030}',
        '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}', '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}',
        '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}',
        '\u{017E}', '\u{0178}',
    ];
    if (0x80..0xA0).contains(&b) {
        HIGH[(b - 0x80) as usize]
    } else {
        b as char
    }
}

pub fn decode_bytes(bytes: &[u8]) -> (String, Encoding) {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let s = String::from_utf8_lossy(&bytes[3..]).into_owned();
        return (s, Encoding::Utf8Bom);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return (String::from_utf16_lossy(&units), Encoding::Utf16Le);
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return (String::from_utf16_lossy(&units), Encoding::Utf16Be);
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => (s.to_string(), Encoding::Utf8),
        Err(_) => {
            let s: String = bytes.iter().map(|&b| cp1252_char(b)).collect();
            (s, Encoding::Ansi)
        }
    }
}

pub fn encode_text(text: &str, eol: Eol, enc: Encoding) -> Vec<u8> {
    let normalized: std::borrow::Cow<str> = if eol == Eol::Lf || !text.contains('\n') {
        std::borrow::Cow::Borrowed(text)
    } else {
        std::borrow::Cow::Owned(text.replace('\n', eol.seq()))
    };
    match enc {
        Encoding::Utf8 => normalized.as_bytes().to_vec(),
        Encoding::Utf8Bom => {
            let mut v = vec![0xEF, 0xBB, 0xBF];
            v.extend_from_slice(normalized.as_bytes());
            v
        }
        Encoding::Utf16Le => {
            let mut v = vec![0xFF, 0xFE];
            for u in normalized.encode_utf16() {
                v.extend_from_slice(&u.to_le_bytes());
            }
            v
        }
        Encoding::Utf16Be => {
            let mut v = vec![0xFE, 0xFF];
            for u in normalized.encode_utf16() {
                v.extend_from_slice(&u.to_be_bytes());
            }
            v
        }
        Encoding::Ansi => normalized
            .chars()
            .map(|c| {
                let cp = c as u32;
                if cp < 0x80 {
                    cp as u8
                } else if cp <= 0xFF {
                    cp as u8
                } else {
                    b'?'
                }
            })
            .collect(),
        Encoding::Codepage(cp) => crate::charsets::encode(&normalized, cp),
    }
}

/// Decodes raw bytes using an explicitly chosen encoding (used when switching a document to a
/// legacy character set: the bytes are reinterpreted instead of converted).
pub fn decode_with(bytes: &[u8], enc: Encoding) -> String {
    match enc {
        Encoding::Utf8 | Encoding::Utf8Bom => {
            let b = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { &bytes[3..] } else { bytes };
            String::from_utf8_lossy(b).into_owned()
        }
        Encoding::Utf16Le => {
            let b = bytes.strip_prefix(&[0xFF, 0xFE]).unwrap_or(bytes);
            let units: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            String::from_utf16_lossy(&units)
        }
        Encoding::Utf16Be => {
            let b = bytes.strip_prefix(&[0xFE, 0xFF]).unwrap_or(bytes);
            let units: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
            String::from_utf16_lossy(&units)
        }
        Encoding::Ansi => bytes.iter().map(|&b| cp1252_char(b)).collect(),
        Encoding::Codepage(cp) => crate::charsets::decode(bytes, cp),
    }
}

pub fn detect_eol(text: &str) -> Eol {
    let b = text.as_bytes();
    let mut crlf = 0usize;
    let mut lf = 0usize;
    let mut cr = 0usize;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\n' {
            lf += 1;
        } else if b[i] == b'\r' {
            if i + 1 < b.len() && b[i + 1] == b'\n' {
                crlf += 1;
                i += 1;
            } else {
                cr += 1;
            }
        }
        i += 1;
    }
    if crlf >= lf && crlf >= cr && crlf > 0 {
        Eol::Crlf
    } else if cr > lf && cr > 0 {
        Eol::Cr
    } else if lf > 0 || crlf > 0 {
        Eol::Lf
    } else {
        Eol::Crlf
    }
}

fn normalize_eol(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\r' {
            out.push('\n');
            if i + 1 < b.len() && b[i + 1] == b'\n' {
                i += 1;
            }
        } else {
            // copy this UTF-8 char
            let ch_len = utf8_len(b[i]);
            let end = (i + ch_len).min(b.len());
            out.push_str(&text[i..end]);
            i = end - 1;
        }
        i += 1;
    }
    out
}

fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else if b >> 3 == 0b11110 {
        4
    } else {
        1
    }
}

pub fn build_lines(text: &str) -> Vec<u32> {
    let mut lines = Vec::with_capacity(text.len() / 32 + 2);
    lines.push(0u32);
    for pos in memchr::memchr_iter(b'\n', text.as_bytes()) {
        lines.push((pos + 1) as u32);
    }
    lines
}

impl Document {
    pub fn new_untitled(id: u64, no: usize, eol: Eol, encoding: Encoding, lang: Lang) -> Document {
        Document {
            id,
            path: None,
            untitled_no: no,
            text: String::new(),
            lines: vec![0],
            encoding,
            eol,
            lang,
            modified: false,
            undo: Vec::new(),
            redo: Vec::new(),
            caret: 0,
            anchor: 0,
            scroll_y: 0.0,
            scroll_x: 0.0,
            read_only: false,
            bookmarks: Vec::new(),
            large: false,
            load_ms: 0.0,
            file_bytes: 0,
            line_rev: 0,
            wrap_prefix: Vec::new(),
            wrap_cols: 0,
            block_states: Vec::new(),
            marks: Vec::new(),
            cur_mark: None,
            pinned: false,
            tab_color: None,
            styles: Vec::new(),
            collapsed: Vec::new(),
            hidden: Vec::new(),
            change_marks: Vec::new(),
        }
    }

    pub fn from_text(id: u64, name: &str, text: &str, lang: Lang) -> Document {
        let text = normalize_eol(text);
        let eol = detect_eol(&text);
        let lines = build_lines(&text);
        Document {
            id,
            path: Some(PathBuf::from(name)),
            untitled_no: 0,
            text,
            lines,
            encoding: Encoding::Utf8,
            eol,
            lang,
            modified: false,
            undo: Vec::new(),
            redo: Vec::new(),
            caret: 0,
            anchor: 0,
            scroll_y: 0.0,
            scroll_x: 0.0,
            read_only: false,
            bookmarks: Vec::new(),
            large: false,
            load_ms: 0.0,
            file_bytes: 0,
            line_rev: 0,
            wrap_prefix: Vec::new(),
            wrap_cols: 0,
            block_states: Vec::new(),
            marks: Vec::new(),
            cur_mark: None,
            pinned: false,
            tab_color: None,
            styles: Vec::new(),
            collapsed: Vec::new(),
            hidden: Vec::new(),
            change_marks: Vec::new(),
        }
    }

    pub fn open(id: u64, path: &Path, large_threshold: u64) -> Result<Document, String> {
        let t0 = Instant::now();
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {}", path.display(), e))?;
        let file_bytes = bytes.len() as u64;
        let large = file_bytes > large_threshold;
        let (text, encoding) = decode_bytes(&bytes);
        drop(bytes);
        let eol = detect_eol(&text);
        let text = normalize_eol(&text);
        let lines = build_lines(&text);
        let lang = Lang::from_path(path);
        let load_ms = t0.elapsed().as_secs_f64() * 1000.0;
        Ok(Document {
            id,
            path: Some(path.to_path_buf()),
            untitled_no: 0,
            text,
            lines,
            encoding,
            eol,
            lang,
            modified: false,
            undo: Vec::new(),
            redo: Vec::new(),
            caret: 0,
            anchor: 0,
            scroll_y: 0.0,
            scroll_x: 0.0,
            read_only: false,
            bookmarks: Vec::new(),
            large,
            load_ms,
            file_bytes,
            line_rev: 0,
            wrap_prefix: Vec::new(),
            wrap_cols: 0,
            block_states: Vec::new(),
            marks: Vec::new(),
            cur_mark: None,
            pinned: false,
            tab_color: None,
            styles: Vec::new(),
            collapsed: Vec::new(),
            hidden: Vec::new(),
            change_marks: Vec::new(),
        })
    }

    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        let bytes = encode_text(&self.text, self.eol, self.encoding);
        std::fs::write(path, &bytes).map_err(|e| format!("{}: {}", path.display(), e))?;
        self.file_bytes = bytes.len() as u64;
        self.path = Some(path.to_path_buf());
        self.modified = false;
        Ok(())
    }

    pub fn display_name(&self) -> String {
        match &self.path {
            Some(p) => p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string()),
            None => format!("new {}", self.untitled_no),
        }
    }

    pub fn full_path(&self) -> String {
        match &self.path {
            Some(p) => p.display().to_string(),
            None => format!("new {}", self.untitled_no),
        }
    }

    // ---- line index helpers -------------------------------------------------

    #[inline]
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Byte length of the Scintilla document buffer for the status bar
    /// (`SCI_GETLENGTH`, 0x7D6 in FUN_1400dc250). The editor stores line breaks
    /// as one `\n`; Scintilla stores CRLF documents with two bytes per break.
    pub fn scintilla_length(&self) -> usize {
        if self.eol == Eol::Crlf {
            let breaks = self.text.as_bytes().iter().filter(|&&b| b == b'\n').count();
            self.text.len() + breaks
        } else {
            self.text.len()
        }
    }

    #[inline]
    pub fn line_start(&self, line: usize) -> usize {
        self.lines[line] as usize
    }

    #[inline]
    pub fn line_end(&self, line: usize) -> usize {
        if line + 1 < self.lines.len() {
            self.lines[line + 1] as usize - 1
        } else {
            self.text.len()
        }
    }

    #[inline]
    pub fn line_text(&self, line: usize) -> &str {
        &self.text[self.line_start(line)..self.line_end(line)]
    }

    #[inline]
    pub fn line_of(&self, pos: usize) -> usize {
        let p = pos.min(self.text.len()) as u32;
        match self.lines.binary_search(&p) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        }
    }

    /// Column for the status bar caret display. `SCI_GETCOLUMN` (0x851 in
    /// FUN_1400dc250) expands tabs to the configured tab stops; it is not a
    /// plain character count.
    pub fn col_of(&self, pos: usize, tab_size: usize) -> usize {
        let tab_size = tab_size.max(1);
        let line = self.line_of(pos);
        let mut col = 0usize;
        for ch in self.text[self.line_start(line)..pos.min(self.text.len())].chars() {
            if ch == '\t' {
                col += tab_size - (col % tab_size);
            } else {
                col += 1;
            }
        }
        col
    }

    pub fn pos_of(&self, line: usize, col_chars: usize) -> usize {
        let line = line.min(self.lines.len() - 1);
        let s = self.line_start(line);
        let e = self.line_end(line);
        let mut n = 0;
        for (i, _) in self.text[s..e].char_indices() {
            if n == col_chars {
                return s + i;
            }
            n += 1;
        }
        e
    }

    pub fn clamp_pos(&self, pos: usize) -> usize {
        let mut p = pos.min(self.text.len());
        while p > 0 && !self.text.is_char_boundary(p) {
            p -= 1;
        }
        p
    }

    pub fn prev_char(&self, pos: usize) -> usize {
        if pos == 0 {
            return 0;
        }
        let mut p = pos - 1;
        while p > 0 && !self.text.is_char_boundary(p) {
            p -= 1;
        }
        p
    }

    pub fn next_char(&self, pos: usize) -> usize {
        if pos >= self.text.len() {
            return self.text.len();
        }
        let mut p = pos + 1;
        while p < self.text.len() && !self.text.is_char_boundary(p) {
            p += 1;
        }
        p
    }

    pub fn sel_range(&self) -> Option<(usize, usize)> {
        let a = self.anchor.min(self.text.len());
        let b = self.caret.min(self.text.len());
        if a == b {
            None
        } else {
            Some((a.min(b), a.max(b)))
        }
    }

    pub fn selected_text(&self) -> Option<String> {
        self.sel_range().map(|(a, b)| self.text[a..b].to_string())
    }

    /// Status-bar selection summary as computed by the original:
    /// `(selected characters, number of lines spanned)`.
    /// 0x1401b24d0 counts characters with SCI_COUNTCHARACTERS (message 0xA49);
    /// 0x1401af970 returns the first and last line, and 0x1400dc250 prints
    /// `Sel: <chars> | <lines>`.
    pub fn selection_summary(&self) -> Option<(usize, usize)> {
        let (a, b) = self.sel_range()?;
        let chars = self.text[a..b].chars().count();
        let (l1, l2) = self.sel_line_range();
        Some((chars, l2 - l1 + 1))
    }

    pub fn sel_line_range(&self) -> (usize, usize) {
        let (a, b) = match self.sel_range() {
            Some((a, b)) => (a, b),
            None => (self.caret, self.caret),
        };
        let mut l1 = self.line_of(a);
        let mut l2 = self.line_of(b);
        // a selection ending exactly at the start of a line does not include that line
        if b > a && b == self.line_start(l2) && l2 > l1 {
            l2 -= 1;
        }
        if l2 < l1 {
            std::mem::swap(&mut l1, &mut l2);
        }
        (l1, l2)
    }

    pub fn word_at(&self, pos: usize) -> Option<(usize, usize)> {
        let b = self.text.as_bytes();
        let mut p = pos.min(b.len());
        if p == b.len() || !(b[p].is_ascii_alphanumeric() || b[p] == b'_') {
            if p == 0 {
                return None;
            }
            p -= 1;
        }
        if !(b[p].is_ascii_alphanumeric() || b[p] == b'_') {
            return None;
        }
        let mut s = p;
        while s > 0 && (b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_') {
            s -= 1;
        }
        let mut e = p + 1;
        while e < b.len() && (b[e].is_ascii_alphanumeric() || b[e] == b'_') {
            e += 1;
        }
        Some((s, e))
    }

    // ---- editing -----------------------------------------------------------

    pub fn apply_edit(&mut self, start: usize, end: usize, new: &str, record: bool) {
        let start = self.clamp_pos(start.min(self.text.len()));
        let end = self.clamp_pos(end.min(self.text.len())).max(start);
        if record {
            let old = self.text[start..end].to_string();
            if old == new {
                return;
            }
            self.undo.push(Edit { start, old, new: new.to_string() });
            if self.undo.len() > MAX_UNDO {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        // Resolve the touched line range against the OLD line table before the text changes;
        // computing it after the replacement can bisect positions past the new text length and
        // leave negative (wrapped) line starts behind when a large selection is replaced.
        let first_line = self.line_of(start);
        let last_line = self.line_of(end);
        self.text.replace_range(start..end, new);
        let delta = new.len() as isize - (end - start) as isize;
        self.lines.drain(first_line + 1..=last_line);
        if delta != 0 {
            for l in &mut self.lines[first_line + 1..] {
                *l = (*l as isize + delta) as u32;
            }
        }
        let mut added: Vec<u32> = Vec::new();
        for (i, b) in new.bytes().enumerate() {
            if b == b'\n' {
                added.push((start + i + 1) as u32);
            }
        }
        if !added.is_empty() {
            let at = first_line + 1;
            self.lines.splice(at..at, added);
        }
        // Keep search styles, change history marks and folded blocks attached to the text.
        if !self.styles.is_empty() {
            let mut out: Vec<(usize, usize, u8)> = Vec::with_capacity(self.styles.len());
            for &(s, e, k) in &self.styles {
                let (ns, ne) = if e <= start {
                    (s, e)
                } else if s >= end {
                    (((s as isize + delta).max(0)) as usize, ((e as isize + delta).max(0)) as usize)
                } else {
                    let ns = s.min(start);
                    let ne = if e >= end { ((e as isize + delta).max(0)) as usize } else { start + new.len() };
                    (ns, ne)
                };
                if ne > ns {
                    out.push((ns, ne, k));
                }
            }
            self.styles = out;
        }
        for m in &mut self.change_marks {
            if *m >= end {
                *m = ((*m as isize + delta).max(0)) as usize;
            } else if *m > start {
                *m = start;
            }
        }
        if record && !self.change_marks.contains(&start) {
            self.change_marks.push(start);
        }
        let added_nl = new.bytes().filter(|&b| b == b'\n').count() as isize;
        let line_delta = added_nl - (last_line as isize - first_line as isize);
        let at_line_start = end == start && (start == 0 || self.text.as_bytes().get(start.saturating_sub(1)) == Some(&b'\n'));
        if !self.collapsed.is_empty() && (line_delta != 0 || at_line_start) {
            let mut out: Vec<u32> = Vec::with_capacity(self.collapsed.len());
            for &l in &self.collapsed {
                let lv = l as isize;
                if lv > last_line as isize {
                    out.push((lv + line_delta).max(0) as u32);
                } else if lv == first_line as isize {
                    if at_line_start && added_nl > 0 {
                        // Inserting whole lines before a header moves it down (a partial line
                        // merges with the header, so the folded state is dropped).
                        if new.ends_with('\n') {
                            out.push(l + added_nl as u32);
                        }
                    } else {
                        out.push(l);
                    }
                } else if lv < first_line as isize {
                    out.push(l);
                }
            }
            self.collapsed = out;
        }
        if !self.hidden.is_empty() {
            self.hidden = self
                .hidden
                .iter()
                .filter_map(|&(a, b)| {
                    let (na, nb) = if a as isize > last_line as isize {
                        (((a as isize + line_delta).max(0)) as u32, ((b as isize + line_delta).max(0)) as u32)
                    } else if b as isize > last_line as isize {
                        (a, ((b as isize + line_delta).max(last_line as isize)) as u32)
                    } else {
                        (a, b)
                    };
                    if nb >= na && nb as isize >= na as isize {
                        Some((na, nb))
                    } else {
                        None
                    }
                })
                .collect();
        }
        self.modified = true;
        self.line_rev = self.line_rev.wrapping_add(1);
        self.wrap_prefix.clear();
        let keep = first_line.min(self.block_states.len());
        self.block_states.truncate(keep);
        // keep bookmarks in range
        if !self.bookmarks.is_empty() {
            let n = self.lines.len() as u32;
            self.bookmarks.retain(|&l| l < n);
        }
    }

    pub fn replace_selection(&mut self, new: &str) -> usize {
        let (a, b) = self.sel_range().unwrap_or((self.caret, self.caret));
        self.apply_edit(a, b, new, true);
        let pos = a + new.len();
        self.caret = pos;
        self.anchor = pos;
        pos
    }

    pub fn insert_text(&mut self, s: &str) {
        if self.read_only {
            return;
        }
        self.replace_selection(s);
    }

    pub fn insert_newline_auto(&mut self, auto_indent: bool, extra_after_brace: bool) {
        if self.read_only {
            return;
        }
        let (a, _b) = self.sel_range().unwrap_or((self.caret, self.caret));
        let mut ins = String::from("\n");
        if auto_indent {
            let line = self.line_of(a);
            let ls = self.line_start(line);
            let before = &self.text[ls..a.min(self.line_end(line))];
            let indent: String = before.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
            ins.push_str(&indent);
            if extra_after_brace && before.trim_end().ends_with('{') {
                ins.push('\t');
            }
        }
        self.replace_selection(&ins);
        // place caret after the auto-indent part
        if auto_indent {
            let (a2, _) = self.sel_range().unwrap_or((self.caret, self.caret));
            let _ = a2;
        }
    }

    pub fn backspace(&mut self) {
        if self.read_only {
            return;
        }
        if self.sel_range().is_some() {
            self.replace_selection("");
            return;
        }
        if self.caret == 0 {
            return;
        }
        let p = self.prev_char(self.caret);
        self.apply_edit(p, self.caret, "", true);
        self.caret = p;
        self.anchor = p;
    }

    pub fn delete_forward(&mut self) {
        if self.read_only {
            return;
        }
        if self.sel_range().is_some() {
            self.replace_selection("");
            return;
        }
        if self.caret >= self.text.len() {
            return;
        }
        let n = self.next_char(self.caret);
        self.apply_edit(self.caret, n, "", true);
        self.anchor = self.caret;
    }

    pub fn undo(&mut self) -> bool {
        if let Some(e) = self.undo.pop() {
            self.apply_edit(e.start, e.start + e.new.len(), &e.old, false);
            self.caret = e.start + e.old.len();
            self.anchor = self.caret;
            self.redo.push(e);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(e) = self.redo.pop() {
            self.apply_edit(e.start, e.start + e.old.len(), &e.new, false);
            self.caret = e.start + e.new.len();
            self.anchor = self.caret;
            self.undo.push(e);
            true
        } else {
            false
        }
    }

    // ---- line operations ---------------------------------------------------

    pub fn duplicate_line(&mut self) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let block = self.text[s..e].to_string();
        let ins_at = e;
        let caret_off = self.caret - s;
        self.apply_edit(ins_at, ins_at, &format!("\n{}", block), true);
        self.caret = ins_at + 1 + caret_off;
        self.anchor = self.caret;
    }

    pub fn delete_lines(&mut self) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let n = self.line_count();
        let (s, e) = if l2 + 1 < n {
            (self.line_start(l1), self.line_start(l2 + 1))
        } else if l1 > 0 {
            (self.line_start(l1) - 1, self.line_end(l2))
        } else {
            (0, self.line_end(l2))
        };
        self.apply_edit(s, e, "", true);
        self.caret = s.min(self.text.len());
        self.anchor = self.caret;
    }

    pub fn insert_blank_line(&mut self, above: bool) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        if above {
            let s = self.line_start(l1);
            self.apply_edit(s, s, "\n", true);
            self.caret = s;
            self.anchor = s;
        } else {
            let e = self.line_end(l2);
            self.apply_edit(e, e, "\n", true);
            self.caret = e + 1;
            self.anchor = self.caret;
        }
    }

    pub fn move_lines(&mut self, up: bool) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let n = self.line_count();
        if up && l1 == 0 {
            return;
        }
        if !up && l2 + 1 >= n {
            return;
        }
        let (start, end, new_text) = if up {
            let prev_s = self.line_start(l1 - 1);
            let prev_e = self.line_end(l1 - 1);
            let block_s = self.line_start(l1);
            let block_e = self.line_end(l2);
            let prev = &self.text[prev_s..prev_e];
            let block = &self.text[block_s..block_e];
            (prev_s, block_e, format!("{}\n{}", block, prev))
        } else {
            let block_s = self.line_start(l1);
            let block_e = self.line_end(l2);
            let next_s = self.line_start(l2 + 1);
            let next_e = self.line_end(l2 + 1);
            let next = &self.text[next_s..next_e];
            let block = &self.text[block_s..block_e];
            (block_s, next_e, format!("{}\n{}", next, block))
        };
        let caret_from = self.caret;
        let anchor_from = self.anchor;
        self.apply_edit(start, end, &new_text, true);
        let delta: isize = if up { -(self.line_start(l1 - 1) as isize) } else { 0 };
        let _ = delta;
        // shift caret by one line
        if up {
            let new_prev = self.line_end(l1 - 1) + 1;
            let off = caret_from.saturating_sub(self.line_start(l1));
            self.caret = (new_prev + off).min(self.text.len());
            let aoff = anchor_from.saturating_sub(self.line_start(l1));
            self.anchor = (new_prev + aoff).min(self.text.len());
        } else {
            let block_len = self.line_end(l2 + 1) + 1 - self.line_start(l2 + 1);
            let ns = self.line_start(l1) + block_len;
            let off = caret_from.saturating_sub(self.line_start(l1));
            self.caret = (ns + off).min(self.text.len());
            let aoff = anchor_from.saturating_sub(self.line_start(l1));
            self.anchor = (ns + aoff).min(self.text.len());
        }
    }

    pub fn indent_lines(&mut self, indent: bool, tab_size: usize, use_spaces: bool) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let unit = if use_spaces { " ".repeat(tab_size) } else { "\t".to_string() };
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        for l in l1..=l2 {
            if indent {
                let s = self.line_start(l);
                if !(l == l2 && self.line_end(l) == s && l > l1) {
                    edits.push((s, s, unit.clone()));
                }
            } else {
                let s = self.line_start(l);
                let e = self.line_end(l);
                let t = &self.text[s..e];
                let mut remove = 0usize;
                if t.starts_with('\t') {
                    remove = 1;
                } else {
                    for (i, c) in t.char_indices() {
                        if c == ' ' && i < tab_size {
                            remove = i + 1;
                        } else {
                            break;
                        }
                    }
                }
                if remove > 0 {
                    edits.push((s, s + remove, String::new()));
                }
            }
        }
        self.apply_multi(&edits);
    }

    pub fn apply_multi(&mut self, edits: &[(usize, usize, String)]) {
        if edits.is_empty() {
            return;
        }
        // apply in reverse document order as a single undo step
        let caret = self.caret;
        let anchor = self.anchor;
        let mut total_delta: isize = 0;
        let mut delta_before_caret: isize = 0;
        let mut delta_before_anchor: isize = 0;
        for (s, e, new) in edits.iter().rev() {
            let d = new.len() as isize - (*e as isize - *s as isize);
            if *e <= caret {
                delta_before_caret += d;
            }
            if *e <= anchor {
                delta_before_anchor += d;
            }
            total_delta += d;
        }
        // record a single undo entry spanning from min start to max end is complex;
        // record each edit separately but keep redo cleared once.
        let undo_len = self.undo.len();
        for (s, e, new) in edits.iter().rev() {
            self.apply_edit(*s, *e, new, true);
        }
        let _ = total_delta;
        let _ = undo_len;
        self.caret = (caret as isize + delta_before_caret).max(0) as usize;
        self.anchor = (anchor as isize + delta_before_anchor).max(0) as usize;
        self.caret = self.clamp_pos(self.caret);
        self.anchor = self.clamp_pos(self.anchor);
    }

    pub fn toggle_line_comment(&mut self, line_comment: &str) {
        if self.read_only || line_comment.is_empty() {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let mut all_commented = true;
        let mut any_content = false;
        for l in l1..=l2 {
            let t = self.line_text(l).trim_start();
            if t.is_empty() {
                continue;
            }
            any_content = true;
            if !t.starts_with(line_comment) {
                all_commented = false;
            }
        }
        if !any_content {
            return;
        }
        let mut edits = Vec::new();
        for l in l1..=l2 {
            let s = self.line_start(l);
            let e = self.line_end(l);
            let t = &self.text[s..e];
            let ws = t.len() - t.trim_start().len();
            if all_commented {
                if t[ws..].starts_with(line_comment) {
                    let mut rem = line_comment.len();
                    if t[ws + rem..].starts_with(' ') {
                        rem += 1;
                    }
                    edits.push((s + ws, s + ws + rem, String::new()));
                }
            } else if !t.trim().is_empty() {
                edits.push((s + ws, s + ws, format!("{} ", line_comment)));
            }
        }
        self.apply_multi(&edits);
    }

    pub fn block_comment(&mut self, start: &str, end: &str, comment: bool) {
        if self.read_only || start.is_empty() || end.is_empty() {
            return;
        }
        let (a, b) = match self.sel_range() {
            Some(r) => r,
            None => {
                // With no selection, wrap the current line.
                let c = self.caret.min(self.text.len());
                (c, c)
            }
        };
        if comment {
            // wrap whole lines
            let l1 = self.line_of(a);
            let l2 = self.line_of(b.saturating_sub(1).max(a));
            let s = self.line_start(l1);
            let e = self.line_end(l2);
            let inner = self.text[s..e].to_string();
            self.apply_edit(s, e, &format!("{}{}{}", start, inner, end), true);
        } else {
            // remove block delimiters around selection
            let s = self.line_start(self.line_of(a));
            let e = self.line_end(self.line_of(b.saturating_sub(1).max(a)));
            let mut inner = self.text[s..e].to_string();
            let trimmed = inner.trim();
            if trimmed.starts_with(start) && trimmed.ends_with(end) && trimmed.len() >= start.len() + end.len() {
                let ns = inner.find(start).unwrap();
                let ne = inner.rfind(end).unwrap();
                let mut out = String::new();
                out.push_str(&inner[..ns]);
                out.push_str(&inner[ns + start.len()..ne]);
                out.push_str(&inner[ne + end.len()..]);
                inner = out;
                self.apply_edit(s, e, &inner, true);
            }
        }
    }

    /// Adds the line-comment prefix to every selected line that does not have it yet.
    pub fn comment_lines(&mut self, line_comment: &str) {
        if self.read_only || line_comment.is_empty() {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        for l in l1..=l2 {
            let s = self.line_start(l);
            let e = self.line_end(l);
            let t = &self.text[s..e];
            let ws = t.len() - t.trim_start().len();
            if !t.trim().is_empty() && !t[ws..].starts_with(line_comment) {
                edits.push((s + ws, s + ws, format!("{} ", line_comment)));
            }
        }
        if !edits.is_empty() {
            self.apply_multi(&edits);
        }
    }

    /// Removes the line-comment prefix from every selected line that has one.
    pub fn uncomment_lines(&mut self, line_comment: &str) {
        if self.read_only || line_comment.is_empty() {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        for l in l1..=l2 {
            let s = self.line_start(l);
            let e = self.line_end(l);
            let t = &self.text[s..e];
            let ws = t.len() - t.trim_start().len();
            if t[ws..].starts_with(line_comment) {
                let mut rem = line_comment.len();
                if t[ws + rem..].starts_with(' ') {
                    rem += 1;
                }
                edits.push((s + ws, s + ws + rem, String::new()));
            }
        }
        if !edits.is_empty() {
            self.apply_multi(&edits);
        }
    }

    /// Trim leading/trailing whitespace on the selected lines and turn line breaks into spaces.
    pub fn trim_both_eol_space(&mut self) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let joined: Vec<String> = (l1..=l2)
            .map(|l| self.line_text(l).trim_matches(|c| c == ' ' || c == '\t').to_string())
            .collect();
        let new = joined.join(" ");
        self.apply_edit(s, e, &new, true);
        self.caret = s + new.len();
        self.anchor = self.caret;
    }

    /// ranDOm CasE: randomly toggles the case of ASCII letters in the selection (or whole document).
    pub fn random_case(&mut self) {
        if self.read_only {
            return;
        }
        let (a, b) = self.sel_range().unwrap_or((0, self.text.len()));
        if a >= b {
            return;
        }
        let mut seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x2545F4914F6CDD1D) | 1;
        let mut out = String::with_capacity(b - a);
        for ch in self.text[a..b].chars() {
            if ch.is_ascii_alphabetic() {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                out.push(if seed & 1 == 0 { ch.to_ascii_uppercase() } else { ch.to_ascii_lowercase() });
            } else {
                out.push(ch);
            }
        }
        self.apply_edit(a, b, &out, true);
        self.caret = a + out.len();
        self.anchor = a;
    }

    fn bookmark_lines_sorted(&self) -> Vec<usize> {
        let n = self.lines.len();
        let mut v: Vec<usize> = self.bookmarks.iter().filter(|&&l| (l as usize) < n).map(|&l| l as usize).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    fn rebuild_lines(&mut self, lines: &[String]) {
        let new = lines.join("\n");
        self.apply_edit(0, self.text.len(), &new, true);
        self.bookmarks.clear();
        self.caret = self.clamp_pos(self.caret.min(new.len()));
        self.anchor = self.caret;
    }

    /// Removes the bookmarked lines and returns their text (for Cut Bookmarked Lines).
    pub fn cut_bookmarked_lines(&mut self) -> String {
        if self.read_only {
            return String::new();
        }
        let marks = self.bookmark_lines_sorted();
        if marks.is_empty() {
            return String::new();
        }
        let mut copied: Vec<String> = Vec::new();
        let mut kept: Vec<String> = Vec::new();
        for l in 0..self.lines.len() {
            if marks.binary_search(&l).is_ok() {
                copied.push(self.line_text(l).to_string());
            } else {
                kept.push(self.line_text(l).to_string());
            }
        }
        self.rebuild_lines(&kept);
        copied.join("\n")
    }

    pub fn copy_bookmarked_lines(&self) -> String {
        self.bookmark_lines_sorted().iter().map(|&l| self.line_text(l)).collect::<Vec<_>>().join("\n")
    }

    /// Replaces each bookmarked line with the next line of `clip` (extra bookmark lines are dropped).
    pub fn paste_to_bookmarked_lines(&mut self, clip: &str) {
        if self.read_only {
            return;
        }
        let marks = self.bookmark_lines_sorted();
        if marks.is_empty() {
            return;
        }
        let norm = clip.replace("\r\n", "\n").replace('\r', "\n");
        let mut src: Vec<&str> = norm.split('\n').collect();
        if src.last() == Some(&"") {
            src.pop();
        }
        let mut next_src = 0usize;
        let mut out: Vec<String> = Vec::new();
        for l in 0..self.lines.len() {
            if marks.binary_search(&l).is_ok() {
                if next_src < src.len() {
                    out.push(src[next_src].to_string());
                    next_src += 1;
                }
            } else {
                out.push(self.line_text(l).to_string());
            }
        }
        self.rebuild_lines(&out);
    }

    pub fn remove_bookmarked_lines(&mut self) {
        let _ = self.cut_bookmarked_lines();
    }

    pub fn remove_non_bookmarked_lines(&mut self) {
        if self.read_only {
            return;
        }
        let marks = self.bookmark_lines_sorted();
        if marks.is_empty() {
            return;
        }
        let out: Vec<String> = marks.iter().map(|&l| self.line_text(l).to_string()).collect();
        self.rebuild_lines(&out);
    }

    pub fn inverse_bookmarks(&mut self) {
        let n = self.lines.len();
        if n > 1_000_000 {
            return;
        }
        let marks = self.bookmark_lines_sorted();
        let mut inv: Vec<u32> = Vec::new();
        let mut mi = 0usize;
        for l in 0..n {
            if mi < marks.len() && marks[mi] == l {
                mi += 1;
            } else {
                inv.push(l as u32);
            }
        }
        self.bookmarks = inv;
    }

    // ---- code folding / hidden lines ---------------------------------------------

    /// Foldable blocks as (header line, last line of block) pairs. Brace based for C-like
    /// languages, indentation based for Python.
    pub fn fold_ranges(&self) -> Vec<(u32, u32)> {
        let n = self.line_count();
        let mut out: Vec<(u32, u32)> = Vec::new();
        if self.large || n < 2 || n > 300_000 {
            return out;
        }
        if self.lang == Lang::Python {
            for l in 0..n {
                let raw = self.line_text(l);
                let trimmed = raw.trim_end();
                if trimmed.trim().is_empty() || !trimmed.ends_with(':') {
                    continue;
                }
                let indent = raw.len() - raw.trim_start().len();
                let mut end = l as u32;
                for k in (l + 1)..n {
                    let t = self.line_text(k);
                    if t.trim().is_empty() {
                        continue;
                    }
                    let ind = t.len() - t.trim_start().len();
                    if ind <= indent {
                        break;
                    }
                    end = k as u32;
                }
                if end > l as u32 {
                    out.push((l as u32, end));
                }
            }
            return out;
        }
        let mut stack: Vec<(u32, i32)> = Vec::new();
        let mut depth: i32 = 0;
        for l in 0..n {
            let raw = self.line_text(l);
            let opens = raw.bytes().filter(|&b| b == b'{').count() as i32;
            let closes = raw.bytes().filter(|&b| b == b'}').count() as i32;
            if opens > 0 {
                stack.push((l as u32, depth));
            }
            depth += opens - closes;
            while let Some(&(start, d)) = stack.last() {
                if depth <= d {
                    stack.pop();
                    if l as u32 > start {
                        out.push((start, l as u32));
                    }
                } else {
                    break;
                }
            }
        }
        out.sort_unstable();
        out
    }

    pub fn fold_headers(&self) -> Vec<u32> {
        self.fold_ranges().iter().map(|(s, _)| *s).collect()
    }

    /// Lines hidden by folded blocks and by View > Hide Lines.
    pub fn hidden_mask(&self) -> Vec<bool> {
        let n = self.line_count();
        let mut mask = vec![false; n];
        if n == 0 || (self.collapsed.is_empty() && self.hidden.is_empty()) {
            return mask;
        }
        if !self.collapsed.is_empty() {
            let folds = self.fold_ranges();
            for &h in &self.collapsed {
                if let Some(&(_, end)) = folds.iter().find(|(s, _)| *s == h) {
                    let hs = (h as usize + 1).min(n);
                    let he = (end as usize).min(n - 1);
                    for l in hs..=he {
                        mask[l] = true;
                    }
                }
            }
        }
        for &(a, b) in &self.hidden {
            for l in (a as usize)..=(b as usize).min(n - 1) {
                mask[l] = true;
            }
        }
        mask[0] = false;
        mask
    }

    /// Folds or unfolds the block starting at `line`.
    pub fn toggle_fold(&mut self, line: u32) {
        if let Some(pos) = self.collapsed.iter().position(|&l| l == line) {
            self.collapsed.remove(pos);
        } else if self.fold_ranges().iter().any(|(s, _)| *s == line) {
            self.collapsed.push(line);
        }
    }

    pub fn fold_all(&mut self) {
        self.hidden.clear();
        self.collapsed = self.fold_headers();
        self.collapse_caret_if_hidden();
    }

    pub fn unfold_all(&mut self) {
        self.collapsed.clear();
        self.hidden.clear();
    }

    pub fn collapse_caret_if_hidden(&mut self) {
        let mask = self.hidden_mask();
        let cl = self.line_of(self.caret);
        if mask.get(cl).copied().unwrap_or(false) {
            let target = (0..cl).rev().find(|&l| !mask[l]).unwrap_or(0);
            let le = self.line_end(target);
            self.caret = le.min(self.text.len());
            self.anchor = self.caret;
        }
    }

    fn fold_depth_of(&self, line: usize) -> usize {
        let mut depth = 0i32;
        for l in 0..=line.min(self.line_count().saturating_sub(1)) {
            let raw = self.line_text(l);
            if l == line {
                break;
            }
            depth += raw.bytes().filter(|&b| b == b'{').count() as i32 - raw.bytes().filter(|&b| b == b'}').count() as i32;
        }
        depth.max(0) as usize
    }

    /// Folds every block at the nesting level of the caret line.
    pub fn fold_current_level(&mut self) {
        let folds = self.fold_ranges();
        if folds.is_empty() {
            return;
        }
        let cl = self.line_of(self.caret);
        // depth of the innermost block containing the caret
        let mut target_depth = usize::MAX;
        let mut innermost: Option<(u32, u32)> = None;
        for &(s, e) in &folds {
            if s as usize <= cl && cl <= e as usize {
                if innermost.map(|(is, ie)| (e - s) < (ie - is)).unwrap_or(true) {
                    innermost = Some((s, e));
                }
            }
        }
        if innermost.is_some() {
            target_depth = self.fold_depth_of(innermost.unwrap().0 as usize);
        }
        for &(s, _) in &folds {
            let keep = if target_depth != usize::MAX { self.fold_depth_of(s as usize) == target_depth } else { s as usize == cl };
            if keep && !self.collapsed.contains(&s) {
                self.collapsed.push(s);
            }
        }
        self.collapse_caret_if_hidden();
    }

    /// Unfolds every folded block at the nesting level of the caret line.
    pub fn unfold_current_level(&mut self) {
        let folds = self.fold_ranges();
        let cl = self.line_of(self.caret);
        let mut innermost: Option<(u32, u32)> = None;
        for &(s, e) in &folds {
            if s as usize <= cl && cl <= e as usize {
                if innermost.map(|(is, ie)| (e - s) < (ie - is)).unwrap_or(true) {
                    innermost = Some((s, e));
                }
            }
        }
        let target_depth = innermost.map(|(s, _)| self.fold_depth_of(s as usize));
        let old = std::mem::take(&mut self.collapsed);
        self.collapsed = old
            .into_iter()
            .filter(|&h| {
                let d = self.fold_depth_of(h as usize);
                !(Some(d) == target_depth || (innermost.is_none() && h as usize == cl))
            })
            .collect();
        self.hidden.clear();
    }

    /// View > Hide Lines: hides the lines touched by the selection (at least the current line).
    pub fn hide_selection_lines(&mut self) {
        let (l1, l2) = if self.sel_range().is_some() {
            let (a, b) = self.sel_range().unwrap();
            (self.line_of(a), self.line_of(b.saturating_sub(1).max(a)))
        } else {
            let l = self.line_of(self.caret);
            (l, l)
        };
        let start = if l1 == 0 { 1 } else { l1 };
        if l2 >= start && self.lines.len() > 2 {
            self.hidden.push((start as u32, l2 as u32));
            self.collapse_caret_if_hidden();
        }
    }

    pub fn add_style(&mut self, start: usize, end: usize, idx: u8) {
        if end > start && end <= self.text.len() {
            self.styles.push((start, end, idx));
        }
    }

    pub fn clear_style(&mut self, idx: Option<u8>) {
        match idx {
            Some(k) => self.styles.retain(|s| s.2 != k),
            None => self.styles.clear(),
        }
    }

    /// Ranges of one style (idx 5 = find mark) sorted by start position.
    pub fn styled_ranges(&self, idx: u8) -> Vec<(usize, usize)> {
        let mut v: Vec<(usize, usize)> = self.styles.iter().filter(|s| s.2 == idx).map(|s| (s.0, s.1)).collect();
        v.sort_unstable();
        v
    }

    /// Jumps the caret to the next / previous change position in the change history.
    pub fn jump_change(&mut self, next: bool) -> bool {
        self.change_marks.sort_unstable();
        self.change_marks.dedup();
        let c = self.caret.min(self.text.len());
        let target = if next {
            self.change_marks.iter().copied().find(|&m| m > c).or_else(|| self.change_marks.first().copied())
        } else {
            self.change_marks.iter().rev().copied().find(|&m| m < c).or_else(|| self.change_marks.last().copied())
        };
        if let Some(m) = target {
            self.caret = self.clamp_pos(m);
            self.anchor = self.caret;
            true
        } else {
            false
        }
    }

    pub fn clear_changes(&mut self) {
        self.change_marks.clear();
    }

    /// Selects the text between the innermost {} / [] / () pair surrounding the caret.
    pub fn select_between_brackets(&mut self) -> bool {
        let t = self.text.as_bytes();
        if t.is_empty() {
            return false;
        }
        let c = self.caret.min(t.len() - 1);
        let mut best: Option<(usize, usize)> = None;
        for &(o, cl) in &[(b'(', b')'), (b'[', b']'), (b'{', b'}')] {
            let mut depth = 0i32;
            let mut open_pos = None;
            let mut i = c as isize;
            while i >= 0 {
                let b = t[i as usize];
                if b == cl {
                    depth += 1;
                } else if b == o {
                    if depth == 0 {
                        open_pos = Some(i as usize);
                        break;
                    }
                    depth -= 1;
                }
                i -= 1;
            }
            if let Some(op) = open_pos {
                let mut depth = 0i32;
                let mut j = op;
                while j < t.len() {
                    if t[j] == o {
                        depth += 1;
                    } else if t[j] == cl {
                        depth -= 1;
                        if depth == 0 {
                            if op <= c && c <= j && best.map(|(bo, _)| op > bo).unwrap_or(true) {
                                best = Some((op, j));
                            }
                            break;
                        }
                    }
                    j += 1;
                }
            }
        }
        if let Some((op, cl)) = best {
            self.anchor = op + 1;
            self.caret = cl;
            true
        } else {
            false
        }
    }

    pub fn trim_lines(&mut self, leading: bool, trailing: bool, eol_to_space: bool) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let mut out_lines: Vec<String> = Vec::new();
        for l in l1..=l2 {
            let mut t = self.line_text(l).to_string();
            if leading {
                t = t.trim_start_matches(|c| c == ' ' || c == '\t').to_string();
            }
            if trailing {
                t = t.trim_end_matches(|c| c == ' ' || c == '\t').to_string();
            }
            if eol_to_space {
                t.push(' ');
            }
            out_lines.push(t);
        }
        let new = out_lines.join("\n");
        let caret_off = self.caret.saturating_sub(s);
        let anchor_off = self.anchor.saturating_sub(s);
        self.apply_edit(s, e, &new, true);
        self.caret = (s + caret_off).min(s + new.len());
        self.anchor = (s + anchor_off).min(s + new.len());
    }

    pub fn tabs_to_spaces(&mut self, tab_size: usize) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let mut out_lines: Vec<String> = Vec::new();
        for l in l1..=l2 {
            let t = self.line_text(l);
            let mut o = String::new();
            let mut col = 0usize;
            for c in t.chars() {
                if c == '\t' {
                    let n = tab_size - (col % tab_size);
                    for _ in 0..n {
                        o.push(' ');
                    }
                    col += n;
                } else {
                    o.push(c);
                    col += 1;
                }
            }
            out_lines.push(o);
        }
        let new = out_lines.join("\n");
        self.apply_edit(s, e, &new, true);
        self.caret = self.clamp_pos(s + self.caret.saturating_sub(s));
    }

    pub fn spaces_to_tabs(&mut self, tab_size: usize, leading_only: bool) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let mut out_lines: Vec<String> = Vec::new();
        for l in l1..=l2 {
            let t = self.line_text(l);
            if leading_only {
                let ws_len = t.len() - t.trim_start_matches(' ').len();
                let ws = &t[..ws_len];
                let rest = &t[ws_len..];
                let mut o = String::new();
                let mut col = 0;
                let mut spaces = 0usize;
                for c in ws.chars() {
                    spaces += 1;
                    if col + spaces == tab_size {
                        o.push('\t');
                        spaces = 0;
                        col = 0;
                    } else if spaces == tab_size {
                        o.push('\t');
                        spaces = 0;
                        col = 0;
                    } else {
                        col += 1;
                    }
                }
                for _ in 0..spaces {
                    o.push(' ');
                }
                o.push_str(rest);
                out_lines.push(o);
            } else {
                let mut o = String::new();
                let mut spaces = 0usize;
                for c in t.chars() {
                    if c == ' ' {
                        spaces += 1;
                        if spaces == tab_size {
                            o.push('\t');
                            spaces = 0;
                        }
                    } else {
                        for _ in 0..spaces {
                            o.push(' ');
                        }
                        spaces = 0;
                        o.push(c);
                    }
                }
                for _ in 0..spaces {
                    o.push(' ');
                }
                out_lines.push(o);
            }
        }
        let new = out_lines.join("\n");
        self.apply_edit(s, e, &new, true);
        self.caret = self.clamp_pos(s + self.caret.saturating_sub(s));
    }

    pub fn sort_lines(&mut self, mode: SortMode) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let mut v: Vec<&str> = (l1..=l2).map(|l| self.line_text(l)).collect();
        match mode {
            SortMode::Asc => v.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then(a.cmp(b))),
            SortMode::Desc => v.sort_by(|a, b| b.to_lowercase().cmp(&a.to_lowercase()).then(b.cmp(a))),
            SortMode::AscCase => v.sort(),
            SortMode::DescCase => v.sort_by(|a, b| b.cmp(a)),
            SortMode::IntAsc => v.sort_by_key(|s| s.trim().parse::<i64>().unwrap_or(0)),
            SortMode::IntDesc => v.sort_by_key(|s| std::cmp::Reverse(s.trim().parse::<i64>().unwrap_or(0))),
            SortMode::LenAsc => v.sort_by_key(|s| s.len()),
            SortMode::LenDesc => v.sort_by_key(|s| std::cmp::Reverse(s.len())),
            SortMode::Reverse => v.reverse(),
            SortMode::DecimalAsc => v.sort_by(|a, b| parse_decimal(a, '.').partial_cmp(&parse_decimal(b, '.')).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(b))),
            SortMode::DecimalDesc => v.sort_by(|a, b| parse_decimal(b, '.').partial_cmp(&parse_decimal(a, '.')).unwrap_or(std::cmp::Ordering::Equal).then(b.cmp(a))),
            SortMode::DecimalCommaAsc => v.sort_by(|a, b| parse_decimal(a, ',').partial_cmp(&parse_decimal(b, ',')).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(b))),
            SortMode::DecimalCommaDesc => v.sort_by(|a, b| parse_decimal(b, ',').partial_cmp(&parse_decimal(a, ',')).unwrap_or(std::cmp::Ordering::Equal).then(b.cmp(a))),
            SortMode::Random => {
                // Fisher-Yates with a small time-seeded xorshift; no external crate needed.
                let mut seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x9E3779B97F4A7C15) | 1;
                let mut next = move || {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    seed
                };
                for i in (1..v.len()).rev() {
                    let j = (next() % (i as u64 + 1)) as usize;
                    v.swap(i, j);
                }
            }
        }
        let new = v.join("\n");
        self.apply_edit(s, e, &new, true);
        self.caret = s;
        self.anchor = s;
    }

    pub fn remove_duplicates(&mut self, consecutive_only: bool) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let lines: Vec<&str> = (l1..=l2).map(|l| self.line_text(l)).collect();
        let mut out: Vec<&str> = Vec::new();
        if consecutive_only {
            for l in lines {
                if out.last().map(|x| *x == l).unwrap_or(false) {
                    continue;
                }
                out.push(l);
            }
        } else {
            let mut seen = std::collections::HashSet::new();
            for l in lines {
                if seen.insert(l) {
                    out.push(l);
                }
            }
        }
        let new = out.join("\n");
        self.apply_edit(s, e, &new, true);
        self.caret = s;
        self.anchor = s;
    }

    pub fn remove_empty_lines(&mut self, blank_chars: bool) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let lines: Vec<&str> = (l1..=l2).map(|l| self.line_text(l)).collect();
        let out: Vec<&str> = lines
            .into_iter()
            .filter(|l| {
                if blank_chars {
                    !l.trim().is_empty()
                } else {
                    !l.is_empty()
                }
            })
            .collect();
        let new = out.join("\n");
        self.apply_edit(s, e, &new, true);
        self.caret = s;
        self.anchor = s;
    }

    pub fn join_lines(&mut self) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        if l2 <= l1 {
            return;
        }
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let mut out = String::new();
        for l in l1..=l2 {
            let t = self.line_text(l).trim();
            if !out.is_empty() && !t.is_empty() {
                out.push(' ');
            }
            out.push_str(t);
        }
        self.apply_edit(s, e, &out, true);
        self.caret = s + out.len();
        self.anchor = s;
    }

    pub fn split_lines(&mut self) {
        if self.read_only {
            return;
        }
        let (l1, l2) = self.sel_line_range();
        let s = self.line_start(l1);
        let e = self.line_end(l2);
        let mut out: Vec<String> = Vec::new();
        for l in l1..=l2 {
            for part in self.line_text(l).split(',') {
                out.push(part.trim().to_string());
            }
        }
        let new = out.join("\n");
        self.apply_edit(s, e, &new, true);
        self.caret = s;
        self.anchor = s;
    }

    // ---- block comment state cache for the highlighter -----------------------

    pub fn block_state(&mut self, line: usize, lang: Lang) -> bool {
        if self.block_states.len() > line {
            return self.block_states[line] != 0;
        }
        let mut i = self.block_states.len();
        let mut state = if i == 0 {
            false
        } else {
            self.block_states[i - 1] != 0
        };
        // note: block_states[i] stores the state at the START of line i.
        // Recompute correctly: state at start of line 0 is false.
        if i == 0 {
            state = false;
        } else {
            // state at the start of line i was stored by the tokenize of line i-1 in `state`
            // which we track by re-tokenizing only when needed.
            state = self.block_states[i - 1] != 0;
        }
        let mut guard = 0usize;
        while i <= line && guard < 200_000 {
            if i == 0 {
                self.block_states.push(0);
                i += 1;
                continue;
            }
            let prev_in = self.block_states[i - 1] != 0;
            let prev_line = self.line_text(i - 1);
            let (_, out) = tokenize(lang, prev_line, prev_in);
            self.block_states.push(if out { 1 } else { 0 });
            i += 1;
            guard += 1;
        }
        self.block_states.get(line).map(|&s| s != 0).unwrap_or(false)
    }

    pub fn ensure_wrap_prefix(&mut self, cols: usize, tab_size: usize) {
        if cols == 0 {
            return;
        }
        if self.wrap_cols == cols && self.wrap_prefix.len() == self.lines.len() + 1 {
            return;
        }
        self.wrap_cols = cols;
        self.wrap_prefix.clear();
        self.wrap_prefix.reserve(self.lines.len() + 1);
        let mut acc: u32 = 0;
        self.wrap_prefix.push(0);
        let b = self.text.as_bytes();
        let mut idx = 0usize;
        for line in 0..self.lines.len() {
            let s = self.lines[line] as usize;
            let e = if line + 1 < self.lines.len() { self.lines[line + 1] as usize - 1 } else { b.len() };
            let mut col = 0usize;
            let mut rows = 1u32;
            let mut i = s;
            while i < e {
                let c = b[i];
                if c == b'\t' {
                    let adv = tab_size - (col % tab_size);
                    col += adv;
                    i += 1;
                } else if c < 0x80 {
                    col += 1;
                    i += 1;
                } else if c < 0xE0 {
                    col += 1;
                    i += 2;
                } else if c < 0xF0 {
                    col += 2;
                    i += 3;
                } else {
                    col += 2;
                    i += 4;
                }
                if col >= cols {
                    rows += 1;
                    col = 0;
                }
            }
            let _ = idx;
            idx = i;
            acc = acc.saturating_add(rows);
            self.wrap_prefix.push(acc);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortMode {
    Asc,
    Desc,
    AscCase,
    DescCase,
    IntAsc,
    IntDesc,
    LenAsc,
    LenDesc,
    Reverse,
    DecimalAsc,
    DecimalDesc,
    DecimalCommaAsc,
    DecimalCommaDesc,
    Random,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> Document {
        let mut d = Document::new_untitled(1, 1, Eol::Crlf, Encoding::Utf8, Lang::Normal);
        d.text = text.to_string();
        d.lines = build_lines(&d.text);
        d.caret = 0;
        d.anchor = 0;
        d
    }

    #[test]
    fn replacing_large_multiline_selection_keeps_line_table_valid() {
        // Regression: select-all + paste over a multi-line document used to compute the touched
        // line range against the already-shrunk text, wrapping line starts and panicking.
        let mut d = doc("line one\nline two\nline three\nline four");
        d.anchor = 0;
        d.caret = d.text.len();
        d.replace_selection("short");
        assert_eq!(d.text, "short");
        assert_eq!(d.lines, vec![0]);
        assert_eq!(d.line_text(0), "short");
        // Grow again with multi-line text and shrink once more.
        d.anchor = 0;
        d.caret = d.text.len();
        d.replace_selection("a\nb\nc\nd\ne");
        assert_eq!(d.lines, build_lines(&d.text));
        assert_eq!(d.line_count(), 5);
        d.anchor = 2;
        d.caret = d.text.len();
        d.replace_selection("x");
        assert_eq!(d.text, "a\nx");
        assert_eq!(d.lines, vec![0, 2]);
        assert_eq!(d.line_text(1), "x");
    }

    #[test]
    fn insert_undo_redo() {
        let mut d = doc("hello world");
        d.caret = 5;
        d.anchor = 5;
        d.insert_text(",");
        assert_eq!(d.text, "hello, world");
        assert!(d.undo());
        assert_eq!(d.text, "hello world");
        assert!(d.redo());
        assert_eq!(d.text, "hello, world");
        assert_eq!(d.caret, 6);
    }

    #[test]
    fn line_index_tracks_edits() {
        let mut d = doc("one\ntwo\nthree");
        assert_eq!(d.line_count(), 3);
        assert_eq!(d.line_of(4), 1);
        assert_eq!(d.col_of(6, 4), 2);
        let tabbed = doc("\ta\tb");
        assert_eq!(tabbed.col_of(2, 4), 5, "SCI_GETCOLUMN expands tabs to tab stops");
        assert_eq!(tabbed.col_of(3, 4), 8);
        d.apply_edit(3, 4, "\n\n", true);
        assert_eq!(d.line_count(), 4);
        assert_eq!(d.line_text(1), "");
        assert_eq!(d.line_text(2), "two");
        assert_eq!(d.line_text(3), "three");
    }

    #[test]
    fn line_operations() {
        let mut d = doc("b\na\nc\nb");
        d.caret = 0;
        d.anchor = d.text.len();
        d.sort_lines(SortMode::Asc);
        assert_eq!(d.text, "a\nb\nb\nc");
        d.caret = 0;
        d.anchor = d.text.len();
        d.remove_duplicates(false);
        assert_eq!(d.text, "a\nb\nc");
        d.caret = 0;
        d.anchor = 0;
        d.duplicate_line();
        assert_eq!(d.text, "a\na\nb\nc");
        d.delete_lines();
        assert_eq!(d.text, "a\nb\nc");
        d.caret = 0;
        d.move_lines(false);
        assert_eq!(d.text, "b\na\nc");
    }

    #[test]
    fn comments_and_trim() {
        let mut d = doc("  x  \n  y  ");
        d.caret = 0;
        d.anchor = d.text.len();
        d.trim_lines(false, true, false);
        assert_eq!(d.text, "  x\n  y");
        d.anchor = 0;
        d.caret = d.text.len();
        d.toggle_line_comment("//");
        assert_eq!(d.text, "  // x\n  // y");
        d.anchor = 0;
        d.caret = d.text.len();
        d.toggle_line_comment("//");
        assert_eq!(d.text, "  x\n  y");
        d.anchor = 0;
        d.caret = 0;
        d.block_comment("/*", "*/", true);
        assert_eq!(d.text, "/*  x*/\n  y");
    }

    #[test]
    fn encodings_roundtrip() {
        let text = "héllo\nwörld\n";
        for enc in [Encoding::Utf8, Encoding::Utf8Bom, Encoding::Utf16Le, Encoding::Utf16Be] {
            for eol in [Eol::Crlf, Eol::Lf, Eol::Cr] {
                let bytes = encode_text(text, eol, enc);
                let (back, detected) = decode_bytes(&bytes);
                assert_eq!(detected, enc);
                assert_eq!(back, text.replace('\n', eol.seq()), "roundtrip failed for {:?} {:?}", enc, eol);
            }
        }
        let ansi = encode_text("café", Eol::Lf, Encoding::Ansi);
        assert_eq!(ansi, vec![b'c', b'a', b'f', 0xE9]);
    }

    #[test]
    fn scintilla_length_counts_crlf_as_two_bytes() {
        let mut d = doc("a\nb");
        d.eol = Eol::Crlf;
        assert_eq!(d.scintilla_length(), 4);
        d.eol = Eol::Lf;
        assert_eq!(d.scintilla_length(), 3);
        d.eol = Eol::Cr;
        assert_eq!(d.scintilla_length(), 3);
    }

    #[test]
    fn apply_multi_replaces_in_one_pass() {
        let mut d = doc("one two three");
        let edits = vec![(0, 3, "1".to_string()), (4, 7, "2".to_string()), (8, 13, "3".to_string())];
        d.apply_multi(&edits);
        assert_eq!(d.text, "1 2 3");
    }

    #[test]
    fn large_file_opens_quickly() {
        // Build a ~48 MB file with 2,000,000 lines, then measure a full open (read + decode + line index).
        let path = std::env::temp_dir().join("notepadx_large_test.txt");
        {
            use std::io::Write;
            let f = std::fs::File::create(&path).unwrap();
            let mut w = std::io::BufWriter::new(f);
            let line = b"0123456789012345678901234567890123456789 some text on this line\n";
            for i in 0..1_000_000u32 {
                w.write_all(line).unwrap();
                if i % 1000 == 0 {
                    writeln!(w, "line {}", i).unwrap();
                }
            }
        }
        let size = std::fs::metadata(&path).unwrap().len();
        let t = std::time::Instant::now();
        let d = Document::open(7, &path, 1024 * 1024 * 1024).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        println!("opened {} bytes / {} lines in {:.1} ms (internal {:.1} ms)", size, d.line_count(), ms, d.load_ms);
        assert!(d.line_count() > 1_000_000);
        assert!(ms < 5000.0, "large file open took too long: {:.1} ms", ms);
        let _ = std::fs::remove_file(&path);
    }
}

#[cfg(test)]
mod feature_tests {
    use super::*;

    fn d(text: &str) -> Document {
        let mut x = Document::new_untitled(1, 1, Eol::Crlf, Encoding::Utf8, Lang::C);
        x.text = text.to_string();
        x.lines = build_lines(&x.text);
        x
    }

    #[test]
    fn bookmark_line_operations() {
        let mut x = d("a\nb\nc\nd");
        x.bookmarks = vec![1, 3];
        assert_eq!(x.copy_bookmarked_lines(), "b\nd");
        x.paste_to_bookmarked_lines("X\r\nY\r\n");
        assert_eq!(x.text, "a\nX\nc\nY");
        assert!(x.bookmarks.is_empty());
        x.bookmarks = vec![0, 2];
        x.remove_non_bookmarked_lines();
        assert_eq!(x.text, "a\nc");
        x.bookmarks = vec![1];
        x.inverse_bookmarks();
        assert_eq!(x.bookmarks, vec![0]);
        x.bookmarks = vec![1];
        let cut = x.cut_bookmarked_lines();
        assert_eq!(cut, "c");
        assert_eq!(x.text, "a");
        let mut y = d("1\n2\n3\n4");
        y.bookmarks = vec![0, 2];
        y.inverse_bookmarks();
        assert_eq!(y.bookmarks, vec![1, 3]);
    }

    #[test]
    fn styles_follow_edits_and_can_be_cleared() {
        let mut x = d("hello world");
        x.add_style(0, 5, 0);
        x.add_style(6, 11, 5);
        x.apply_edit(0, 0, "XX", true);
        let r = x.styled_ranges(0);
        assert_eq!(r, vec![(2, 7)]);
        assert_eq!(&x.text[2..7], "hello");
        assert_eq!(x.styled_ranges(5), vec![(8, 13)]);
        x.apply_edit(2, 7, "hi", true);
        assert_eq!(x.text, "XXhi world");
        x.clear_style(Some(0));
        assert!(x.styled_ranges(0).is_empty());
        assert_eq!(x.styled_ranges(5), vec![(5, 10)]);
        assert_eq!(&x.text[5..10], "world");
        x.clear_style(None);
        assert!(x.styles.is_empty());
    }

    #[test]
    fn select_between_brackets_picks_innermost_pair() {
        let mut x = d("foo(bar[baz]qux)");
        x.caret = 10; // inside "baz"
        assert!(x.select_between_brackets());
        assert_eq!(x.selected_text().as_deref(), Some("baz"));
        x.caret = 5; // inside "bar[baz]qux"
        assert!(x.select_between_brackets());
        assert_eq!(x.selected_text().as_deref(), Some("bar[baz]qux"));
        let mut y = d("no brackets here");
        y.caret = 3;
        assert!(!y.select_between_brackets());
    }

    #[test]
    fn decimal_and_random_sorts() {
        let mut x = d("10.5\n2.25\n3");
        x.anchor = 0;
        x.caret = x.text.len();
        x.sort_lines(SortMode::DecimalAsc);
        assert_eq!(x.text, "2.25\n3\n10.5");
        let mut y = d("1,5\n0,25\n10,0");
        y.anchor = 0;
        y.caret = y.text.len();
        y.sort_lines(SortMode::DecimalCommaDesc);
        assert_eq!(y.text, "10,0\n1,5\n0,25");
        let mut z = d("a\nb\nc\nd\ne\nf");
        z.anchor = 0;
        z.caret = z.text.len();
        z.sort_lines(SortMode::Random);
        let mut got: Vec<&str> = z.text.split('\n').collect();
        got.sort_unstable();
        assert_eq!(got, vec!["a", "b", "c", "d", "e", "f"], "random sort must keep every line");
    }

    #[test]
    fn comment_uncomment_indent_and_eol_trim() {
        let mut x = d("one\ntwo");
        x.anchor = 0;
        x.caret = x.text.len();
        x.comment_lines("//");
        assert_eq!(x.text, "// one\n// two");
        x.uncomment_lines("//");
        assert_eq!(x.text, "one\ntwo");
        x.anchor = 0;
        x.caret = x.text.len();
        x.indent_lines(true, 4, true);
        assert_eq!(x.text, "    one\n    two");
        x.anchor = 0;
        x.caret = x.text.len();
        x.indent_lines(false, 4, true);
        assert_eq!(x.text, "one\ntwo");
        let mut y = d("  alpha  \n\tbeta\t");
        y.anchor = 0;
        y.caret = y.text.len();
        y.trim_both_eol_space();
        assert_eq!(y.text, "alpha beta");
    }

    #[test]
    fn change_history_tracks_edits_and_jumps() {
        let mut x = d("abc");
        x.caret = 3;
        x.anchor = 3;
        x.apply_edit(3, 3, "def", true);
        x.caret = 0;
        x.anchor = 0;
        assert!(x.jump_change(true));
        assert!(x.caret > 0);
        x.clear_changes();
        assert!(!x.jump_change(true));
    }

    #[test]
    fn charsets_decode_with_encoding_and_eol_normalisation() {
        // Bytes "Caf\xE9" decoded as Windows-1252 give "Café"; as UTF-8 they are invalid.
        let bytes = [b'C', b'a', b'f', 0xE9];
        assert_eq!(decode_with(&bytes, Encoding::Codepage(1252)), "Café");
        assert_eq!(decode_with(&bytes, Encoding::Codepage(1250)), "Café");
        assert!(decode_with(&bytes, Encoding::Utf8).contains('\u{FFFD}'));
        let enc = encode_text("Café", Eol::Lf, Encoding::Codepage(1252));
        assert_eq!(enc, bytes);
        assert_eq!(Encoding::Codepage(1252).label(), "Windows-1252");
    }

    #[test]
    fn brace_folding_hides_block_and_moves_caret_out() {
        let mut x = d("fn a() {\n    one();\n    two();\n}\nfn b() {\n    three();\n}\n");
        let folds = x.fold_ranges();
        assert_eq!(folds, vec![(0, 3), (4, 6)], "{:?}", folds);
        x.toggle_fold(0);
        assert_eq!(x.collapsed, vec![0]);
        assert_eq!(x.hidden_mask(), vec![false, true, true, true, false, false, false, false]);
        x.caret = x.line_start(2);
        x.collapse_caret_if_hidden();
        assert_eq!(x.line_of(x.caret), 0);
        x.fold_all();
        assert_eq!(x.collapsed, vec![0, 4]);
        x.unfold_all();
        assert!(!x.hidden_mask().iter().any(|&b| b));
        let mut y = d("a\nb\nc\nd\ne\nf\n");
        y.caret = y.line_start(2);
        y.anchor = y.caret;
        y.hide_selection_lines();
        assert!(y.hidden_mask()[2]);
        assert!(!y.hidden_mask()[1]);
        assert!(!y.hidden_mask()[3]);
    }

    #[test]
    fn python_folding_follows_indentation() {
        let mut p = Document::new_untitled(2, 2, Eol::Lf, Encoding::Utf8, Lang::Python);
        p.text = "def f():\n    if x:\n        a()\n        b()\n    c()\nd()\n".to_string();
        p.lines = build_lines(&p.text);
        let folds = p.fold_ranges();
        assert!(folds.contains(&(0, 4)), "{:?}", folds);
        assert!(folds.contains(&(1, 3)), "{:?}", folds);
        p.toggle_fold(0);
        let mask = p.hidden_mask();
        assert!(mask[1] && mask[2] && mask[3] && mask[4] && !mask[5]);
    }

    #[test]
    fn fold_all_then_edits_keep_hidden_ranges_valid() {
        let mut x = d("a {\n  b\n}\nc\nd\n");
        x.toggle_fold(0);
        assert!(x.hidden_mask()[1]);
        // inserting a line above the folded block shifts the collapsed header down
        x.apply_edit(0, 0, "// top\n", true);
        assert_eq!(x.collapsed, vec![1]);
        let mask = x.hidden_mask();
        assert!(!mask[0] && !mask[1] && mask[2] && !mask[4]);
    }

}
