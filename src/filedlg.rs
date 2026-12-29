// egui-drawn file dialogs (open, save, folder picker, program picker).
//
// These replace the former Win32 common dialogs so that every pixel of the interface is rendered
// by egui. The dialogs keep the classic Windows "Open / Save As" layout used by the rest of
// NotepadX: a places panel, a path bar, a details list (name, size, date modified), a file name
// field, a file type selector and the action buttons.
use crate::app::ui_font;
use crate::dlg::{self, DlgPal};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, Context, CursorIcon, Frame, Key, Layout, Margin, Painter, Pos2, Rect, RichText,
    Sense, Stroke, Ui,
};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileDialogKind {
    Open,
    Save,
    SelectFolder,
    SelectProgram,
}

#[derive(Clone, Copy, Debug)]
pub struct FileFilter {
    pub label: &'static str,
    /// Empty = every file name matches.
    pub exts: &'static [&'static str],
}

const SOURCE_EXTS: &[&str] = &[
    "c", "cpp", "h", "hpp", "rs", "py", "js", "ts", "java", "cs", "go", "php", "rb", "lua", "sql",
];

pub const OPEN_FILTERS: &[FileFilter] = &[
    FileFilter { label: "All types (*.*)", exts: &[] },
    FileFilter { label: "Text files (*.txt)", exts: &["txt"] },
    FileFilter {
        label: "Source files (*.c;*.cpp;*.h;*.rs;*.py;*.js;*.ts;*.java;*.cs;*.go;*.php;*.rb;*.lua;*.sql)",
        exts: SOURCE_EXTS,
    },
];

pub const SAVE_FILTERS: &[FileFilter] = &[
    FileFilter { label: "All types (*.*)", exts: &[] },
    FileFilter { label: "Text files (*.txt)", exts: &["txt"] },
];

pub const PROGRAM_FILTERS: &[FileFilter] = &[
    FileFilter { label: "Programs (*.exe)", exts: &["exe"] },
    FileFilter { label: "All types (*.*)", exts: &[] },
];

#[derive(Clone, Debug)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_drive: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

pub enum FileDialogOutcome {
    None,
    Accepted(PathBuf),
    Cancelled,
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Confirm {
    None,
    Accept(PathBuf),
    Navigate(PathBuf),
}

#[derive(Default)]
struct DialogAction {
    nav: Option<PathBuf>,
    up: bool,
    refresh: bool,
    go_typed: bool,
    confirm: bool,
    cancel: bool,
    accept: Option<PathBuf>,
}

pub struct FileDialogState {
    pub kind: FileDialogKind,
    pub title: String,
    pub dir: PathBuf,
    pub entries: Vec<FileEntry>,
    pub selected: Option<usize>,
    pub file_name: String,
    pub default_ext: String,
    pub filter_index: usize,
    pub typed_path: String,
    pub error: String,
    pub scroll: f32,
    pub focus_name: bool,
    pub focus_path: bool,
    pub overwrite: Option<PathBuf>,
    pub places: Vec<(String, PathBuf)>,
    pub drives: Vec<(String, PathBuf)>,
}

/// Removes the Win32 verbatim prefix that `std::fs::canonicalize` adds on Windows.
pub fn clean_path(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{}", rest))
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        p.to_path_buf()
    }
}

pub fn same_path(a: &Path, b: &Path) -> bool {
    a.as_os_str().to_string_lossy().to_lowercase() == b.as_os_str().to_string_lossy().to_lowercase()
}

pub fn ext_matches(exts: &[&str], path: &Path) -> bool {
    if exts.is_empty() {
        return true;
    }
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => {
            let lower = ext.to_lowercase();
            exts.iter().any(|e| *e == lower)
        }
        None => false,
    }
}

/// Appends the dialog's default extension when the typed name has none.
pub fn with_default_ext(dir: &Path, name: &str, default_ext: &str) -> PathBuf {
    let raw = PathBuf::from(name);
    let mut path = if raw.is_absolute() { raw } else { dir.join(&raw) };
    let ext = default_ext.trim_start_matches('.');
    if !ext.is_empty() && path.extension().is_none() {
        let stem = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        path.set_file_name(format!("{}.{}", stem, ext));
    }
    path
}

/// Lists `dir` for the file dialog: directories first, then files, each sorted case-insensitively.
/// `all_files` keeps files that do not match the active filter (Save / Select Folder dialogs).
pub fn list_dir(dir: &Path, filters: &[FileFilter], filter_index: usize, all_files: bool) -> Result<Vec<FileEntry>, String> {
    let reader = std::fs::read_dir(dir).map_err(|e| format!("Cannot open \"{}\": {}", dir.display(), e))?;
    let filter = filters.get(filter_index).copied().unwrap_or(FileFilter { label: "", exts: &[] });
    let mut out: Vec<FileEntry> = Vec::new();
    for item in reader.flatten() {
        let path = item.path();
        let name = match item.file_name().into_string() {
            Ok(n) => n,
            Err(_) => item.file_name().to_string_lossy().into_owned(),
        };
        if name == "." || name == ".." || name.is_empty() {
            continue;
        }
        let md = item.metadata().ok();
        let is_dir = md.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        if !is_dir && !all_files && !ext_matches(filter.exts, &path) {
            continue;
        }
        let (size, modified) = match &md {
            Some(m) if !is_dir => (m.len(), m.modified().ok()),
            Some(m) => (0, m.modified().ok()),
            None => (0, None),
        };
        out.push(FileEntry { name, path, is_dir, is_drive: false, size, modified });
    }
    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

pub fn quick_places() -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = Vec::new();
    let home = std::env::var("USERPROFILE").ok().map(PathBuf::from);
    if let Some(h) = &home {
        if h.is_dir() {
            v.push(("Home".to_string(), h.clone()));
        }
        for (label, sub) in [("Desktop", "Desktop"), ("Documents", "Documents"), ("Downloads", "Downloads")] {
            let p = h.join(sub);
            if p.is_dir() {
                v.push((label.to_string(), p));
            }
        }
    }
    v
}

/// Lists drive letters without touching the drives themselves. Probing every letter with
/// `Path::exists` can stall for a long time on disconnected network shares, so the letters come
/// from `GetLogicalDrives` (a pure bitmask query) and network/unknown drives are skipped.
#[cfg(windows)]
pub fn drive_roots() -> Vec<(String, PathBuf)> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLogicalDrives() -> u32;
        fn GetDriveTypeW(lp_root_path_name: *const u16) -> u32;
    }
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    const DRIVE_CDROM: u32 = 5;
    const DRIVE_RAMDISK: u32 = 6;
    let mut v = Vec::new();
    let mask = unsafe { GetLogicalDrives() };
    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root = format!("{}:\\", letter);
        let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
        let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
        if matches!(kind, DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_CDROM | DRIVE_RAMDISK) {
            v.push((format!("{}:", letter), PathBuf::from(root)));
        }
    }
    v
}

#[cfg(not(windows))]
pub fn drive_roots() -> Vec<(String, PathBuf)> {
    vec![("/".to_string(), PathBuf::from("/"))]
}

/// Days since 1970-01-01 to a proleptic Gregorian (year, month, day) date.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// "YYYY-MM-DD HH:MM" in UTC (no third-party time crate is needed for a details column).
pub fn format_time(t: Option<SystemTime>) -> String {
    let Some(t) = t else { return String::new() };
    let secs = match t.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(_) => return String::new(),
    };
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400) as u64;
    let (y, m, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02} {:02}:{:02}", y, m, d, rem / 3600, (rem % 3600) / 60)
}

pub fn format_size(n: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let f = n as f64;
    if n < 1024 {
        "1 KB".to_string()
    } else if f < MB {
        format!("{} KB", ((n + 1023) / 1024).max(1))
    } else if f < GB {
        format!("{:.1} MB", f / MB)
    } else {
        format!("{:.2} GB", f / GB)
    }
}

fn sel_bg(dp: &DlgPal) -> Color32 {
    if dp.dark {
        Color32::from_rgb(0x2A, 0x5A, 0x82)
    } else {
        Color32::from_rgb(0xCC, 0xE8, 0xFF)
    }
}

fn sel_fg(dp: &DlgPal) -> Color32 {
    if dp.dark {
        Color32::WHITE
    } else {
        dp.fg
    }
}

fn elide(ui: &Ui, text: &str, font: &egui::FontId, max_w: f32) -> String {
    if max_w <= 4.0 {
        return String::new();
    }
    let width = |s: &str| ui.fonts(|f| f.layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE).size().x);
    if width(text) <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let cand: String = chars[..mid].iter().collect::<String>() + "...";
        if width(&cand) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    chars[..lo].iter().collect::<String>() + "..."
}

fn draw_folder(p: &Painter, c: Pos2, dp: &DlgPal) {
    let (body, tab, edge) = if dp.dark {
        (Color32::from_rgb(0xC9, 0xA0, 0x3A), Color32::from_rgb(0xD9, 0xB4, 0x4E), Color32::from_rgb(0x7A, 0x5E, 0x1A))
    } else {
        (Color32::from_rgb(0xF7, 0xD2, 0x6B), Color32::from_rgb(0xFB, 0xE3, 0x9A), Color32::from_rgb(0xB9, 0x93, 0x2B))
    };
    let tab_r = Rect::from_min_max(pos2(c.x - 7.0, c.y - 6.0), pos2(c.x - 1.0, c.y - 3.0));
    p.rect_filled(tab_r, 1.0, tab);
    let body_r = Rect::from_min_max(pos2(c.x - 7.0, c.y - 4.0), pos2(c.x + 7.0, c.y + 5.0));
    p.rect_filled(body_r, 1.0, body);
    p.rect_stroke(body_r, 1.0, Stroke::new(1.0_f32, edge));
    p.line_segment([pos2(body_r.left() + 1.5, body_r.top() + 1.5), pos2(body_r.right() - 1.5, body_r.top() + 1.5)], Stroke::new(1.0_f32, tab));
}

fn draw_drive(p: &Painter, c: Pos2, dp: &DlgPal) {
    let (body, edge) = if dp.dark {
        (Color32::from_rgb(0x8A, 0x8F, 0x98), Color32::from_rgb(0x55, 0x59, 0x60))
    } else {
        (Color32::from_rgb(0xC8, 0xCC, 0xD4), Color32::from_rgb(0x7A, 0x7F, 0x88))
    };
    let r = Rect::from_min_max(pos2(c.x - 8.0, c.y - 4.5), pos2(c.x + 8.0, c.y + 4.5));
    p.rect_filled(r, 1.5, body);
    p.rect_stroke(r, 1.5, Stroke::new(1.0_f32, edge));
    p.line_segment([pos2(r.left() + 2.0, r.bottom() - 2.5), pos2(r.right() - 6.0, r.bottom() - 2.5)], Stroke::new(1.2_f32, edge));
    p.circle_filled(pos2(r.right() - 3.0, r.bottom() - 2.5), 1.2, Color32::from_rgb(0x3C, 0xC8, 0x5A));
}

fn draw_page(p: &Painter, c: Pos2, dp: &DlgPal, accent: bool) {
    let (paper, edge) = if dp.dark {
        (Color32::from_rgb(0xE6, 0xE6, 0xE6), Color32::from_rgb(0x9A, 0x9A, 0x9A))
    } else {
        (Color32::WHITE, Color32::from_rgb(0x7A, 0x7A, 0x7A))
    };
    let r = Rect::from_min_max(pos2(c.x - 5.5, c.y - 7.5), pos2(c.x + 5.5, c.y + 7.5));
    p.rect_filled(r, 1.0, paper);
    p.rect_stroke(r, 1.0, Stroke::new(1.0_f32, edge));
    let line = if accent {
        if dp.dark {
            Color32::from_rgb(0x6C, 0xA8, 0xDC)
        } else {
            Color32::from_rgb(0x2F, 0x6F, 0xC0)
        }
    } else {
        edge
    };
    for i in 0..3 {
        let y = c.y - 3.5 + i as f32 * 3.0;
        p.line_segment([pos2(c.x - 3.0, y), pos2(c.x + 3.0, y)], Stroke::new(1.0_f32, line));
    }
}

fn draw_entry_icon(p: &Painter, c: Pos2, e: &FileEntry, dp: &DlgPal) {
    if e.is_drive {
        draw_drive(p, c, dp);
    } else if e.is_dir {
        draw_folder(p, c, dp);
    } else {
        let accent = ext_matches(SOURCE_EXTS, &e.path) || ext_matches(&["txt", "md"], &e.path);
        draw_page(p, c, dp, accent);
    }
}

impl FileDialogState {
    pub fn new(kind: FileDialogKind, title: &str, dir: Option<&Path>, initial_name: &str, default_ext: &str) -> FileDialogState {
        let cwd = std::env::current_dir().unwrap_or_default();
        let start = dir
            .filter(|p| p.is_dir())
            .map(|p| if p.is_absolute() { p.to_path_buf() } else { cwd.join(p) })
            .map(|p| clean_path(&p))
            .or_else(|| {
                std::env::var("USERPROFILE")
                    .ok()
                    .map(|h| PathBuf::from(h).join("Documents"))
                    .filter(|p| p.is_dir())
            })
            .or_else(|| std::env::var("USERPROFILE").ok().map(PathBuf::from).filter(|p| p.is_dir()))
            .or_else(|| Some(cwd))
            .unwrap_or_else(|| PathBuf::from("C:\\"));
        let mut st = FileDialogState {
            kind,
            title: title.to_string(),
            dir: start.clone(),
            entries: Vec::new(),
            selected: None,
            file_name: initial_name.to_string(),
            default_ext: default_ext.to_string(),
            filter_index: 0,
            typed_path: start.display().to_string(),
            error: String::new(),
            scroll: 0.0,
            focus_name: kind != FileDialogKind::SelectFolder,
            focus_path: false,
            overwrite: None,
            places: quick_places(),
            drives: drive_roots(),
        };
        st.refresh();
        st
    }

    pub fn filters(&self) -> &'static [FileFilter] {
        match self.kind {
            FileDialogKind::Open | FileDialogKind::SelectFolder => OPEN_FILTERS,
            FileDialogKind::Save => SAVE_FILTERS,
            FileDialogKind::SelectProgram => PROGRAM_FILTERS,
        }
    }

    fn shows_files_filtered(&self) -> bool {
        matches!(self.kind, FileDialogKind::Open | FileDialogKind::SelectProgram)
    }

    fn refresh(&mut self) {
        match list_dir(&self.dir, self.filters(), self.filter_index, !self.shows_files_filtered()) {
            Ok(entries) => {
                self.entries = entries;
                self.selected = None;
            }
            Err(e) => {
                self.entries.clear();
                self.selected = None;
                self.error = e;
            }
        }
    }

    fn refresh_keep(&mut self) {
        let sel = self.selected.and_then(|i| self.entries.get(i)).map(|e| e.path.clone());
        match list_dir(&self.dir, self.filters(), self.filter_index, !self.shows_files_filtered()) {
            Ok(entries) => {
                self.entries = entries;
                self.selected = sel.and_then(|p| self.entries.iter().position(|e| same_path(&e.path, &p)));
            }
            Err(e) => {
                self.entries.clear();
                self.selected = None;
                self.error = e;
            }
        }
    }

    pub fn set_dir(&mut self, dir: &Path) {
        let target = clean_path(dir);
        self.dir = target;
        self.typed_path = self.dir.display().to_string();
        self.selected = None;
        self.scroll = 0.0;
        self.error.clear();
        if self.kind != FileDialogKind::Save {
            self.file_name.clear();
        }
        self.refresh();
    }

    fn up(&mut self) {
        if let Some(p) = self.dir.parent() {
            let p = p.to_path_buf();
            self.set_dir(&p);
        }
    }

    fn go_typed(&mut self) {
        let raw = self.typed_path.trim().trim_matches('"').to_string();
        if raw.is_empty() {
            self.typed_path = self.dir.display().to_string();
            return;
        }
        let p = PathBuf::from(&raw);
        let p = if p.is_absolute() { p } else { self.dir.join(&p) };
        if p.is_dir() {
            self.set_dir(&p);
        } else if p.is_file() {
            let parent = p.parent().map(|x| x.to_path_buf());
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if let Some(parent) = parent {
                self.set_dir(&parent);
            }
            self.file_name = name.clone();
            self.selected = self.entries.iter().position(|e| e.name.eq_ignore_ascii_case(&name));
            self.error.clear();
        } else {
            self.error = format!("The path \"{}\" was not found.", raw);
            self.typed_path = self.dir.display().to_string();
        }
    }

    fn confirm(&mut self) -> Confirm {
        self.error.clear();
        if self.kind == FileDialogKind::SelectFolder {
            let folder = if let Some(i) = self.selected {
                let e = &self.entries[i];
                if e.is_dir {
                    e.path.clone()
                } else {
                    e.path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| self.dir.clone())
                }
            } else {
                self.dir.clone()
            };
            return Confirm::Accept(folder);
        }
        let raw = self.file_name.trim().to_string();
        if raw.is_empty() {
            self.error = "Please enter a file name.".to_string();
            return Confirm::None;
        }
        let typed = PathBuf::from(&raw);
        let mut path = if typed.is_absolute() { typed } else { self.dir.join(&raw) };
        if path.is_dir() {
            if self.kind == FileDialogKind::Save {
                self.file_name.clear();
            }
            return Confirm::Navigate(path);
        }
        match self.kind {
            FileDialogKind::Open | FileDialogKind::SelectProgram => {
                if path.is_file() {
                    Confirm::Accept(clean_path(&path))
                } else {
                    self.error = format!("The file \"{}\" does not exist.", raw);
                    Confirm::None
                }
            }
            FileDialogKind::Save => {
                path = with_default_ext(&self.dir, &raw, &self.default_ext);
                if path.is_dir() {
                    return Confirm::Navigate(path);
                }
                if let Some(parent) = path.parent() {
                    if !parent.as_os_str().is_empty() && !parent.is_dir() {
                        self.error = format!("The folder \"{}\" does not exist.", parent.display());
                        return Confirm::None;
                    }
                }
                if path.exists() {
                    self.overwrite = Some(clean_path(&path));
                    Confirm::None
                } else {
                    Confirm::Accept(clean_path(&path))
                }
            }
            FileDialogKind::SelectFolder => unreachable!(),
        }
    }

    fn title_button(&self) -> &'static str {
        match self.kind {
            FileDialogKind::Open => "Open",
            FileDialogKind::Save => "Save",
            FileDialogKind::SelectFolder => "Select Folder",
            FileDialogKind::SelectProgram => "Select",
        }
    }

    // ------------------------------------------------------------------ UI pieces

    fn ui_top_row(&mut self, ui: &mut Ui, dp: &DlgPal, act: &mut DialogAction) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
            dlg::wlabel(ui, dp, "Look in:", 56.0, 27.0);
            let up_enabled = self.dir.parent().is_some();
            let field_w = (ui.available_width() - 46.0 - 62.0 - 12.0).max(120.0);
            let pr = dlg::wfield(ui, dp, &mut self.typed_path, field_w, self.focus_path, "");
            if self.focus_path {
                self.focus_path = false;
            }
            if pr.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                act.go_typed = true;
            }
            if dlg::wbtn(ui, dp, "Up", 46.0, 27.0, up_enabled, false) {
                act.up = true;
            }
            if dlg::wbtn(ui, dp, "Refresh", 62.0, 27.0, true, false) {
                act.refresh = true;
            }
        });
    }

    fn ui_places(&mut self, ui: &mut Ui, dp: &DlgPal, h: f32, act: &mut DialogAction) {
        let w = 134.0;
        ui.allocate_ui_with_layout(vec2(w, h), Layout::top_down(Align::Min), |ui| {
            ui.set_width(w);
            ui.set_height(h);
            Frame::none()
                .fill(dp.input_bg)
                .stroke(Stroke::new(1.0_f32, dp.input_border))
                .inner_margin(Margin::same(4.0))
                .show(ui, |ui| {
                    ui.set_width(w - 10.0);
                    ui.set_height(h - 10.0);
                    ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                    let cap = |ui: &mut Ui, text: &str| {
                        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
                        ui.painter().text(pos2(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, text, ui_font(11.0), dp.disabled);
                    };
                    cap(ui, "Quick access");
                    let places = self.places.clone();
                    for (label, path) in &places {
                        if place_row(ui, dp, label, same_path(&self.dir, path)) {
                            act.nav = Some(path.clone());
                        }
                    }
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
                    ui.painter().line_segment(
                        [pos2(r.left() + 2.0, r.center().y), pos2(r.right() - 2.0, r.center().y)],
                        Stroke::new(1.0_f32, dp.sep),
                    );
                    cap(ui, "Drives");
                    let drives = self.drives.clone();
                    for (label, path) in &drives {
                        if place_row(ui, dp, label, same_path(&self.dir, path)) {
                            act.nav = Some(path.clone());
                        }
                    }
                });
        });
    }

    fn ui_list(&mut self, ui: &mut Ui, dp: &DlgPal, w: f32, h: f32, act: &mut DialogAction) {
        let (outer, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let p = ui.painter_at(outer);
        p.rect_filled(outer, 0.0, dp.input_bg);
        p.rect_stroke(outer, 0.0, Stroke::new(1.0_f32, dp.input_border));
        let header = Rect::from_min_max(outer.min, pos2(outer.right(), outer.top() + 24.0));
        p.rect_filled(header, 0.0, dp.tab_bg);
        p.line_segment(
            [pos2(header.left(), header.bottom() - 0.5), pos2(header.right(), header.bottom() - 0.5)],
            Stroke::new(1.0_f32, dp.tab_border),
        );
        let date_w = 134.0;
        let size_w = 86.0;
        let name_x = outer.left() + 29.0;
        let size_right = outer.right() - date_w - 10.0;
        let date_x = outer.right() - date_w + 2.0;
        let head_font = ui_font(11.5);
        p.text(pos2(name_x, header.center().y), Align2::LEFT_CENTER, "Name", head_font.clone(), dp.fg);
        p.text(pos2(size_right, header.center().y), Align2::RIGHT_CENTER, "Size", head_font.clone(), dp.fg);
        p.text(pos2(date_x, header.center().y), Align2::LEFT_CENTER, "Date modified", head_font, dp.fg);
        p.line_segment(
            [pos2(size_right - size_w + 8.0, header.top() + 4.0), pos2(size_right - size_w + 8.0, header.bottom() - 4.0)],
            Stroke::new(1.0_f32, dp.sep),
        );
        p.line_segment(
            [pos2(date_x - 6.0, header.top() + 4.0), pos2(date_x - 6.0, header.bottom() - 4.0)],
            Stroke::new(1.0_f32, dp.sep),
        );

        let rows_rect = Rect::from_min_max(
            pos2(outer.left() + 1.0, header.bottom() + 1.0),
            pos2(outer.right() - 1.0, outer.bottom() - 1.0),
        );
        let row_h = 23.0;
        let total = self.entries.len() as f32 * row_h;
        let view_h = rows_rect.height();
        let max_scroll = (total - view_h).max(0.0);
        if ui.rect_contains_pointer(rows_rect) {
            let dy = ui.input(|i| i.raw_scroll_delta.y);
            if dy != 0.0 {
                self.scroll = (self.scroll - dy).clamp(0.0, max_scroll);
            }
        }
        self.scroll = self.scroll.clamp(0.0, max_scroll);

        let clip = ui.painter_at(rows_rect);
        if self.entries.is_empty() && self.error.is_empty() {
            clip.text(rows_rect.center(), Align2::CENTER_CENTER, "(This folder is empty)", ui_font(12.0), dp.disabled);
        }
        let sel_fill = sel_bg(dp);
        let sel_text = sel_fg(dp);
        let first = (self.scroll / row_h).floor().max(0.0) as usize;
        let visible = (view_h / row_h).ceil() as usize + 2;
        let mut click_idx: Option<usize> = None;
        let mut dbl_idx: Option<usize> = None;
        let name_font = ui_font(12.5);
        let small_font = ui_font(11.5);
        for i in first..(first + visible).min(self.entries.len()) {
            let y = rows_rect.top() + i as f32 * row_h - self.scroll;
            let row = Rect::from_min_max(pos2(rows_rect.left(), y), pos2(rows_rect.right(), y + row_h));
            if row.bottom() <= rows_rect.top() || row.top() >= rows_rect.bottom() {
                continue;
            }
            let resp = ui.interact(row, ui.id().with(("fd_row", i)), Sense::click());
            if resp.hovered() {
                ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
            }
            let selected = self.selected == Some(i);
            if selected {
                clip.rect_filled(row, 0.0, sel_fill);
            } else if resp.hovered() {
                clip.rect_filled(row, 0.0, dp.btn_hover);
            }
            let e = &self.entries[i];
            let fg = if selected { sel_text } else { dp.fg };
            let dim = if selected { sel_text } else { dp.disabled };
            draw_entry_icon(&clip, pos2(row.left() + 14.0, row.center().y), e, dp);
            let name_w = (size_right - size_w + 8.0 - name_x - 6.0).max(40.0);
            let shown = elide(ui, &e.name, &name_font, name_w);
            clip.text(pos2(name_x, row.center().y), Align2::LEFT_CENTER, shown, name_font.clone(), fg);
            if !e.is_dir {
                clip.text(pos2(size_right, row.center().y), Align2::RIGHT_CENTER, format_size(e.size), small_font.clone(), dim);
                clip.text(pos2(date_x, row.center().y), Align2::LEFT_CENTER, format_time(e.modified), small_font.clone(), dim);
            }
            if resp.double_clicked() {
                dbl_idx = Some(i);
            } else if resp.clicked() {
                click_idx = Some(i);
            }
        }

        // thin vertical scrollbar when the list overflows
        if max_scroll > 0.0 {
            let track = Rect::from_min_max(pos2(outer.right() - 9.0, rows_rect.top() + 1.0), pos2(outer.right() - 2.0, rows_rect.bottom() - 1.0));
            let frac = view_h / total.max(1.0);
            let thumb_h = (track.height() * frac).max(18.0);
            let t = if max_scroll > 0.0 { self.scroll / max_scroll } else { 0.0 };
            let thumb = Rect::from_min_size(pos2(track.left(), track.top() + (track.height() - thumb_h) * t), vec2(track.width(), thumb_h));
            clip.rect_filled(thumb, 3.0, if dp.dark { Color32::from_rgb(0x5A, 0x5A, 0x5A) } else { Color32::from_rgb(0xC2, 0xC2, 0xC2) });
        }

        if let Some(i) = click_idx {
            if i < self.entries.len() {
                self.selected = Some(i);
                self.file_name = self.entries[i].name.clone();
                self.error.clear();
            }
        }
        if let Some(i) = dbl_idx {
            if i < self.entries.len() {
                let e = self.entries[i].clone();
                self.selected = Some(i);
                if e.is_dir {
                    act.nav = Some(e.path);
                } else {
                    match self.kind {
                        FileDialogKind::Open | FileDialogKind::SelectProgram => act.accept = Some(e.path),
                        FileDialogKind::Save => {
                            self.file_name = e.name;
                        }
                        FileDialogKind::SelectFolder => {}
                    }
                }
            }
        }
    }

    fn ui_filter_combo(&mut self, ui: &mut Ui, dp: &DlgPal, w: f32) {
        let filters = self.filters();
        let current = filters.get(self.filter_index).copied().unwrap_or(filters[0]);
        let mut picked: Option<usize> = None;
        let mut st = (**ui.style()).clone();
        st.spacing.interact_size.y = 24.0;
        st.visuals.extreme_bg_color = dp.input_bg;
        st.visuals.window_fill = dp.bg;
        st.visuals.panel_fill = dp.bg;
        st.visuals.override_text_color = Some(dp.fg);
        st.visuals.selection.bg_fill = sel_bg(dp);
        st.visuals.selection.stroke = Stroke::new(1.0_f32, dp.accent);
        for wv in [
            &mut st.visuals.widgets.inactive,
            &mut st.visuals.widgets.hovered,
            &mut st.visuals.widgets.active,
            &mut st.visuals.widgets.open,
        ] {
            wv.rounding = 1.0.into();
            wv.bg_stroke = Stroke::new(1.0_f32, dp.btn_border);
            wv.fg_stroke = Stroke::new(1.0_f32, dp.fg);
        }
        st.visuals.widgets.inactive.bg_fill = dp.btn_bg;
        st.visuals.widgets.inactive.weak_bg_fill = dp.btn_bg;
        st.visuals.widgets.hovered.bg_fill = dp.btn_hover;
        st.visuals.widgets.hovered.weak_bg_fill = dp.btn_hover;
        st.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, dp.accent);
        st.visuals.widgets.active.bg_fill = dp.btn_pressed;
        st.visuals.widgets.active.weak_bg_fill = dp.btn_pressed;
        st.visuals.widgets.open.bg_fill = dp.btn_bg;
        st.visuals.widgets.open.weak_bg_fill = dp.btn_bg;
        ui.scope(|ui| {
            ui.set_style(st);
            egui::ComboBox::from_id_salt("np_fd_filter")
                .width(w)
                .selected_text(RichText::new(current.label).font(ui_font(11.5)).color(dp.fg))
                .show_ui(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    for (i, f) in filters.iter().enumerate() {
                        let resp = ui.selectable_label(i == self.filter_index, RichText::new(f.label).font(ui_font(11.5)).color(dp.fg));
                        if resp.clicked() {
                            picked = Some(i);
                        }
                    }
                });
        });
        if let Some(i) = picked {
            if i != self.filter_index {
                self.filter_index = i;
                self.refresh_keep();
            }
        }
    }

    fn selected_folder_text(&self) -> String {
        if let Some(i) = self.selected {
            if let Some(e) = self.entries.get(i) {
                if e.is_dir {
                    return e.path.display().to_string();
                }
            }
        }
        self.dir.display().to_string()
    }

    fn ui_bottom(&mut self, ui: &mut Ui, dp: &DlgPal, act: &mut DialogAction) {
        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
        if self.kind == FileDialogKind::SelectFolder {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                dlg::wlabel(ui, dp, "Folder:", 66.0, 27.0);
                let w = (ui.available_width() - 2.0).max(100.0);
                let text = self.selected_folder_text();
                let shown = elide(ui, &text, &ui_font(12.0), w - 12.0);
                dlg::wstatic(ui, dp, &shown, w, 27.0);
            });
            ui.add_space(20.0);
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                dlg::wlabel(ui, dp, "File name:", 66.0, 27.0);
                let fw = (ui.available_width() - 2.0).max(120.0);
                let resp = dlg::wfield(ui, dp, &mut self.file_name, fw, self.focus_name, "");
                if self.focus_name {
                    self.focus_name = false;
                }
                if resp.changed() {
                    self.error.clear();
                }
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    act.confirm = true;
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                dlg::wlabel(ui, dp, "File type:", 66.0, 25.0);
                self.ui_filter_combo(ui, dp, 300.0);
            });
            ui.add_space(8.0);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if dlg::wbtn(ui, dp, "Cancel", 88.0, 26.0, true, false) {
                    act.cancel = true;
                }
                let label = self.title_button();
                let pw = if label.len() > 6 { 100.0 } else { 88.0 };
                if dlg::wbtn(ui, dp, label, pw, 26.0, true, true) {
                    act.confirm = true;
                }
            });
        });
        ui.add_space(6.0);
        let (er, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
        if !self.error.is_empty() {
            let shown = elide(ui, &self.error, &ui_font(11.5), er.width() - 4.0);
            ui.painter().text(pos2(er.left() + 2.0, er.center().y), Align2::LEFT_CENTER, shown, ui_font(11.5), dp.status_err);
        }
    }

    /// Draws the dialog. Returns once when the user picks a file/folder or cancels.
    pub fn show(&mut self, ctx: &Context, dark: bool) -> FileDialogOutcome {
        let w = 760.0;
        let h = 520.0;
        let title = self.title.clone();
        let mut act = DialogAction::default();
        let (xclose, _) = dlg::win_dialog(ctx, dark, "np_file_dialog", &title, w, h, [0.0, -8.0], |ui, dp| {
            self.ui_top_row(ui, dp, &mut act);
            ui.add_space(8.0);
            let mid_h = 292.0;
            let list_w = (w - 2.0 - 24.0 - 134.0 - 8.0).max(200.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                self.ui_places(ui, dp, mid_h, &mut act);
                self.ui_list(ui, dp, list_w, mid_h, &mut act);
            });
            ui.add_space(8.0);
            self.ui_bottom(ui, dp, &mut act);
            // While the overwrite prompt is open, Escape dismisses only that prompt.
            if ui.input(|i| i.key_pressed(Key::Escape)) && self.overwrite.is_none() {
                act.cancel = true;
            }
        });
        if xclose {
            act.cancel = true;
        }

        // Apply navigation actions collected by the UI closures.
        if let Some(d) = act.nav.take() {
            self.set_dir(&d);
            self.error.clear();
        }
        if act.up {
            self.up();
        }
        if act.refresh {
            self.error.clear();
            self.refresh_keep();
        }
        if act.go_typed {
            self.go_typed();
        }
        if act.cancel {
            self.overwrite = None;
            return FileDialogOutcome::Cancelled;
        }
        if act.confirm {
            match self.confirm() {
                Confirm::Accept(p) => return FileDialogOutcome::Accepted(p),
                Confirm::Navigate(p) => self.set_dir(&p),
                Confirm::None => {}
            }
        }
        if let Some(p) = act.accept.take() {
            return FileDialogOutcome::Accepted(p);
        }

        // Overwrite confirmation (Save dialogs only).
        if let Some(path) = self.overwrite.clone() {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());
            let mut yes = false;
            let mut no = false;
            let (ox, _) = dlg::win_dialog(ctx, dark, "np_fd_overwrite", "Confirm Save As", 440.0, 152.0, [0.0, 0.0], |ui, dp| {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{} already exists.\nDo you want to replace it?", name))
                        .font(ui_font(12.5))
                        .color(dp.fg),
                );
                ui.add_space(18.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if dlg::wbtn(ui, dp, "No", 86.0, 26.0, true, false) {
                        no = true;
                    }
                    if dlg::wbtn(ui, dp, "Yes", 86.0, 26.0, true, true) {
                        yes = true;
                    }
                });
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    no = true;
                }
            });
            if ox {
                no = true;
            }
            if yes {
                self.overwrite = None;
                return FileDialogOutcome::Accepted(path);
            }
            if no {
                self.overwrite = None;
            }
        }
        FileDialogOutcome::None
    }
}

fn place_row(ui: &mut Ui, dp: &DlgPal, label: &str, active: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
    if resp.hovered() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::PointingHand);
    }
    let p = ui.painter();
    if active {
        p.rect_filled(rect, 2.0, sel_bg(dp));
    } else if resp.hovered() {
        p.rect_filled(rect, 2.0, dp.btn_hover);
    }
    let fg = if active { sel_fg(dp) } else { dp.fg };
    let font = ui_font(12.0);
    let shown = elide(ui, label, &font, rect.width() - 14.0);
    p.text(pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, shown, font, fg);
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let p = std::env::temp_dir().join(format!("npx_filedlg_{}_{}_{}", tag, std::process::id(), nanos));
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn extension_filter_matches_case_insensitively() {
        assert!(ext_matches(&[], Path::new("anything.bin")));
        assert!(ext_matches(&["rs", "txt"], Path::new("Main.RS")));
        assert!(ext_matches(&["rs", "txt"], Path::new("notes.txt")));
        assert!(!ext_matches(&["rs", "txt"], Path::new("notes.md")));
        assert!(!ext_matches(&["rs"], Path::new("Makefile")));
    }

    #[test]
    fn default_extension_is_appended_only_when_missing() {
        let dir = Path::new("C:\\work");
        assert_eq!(with_default_ext(dir, "notes", "txt"), PathBuf::from("C:\\work\\notes.txt"));
        assert_eq!(with_default_ext(dir, "notes.md", "txt"), PathBuf::from("C:\\work\\notes.md"));
        assert_eq!(with_default_ext(dir, "notes", ""), PathBuf::from("C:\\work\\notes"));
    }

    #[test]
    fn listing_sorts_folders_first_and_applies_the_active_filter() {
        let dir = temp_dir("list");
        fs::create_dir(dir.join("sub")).unwrap();
        fs::write(dir.join("b.txt"), b"hello").unwrap();
        fs::write(dir.join("a.md"), b"x").unwrap();
        fs::write(dir.join("c.rs"), b"fn main() {}").unwrap();
        fs::write(dir.join("UPPER.TXT"), b"y").unwrap();

        let all = list_dir(&dir, OPEN_FILTERS, 0, false).unwrap();
        let names: Vec<&str> = all.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["sub", "a.md", "b.txt", "c.rs", "UPPER.TXT"]);
        assert!(all[0].is_dir);
        assert_eq!(all[2].size, 5);

        let txt = list_dir(&dir, OPEN_FILTERS, 1, false).unwrap();
        let names: Vec<&str> = txt.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["sub", "b.txt", "UPPER.TXT"]);

        let src = list_dir(&dir, OPEN_FILTERS, 2, false).unwrap();
        let names: Vec<&str> = src.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["sub", "c.rs"]);

        // Save dialogs keep every file regardless of the filter.
        let saved = list_dir(&dir, SAVE_FILTERS, 1, true).unwrap();
        assert_eq!(saved.len(), 5);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn confirm_and_navigation_follow_dialog_rules() {
        let dir = temp_dir("nav");
        fs::create_dir(dir.join("inner")).unwrap();
        fs::write(dir.join("note.txt"), b"hi").unwrap();

        // Open: a missing file reports an error, an existing file is accepted.
        let mut st = FileDialogState::new(FileDialogKind::Open, "Open", Some(&dir), "", "txt");
        st.file_name = "missing.txt".to_string();
        assert!(matches!(st.confirm(), Confirm::None));
        assert!(st.error.contains("does not exist"));
        st.file_name = "note.txt".to_string();
        match st.confirm() {
            Confirm::Accept(p) => assert_eq!(p, dir.join("note.txt")),
            _ => panic!("existing file should be accepted"),
        }

        // Typing a directory name navigates into it instead of failing.
        st.file_name = "inner".to_string();
        match st.confirm() {
            Confirm::Navigate(p) => assert_eq!(p, dir.join("inner")),
            _ => panic!("directory should navigate"),
        }

        // Up returns to the parent directory and refreshes the typed path.
        st.set_dir(&dir.join("inner"));
        assert_eq!(st.entries.len(), 0);
        st.up();
        assert!(same_path(&st.dir, &dir));
        assert_eq!(st.entries.len(), 2);
        assert_eq!(st.typed_path, dir.display().to_string());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn save_adds_default_extension_and_asks_before_overwriting() {
        let dir = temp_dir("save");
        let mut st = FileDialogState::new(FileDialogKind::Save, "Save As", Some(&dir), "draft", "txt");
        st.file_name = "draft".to_string();
        match st.confirm() {
            Confirm::Accept(p) => assert_eq!(p, dir.join("draft.txt")),
            _ => panic!("new file should be accepted with the default extension"),
        }
        fs::write(dir.join("draft.txt"), b"old").unwrap();
        assert!(matches!(st.confirm(), Confirm::None));
        assert_eq!(st.overwrite.as_deref(), Some(dir.join("draft.txt").as_path()));
        // Dismissing the overwrite prompt keeps the dialog usable.
        st.overwrite = None;
        st.file_name = "draft.md".to_string();
        match st.confirm() {
            Confirm::Accept(p) => assert_eq!(p, dir.join("draft.md")),
            _ => panic!("explicit extension must be preserved"),
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn folder_picker_accepts_selected_folder_or_selected_file_parent() {
        let dir = temp_dir("folder");
        fs::create_dir(dir.join("inner")).unwrap();
        fs::write(dir.join("f.txt"), b"x").unwrap();
        let mut st = FileDialogState::new(FileDialogKind::SelectFolder, "Select Folder", Some(&dir), "", "");
        // nothing selected: the current folder is chosen
        match st.confirm() {
            Confirm::Accept(p) => assert!(same_path(&p, &dir)),
            _ => panic!(),
        }
        // a selected directory is chosen
        let idx = st.entries.iter().position(|e| e.name == "inner").unwrap();
        st.selected = Some(idx);
        match st.confirm() {
            Confirm::Accept(p) => assert!(same_path(&p, &dir.join("inner"))),
            _ => panic!(),
        }
        // a selected file selects the folder that contains it
        let idx = st.entries.iter().position(|e| e.name == "f.txt").unwrap();
        st.selected = Some(idx);
        match st.confirm() {
            Confirm::Accept(p) => assert!(same_path(&p, &dir)),
            _ => panic!(),
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn time_and_size_formatting_are_stable() {
        assert_eq!(format_time(None), "");
        assert_eq!(format_time(Some(UNIX_EPOCH)), "1970-01-01 00:00");
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_454), (2026, 1, 1));
        assert_eq!(format_size(10), "1 KB");
        assert_eq!(format_size(2048), "2 KB");
        assert_eq!(format_size(1024 * 1024 * 3 / 2), "1.5 MB");
    }
}