// Application state, commands, dialogs and the eframe entry point.
use crate::chrome::chrome;
use crate::dlg;
use crate::doc::{build_lines, encode_text, Document, Edit, Encoding, Eol, SortMode};
use crate::editor::{EditorCfg, EditorView, FontKind, font_id};
use crate::filedlg::{self, FileDialogKind, FileDialogOutcome, FileDialogState};
use crate::hashes::HashAlgo;
use crate::lang::{palette, Lang, ALL_LANGS};
use crate::search::{self, SearchMode, SearchOpts};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, Context, CursorIcon, Event, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Id, Key, KeyboardShortcut, Layout, Margin, Modifiers, RichText, ScrollArea, Sense, Stroke, TextEdit, TextStyle, Ui,
    ViewportCommand, Window,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub const APP_NAME: &str = "NotepadX";
pub const VERSION: &str = "1.0.0";
// Sources from notepad++.exe (see MECHANICS.md):
// - 0x140191b40: Large File Restriction dialog resets an empty/zero size field to 200 MB on kill focus.
// - 0x14015d4e0: config loader accepts fileSizeMB 1..=4096 ((uint)(v - 1) < 0x1000) and stores v << 20.
pub const DEFAULT_LARGE_MB: u64 = 200;
pub const LARGE_FILE_MIN_MB: u64 = 1;
pub const LARGE_FILE_MAX_MB: u64 = 4096;
// - 0x140191b40: dialog clamps typed values above 0x7FE (2046) MB to 2046 in the edit box,
//   and resets an empty/zero field to 200 MB on EN_KILLFOCUS.
pub const LARGE_FILE_DIALOG_MAX_MB: u64 = 2046;
// - 0x14005b160: lfHeight = -MulDiv(point_size, dpi, 72). Windows MulDiv rounds
//   to the nearest integer: MulDiv(10, 96, 72) = 13, so 10 pt at 96 dpi is 13 px.
pub const EDITOR_FONT_PT: i32 = 10;
pub const DEFAULT_DPI: i32 = 96;

/// Windows `MulDiv` for positive operands (rounds to nearest integer).
pub const fn muldiv(n: i32, numerator: i32, denominator: i32) -> i32 {
    let v = (n as i64 * numerator as i64 + (denominator as i64 / 2)) / denominator as i64;
    v as i32
}

/// Positive pixel height used for `lfHeight` in FUN_14005b160:
/// `-MulDiv(point_size, dpi, 72)`.
pub const fn gdi_font_height_px(point_size: i32, dpi: i32) -> i32 {
    muldiv(point_size, dpi, 72)
}

pub const BASE_PX: f32 = gdi_font_height_px(EDITOR_FONT_PT, DEFAULT_DPI) as f32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dialog {
    None,
    Find,
    Replace,
    Goto,
    Preferences,
    About,
    Run,
    InFiles,
    Message,
    ConfirmClose,
    FileDialog,
    Rename,
    DateTimeCustom,
    Mark,
    MacroSave,
    MacroRun,
    MacroManage,
    WindowsList,
    ColumnEditor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FoldCmd {
    All,
    UnfoldAll,
    CurrentLevel,
    UnfoldCurrentLevel,
    Level(usize),
    UnfoldLevel(usize),
    HideLines,
}

/// What to do with the path picked in the egui file dialog.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileDialogTarget {
    Open,
    Save { doc_id: u64, for_close: bool },
    SaveCopy { doc_id: u64 },
    PickFolder,
    PickProgram,
    SessionSave,
    SessionLoad,
    OpenWorkspace,
    HashFile(HashAlgo),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CopyWhat {
    FullPath,
    FileName,
    DirPath,
    AllNames,
    AllPaths,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReadOnlyScope {
    Current,
    All,
    ClearAll,
    WindowsAttr,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DateTimeKind {
    Short,
    Long,
    Custom,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CloseMany {
    ButActive,
    ButPinned,
    ToLeft,
    ToRight,
    Unchanged,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TabOp {
    First,
    Last,
    Next,
    Prev,
    MoveForward,
    MoveBackward,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DocSort {
    NameAsc,
    NameDesc,
    PathAsc,
    PathDesc,
    TypeAsc,
    TypeDesc,
    LenAsc,
    LenDesc,
    TimeAsc,
    TimeDesc,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BookmarkOp {
    Cut,
    Copy,
    Paste,
    Remove,
    RemoveNon,
    Inverse,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HashSource {
    Doc,
    File,
    Selection,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PanelKind {
    FolderWorkspace,
    DocList,
    DocMap,
    CharPanel,
    ClipHistory,
    FuncList,
    SearchResults,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CompletionKind {
    Function,
    Word,
    Path,
}

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub path: Option<PathBuf>,
    pub doc_id: Option<u64>,
    pub pos: usize,
    pub line: usize,
    pub text: String,
    pub in_file: bool,
}

#[derive(Clone)]
pub struct CompletionState {
    pub kind: CompletionKind,
    pub start: usize,
    pub items: Vec<String>,
    pub sel: usize,
}

pub struct IncrementalState {
    pub origin: usize,
    pub query: String,
    pub focus: bool,
}

enum MultiEdit {
    Insert(String),
    Backspace,
    Delete,
    Enter,
    Tab,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CaseOp {
    Upper,
    Lower,
    Proper,
    Invert,
    Sentence,
}

#[derive(Clone, Debug)]
pub enum Action {
    New,
    Open,
    OpenRecent(PathBuf),
    OpenAllRecent,
    ClearRecent,
    OpenContainingFolder,
    Reload,
    Save,
    SaveAs,
    SaveCopyAs,
    SaveAll,
    Close,
    CloseAll,
    CloseOthers,
    Print,
    Exit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
    BeginEndSelect,
    Eol(Eol),
    TrimTrailing,
    TrimLeading,
    TrimBoth,
    EolToSpace,
    TabsToSpaces,
    SpacesToTabsAll,
    SpacesToTabsLeading,
    DuplicateLine,
    DeleteLine,
    BlankAbove,
    BlankBelow,
    MoveLineUp,
    MoveLineDown,
    ReverseLines,
    Sort(SortMode),
    RemoveDupLines,
    RemoveConsecDup,
    RemoveEmptyLines,
    RemoveEmptyLinesBlank,
    JoinLines,
    SplitLines,
    Case(CaseOp),
    ToggleLineComment,
    ToggleBlockComment,
    Find,
    FindNext,
    FindPrev,
    SelectFindNext,
    SelectFindPrev,
    FindInFiles,
    Replace,
    Goto,
    GotoMatchingBrace,
    ToggleBookmark,
    NextBookmark,
    PrevBookmark,
    ClearBookmarks,
    ToggleAlwaysOnTop,
    ToggleFullscreen,
    ToggleShowWs,
    ToggleShowEol,
    ToggleShowAll,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ToggleWordWrap,
    /// Toolbar buttons for features that only make sense with a split view (kept as visual stubs).
    NoOp,
    ToggleIndentGuide,
    SetEncoding(Encoding),
    SetLang(Lang),
    OpenPreferences,
    About,
    MacroStart,
    MacroStop,
    MacroPlay,
    MacroTrimSave,
    Run,
    SwitchTo(usize),
    CloseTab(usize),
    IndentLines(bool),
    CommentLines,
    UncommentLines,
    BlockUncomment,
    TrimBothEolSpace,
    RandomCase,
    CopyWhat(CopyWhat),
    ReadOnly(ReadOnlyScope),
    DateTime(DateTimeKind),
    CloseMany(CloseMany),
    Rename,
    RecycleBin,
    RestoreClosed,
    LoadSession,
    SaveSession,
    PrintNow,
    OpenFolderWorkspace,
    OpenCmdHere,
    OpenDefaultViewer,
    ViewInBrowser(u8),
    TabOp(TabOp),
    TabColor(Option<u8>),
    DocSort(DocSort),
    WindowsList,
    Summary,
    DebugInfo,
    CmdLineArgs,
    FindVolatile(bool),
    IncrementalSearch,
    ToggleSearchResults,
    HitStep(bool),
    SelectBetweenBrackets,
    ChangeStep(bool),
    ClearChangeHistory,
    MarkDialog,
    StyleToken(u8, bool),
    ClearStyle(Option<u8>),
    JumpStyle(u8, bool),
    CopyStyled(u8),
    Bookmark(BookmarkOp),
    Hash(HashAlgo, HashSource),
    MacroSave,
    MacroRunTimes,
    MacroManage,
    Panel(PanelKind),
    Complete(CompletionKind),
    ParamHint,
    Fold(FoldCmd),
    MultiSelect { next: bool, match_case: bool, whole_word: bool },
    MultiUndo,
    MultiSkip,
    ColumnBeginEnd,
    ColumnModeToggle,
    ColumnEditor,
    MoveCloneView(u8),
    FocusOtherView,
    SyncScroll(bool),
    OpenInNewInstance,
    PostIt,
    DistractionFree,
    Monitoring,
}

#[derive(Clone)]
pub struct FindState {
    pub query: String,
    pub replace: String,
    pub match_case: bool,
    pub whole_word: bool,
    pub wrap: bool,
    pub mode: SearchMode,
    pub in_selection: bool,
    pub direction_down: bool,
    pub status: String,
    pub status_red: bool,
    pub focus_query: bool,
}

impl Default for FindState {
    fn default() -> Self {
        FindState {
            query: String::new(),
            replace: String::new(),
            match_case: false,
            whole_word: false,
            wrap: true,
            mode: SearchMode::Normal,
            in_selection: false,
            direction_down: true,
            status: String::new(),
            status_red: false,
            focus_query: false,
        }
    }
}

pub struct InFilesState {
    pub dir: String,
    pub filter: String,
    pub query: String,
    pub match_case: bool,
    pub whole_word: bool,
    pub mode: SearchMode,
    pub status: String,
    pub recursive: bool,
    pub hidden: bool,
}

impl Default for InFilesState {
    fn default() -> Self {
        InFilesState {
            dir: String::new(),
            filter: "*.*".to_string(),
            query: String::new(),
            match_case: false,
            whole_word: false,
            mode: SearchMode::Normal,
            status: String::new(),
            recursive: true,
            hidden: false,
        }
    }
}

pub struct ClosePrompt {
    pub ids: Vec<u64>,
    pub quit: bool,
}

pub struct MacroRec {
    pub doc_id: u64,
    pub undo_start: usize,
}

pub struct Startup {
    pub screenshot: Option<PathBuf>,
    pub files: Vec<PathBuf>,
}

pub struct NotepadX {
    pub docs: Vec<Document>,
    pub active: usize,
    pub next_id: u64,
    pub next_untitled: usize,
    pub dark: bool,
    pub theme_dirty: bool,
    pub cfg: EditorCfg,
    pub base_px: f32,
    pub zoom_pct: i32,
    pub large_threshold: u64,
    pub large_threshold_mb: u64,
    pub large_restrict: bool,
    pub large_deactivate_word_wrap: bool,
    pub editor: EditorView,
    pub find: FindState,
    pub dialog: Dialog,
    pub goto_input: String,
    pub goto_focus: bool,
    pub goto_offset: bool,
    pub run_cmd: String,
    pub run_focus: bool,
    pub fif: InFilesState,
    pub fif_focus: bool,
    pub msg_title: String,
    pub msg_text: String,
    pub close_prompt: Option<ClosePrompt>,
    pub file_dlg: Option<FileDialogState>,
    pub file_dlg_target: FileDialogTarget,
    pub last_dialog_dir: Option<PathBuf>,
    pub clipboard_text: Option<String>,
    pub always_on_top: bool,
    pub fullscreen: bool,
    pub begin_end_select: Option<usize>,
    pub macro_rec: Option<MacroRec>,
    pub macros: Vec<(String, Vec<Edit>)>,
    pub recent: Vec<PathBuf>,
    pub toast: Option<(String, f64)>,
    pub last_title: String,
    pub focus_editor: bool,
    pub frames: u32,
    pub screenshot_path: Option<PathBuf>,
    pub shot_requested: bool,
    pub shot_saved: bool,
    pub window_rect: Option<egui::Rect>,
    pub closed_recent: Vec<PathBuf>,
    pub config_dirty: bool,
    pub workspace_dir: Option<PathBuf>,
    pub workspace_expanded: BTreeSet<PathBuf>,
    pub panel: Option<PanelKind>,
    pub search_hits: Vec<SearchHit>,
    pub search_hit_cur: usize,
    pub date_time_format: String,
    pub clipboard_history: Vec<String>,
    pub rename_input: String,
    pub date_fmt_input: String,
    pub mark_pattern: String,
    pub mark_style: u8,
    pub mark_match_case: bool,
    pub mark_whole_word: bool,
    pub mark_regex: bool,
    pub macro_name: String,
    pub macro_times: usize,
    pub macro_sel: usize,
    pub focus_dlg_field: bool,
    pub incremental: Option<IncrementalState>,
    pub completion: Option<CompletionState>,
    pub param_hint: Option<String>,
    pub char_code_input: String,
    pub multi: Vec<(usize, usize)>,
    pub column_anchor: Option<(usize, usize)>,
    pub column_block: Option<(usize, usize, usize, usize)>,
    pub column_mode: bool,
    pub col_text: String,
    pub col_number: bool,
    pub col_start: i64,
    pub col_inc: i64,
    pub col_repeat: usize,
    pub col_leading: usize,
    pub col_format: u8,
    pub view2_doc: Option<u64>,
    pub focus_pane: u8,
    pub sync_v: bool,
    pub sync_h: bool,
    pub editor2: EditorView,
    pub post_it: bool,
    pub distraction_free: bool,
    pub monitoring: Option<(u64, std::time::SystemTime, u64)>,
}

impl NotepadX {
    /// Minimal in-memory instance for headless UI tests (no eframe window needed).
    #[cfg(test)]
    pub fn new_for_test(ctx: &Context) -> NotepadX {
        let mut app = NotepadX {
            docs: vec![Document::new_untitled(1, 1, Eol::Crlf, Encoding::Utf8, Lang::Normal)],
            active: 0,
            next_id: 2,
            next_untitled: 2,
            dark: false,
            theme_dirty: false,
            cfg: EditorCfg::default(),
            base_px: BASE_PX,
            zoom_pct: 100,
            large_threshold: DEFAULT_LARGE_MB << 20,
            large_threshold_mb: DEFAULT_LARGE_MB,
            large_restrict: true,
            large_deactivate_word_wrap: true,
            editor: EditorView::default(),
            find: FindState::default(),
            dialog: Dialog::None,
            goto_input: String::new(),
            goto_focus: false,
            goto_offset: false,
            run_cmd: String::new(),
            run_focus: false,
            fif: InFilesState::default(),
            fif_focus: false,
            msg_title: String::new(),
            msg_text: String::new(),
            close_prompt: None,
            file_dlg: None,
            file_dlg_target: FileDialogTarget::Open,
            last_dialog_dir: None,
            clipboard_text: None,
            always_on_top: false,
            fullscreen: false,
            begin_end_select: None,
            macro_rec: None,
            macros: vec![("Trim Trailing Space and Save".to_string(), Vec::new())],
            recent: Vec::new(),
            toast: None,
            last_title: String::new(),
            focus_editor: true,
            frames: 0,
            screenshot_path: None,
            shot_requested: false,
            shot_saved: false,
            window_rect: None,
            closed_recent: Vec::new(),
            config_dirty: false,
            workspace_dir: None,
            workspace_expanded: BTreeSet::new(),
            panel: None,
            search_hits: Vec::new(),
            search_hit_cur: 0,
            date_time_format: "%Y-%m-%d %H:%M:%S".to_string(),
            clipboard_history: Vec::new(),
            rename_input: String::new(),
            date_fmt_input: String::new(),
            mark_pattern: String::new(),
            mark_style: 0,
            mark_match_case: false,
            mark_whole_word: false,
            mark_regex: false,
            macro_name: String::new(),
            macro_times: 2,
            macro_sel: 0,
            focus_dlg_field: false,
            incremental: None,
            completion: None,
            param_hint: None,
            char_code_input: String::new(),
            multi: Vec::new(),
            column_anchor: None,
            column_block: None,
            column_mode: false,
            col_text: String::new(),
            col_number: false,
            col_start: 1,
            col_inc: 1,
            col_repeat: 1,
            col_leading: 0,
            col_format: 0,
            view2_doc: None,
            focus_pane: 0,
            sync_v: false,
            sync_h: false,
            editor2: EditorView::with_tag("np_editor2"),
            post_it: false,
            distraction_free: false,
            monitoring: None,
        };
        app.sync_cfg();
        install_fonts(ctx, app.dark);
        apply_style(ctx, app.dark);
        app
    }

    pub fn new(cc: &eframe::CreationContext<'_>, startup: Startup) -> NotepadX {
        let ctx = &cc.egui_ctx;
        let mut app = NotepadX {
            docs: Vec::new(),
            active: 0,
            next_id: 1,
            next_untitled: 1,
            dark: false,
            theme_dirty: false,
            cfg: EditorCfg::default(),
            base_px: BASE_PX,
            zoom_pct: 100,
            large_threshold: DEFAULT_LARGE_MB << 20,
            large_threshold_mb: DEFAULT_LARGE_MB,
            large_restrict: true,
            large_deactivate_word_wrap: true,
            editor: EditorView::default(),
            find: FindState::default(),
            dialog: Dialog::None,
            goto_input: String::new(),
            goto_focus: false,
            goto_offset: false,
            run_cmd: String::new(),
            run_focus: false,
            fif: InFilesState::default(),
            fif_focus: false,
            msg_title: String::new(),
            msg_text: String::new(),
            close_prompt: None,
            file_dlg: None,
            file_dlg_target: FileDialogTarget::Open,
            last_dialog_dir: None,
            clipboard_text: None,
            always_on_top: false,
            fullscreen: false,
            begin_end_select: None,
            macro_rec: None,
            macros: vec![("Trim Trailing Space and Save".to_string(), Vec::new())],
            recent: Vec::new(),
            toast: None,
            last_title: String::new(),
            focus_editor: true,
            frames: 0,
            screenshot_path: startup.screenshot.clone(),
            shot_requested: false,
            shot_saved: false,
            window_rect: None,
            closed_recent: Vec::new(),
            config_dirty: false,
            workspace_dir: None,
            workspace_expanded: BTreeSet::new(),
            panel: None,
            search_hits: Vec::new(),
            search_hit_cur: 0,
            date_time_format: "%Y-%m-%d %H:%M:%S".to_string(),
            clipboard_history: Vec::new(),
            rename_input: String::new(),
            date_fmt_input: String::new(),
            mark_pattern: String::new(),
            mark_style: 0,
            mark_match_case: false,
            mark_whole_word: false,
            mark_regex: false,
            macro_name: String::new(),
            macro_times: 2,
            macro_sel: 0,
            focus_dlg_field: false,
            incremental: None,
            completion: None,
            param_hint: None,
            char_code_input: String::new(),
            multi: Vec::new(),
            column_anchor: None,
            column_block: None,
            column_mode: false,
            col_text: String::new(),
            col_number: false,
            col_start: 1,
            col_inc: 1,
            col_repeat: 1,
            col_leading: 0,
            col_format: 0,
            view2_doc: None,
            focus_pane: 0,
            sync_v: false,
            sync_h: false,
            editor2: EditorView::with_tag("np_editor2"),
            post_it: false,
            distraction_free: false,
            monitoring: None,
        };
        if startup.screenshot.is_none() {
            app.load_config();
        }
        app.sync_cfg();
        app.apply_theme(ctx);
        let mut errors: Vec<String> = Vec::new();
        let mut opened_any = false;
        for p in &startup.files {
            match app.open_path_inner(p) {
                Ok(idx) => {
                    app.active = idx;
                    opened_any = true;
                }
                Err(e) => errors.push(e),
            }
        }
        if !opened_any {
            app.new_untitled_inner();
        }
        if !errors.is_empty() {
            app.msg_title = "Open failed".to_string();
            app.msg_text = errors.join("\n");
            app.dialog = Dialog::Message;
        }
        if app.screenshot_path.is_some() {
            app.editor.force_caret = true;
            app.focus_editor = false;
            // Optional capture aids, used only when taking automated screenshots:
            //   NOTEPADX_SHOT_DIALOG=find|replace|goto|prefs|about|run|infiles
            //   NOTEPADX_SHOT_DARK=1
            if std::env::var("NOTEPADX_SHOT_DARK").is_ok() {
                app.dark = true;
                app.apply_theme(ctx);
            }
            if let Ok(d) = std::env::var("NOTEPADX_SHOT_DIALOG") {
                match d.as_str() {
                    "find" => {
                        app.find.query = "score".to_string();
                        app.find.status = "Count: 4".to_string();
                        app.dialog = Dialog::Find;
                    }
                    "replace" => {
                        app.find.query = "score".to_string();
                        app.find.replace = "points".to_string();
                        app.dialog = Dialog::Replace;
                    }
                    "goto" => {
                        app.goto_input = "12".to_string();
                        app.dialog = Dialog::Goto;
                    }
                    "prefs" => app.dialog = Dialog::Preferences,
                    "about" => app.dialog = Dialog::About,
                    "run" => {
                        app.run_cmd = "notepad.exe \"$(FULL_CURRENT_PATH)\"".to_string();
                        app.dialog = Dialog::Run;
                    }
                    "infiles" => app.dialog = Dialog::InFiles,
                    "open" | "save" | "overwrite" | "folder" | "program" => {
                        // File dialogs for visual checks; prefer the bundled samples folder.
                        let dir = ["samples", "../samples", "../../samples"]
                            .iter()
                            .map(PathBuf::from)
                            .find(|p| p.is_dir())
                            .or_else(|| std::env::current_dir().ok());
                        match d.as_str() {
                            "open" => {
                                app.begin_file_dialog(FileDialogKind::Open, "Open", dir.as_deref(), "", "txt", FileDialogTarget::Open);
                                if let Some(st) = app.file_dlg.as_mut() {
                                    if let Some(i) = st.entries.iter().position(|e| e.name == "sample.rs") {
                                        st.selected = Some(i);
                                        st.file_name = "sample.rs".to_string();
                                    }
                                }
                            }
                            "save" => {
                                app.begin_file_dialog(
                                    FileDialogKind::Save,
                                    "Save As",
                                    dir.as_deref(),
                                    "new 1",
                                    "txt",
                                    FileDialogTarget::Save { doc_id: 1, for_close: false },
                                );
                            }
                            "overwrite" => {
                                app.begin_file_dialog(
                                    FileDialogKind::Save,
                                    "Save As",
                                    dir.as_deref(),
                                    "notes.txt",
                                    "txt",
                                    FileDialogTarget::Save { doc_id: 1, for_close: false },
                                );
                                if let Some(st) = app.file_dlg.as_mut() {
                                    if let Some(p) = dir.as_ref().map(|d| d.join("notes.txt")) {
                                        st.overwrite = Some(p);
                                    }
                                }
                            }
                            "folder" => {
                                app.begin_file_dialog(FileDialogKind::SelectFolder, "Select Folder", dir.as_deref(), "", "", FileDialogTarget::PickFolder);
                            }
                            "program" => {
                                app.begin_file_dialog(
                                    FileDialogKind::SelectProgram,
                                    "Select program",
                                    dir.as_deref(),
                                    "",
                                    "exe",
                                    FileDialogTarget::PickProgram,
                                );
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            // Optional capture aid: NOTEPADX_SHOT_PANEL=doclist|func|docmap|char|clip|workspace|search|incremental
            // Optional capture aid: NOTEPADX_SHOT_VIEW=fold|multi|split|columns
            if let Ok(v) = std::env::var("NOTEPADX_SHOT_VIEW") {
                match v.as_str() {
                    "fold" => {
                        app.apply_fold(FoldCmd::All);
                        app.editor.force_caret = true;
                    }
                    "multi" => {
                        let mut done = false;
                        if let Some(d) = app.docs.get_mut(app.active) {
                            if let Some(p) = d.text.find("st") {
                                d.anchor = p;
                                d.caret = p + 2;
                                done = true;
                            }
                        }
                        if done {
                            app.multi_select(false, true, false);
                        }
                    }
                    "split" => app.move_clone_view(1),
                    "columns" => {
                        if let Some(d) = app.docs.get_mut(app.active) {
                            let l0 = d.line_start(0);
                            d.caret = l0 + 3;
                            d.anchor = d.caret;
                        }
                        app.column_begin_end();
                        if let Some(d) = app.docs.get_mut(app.active) {
                            let last = d.line_count().min(8) - 1;
                            let l = d.line_start(last);
                            let le = d.line_end(last);
                            d.caret = (l + 9).min(le);
                        }
                        app.column_begin_end();
                    }
                    _ => {}
                }
            }
            if let Ok(p) = std::env::var("NOTEPADX_SHOT_PANEL") {
                match p.as_str() {
                    "doclist" => app.panel = Some(PanelKind::DocList),
                    "func" => app.panel = Some(PanelKind::FuncList),
                    "docmap" => app.panel = Some(PanelKind::DocMap),
                    "char" => app.panel = Some(PanelKind::CharPanel),
                    "clip" => {
                        app.clipboard_history = vec!["first copied line".to_string(), "second copied text".to_string()];
                        app.panel = Some(PanelKind::ClipHistory);
                    }
                    "workspace" => {
                        let dir = ["samples", "../samples", "../../samples"]
                            .iter()
                            .map(PathBuf::from)
                            .find(|p| p.is_dir())
                            .or_else(|| std::env::current_dir().ok());
                        app.workspace_dir = dir;
                        app.panel = Some(PanelKind::FolderWorkspace);
                    }
                    "search" => {
                        app.search_hits = vec![
                            SearchHit { path: None, doc_id: None, pos: 0, line: 1, text: "sample search hit".to_string(), in_file: false },
                            SearchHit { path: None, doc_id: None, pos: 0, line: 2, text: "second sample hit".to_string(), in_file: false },
                        ];
                        app.search_hit_cur = 0;
                        app.panel = Some(PanelKind::SearchResults);
                    }
                    "incremental" => {
                        app.incremental = Some(IncrementalState { origin: 0, query: "fn".to_string(), focus: false });
                    }
                    _ => {}
                }
            }
        } else {
            app.focus_editor = true;
        }
        app
    }

    pub fn sync_cfg(&mut self) {
        // Scintilla styles use integer pixel heights; round the scaled 10 pt height.
        self.cfg.font_px = (self.base_px * self.zoom_pct as f32 / 100.0).round().max(1.0);
        self.cfg.dark = self.dark;
        self.cfg.large_restrict = self.large_restrict;
        self.cfg.large_deactivate_word_wrap = self.large_deactivate_word_wrap;
        self.large_threshold_mb = self.large_threshold_mb.clamp(LARGE_FILE_MIN_MB, LARGE_FILE_MAX_MB);
        self.large_threshold = self.large_threshold_mb << 20;
    }

    pub fn apply_theme(&mut self, ctx: &Context) {
        install_fonts(ctx, self.dark);
        apply_style(ctx, self.dark);
        self.cfg.dark = self.dark;
        self.editor.clear_cache();
    }

    pub fn show_message(&mut self, title: &str, text: String) {
        self.msg_title = title.to_string();
        self.msg_text = text;
        self.dialog = Dialog::Message;
    }

    pub fn set_toast(&mut self, text: &str) {
        self.toast = Some((text.to_string(), 0.0));
    }

    // ------------------------------------------------------------------ documents

    pub fn current(&self) -> Option<&Document> {
        self.docs.get(self.active)
    }

    pub fn current_mut(&mut self) -> Option<&mut Document> {
        self.docs.get_mut(self.active)
    }

    pub fn new_untitled_inner(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let no = self.next_untitled;
        self.next_untitled += 1;
        let doc = Document::new_untitled(id, no, Eol::Crlf, Encoding::Utf8, Lang::Normal);
        self.docs.push(doc);
        let idx = self.docs.len() - 1;
        self.active = idx;
        idx
    }

    fn path_key(p: &Path) -> String {
        std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().to_lowercase()
    }

    pub fn remember_recent(&mut self, path: &Path) {
        let key = Self::path_key(path);
        self.recent.retain(|p| Self::path_key(p) != key);
        self.recent.insert(0, path.to_path_buf());
        self.recent.truncate(15);
        if self.screenshot_path.is_none() {
            self.config_dirty = true;
        }
    }

    pub fn open_path_inner(&mut self, path: &Path) -> Result<usize, String> {
        let key = Self::path_key(path);
        if let Some(i) = self.docs.iter().position(|d| d.path.as_ref().map(|p| Self::path_key(p) == key).unwrap_or(false)) {
            return Ok(i);
        }
        let id = self.next_id;
        let doc = Document::open(id, path, self.large_threshold)?;
        self.next_id += 1;
        self.docs.push(doc);
        self.remember_recent(path);
        Ok(self.docs.len() - 1)
    }

    /// Opens the egui-drawn file dialog and remembers what to do with the chosen path.
    pub fn begin_file_dialog(
        &mut self,
        kind: FileDialogKind,
        title: &str,
        dir: Option<&Path>,
        initial_name: &str,
        default_ext: &str,
        target: FileDialogTarget,
    ) {
        let start = dir
            .filter(|p| p.is_dir())
            .map(|p| p.to_path_buf())
            .or_else(|| self.last_dialog_dir.clone().filter(|p| p.is_dir()));
        self.file_dlg = Some(FileDialogState::new(kind, title, start.as_deref(), initial_name, default_ext));
        self.file_dlg_target = target;
        self.dialog = Dialog::FileDialog;
        self.focus_editor = false;
    }

    pub fn open_with_dialog(&mut self) {
        let dir = self.current().and_then(|d| d.path.as_ref()).and_then(|p| p.parent()).map(|p| p.to_path_buf());
        self.begin_file_dialog(FileDialogKind::Open, "Open", dir.as_deref(), "", "txt", FileDialogTarget::Open);
    }

    /// Saves document `idx`. Without a path (or when `save_as`) the egui "Save As" dialog is shown
    /// first and the actual write happens once the user confirms a path there.
    pub fn save_doc(&mut self, idx: usize, save_as: bool) -> bool {
        if idx >= self.docs.len() {
            return false;
        }
        let (path, name, dir, doc_id) = {
            let doc = &self.docs[idx];
            let dir = doc.path.as_ref().and_then(|p| p.parent()).map(|p| p.to_path_buf());
            (doc.path.clone(), doc.display_name(), dir, doc.id)
        };
        let Some(path) = path.filter(|_| !save_as) else {
            let title = if save_as { "Save As" } else { "Save" };
            self.begin_file_dialog(
                FileDialogKind::Save,
                title,
                dir.as_deref(),
                &name,
                "txt",
                FileDialogTarget::Save { doc_id, for_close: false },
            );
            return false;
        };
        self.save_doc_to(idx, &path)
    }

    /// Writes the document to `path` right away (no dialog) and updates its language/recent list.
    pub fn save_doc_to(&mut self, idx: usize, path: &Path) -> bool {
        let res = {
            let doc = &mut self.docs[idx];
            let r = doc.save(path);
            if r.is_ok() && doc.lang == Lang::Normal {
                doc.lang = Lang::from_path(path);
            }
            r
        };
        match res {
            Ok(()) => {
                self.remember_recent(path);
                true
            }
            Err(e) => {
                self.show_message("Save failed", e);
                false
            }
        }
    }

    pub fn save_copy_as(&mut self) {
        let Some(doc) = self.current() else { return };
        let name = doc.display_name();
        let dir = doc.path.as_ref().and_then(|p| p.parent()).map(|p| p.to_path_buf());
        let doc_id = doc.id;
        self.begin_file_dialog(
            FileDialogKind::Save,
            "Save a Copy As",
            dir.as_deref(),
            &name,
            "txt",
            FileDialogTarget::SaveCopy { doc_id },
        );
    }

    pub fn reload_current(&mut self) {
        let idx = self.active;
        let Some(path) = self.docs.get(idx).and_then(|d| d.path.clone()) else {
            return;
        };
        match Document::open(self.next_id, &path, self.large_threshold) {
            Ok(mut d) => {
                self.next_id += 1;
                // keep the language if the user chose one explicitly
                let old_lang = self.docs[idx].lang;
                if old_lang != Lang::from_path(&path) {
                    d.lang = old_lang;
                }
                d.scroll_y = 0.0;
                self.docs[idx] = d;
                self.editor.clear_cache();
                self.focus_editor = true;
                self.begin_end_select = None;
            }
            Err(e) => self.show_message("Reload failed", e),
        }
    }

    pub fn remove_doc_by_id(&mut self, id: u64) {
        if self.view2_doc == Some(id) {
            self.view2_doc = None;
            self.focus_pane = 0;
        }
        if self.monitoring.as_ref().map(|m| m.0) == Some(id) {
            self.monitoring = None;
        }
        if let Some(i) = self.docs.iter().position(|d| d.id == id) {
            if let Some(p) = self.docs[i].path.clone() {
                self.closed_recent.retain(|c| Self::path_key(c) != Self::path_key(&p));
                self.closed_recent.push(p);
                if self.closed_recent.len() > 20 {
                    self.closed_recent.remove(0);
                }
                if self.screenshot_path.is_none() {
                    self.config_dirty = true;
                }
            }
            self.docs.remove(i);
            if self.docs.is_empty() {
                self.new_untitled_inner();
            } else if self.active > i {
                self.active -= 1;
            } else if self.active >= self.docs.len() {
                self.active = self.docs.len() - 1;
            }
            self.focus_editor = true;
            self.begin_end_select = None;
            self.editor.clear_cache();
        }
    }

    pub fn request_close(&mut self, ids: Vec<u64>, quit: bool, ctx: &Context) {
        let mut modified = Vec::new();
        for id in ids {
            if let Some(d) = self.docs.iter().find(|d| d.id == id) {
                if d.modified && !d.read_only {
                    modified.push(id);
                } else {
                    self.remove_doc_by_id(id);
                }
            }
        }
        if modified.is_empty() {
            if quit {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            return;
        }
        self.close_prompt = Some(ClosePrompt { ids: modified, quit });
        self.dialog = Dialog::ConfirmClose;
    }

    pub fn resolve_close_prompt(&mut self, save: bool, ctx: &Context) {
        let Some(mut prompt) = self.close_prompt.take() else {
            self.dialog = Dialog::None;
            return;
        };
        if prompt.ids.is_empty() {
            self.dialog = Dialog::None;
            if prompt.quit {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            return;
        }
        let id = prompt.ids[0];
        if save {
            if let Some(i) = self.docs.iter().position(|d| d.id == id) {
                if self.docs[i].path.is_none() {
                    // Untitled document: ask for a path with the egui Save As dialog and resume this
                    // close flow once the save has completed.
                    let name = self.docs[i].display_name();
                    self.close_prompt = Some(prompt);
                    self.begin_file_dialog(
                        FileDialogKind::Save,
                        "Save As",
                        None,
                        &name,
                        "txt",
                        FileDialogTarget::Save { doc_id: id, for_close: true },
                    );
                    return;
                }
                if !self.save_doc(i, false) {
                    // cancelled or failed: keep the prompt
                    self.close_prompt = Some(prompt);
                    self.dialog = Dialog::ConfirmClose;
                    return;
                }
            }
        }
        self.remove_doc_by_id(id);
        prompt.ids.remove(0);
        if prompt.ids.is_empty() {
            self.dialog = Dialog::None;
            self.close_prompt = None;
            if prompt.quit {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        } else {
            self.close_prompt = Some(prompt);
            self.dialog = Dialog::ConfirmClose;
        }
    }

    // ------------------------------------------------------------------ search

    pub fn find_opts(&self) -> SearchOpts {
        SearchOpts {
            query: self.find.query.clone(),
            match_case: self.find.match_case,
            whole_word: self.find.whole_word,
            wrap: self.find.wrap,
            mode: self.find.mode,
            in_selection: self.find.in_selection,
        }
    }

    pub fn open_find_dialog(&mut self, replace: bool) {
        if let Some(doc) = self.current() {
            if let Some(s) = doc.selected_text() {
                if !s.contains('\n') && s.len() <= 512 {
                    self.find.query = s;
                }
            }
        }
        self.dialog = if replace { Dialog::Replace } else { Dialog::Find };
        self.find.focus_query = true;
        self.find.status.clear();
    }

    pub fn do_find(&mut self, forward: bool, select_only: bool) -> bool {
        if self.find.query.is_empty() {
            self.find.status = "Find: empty search string".to_string();
            self.find.status_red = true;
            return false;
        }
        let opts = self.find_opts();
        let doc = &mut self.docs[self.active];
        let full = (0usize, doc.text.len());
        let range = if opts.in_selection {
            doc.sel_range().unwrap_or(full)
        } else {
            full
        };
        let mut found: Option<(usize, usize)> = None;
        let sel = doc.sel_range();
        if forward {
            let cursor = sel.map(|(_, b)| b).unwrap_or(doc.caret);
            let (start, end) = if opts.in_selection { range } else { (0, doc.text.len()) };
            if cursor <= end && start <= end {
                let sub = &doc.text[start..end];
                let rel_from = cursor.saturating_sub(start).min(sub.len());
                match search::find_next(sub, &opts, rel_from) {
                    Ok(Some((s, e))) => found = Some((start + s, start + e)),
                    Ok(None) => {
                        if opts.wrap && rel_from > 0 {
                            if let Ok(Some((s, e))) = search::find_next(sub, &opts, 0) {
                                found = Some((start + s, start + e));
                            }
                        }
                    }
                    Err(e) => {
                        self.find.status = format!("Find: {}", e);
                        self.find.status_red = true;
                        return false;
                    }
                }
            }
        } else {
            let cursor = sel.map(|(a, _)| a).unwrap_or(doc.caret);
            let (start, end) = if opts.in_selection { range } else { (0, doc.text.len()) };
            let mut opts2 = opts.clone();
            opts2.wrap = false;
            let sub = &doc.text[start..end];
            let rel_cursor = cursor.saturating_sub(start).min(sub.len());
            // find all matches that start before the cursor and take the last one
            let mut before: Option<(usize, usize)> = None;
            let mut last: Option<(usize, usize)> = None;
            let mut p = 0usize;
            let mut guard = 0usize;
            while guard < 200_000 {
                guard += 1;
                match search::find_next(sub, &opts2, p) {
                    Ok(Some((s, e))) => {
                        last = Some((start + s, start + e));
                        if s < rel_cursor {
                            before = Some((start + s, start + e));
                        }
                        if s >= rel_cursor {
                            break;
                        }
                        if e == s {
                            let nc = sub[e..].chars().next();
                            p = e + nc.map(|c| c.len_utf8()).unwrap_or(1);
                            if p > sub.len() {
                                break;
                            }
                        } else {
                            p = e;
                        }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        self.find.status = format!("Find: {}", e);
                        self.find.status_red = true;
                        return false;
                    }
                }
            }
            found = before.or(if opts.wrap { last } else { None });
        }
        match found {
            Some((s, e)) => {
                doc.anchor = s;
                doc.caret = e;
                self.find.status.clear();
                self.find.status_red = false;
                self.editor.reveal();
                let _ = select_only;
                self.refresh_find_marks();
                true
            }
            None => {
                self.find.status = format!("Find: {}", self.find.query);
                self.find.status_red = true;
                false
            }
        }
    }

    pub fn do_count(&mut self) {
        if self.find.query.is_empty() {
            self.find.status = "Count: 0".to_string();
            self.find.status_red = false;
            return;
        }
        let opts = self.find_opts();
        let doc = &self.docs[self.active];
        let range = if opts.in_selection {
            doc.sel_range().unwrap_or((0, doc.text.len()))
        } else {
            (0, doc.text.len())
        };
        match search::find_all_range(&doc.text, &opts, range, 1_000_000) {
            Ok(v) => {
                self.find.status = format!("Count: {}", v.len());
                self.find.status_red = false;
            }
            Err(e) => {
                self.find.status = format!("Count: {}", e);
                self.find.status_red = true;
            }
        }
    }

    pub fn do_replace_one(&mut self) -> bool {
        if self.find.query.is_empty() {
            self.find.status = "Replace: empty search string".to_string();
            self.find.status_red = true;
            return false;
        }
        if !self.do_find(true, false) {
            return false;
        }
        let opts = self.find_opts();
        let replace_with = self.find.replace.clone();
        let doc = &mut self.docs[self.active];
        let Some((a, b)) = doc.sel_range() else { return false };
        let caps = match search::find_next_caps(&doc.text, &opts, a) {
            Ok(Some((s, e, c))) if s == a && e == b => c,
            _ => Vec::new(),
        };
        let repl = search::expand_replacement(&opts, &replace_with, &doc.text[a..b], &caps);
        doc.apply_edit(a, b, &repl, true);
        doc.anchor = a;
        doc.caret = a + repl.len();
        self.editor.reveal();
        self.find.status = "Replace: 1 occurrence replaced".to_string();
        self.find.status_red = false;
        true
    }

    pub fn do_replace_all(&mut self) -> usize {
        if self.find.query.is_empty() {
            self.find.status = "Replace All: 0 occurrences replaced".to_string();
            self.find.status_red = false;
            return 0;
        }
        let opts = self.find_opts();
        let replace_with = self.find.replace.clone();
        let doc = &mut self.docs[self.active];
        let range = if opts.in_selection {
            doc.sel_range().unwrap_or((0, doc.text.len()))
        } else {
            (0, doc.text.len())
        };
        let mut opts2 = opts.clone();
        opts2.wrap = false;
        opts2.in_selection = false;
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        let mut from = 0usize;
        let mut guard = 0usize;
        let mut err: Option<String> = None;
        loop {
            if edits.len() >= 5_000_000 || guard > 10_000_000 {
                break;
            }
            guard += 1;
            let sub = &doc.text[range.0..range.1];
            match search::find_next_caps(sub, &opts2, from) {
                Ok(Some((s, e, caps))) => {
                    let (gs, ge) = (range.0 + s, range.0 + e);
                    let repl = search::expand_replacement(&opts, &replace_with, &doc.text[gs..ge], &caps);
                    edits.push((gs, ge, repl));
                    if e == s {
                        let nc = sub[e..].chars().next();
                        from = e + nc.map(|c| c.len_utf8()).unwrap_or(1);
                        if from > sub.len() {
                            break;
                        }
                    } else {
                        from = e;
                    }
                }
                Ok(None) => break,
                Err(e) => {
                    err = Some(e);
                    break;
                }
            }
        }
        if let Some(e) = err {
            self.find.status = format!("Replace All: {}", e);
            self.find.status_red = true;
            return 0;
        }
        let n = edits.len();
        // `edits` is in ascending document order; apply_multi applies it back-to-front.
        doc.apply_multi(&edits);
        doc.anchor = range.0.min(doc.text.len());
        doc.caret = range.0.min(doc.text.len());
        self.editor.reveal();
        self.find.status = format!("Replace All: {} occurrence{} replaced", n, if n == 1 { "" } else { "s" });
        self.find.status_red = false;
        n
    }

    pub fn find_all_to_doc(&mut self) {
        if self.find.query.is_empty() {
            self.find.status = "Find All: empty search string".to_string();
            self.find.status_red = true;
            return;
        }
        let opts = self.find_opts();
        let doc = &self.docs[self.active];
        let range = if opts.in_selection {
            doc.sel_range().unwrap_or((0, doc.text.len()))
        } else {
            (0, doc.text.len())
        };
        let matches = match search::find_all_range(&doc.text, &opts, range, 50_000) {
            Ok(v) => v,
            Err(e) => {
                self.find.status = format!("Find All: {}", e);
                self.find.status_red = true;
                return;
            }
        };
        let name = doc.display_name();
        let mut out = String::new();
        for (s, e) in &matches {
            let line = doc.line_of(*s);
            let ls = doc.line_start(line);
            let le = doc.line_end(line);
            let text = doc.text[ls..le].trim_end();
            out.push_str(&format!("Line {}: {}\n", line + 1, text));
            let _ = (s, e);
        }
        let n = matches.len();
        self.refresh_find_marks();
        let id = self.next_id;
        self.next_id += 1;
        let no = self.next_untitled;
        self.next_untitled += 1;
        let mut d = Document::new_untitled(id, no, Eol::Crlf, Encoding::Utf8, Lang::Normal);
        d.text = out;
        d.lines = build_lines(&d.text);
        d.modified = false;
        d.path = None;
        self.docs.push(d);
        self.active = self.docs.len() - 1;
        self.focus_editor = true;
        self.find.status = format!("Find All: {} match(es) in \"{}\"", n, name);
        self.find.status_red = false;
    }

    pub fn goto_line(&mut self) {
        let n: usize = self.goto_input.trim().parse().unwrap_or(0);
        let offset_mode = self.goto_offset;
        let doc = &mut self.docs[self.active];
        let pos = if offset_mode {
            // 1-based character offset, clamped to the end of the document
            let mut p = doc.text.len();
            let mut seen = 0usize;
            for (i, ch) in doc.text.char_indices() {
                if seen + 1 >= n.max(1) {
                    p = i;
                    break;
                }
                seen += 1;
                let _ = ch;
            }
            p
        } else {
            let target = n.clamp(1, doc.line_count());
            doc.line_start(target - 1)
        };
        doc.caret = pos;
        doc.anchor = pos;
        self.editor.reveal();
        self.dialog = Dialog::None;
        self.focus_editor = true;
        self.begin_end_select = None;
    }

    pub fn goto_matching_brace(&mut self) {
        let doc = &mut self.docs[self.active];
        let b = doc.text.as_bytes();
        let pos = doc.caret.min(b.len());
        let pairs: [(u8, u8); 3] = [(b'{', b'}'), (b'(', b')'), (b'[', b']')];
        let mut target: Option<usize> = None;
        for (open, close) in pairs {
            if pos < b.len() && b[pos] == open {
                let mut depth = 0i32;
                let mut i = pos;
                while i < b.len() {
                    if b[i] == open {
                        depth += 1;
                    } else if b[i] == close {
                        depth -= 1;
                        if depth == 0 {
                            target = Some(i);
                            break;
                        }
                    }
                    i += 1;
                }
                if target.is_some() {
                    break;
                }
            }
            if pos < b.len() && b[pos] == close {
                let mut depth = 0i32;
                let mut i = pos;
                loop {
                    if b[i] == close {
                        depth += 1;
                    } else if b[i] == open {
                        depth -= 1;
                        if depth == 0 {
                            target = Some(i);
                            break;
                        }
                    }
                    if i == 0 {
                        break;
                    }
                    i -= 1;
                }
                if target.is_some() {
                    break;
                }
            }
            // if caret sits right before a closing brace, jump to its opening partner
            if pos < b.len() && b[pos] == close {
                let mut depth = 0i32;
                let mut i = pos;
                loop {
                    if b[i] == close {
                        depth += 1;
                    } else if b[i] == open {
                        depth -= 1;
                        if depth == 0 {
                            target = Some(i);
                            break;
                        }
                    }
                    if i == 0 {
                        break;
                    }
                    i -= 1;
                }
                if target.is_some() {
                    break;
                }
            }
        }
        if let Some(t) = target {
            doc.caret = t;
            doc.anchor = t;
            self.editor.reveal();
        } else {
            self.set_toast("No matching brace found");
        }
    }

    // ------------------------------------------------------------------ editing helpers

    pub fn selection_or_word(&self) -> Option<(usize, usize)> {
        let doc = self.current()?;
        doc.sel_range().or_else(|| doc.word_at(doc.caret))
    }

    pub fn apply_case(&mut self, op: CaseOp) {
        let Some(doc) = self.current_mut() else { return };
        if doc.read_only {
            return;
        }
        let range = doc.sel_range().or_else(|| doc.word_at(doc.caret));
        let Some((a, b)) = range else { return };
        let src = doc.text[a..b].to_string();
        let out = match op {
            CaseOp::Upper => src.to_uppercase(),
            CaseOp::Lower => src.to_lowercase(),
            CaseOp::Proper => {
                let mut o = String::new();
                let mut new_word = true;
                for c in src.chars() {
                    if c.is_alphanumeric() || c == '_' {
                        if new_word {
                            o.extend(c.to_uppercase());
                        } else {
                            o.extend(c.to_lowercase());
                        }
                        new_word = false;
                    } else {
                        o.push(c);
                        new_word = true;
                    }
                }
                o
            }
            CaseOp::Invert => src
                .chars()
                .map(|c| {
                    if c.is_uppercase() {
                        c.to_lowercase().next().unwrap_or(c)
                    } else if c.is_lowercase() {
                        c.to_uppercase().next().unwrap_or(c)
                    } else {
                        c
                    }
                })
                .collect(),
            CaseOp::Sentence => {
                let mut o = String::new();
                let mut start = true;
                for c in src.chars() {
                    if start && c.is_alphabetic() {
                        o.extend(c.to_uppercase());
                        start = false;
                    } else {
                        o.extend(c.to_lowercase());
                        if matches!(c, '.' | '!' | '?' | '\n') {
                            start = true;
                        }
                    }
                }
                o
            }
        };
        doc.apply_edit(a, b, &out, true);
        doc.anchor = a;
        doc.caret = a + out.len();
        self.editor.reveal();
    }

    pub fn copy_selection(&mut self, ctx: &Context, cut: bool) {
        let (sel, read_only) = match self.current() {
            Some(d) => (d.selected_text(), d.read_only),
            None => return,
        };
        if let Some(s) = sel {
            self.set_clipboard(ctx, s);
            if cut && !read_only {
                if let Some(doc) = self.current_mut() {
                    doc.replace_selection("");
                }
            }
        }
    }

    /// Pastes the text last seen on the clipboard. egui delivers clipboard text through
    /// `Event::Paste` (Ctrl+V) and `Context::copy_text` writes to it, so no Win32 clipboard
    /// access is needed.
    pub fn paste_clipboard(&mut self) {
        let Some(s) = self.clipboard_text.clone() else { return };
        let s = s.replace("\r\n", "\n").replace('\r', "\n");
        let mut changed = false;
        if let Some(doc) = self.current_mut() {
            if !doc.read_only {
                doc.insert_text(&s);
                changed = true;
            }
        }
        if changed {
            self.editor.reveal();
        }
    }

    pub fn toggle_bookmark(&mut self) {
        let Some(doc) = self.current_mut() else { return };
        let line = doc.line_of(doc.caret) as u32;
        if let Some(p) = doc.bookmarks.iter().position(|&l| l == line) {
            doc.bookmarks.remove(p);
        } else {
            doc.bookmarks.push(line);
            doc.bookmarks.sort_unstable();
        }
    }

    pub fn jump_bookmark(&mut self, next: bool) {
        let Some(doc) = self.current_mut() else { return };
        if doc.bookmarks.is_empty() {
            self.set_toast("No bookmarks");
            return;
        }
        let cur = doc.line_of(doc.caret) as u32;
        let target = if next {
            doc.bookmarks.iter().copied().find(|&l| l > cur).unwrap_or(doc.bookmarks[0])
        } else {
            doc.bookmarks.iter().rev().copied().find(|&l| l < cur).unwrap_or(*doc.bookmarks.last().unwrap())
        };
        let pos = doc.line_start(target as usize);
        doc.caret = pos;
        doc.anchor = pos;
        self.editor.reveal();
    }

    pub fn zoom_by(&mut self, delta: i32) {
        let z = (self.zoom_pct + delta).clamp(20, 500);
        self.zoom_pct = z;
        self.sync_cfg();
    }

    pub fn toggle_show_all(&mut self) {
        let both = self.cfg.show_ws && self.cfg.show_eol;
        self.cfg.show_ws = !both;
        self.cfg.show_eol = !both;
    }

    pub fn open_containing_folder(&mut self) {
        let Some(doc) = self.current() else { return };
        if let Some(p) = &doc.path {
            let _ = std::process::Command::new("explorer").arg(format!("/select,{}", p.display())).spawn();
        } else {
            let dir = std::env::current_dir().unwrap_or_default();
            let _ = std::process::Command::new("explorer").arg(dir).spawn();
        }
    }

    pub fn expand_run_vars(&self, cmd: &str) -> String {
        let Some(doc) = self.current() else { return cmd.to_string() };
        let full = doc.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        let dir = doc.path.as_ref().and_then(|p| p.parent()).map(|p| p.display().to_string()).unwrap_or_else(|| std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default());
        let file = doc.path.as_ref().and_then(|p| p.file_name()).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| doc.display_name());
        let name = doc.path.as_ref().and_then(|p| p.file_stem()).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| doc.display_name());
        let ext = doc.path.as_ref().and_then(|p| p.extension()).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let line = doc.line_of(doc.caret) + 1;
        let col = doc.col_of(doc.caret, self.cfg.tab_size) + 1;
        let word = doc.word_at(doc.caret).map(|(a, b)| doc.text[a..b].to_string()).unwrap_or_default();
        cmd.replace("$(FULL_CURRENT_PATH)", &full)
            .replace("$(CURRENT_DIRECTORY)", &dir)
            .replace("$(FILE_NAME)", &file)
            .replace("$(NAME_PART)", &name)
            .replace("$(EXT_PART)", &ext)
            .replace("$(CURRENT_LINE)", &line.to_string())
            .replace("$(CURRENT_COLUMN)", &col.to_string())
            .replace("$(CURRENT_WORD)", &word)
    }

    pub fn execute_run(&mut self, ctx: &Context) {
        let raw = self.run_cmd.trim().to_string();
        if raw.is_empty() {
            return;
        }
        let cmd = self.expand_run_vars(&raw);
        let dir = self.current().and_then(|d| d.path.as_ref()).and_then(|p| p.parent()).map(|p| p.to_path_buf()).unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
        match std::process::Command::new("cmd").args(["/C", &cmd]).current_dir(&dir).spawn() {
            Ok(_) => {
                self.dialog = Dialog::None;
                self.focus_editor = true;
            }
            Err(e) => {
                self.show_message("Run failed", format!("{}: {}", cmd, e));
            }
        }
        let _ = ctx;
    }

    // ------------------------------------------------------------------ macro

    pub fn macro_start(&mut self) {
        if let Some(doc) = self.current() {
            self.macro_rec = Some(MacroRec { doc_id: doc.id, undo_start: doc.undo.len() });
            self.set_toast("Recording macro...");
        }
    }

    pub fn macro_stop(&mut self) {
        let Some(rec) = self.macro_rec.take() else { return };
        if let Some(doc) = self.docs.iter().find(|d| d.id == rec.doc_id) {
            let start = rec.undo_start.min(doc.undo.len());
            let mut edits: Vec<Edit> = doc.undo[start..].to_vec();
            edits.reverse();
            if edits.is_empty() {
                self.set_toast("Macro is empty");
            } else {
                self.macros.push(("Recorded Macro".to_string(), edits));
                self.set_toast("Macro recorded");
            }
        }
    }

    pub fn macro_play(&mut self) {
        let Some((_, edits)) = self.macros.last().cloned() else { return };
        if edits.is_empty() {
            self.set_toast("No macro recorded");
            return;
        }
        let Some(doc) = self.current_mut() else { return };
        if doc.read_only {
            return;
        }
        for e in edits {
            let start = e.start.min(doc.text.len());
            if doc.text.len() >= start + e.old.len() && &doc.text[start..start + e.old.len()] == e.old.as_str() {
                doc.apply_edit(start, start + e.old.len(), &e.new, true);
                doc.caret = start + e.new.len();
                doc.anchor = doc.caret;
            }
        }
        self.editor.reveal();
    }

    pub fn macro_trim_save(&mut self, ctx: &Context) {
        if let Some(doc) = self.current_mut() {
            if !doc.read_only {
                let all = (0, doc.line_count() - 1);
                let _ = all;
                doc.anchor = 0;
                doc.caret = doc.text.len();
                doc.trim_lines(false, true, false);
                doc.anchor = 0;
                doc.caret = 0;
            }
        }
        let idx = self.active;
        if self.docs.get(idx).map(|d| d.path.is_some() && d.modified).unwrap_or(false) {
            self.save_doc(idx, false);
        }
        let _ = ctx;
    }

    // ------------------------------------------------------------------ actions

    // ------------------------------------------------------------------ additions (phases 1+2)

    fn config_file() -> Option<PathBuf> {
        if let Ok(a) = std::env::var("APPDATA") {
            return Some(PathBuf::from(a).join("NotepadX").join("config.ini"));
        }
        std::env::var("USERPROFILE").ok().map(|h| PathBuf::from(h).join(".notepadx.ini"))
    }

    pub fn load_config(&mut self) {
        let Some(p) = Self::config_file() else { return };
        let Ok(text) = std::fs::read_to_string(&p) else { return };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            match k.trim() {
                "dark" => self.dark = v == "1",
                "font_pt" => {
                    if let Ok(pt) = v.parse::<i32>() {
                        self.base_px = (pt.clamp(6, 48) * DEFAULT_DPI / 72) as f32;
                    }
                }
                "tab_size" => {
                    if let Ok(n) = v.parse::<usize>() {
                        self.cfg.tab_size = n.clamp(1, 16);
                    }
                }
                "large_mb" => {
                    if let Ok(n) = v.parse::<u64>() {
                        self.large_threshold_mb = n.clamp(LARGE_FILE_MIN_MB, LARGE_FILE_MAX_MB);
                    }
                }
                "large_restrict" => self.large_restrict = v == "1",
                "large_wrap" => self.large_deactivate_word_wrap = v == "1",
                "wrap" => self.cfg.wrap = v == "1",
                "use_spaces" => self.cfg.use_spaces = v == "1",
                "auto_indent" => self.cfg.auto_indent = v == "1",
                "show_ws" => self.cfg.show_ws = v == "1",
                "show_eol" => self.cfg.show_eol = v == "1",
                "indent_guide" => self.cfg.indent_guide = v == "1",
                "zoom_pct" => {
                    if let Ok(n) = v.parse::<i32>() {
                        self.zoom_pct = n.clamp(20, 500);
                    }
                }
                "date_format" if !v.is_empty() => self.date_time_format = v.to_string(),
                "recent" => self.recent = v.split('|').filter(|s| !s.is_empty()).map(PathBuf::from).collect(),
                "closed_recent" => {
                    self.closed_recent = v.split('|').filter(|s| !s.is_empty()).map(PathBuf::from).collect();
                }
                _ => {}
            }
        }
    }

    pub fn save_config(&mut self) {
        self.config_dirty = false;
        let Some(p) = Self::config_file() else { return };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let b = |v: bool| if v { "1" } else { "0" };
        let pt = (self.base_px * 72.0 / DEFAULT_DPI as f32).round() as i32;
        let join = |v: &[PathBuf]| v.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("|");
        let body = format!(
            "dark={}\nfont_pt={}\ntab_size={}\nlarge_mb={}\nlarge_restrict={}\nlarge_wrap={}\nwrap={}\nuse_spaces={}\nauto_indent={}\nshow_ws={}\nshow_eol={}\nindent_guide={}\nzoom_pct={}\ndate_format={}\nrecent={}\nclosed_recent={}\n",
            b(self.dark),
            pt,
            self.cfg.tab_size,
            self.large_threshold_mb,
            b(self.large_restrict),
            b(self.large_deactivate_word_wrap),
            b(self.cfg.wrap),
            b(self.cfg.use_spaces),
            b(self.cfg.auto_indent),
            b(self.cfg.show_ws),
            b(self.cfg.show_eol),
            b(self.cfg.indent_guide),
            self.zoom_pct,
            self.date_time_format,
            join(&self.recent),
            join(&self.closed_recent),
        );
        let _ = std::fs::write(&p, body);
    }

    pub fn remember_clipboard(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        self.clipboard_text = Some(s.to_string());
        self.clipboard_history.retain(|x| x != s);
        self.clipboard_history.insert(0, s.to_string());
        self.clipboard_history.truncate(30);
    }

    pub fn set_clipboard(&mut self, ctx: &Context, text: String) {
        ctx.copy_text(text.clone());
        self.remember_clipboard(&text);
    }

    fn local_time_parts() -> (i32, u32, u32, u32, u32, u32) {
        #[cfg(windows)]
        unsafe {
            #[repr(C)]
            struct SysTime {
                year: u16,
                month: u16,
                dow: u16,
                day: u16,
                hour: u16,
                minute: u16,
                second: u16,
                ms: u16,
            }
            #[link(name = "kernel32")]
            extern "system" {
                fn GetLocalTime(t: *mut SysTime);
            }
            let mut st = SysTime { year: 0, month: 0, dow: 0, day: 0, hour: 0, minute: 0, second: 0, ms: 0 };
            GetLocalTime(&mut st);
            (st.year as i32, st.month as u32, st.day as u32, st.hour as u32, st.minute as u32, st.second as u32)
        }
        #[cfg(not(windows))]
        {
            use std::time::{SystemTime, UNIX_EPOCH};
            let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let days = (secs / 86400) as i64;
            let rem = secs % 86400;
            let z = days + 719468;
            let era = if z >= 0 { z } else { z - 146096 } / 146097;
            let doe = (z - era * 146097) as u64;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let y = yoe as i64 + era * 400;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
            let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
            (if m <= 2 { y + 1 } else { y } as i32, m, d, (rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32)
        }
    }

    /// Expands %Y %m %d %H %M %S and %% in a Notepad++-style date/time format string.
    pub fn format_datetime(fmt: &str) -> String {
        let (y, mo, d, h, mi, s) = Self::local_time_parts();
        let mut out = String::new();
        let mut it = fmt.chars().peekable();
        while let Some(c) = it.next() {
            if c == '%' {
                match it.next() {
                    Some('Y') => out.push_str(&format!("{:04}", y)),
                    Some('y') => out.push_str(&format!("{:02}", y % 100)),
                    Some('m') => out.push_str(&format!("{:02}", mo)),
                    Some('d') => out.push_str(&format!("{:02}", d)),
                    Some('H') => out.push_str(&format!("{:02}", h)),
                    Some('M') => out.push_str(&format!("{:02}", mi)),
                    Some('S') => out.push_str(&format!("{:02}", s)),
                    Some('%') => out.push('%'),
                    Some(o) => {
                        out.push('%');
                        out.push(o);
                    }
                    None => out.push('%'),
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    fn insert_at_caret(&mut self, text: &str) {
        if let Some(doc) = self.current_mut() {
            if !doc.read_only {
                doc.insert_text(text);
                self.editor.reveal();
            }
        }
    }

    fn copy_what(&mut self, ctx: &Context, what: CopyWhat) {
        let full = |p: &PathBuf| p.display().to_string();
        let out: String = match what {
            CopyWhat::FullPath => match self.current().and_then(|d| d.path.as_ref()) {
                Some(p) => full(p),
                None => return,
            },
            CopyWhat::FileName => match self.current() {
                Some(d) => d.display_name(),
                None => return,
            },
            CopyWhat::DirPath => match self.current().and_then(|d| d.path.as_ref()).and_then(|p| p.parent()) {
                Some(p) => p.display().to_string(),
                None => return,
            },
            CopyWhat::AllNames => self.docs.iter().map(|d| d.display_name()).collect::<Vec<_>>().join("\n"),
            CopyWhat::AllPaths => self.docs.iter().map(|d| d.full_path()).collect::<Vec<_>>().join("\n"),
        };
        self.set_clipboard(ctx, out);
        self.set_toast("Copied to clipboard");
    }

    fn apply_readonly(&mut self, scope: ReadOnlyScope) {
        match scope {
            ReadOnlyScope::Current => {
                if let Some(d) = self.current_mut() {
                    d.read_only = !d.read_only;
                }
            }
            ReadOnlyScope::All => {
                for d in &mut self.docs {
                    d.read_only = true;
                }
            }
            ReadOnlyScope::ClearAll => {
                for d in &mut self.docs {
                    d.read_only = false;
                }
            }
            ReadOnlyScope::WindowsAttr => {
                let Some(p) = self.current().and_then(|d| d.path.clone()) else { return };
                let Ok(md) = std::fs::metadata(&p) else { return };
                let mut perm = md.permissions();
                let was = perm.readonly();
                perm.set_readonly(!was);
                match std::fs::set_permissions(&p, perm) {
                    Ok(()) => self.set_toast(if was { "Cleared the read-only attribute" } else { "Set the read-only attribute" }),
                    Err(e) => self.show_message("Read-Only Attribute", format!("{}: {}", p.display(), e)),
                }
            }
        }
    }

    fn close_many(&mut self, mode: CloseMany, ctx: &Context) {
        let ids: Vec<u64> = match mode {
            CloseMany::ButActive => {
                let Some(active) = self.current().map(|d| d.id) else { return };
                self.docs.iter().filter(|d| d.id != active).map(|d| d.id).collect()
            }
            CloseMany::ButPinned => self.docs.iter().filter(|d| !d.pinned).map(|d| d.id).collect(),
            CloseMany::ToLeft => self.docs.iter().take(self.active).map(|d| d.id).collect(),
            CloseMany::ToRight => self.docs.iter().skip(self.active + 1).map(|d| d.id).collect(),
            CloseMany::Unchanged => self.docs.iter().filter(|d| !d.modified).map(|d| d.id).collect(),
        };
        if !ids.is_empty() {
            self.request_close(ids, false, ctx);
        }
    }

    fn complete_rename(&mut self) {
        let name = self.rename_input.trim().to_string();
        if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains(':') {
            self.show_message("Rename", "Please enter a valid file name.".to_string());
            return;
        }
        let Some(doc) = self.current() else { return };
        let Some(old) = doc.path.clone() else {
            // untitled documents are renamed by saving under a new name
            let idx = self.active;
            self.save_doc(idx, true);
            return;
        };
        let new_path = old.parent().map(|p| p.join(&name)).unwrap_or_else(|| PathBuf::from(&name));
        if new_path != old {
            if new_path.exists() {
                self.show_message("Rename", format!("A file named \"{}\" already exists.", name));
                return;
            }
            if let Err(e) = std::fs::rename(&old, &new_path) {
                self.show_message("Rename", format!("Cannot rename: {}", e));
                return;
            }
            let old_key = Self::path_key(&old);
            self.recent.retain(|p| Self::path_key(p) != old_key);
            if let Some(d) = self.current_mut() {
                d.path = Some(new_path.clone());
                if d.lang == Lang::Normal || d.lang == Lang::from_path(&old) {
                    d.lang = Lang::from_path(&new_path);
                }
                d.modified = false;
            }
            self.remember_recent(&new_path);
            self.set_toast(&format!("Renamed to {}", name));
        }
        self.dialog = Dialog::None;
        self.focus_editor = true;
    }

    fn recycle_current(&mut self) {
        let Some(p) = self.current().and_then(|d| d.path.clone()) else { return };
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            #[repr(C)]
            struct ShFileOp {
                hwnd: *mut std::ffi::c_void,
                w_func: u32,
                p_from: *const u16,
                p_to: *mut u16,
                f_flags: u16,
                any_aborted: i32,
                name_mappings: *mut std::ffi::c_void,
                progress_title: *const u16,
            }
            #[link(name = "shell32")]
            extern "system" {
                fn SHFileOperationW(op: *mut ShFileOp) -> i32;
            }
            let mut wide: Vec<u16> = p.as_os_str().encode_wide().collect();
            wide.push(0);
            wide.push(0);
            let mut op = ShFileOp {
                hwnd: std::ptr::null_mut(),
                w_func: 3, // FO_DELETE
                p_from: wide.as_ptr(),
                p_to: std::ptr::null_mut(),
                f_flags: 0x40 | 0x10 | 0x4 | 0x400, // ALLOWUNDO | NOCONFIRMATION | SILENT | NOERRORUI
                any_aborted: 0,
                name_mappings: std::ptr::null_mut(),
                progress_title: std::ptr::null(),
            };
            let ok = unsafe { SHFileOperationW(&mut op) == 0 && op.any_aborted == 0 };
            if ok {
                let key = Self::path_key(&p);
                self.recent.retain(|r| Self::path_key(r) != key);
                if let Some(id) = self.current().map(|d| d.id) {
                    self.remove_doc_by_id(id);
                }
                self.set_toast("Moved to Recycle Bin");
                self.config_dirty = true;
            } else {
                self.show_message("Move to Recycle Bin", format!("Could not move \"{}\" to the Recycle Bin.", p.display()));
            }
        }
        #[cfg(not(windows))]
        {
            let _ = p;
        }
    }

    fn restore_closed(&mut self) {
        let Some(p) = self.closed_recent.pop() else {
            self.set_toast("No recently closed file");
            return;
        };
        match self.open_path_inner(&p) {
            Ok(i) => {
                self.active = i;
                self.focus_editor = true;
            }
            Err(e) => self.show_message("Restore Recent Closed File", e),
        }
        self.config_dirty = true;
    }

    fn begin_save_session(&mut self) {
        let dir = self.current().and_then(|d| d.path.as_ref()).and_then(|p| p.parent()).map(|p| p.to_path_buf());
        self.begin_file_dialog(FileDialogKind::Save, "Save Session", dir.as_deref(), "session", "session", FileDialogTarget::SessionSave);
    }

    fn begin_load_session(&mut self) {
        let dir = self.current().and_then(|d| d.path.as_ref()).and_then(|p| p.parent()).map(|p| p.to_path_buf());
        self.begin_file_dialog(FileDialogKind::Open, "Load Session", dir.as_deref(), "", "session", FileDialogTarget::SessionLoad);
    }

    fn write_session(&mut self, path: &Path) {
        let mut out = String::from("# NotepadX session v1\n");
        out.push_str(&format!("active={}\n", self.active));
        for d in &self.docs {
            if let Some(p) = &d.path {
                out.push_str(&format!("file={}\n", p.display()));
            }
        }
        if let Err(e) = std::fs::write(path, out) {
            self.show_message("Save Session", format!("{}: {}", path.display(), e));
        } else {
            self.set_toast(&format!("Session saved: {}", path.display()));
        }
    }

    fn read_session(&mut self, path: &Path) {
        let Ok(text) = std::fs::read_to_string(path) else {
            self.show_message("Load Session", format!("Cannot read {}", path.display()));
            return;
        };
        let mut want_active = 0usize;
        let mut opened: Vec<(usize, usize)> = Vec::new(); // (index in session, doc index)
        let mut n = 0usize;
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("active=") {
                want_active = v.trim().parse().unwrap_or(0);
            } else if let Some(v) = line.strip_prefix("file=") {
                match self.open_path_inner(Path::new(v.trim())) {
                    Ok(i) => opened.push((n, i)),
                    Err(e) => self.show_message("Open failed", e),
                }
                n += 1;
            }
        }
        if let Some(&(_, i)) = opened.iter().find(|(s, _)| *s == want_active).or_else(|| opened.last()) {
            self.active = i;
            self.focus_editor = true;
        }
        self.dialog = Dialog::None;
        self.set_toast(&format!("Session loaded: {} file(s)", opened.len()));
    }

    fn open_cmd_here(&mut self) {
        let dir = self
            .current()
            .and_then(|d| d.path.as_ref())
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
        let _ = std::process::Command::new("cmd").current_dir(&dir).args(["/C", "start", "", "cmd.exe"]).spawn();
    }

    fn open_default_viewer(&mut self) {
        let Some(p) = self.current().and_then(|d| d.path.clone()) else { return };
        let _ = std::process::Command::new("cmd").args(["/C", "start", "", &p.display().to_string()]).spawn();
    }

    fn view_in_browser(&mut self, which: u8) {
        let Some(p) = self.current().and_then(|d| d.path.clone()) else { return };
        let exe = match which {
            0 => "firefox.exe",
            1 => "chrome.exe",
            2 => "msedge.exe",
            _ => "iexplore.exe",
        };
        let _ = std::process::Command::new("cmd")
            .args(["/C", &format!("start \"\" {} \"{}\"", exe, p.display())])
            .spawn();
    }

    fn tab_op(&mut self, op: TabOp) {
        let n = self.docs.len();
        if n == 0 {
            return;
        }
        match op {
            TabOp::First => self.active = 0,
            TabOp::Last => self.active = n - 1,
            TabOp::Next => self.active = (self.active + 1) % n,
            TabOp::Prev => self.active = (self.active + n - 1) % n,
            TabOp::MoveForward => {
                if self.active + 1 < n {
                    self.docs.swap(self.active, self.active + 1);
                    self.active += 1;
                }
            }
            TabOp::MoveBackward => {
                if self.active > 0 {
                    self.docs.swap(self.active, self.active - 1);
                    self.active -= 1;
                }
            }
        }
        self.focus_editor = true;
    }

    fn sort_docs(&mut self, mode: DocSort) {
        if self.docs.is_empty() {
            return;
        }
        let active_id = self.docs[self.active].id;
        let key_str = |d: &Document, kind: u8| -> String {
            match kind {
                0 => d.display_name().to_lowercase(),
                1 => d.full_path().to_lowercase(),
                _ => d
                    .path
                    .as_ref()
                    .and_then(|p| p.extension())
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default(),
            }
        };
        let mtime = |d: &Document| -> std::time::SystemTime {
            d.path
                .as_ref()
                .and_then(|p| std::fs::metadata(p).ok())
                .and_then(|m| m.modified().ok())
                .unwrap_or(std::time::UNIX_EPOCH)
        };
        self.docs.sort_by(|a, b| match mode {
            DocSort::NameAsc => key_str(a, 0).cmp(&key_str(b, 0)),
            DocSort::NameDesc => key_str(b, 0).cmp(&key_str(a, 0)),
            DocSort::PathAsc => key_str(a, 1).cmp(&key_str(b, 1)),
            DocSort::PathDesc => key_str(b, 1).cmp(&key_str(a, 1)),
            DocSort::TypeAsc => key_str(a, 2).cmp(&key_str(b, 2)).then(key_str(a, 0).cmp(&key_str(b, 0))),
            DocSort::TypeDesc => key_str(b, 2).cmp(&key_str(a, 2)).then(key_str(a, 0).cmp(&key_str(b, 0))),
            DocSort::LenAsc => a.text.len().cmp(&b.text.len()),
            DocSort::LenDesc => b.text.len().cmp(&a.text.len()),
            DocSort::TimeAsc => mtime(a).cmp(&mtime(b)),
            DocSort::TimeDesc => mtime(b).cmp(&mtime(a)),
        });
        if let Some(i) = self.docs.iter().position(|d| d.id == active_id) {
            self.active = i;
        }
    }

    fn print_current_document(&mut self) {
        let Some((text, name)) = self.current().map(|d| (d.text.clone(), d.display_name())) else { return };
        let mut tmp = std::env::temp_dir();
        tmp.push("notepadx_print.txt");
        if let Err(e) = std::fs::write(&tmp, text.as_bytes()) {
            self.show_message("Print", format!("Cannot prepare the document for printing: {}", e));
            return;
        }
        match std::process::Command::new("notepad.exe").arg("/p").arg(&tmp).spawn() {
            Ok(_) => self.set_toast(&format!("Printing {}", name)),
            Err(e) => self.show_message("Print", format!("Cannot start the print job: {}", e)),
        }
    }

    fn summary_text(&self) -> String {
        let Some(d) = self.current() else { return "No open document.".to_string() };
        let words = d.text.split_whitespace().count();
        let chars = d.text.chars().count();
        let bytes = d.text.len();
        format!(
            "{} ({})\n\nLines: {}\nWords: {}\nCharacters: {}\nBytes (UTF-8): {}\nEncoding: {}\nLine endings: {}\nLanguage: {}",
            d.display_name(),
            d.full_path(),
            d.line_count(),
            words,
            chars,
            bytes,
            d.encoding.label(),
            d.eol.label(),
            d.lang.display()
        )
    }

    fn debug_info_text(&self) -> String {
        let cfg = Self::config_file().map(|p| p.display().to_string()).unwrap_or_else(|| "(none)".into());
        format!(
            "{} {}\nUI: Rust + eframe/egui {}\n\nOpen documents: {}\nActive document: {}\nRecent files: {}\nSettings file: {}\nDate/time format: {}\nWorkspace folder: {}\nActive panel: {:?}\nSearch hits: {}\nClipboard history entries: {}",
            APP_NAME,
            VERSION,
            "0.29.1",
            self.docs.len(),
            self.current().map(|d| d.display_name()).unwrap_or_else(|| "-".into()),
            self.recent.len(),
            cfg,
            self.date_time_format,
            self.workspace_dir.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "-".into()),
            self.panel,
            self.search_hits.len(),
            self.clipboard_history.len()
        )
    }

    fn cmdline_args_text() -> String {
        "Usage: notepadx [options] [files...]\n\n  files...                 open one or more files (paths may contain spaces)\n  --screenshot <out.png>   render the window off-screen and save a PNG, then exit\n  --help                   show the command line help\n\nOther NotepadX switches are ignored so the editor can be used as a file handler.".to_string()
    }

    fn toggle_panel(&mut self, kind: PanelKind) {
        self.panel = if self.panel == Some(kind) { None } else { Some(kind) };
    }

    pub(crate) fn begin_open_workspace(&mut self) {
        let init = self.workspace_dir.clone().or_else(|| self.current().and_then(|d| d.path.as_ref()).and_then(|p| p.parent()).map(|p| p.to_path_buf()));
        self.begin_file_dialog(FileDialogKind::SelectFolder, "Open Folder as Workspace", init.as_deref(), "", "", FileDialogTarget::OpenWorkspace);
    }

    // ---- search results / marks / styles ------------------------------------------------

    fn remember_hits_from_doc(&mut self, doc_idx: usize, matches: &[(usize, usize)]) {
        let Some(doc) = self.docs.get(doc_idx) else { return };
        let doc_id = doc.id;
        let mut hits = Vec::with_capacity(matches.len());
        for (s, _e) in matches {
            let line = doc.line_of(*s);
            let ls = doc.line_start(line);
            let le = doc.line_end(line);
            let mut text = doc.text[ls..le].trim().to_string();
            if text.chars().count() > 160 {
                text = text.chars().take(160).collect::<String>() + "...";
            }
            hits.push(SearchHit { path: doc.path.clone(), doc_id: Some(doc_id), pos: *s, line: line + 1, text, in_file: false });
        }
        self.search_hits = hits;
        self.search_hit_cur = usize::MAX;
    }

    /// Recomputes the "find mark" style (index 5) and the search-result hit list for the
    /// active document from the current Find query.
    fn refresh_find_marks(&mut self) {
        let mut opts = self.find_opts();
        opts.in_selection = false;
        opts.wrap = false;
        let q = opts.query.clone();
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        doc.clear_style(Some(5));
        if q.is_empty() {
            self.search_hits.clear();
            self.search_hit_cur = usize::MAX;
            return;
        }
        let res = search::find_all_range(&doc.text, &opts, (0, doc.text.len()), 20_000);
        if let Ok(v) = res {
            for (s, e) in &v {
                doc.add_style(*s, *e, 5);
            }
            let idx = self.active;
            self.remember_hits_from_doc(idx, &v);
        }
    }

    pub(crate) fn jump_to_hit(&mut self, idx: usize) -> bool {
        let Some(hit) = self.search_hits.get(idx).cloned() else { return false };
        if hit.in_file {
            let Some(p) = hit.path.clone() else { return false };
            match self.open_path_inner(&p) {
                Ok(i) => {
                    self.active = i;
                    if let Some(doc) = self.docs.get_mut(i) {
                        let l = hit.line.saturating_sub(1).min(doc.line_count().saturating_sub(1));
                        let pos = doc.line_start(l);
                        doc.caret = pos;
                        doc.anchor = pos;
                    }
                    self.focus_editor = true;
                    self.editor.reveal();
                    self.search_hit_cur = idx;
                    true
                }
                Err(e) => {
                    self.show_message("Open failed", e);
                    false
                }
            }
        } else if let Some(id) = hit.doc_id {
            if let Some(i) = self.docs.iter().position(|d| d.id == id) {
                self.active = i;
                if let Some(doc) = self.docs.get_mut(i) {
                    let pos = hit.pos.min(doc.text.len());
                    doc.caret = pos;
                    doc.anchor = pos;
                }
                self.focus_editor = true;
                self.editor.reveal();
                self.search_hit_cur = idx;
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    fn hit_step(&mut self, next: bool) {
        let n = self.search_hits.len();
        if n == 0 {
            self.set_toast("No search results");
            return;
        }
        let i = if self.search_hit_cur == usize::MAX || self.search_hit_cur >= n {
            if next { 0 } else { n - 1 }
        } else if next {
            (self.search_hit_cur + 1) % n
        } else {
            (self.search_hit_cur + n - 1) % n
        };
        self.jump_to_hit(i);
    }

    fn find_prev_match(text: &str, opts: &SearchOpts, before: usize) -> Option<(usize, usize)> {
        let mut best = None;
        let mut p = 0usize;
        let mut guard = 0usize;
        while guard < 200_000 {
            guard += 1;
            match search::find_next(text, opts, p) {
                Ok(Some((s, e))) => {
                    if s < before {
                        best = Some((s, e));
                    } else {
                        break;
                    }
                    p = if e == s { e + 1 } else { e };
                    if p > text.len() {
                        break;
                    }
                }
                _ => break,
            }
        }
        best
    }

    fn find_volatile(&mut self, forward: bool) {
        let Some(doc) = self.current() else { return };
        let q = doc
            .selected_text()
            .filter(|s| !s.is_empty())
            .or_else(|| doc.word_at(doc.caret).map(|(a, b)| doc.text[a..b].to_string()));
        let Some(q) = q else {
            self.set_toast("Select a word first");
            return;
        };
        let opts = SearchOpts { query: q, match_case: false, whole_word: false, wrap: true, mode: SearchMode::Normal, in_selection: false };
        let doc = &mut self.docs[self.active];
        let len = doc.text.len();
        let found = if forward {
            let from = doc.sel_range().map(|(_, b)| b).unwrap_or(doc.caret).min(len);
            match search::find_next(&doc.text, &opts, from) {
                Ok(Some(x)) => Some(x),
                _ => search::find_next(&doc.text, &opts, 0).ok().flatten(),
            }
        } else {
            let from = doc.sel_range().map(|(a, _)| a).unwrap_or(doc.caret).min(len);
            match Self::find_prev_match(&doc.text, &opts, from) {
                Some(x) => Some(x),
                None => Self::find_prev_match(&doc.text, &opts, len + 1),
            }
        };
        if let Some((s, e)) = found {
            doc.anchor = s;
            doc.caret = e;
            self.editor.reveal();
        } else {
            self.set_toast("Not found");
        }
    }

    pub(crate) fn incremental_update(&mut self) {
        let Some(inc) = self.incremental.as_ref() else { return };
        let q = inc.query.clone();
        let origin = inc.origin.min(self.docs[self.active].text.len());
        let doc = &mut self.docs[self.active];
        if q.is_empty() {
            doc.anchor = origin;
            doc.caret = origin;
            return;
        }
        let opts = SearchOpts { query: q.clone(), match_case: false, whole_word: false, wrap: true, mode: SearchMode::Normal, in_selection: false };
        let found = match search::find_next(&doc.text, &opts, origin) {
            Ok(Some(x)) => Some(x),
            _ => search::find_next(&doc.text, &opts, 0).ok().flatten(),
        };
        if let Some((s, e)) = found {
            doc.anchor = s;
            doc.caret = e;
            self.editor.reveal();
        }
    }

    pub(crate) fn incremental_step(&mut self) {
        let Some(inc) = self.incremental.as_ref() else { return };
        let q = inc.query.clone();
        let origin = self.docs[self.active].sel_range().map(|(_, b)| b);
        let doc = &mut self.docs[self.active];
        let opts = SearchOpts { query: q, match_case: false, whole_word: false, wrap: true, mode: SearchMode::Normal, in_selection: false };
        let from = origin.filter(|b| *b < doc.text.len()).unwrap_or(0);
        let found = match search::find_next(&doc.text, &opts, from) {
            Ok(Some(x)) => Some(x),
            _ => search::find_next(&doc.text, &opts, 0).ok().flatten(),
        };
        if let Some((s, e)) = found {
            doc.anchor = s;
            doc.caret = e;
            self.editor.reveal();
        }
    }

    fn apply_mark_dialog(&mut self) {
        let q = self.mark_pattern.trim().to_string();
        if q.is_empty() {
            self.show_message("Mark", "Please enter a search string.".to_string());
            return;
        }
        let opts = SearchOpts {
            query: q,
            match_case: self.mark_match_case,
            whole_word: self.mark_whole_word,
            wrap: false,
            mode: if self.mark_regex { SearchMode::Regex } else { SearchMode::Normal },
            in_selection: false,
        };
        let style = self.mark_style.min(5);
        let doc_id = match self.current() {
            Some(d) => d.id,
            None => return,
        };
        let matches = {
            let doc = &self.docs[self.active];
            search::find_all_range(&doc.text, &opts, (0, doc.text.len()), 20_000)
        };
        match matches {
            Ok(v) => {
                let n = v.len();
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.clear_style(Some(style));
                    for (s, e) in v {
                        doc.add_style(s, e, style);
                    }
                    let _ = doc_id;
                }
                self.dialog = Dialog::None;
                self.focus_editor = true;
                self.set_toast(&format!("Marked {} occurrence(s)", n));
            }
            Err(e) => self.show_message("Mark", e),
        }
    }

    fn style_token(&mut self, idx: u8, all: bool) {
        let idx = idx.min(4);
        let Some(doc) = self.current() else { return };
        let range = match doc.sel_range() {
            Some(r) if r.1 > r.0 => r,
            _ => match doc.word_at(doc.caret) {
                Some(r) => r,
                None => {
                    self.set_toast("Select a word or token first");
                    return;
                }
            },
        };
        let token = doc.text[range.0..range.1].to_string();
        let text_len = doc.text.len();
        let doc = &mut self.docs[self.active];
        let mut n = 0usize;
        if all {
            let opts = SearchOpts { query: token.clone(), match_case: true, whole_word: false, wrap: false, mode: SearchMode::Normal, in_selection: false };
            if let Ok(v) = search::find_all_range(&doc.text, &opts, (0, text_len), 20_000) {
                n = v.len();
                for (s, e) in v {
                    doc.add_style(s, e, idx);
                }
            }
        } else {
            doc.add_style(range.0, range.1, idx);
            n = 1;
        }
        self.set_toast(&format!("Styled {} token(s) with style {}", n, idx + 1));
    }

    fn jump_style(&mut self, idx: u8, down: bool) {
        let Some(doc) = self.current_mut() else { return };
        let ranges = doc.styled_ranges(idx.min(5));
        if ranges.is_empty() {
            self.set_toast("No styled tokens");
            return;
        }
        let c = doc.caret;
        let pick = if down {
            ranges.iter().find(|(s, _)| *s > c).or_else(|| ranges.first())
        } else {
            ranges.iter().rev().find(|(s, _)| *s < c).or_else(|| ranges.last())
        };
        if let Some(&(s, e)) = pick {
            doc.anchor = s;
            doc.caret = e;
            self.editor.reveal();
        }
    }

    fn copy_styled(&mut self, ctx: &Context, which: u8) {
        let Some(doc) = self.current() else { return };
        let mut ranges: Vec<(usize, usize)> = match which {
            0..=4 => doc.styled_ranges(which),
            5 => doc.styled_ranges(5),
            _ => doc.styles.iter().map(|s| (s.0, s.1)).collect(),
        };
        ranges.sort_unstable();
        if ranges.is_empty() {
            self.set_toast("No styled tokens to copy");
            return;
        }
        let text = ranges.iter().map(|(s, e)| &doc.text[*s..*e]).collect::<Vec<_>>().join("\n");
        let n = ranges.len();
        self.set_clipboard(ctx, text);
        self.set_toast(&format!("Copied {} styled token(s)", n));
    }

    fn bookmark_op(&mut self, ctx: &Context, op: BookmarkOp) {
        let clip = self.clipboard_text.clone().unwrap_or_default();
        let mut copied: Option<String> = None;
        if let Some(doc) = self.current_mut() {
            match op {
                BookmarkOp::Cut => {
                    let t = doc.cut_bookmarked_lines();
                    if !t.is_empty() {
                        copied = Some(t);
                    }
                }
                BookmarkOp::Copy => {
                    let t = doc.copy_bookmarked_lines();
                    if !t.is_empty() {
                        copied = Some(t);
                    }
                }
                BookmarkOp::Paste => doc.paste_to_bookmarked_lines(&clip),
                BookmarkOp::Remove => doc.remove_bookmarked_lines(),
                BookmarkOp::RemoveNon => doc.remove_non_bookmarked_lines(),
                BookmarkOp::Inverse => doc.inverse_bookmarks(),
            }
        }
        if let Some(t) = copied {
            self.set_clipboard(ctx, t);
        }
        self.editor.reveal();
    }

    fn hash_action(&mut self, ctx: &Context, algo: HashAlgo, source: HashSource) {
        match source {
            HashSource::File => {
                let dir = self.current().and_then(|d| d.path.as_ref()).and_then(|p| p.parent()).map(|p| p.to_path_buf());
                self.begin_file_dialog(FileDialogKind::Open, &format!("{} - Generate from files", algo.label()), dir.as_deref(), "", "", FileDialogTarget::HashFile(algo));
            }
            HashSource::Selection => {
                let Some(text) = self.current().map(|doc| doc.selected_text().unwrap_or_else(|| doc.text.clone())) else { return };
                let hex = algo.hex(text.as_bytes());
                self.set_clipboard(ctx, hex.clone());
                self.show_message(&format!("{} from selection", algo.label()), hex);
            }
            HashSource::Doc => {
                let Some((text, name)) = self.current().map(|doc| (doc.text.clone(), doc.display_name())) else { return };
                let hex = algo.hex(text.as_bytes());
                self.set_clipboard(ctx, hex.clone());
                self.show_message(&format!("{} - {}", algo.label(), name), hex);
            }
        }
    }

    fn run_macro_index(&mut self, idx: usize, times: usize) {
        let Some((_, edits)) = self.macros.get(idx).cloned() else { return };
        if edits.is_empty() {
            self.set_toast("Macro is empty");
            return;
        }
        for _ in 0..times.max(1) {
            let Some(doc) = self.current_mut() else { return };
            if doc.read_only {
                return;
            }
            for e in &edits {
                let start = e.start.min(doc.text.len());
                if doc.text.len() >= start + e.old.len() && &doc.text[start..start + e.old.len()] == e.old.as_str() {
                    doc.apply_edit(start, start + e.old.len(), &e.new, true);
                    doc.caret = start + e.new.len();
                    doc.anchor = doc.caret;
                }
            }
        }
        self.editor.reveal();
    }

    fn save_recorded_macro(&mut self) {
        let name = self.macro_name.trim().to_string();
        if name.is_empty() {
            self.show_message("Save Macro", "Please enter a macro name.".to_string());
            return;
        }
        let Some((_, edits)) = self.macros.iter().rev().find(|(_, e)| !e.is_empty()).cloned() else {
            self.show_message("Save Macro", "No macro has been recorded yet.".to_string());
            return;
        };
        self.macros.push((name.clone(), edits));
        self.dialog = Dialog::None;
        self.focus_editor = true;
        self.set_toast(&format!("Macro saved: {}", name));
    }

    // ---- autocomplete / parameter hint -------------------------------------------------

    fn start_completion(&mut self, kind: CompletionKind, ctx: &Context) {
        let Some(doc) = self.current() else { return };
        let text = &doc.text;
        let caret = doc.caret.min(text.len());
        if doc.read_only {
            return;
        }
        let bytes = text.as_bytes();
        let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
        let mut items: Vec<String> = Vec::new();
        let start;
        match kind {
            CompletionKind::Word | CompletionKind::Function => {
                let mut s = caret;
                while s > 0 && is_ident(bytes[s - 1]) {
                    s -= 1;
                }
                start = s;
                let prefix = &text[s..caret];
                let mut seen = std::collections::BTreeSet::new();
                let mut i = 0usize;
                while i < bytes.len() {
                    if is_ident(bytes[i]) && (i == 0 || !is_ident(bytes[i - 1])) {
                        let mut j = i;
                        while j < bytes.len() && is_ident(bytes[j]) {
                            j += 1;
                        }
                        let w = &text[i..j];
                        if w.len() >= 2 && w.starts_with(prefix) && w != prefix {
                            let ok = if kind == CompletionKind::Function {
                                text[j..].trim_start().starts_with('(')
                            } else {
                                true
                            };
                            if ok && seen.insert(w.to_string()) {
                                items.push(w.to_string());
                                if items.len() >= 200 {
                                    break;
                                }
                            }
                        }
                        i = j;
                    } else {
                        i += 1;
                    }
                }
            }
            CompletionKind::Path => {
                let mut s = caret;
                while s > 0 {
                    let ch = text[..s].chars().next_back().unwrap_or(' ');
                    if ch.is_whitespace() || matches!(ch, '"' | '\'' | '(' | ')' | '<' | '>' | ',' | ';') {
                        break;
                    }
                    s -= ch.len_utf8();
                }
                start = s;
                let token = &text[s..caret];
                let sep_idx = token.rfind(|c| c == '/' || c == '\\');
                let (dir_part, base) = match sep_idx {
                    Some(i) => (&token[..=i], &token[i + 1..]),
                    None => ("", token),
                };
                let base_dir = if dir_part.is_empty() {
                    doc.path.as_ref().and_then(|p| p.parent()).map(|p| p.to_path_buf()).or_else(|| std::env::current_dir().ok()).or_else(|| self.workspace_dir.clone())
                } else {
                    let dp = PathBuf::from(dir_part);
                    Some(if dp.is_absolute() { dp } else { doc.path.as_ref().and_then(|p| p.parent()).map(|p| p.join(&dp)).unwrap_or(dp) })
                };
                if let Some(dir) = base_dir {
                    if let Ok(rd) = std::fs::read_dir(&dir) {
                        for e in rd.flatten().take(400) {
                            let name = e.file_name().to_string_lossy().into_owned();
                            if name.to_lowercase().starts_with(&base.to_lowercase()) {
                                let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
                                items.push(format!("{}{}{}", dir_part, name, if is_dir { "\\" } else { "" }));
                            }
                        }
                        items.sort_by_key(|s| s.to_lowercase());
                        items.truncate(200);
                    }
                }
            }
        }
        if items.is_empty() {
            self.set_toast("No suggestions");
            self.completion = None;
            return;
        }
        let _ = ctx;
        self.completion = Some(CompletionState { kind, start, items, sel: 0 });
    }

    /// Handles keys and draws the completion list while it is open. Returns true while active.
    fn show_completion_popup(&mut self, ctx: &Context) -> bool {
        let Some(mut c) = self.completion.clone() else { return false };
        let n = c.items.len();
        let mut apply = false;
        let mut close = false;
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                c.sel = (c.sel + 1) % n;
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                c.sel = (c.sel + n - 1) % n;
            }
            if i.consume_key(Modifiers::NONE, Key::Escape) {
                close = true;
            }
            if i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::Tab) {
                apply = true;
            }
        });
        if close {
            self.completion = None;
            return false;
        }
        if apply {
            if let Some(word) = c.items.get(c.sel).cloned() {
                let caret = self.docs[self.active].caret.min(self.docs[self.active].text.len());
                if c.start <= caret {
                    let doc = &mut self.docs[self.active];
                    doc.apply_edit(c.start, caret, &word, true);
                    doc.caret = c.start + word.len();
                    doc.anchor = doc.caret;
                }
                self.editor.reveal();
            }
            self.completion = None;
            self.focus_editor = true;
            return false;
        }
        self.completion = Some(c.clone());
        // Popup anchored near the top-left corner of the editor area.
        let rect = self.window_rect.unwrap_or_else(|| ctx.screen_rect());
        let dark = self.dark;
        let ch = chrome_for_popup(dark);
        let rows = n.min(12);
        let first = if c.sel >= rows { c.sel + 1 - rows } else { 0 };
        egui::Area::new(Id::new("np_completion_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(rect.left() + 24.0, rect.top() + 24.0))
            .show(ctx, |ui| {
                Frame::none().fill(ch.0).stroke(Stroke::new(1.0_f32, ch.1)).inner_margin(Margin::same(2.0)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    for (k, item) in c.items.iter().enumerate().skip(first).take(rows) {
                        let (r, resp) = ui.allocate_exact_size(vec2(280.0, 20.0), Sense::click());
                        let p = ui.painter();
                        if k == c.sel {
                            p.rect_filled(r, 0.0, ch.2);
                        } else if resp.hovered() {
                            p.rect_filled(r, 0.0, ch.2);
                        }
                        let shown: String = if item.chars().count() > 44 { item.chars().take(41).collect::<String>() + "..." } else { item.clone() };
                        p.text(pos2(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, shown, ui_font(12.5), ch.3);
                    }
                });
            });
        ctx.request_repaint();
        true
    }

    fn show_param_hint(&mut self, ctx: &Context) {
        let Some(hint) = self.param_hint.clone() else { return };
        let screen = ctx.screen_rect();
        let bg = if self.dark { Color32::from_rgb(0x2A, 0x2A, 0x2A) } else { Color32::from_rgb(0xFF, 0xFF, 0xE1) };
        let fg = if self.dark { Color32::from_rgb(0xDC, 0xDC, 0xCC) } else { Color32::BLACK };
        let border = if self.dark { Color32::from_rgb(0x66, 0x66, 0x66) } else { Color32::from_rgb(0x80, 0x80, 0x80) };
        egui::Area::new(Id::new("np_param_hint"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_TOP, [0.0, 86.0])
            .show(ctx, |ui| {
                Frame::none().fill(bg).stroke(Stroke::new(1.0_f32, border)).inner_margin(Margin::symmetric(10.0, 5.0)).show(ui, |ui| {
                    let _ = screen;
                    ui.label(RichText::new(hint.clone()).font(ui_font(12.0)).color(fg));
                });
            });
    }

    fn compute_param_hint(&mut self) {
        let Some(doc) = self.current() else { return };
        let text = &doc.text;
        let caret = doc.caret.min(text.len());
        let bytes = text.as_bytes();
        // find the innermost unclosed '(' before the caret
        let mut depth = 0i32;
        let mut open: Option<usize> = None;
        let mut i = caret as isize - 1;
        while i >= 0 {
            let b = bytes[i as usize];
            if b == b')' {
                depth += 1;
            } else if b == b'(' {
                if depth == 0 {
                    open = Some(i as usize);
                    break;
                }
                depth -= 1;
            }
            i -= 1;
        }
        let Some(op) = open else {
            self.set_toast("No function call at the caret");
            return;
        };
        // function name before '('
        let mut ns = op;
        while ns > 0 && (bytes[ns - 1].is_ascii_alphanumeric() || bytes[ns - 1] == b'_') {
            ns -= 1;
        }
        let name = if ns < op { &text[ns..op] } else { "?" };
        // matching ')'
        let mut d = 0i32;
        let mut close = None;
        let mut j = op;
        while j < bytes.len() {
            match bytes[j] {
                b'(' => d += 1,
                b')' => {
                    d -= 1;
                    if d == 0 {
                        close = Some(j);
                        break;
                    }
                }
                _ => {}
            }
            j += 1;
        }
        let params = match close {
            Some(cl) => text[op + 1..cl].split_whitespace().collect::<Vec<_>>().join(" "),
            None => "...".to_string(),
        };
        let params: String = if params.chars().count() > 140 { params.chars().take(140).collect::<String>() + " ..." } else { params };
        self.param_hint = Some(format!("{}({})", name, params));
    }

    // ------------------------------------------------------------------ phase 3: folding / multi-select / split view

    fn apply_fold(&mut self, cmd: FoldCmd) {
        let Some(doc) = self.current_mut() else { return };
        match cmd {
            FoldCmd::All => doc.fold_all(),
            FoldCmd::UnfoldAll => doc.unfold_all(),
            FoldCmd::CurrentLevel => doc.fold_current_level(),
            FoldCmd::UnfoldCurrentLevel => doc.unfold_current_level(),
            FoldCmd::Level(n) => {
                let folds = doc.fold_ranges();
                let mut add: Vec<u32> = Vec::new();
                for (s, _) in folds {
                    let depth: usize = {
                        let mut d = 0i32;
                        for l in 0..(s as usize) {
                            let raw = doc.line_text(l);
                            d += raw.bytes().filter(|&b| b == b'{').count() as i32 - raw.bytes().filter(|&b| b == b'}').count() as i32;
                        }
                        d.max(0) as usize
                    };
                    if depth + 1 <= n && !doc.collapsed.contains(&s) {
                        add.push(s);
                    }
                }
                doc.collapsed.extend(add);
                doc.collapse_caret_if_hidden();
            }
            FoldCmd::UnfoldLevel(n) => {
                let old = std::mem::take(&mut doc.collapsed);
                let mut keep: Vec<u32> = Vec::new();
                for s in old {
                    let depth: usize = {
                        let mut d = 0i32;
                        for l in 0..(s as usize) {
                            let raw = doc.line_text(l);
                            d += raw.bytes().filter(|&b| b == b'{').count() as i32 - raw.bytes().filter(|&b| b == b'}').count() as i32;
                        }
                        d.max(0) as usize
                    };
                    if depth + 1 < n {
                        keep.push(s);
                    }
                }
                doc.collapsed = keep;
            }
            FoldCmd::HideLines => doc.hide_selection_lines(),
        }
        self.editor.reveal();
    }

    pub(crate) fn clear_multi(&mut self) {
        self.multi.clear();
        self.column_anchor = None;
        self.column_block = None;
    }

    pub(crate) fn all_edit_ranges(&self) -> Vec<(usize, usize)> {
        let Some(doc) = self.current() else { return Vec::new() };
        let main = doc.sel_range().unwrap_or((doc.caret, doc.caret));
        let mut v = vec![main];
        for &r in &self.multi {
            if !v.contains(&r) {
                v.push(r);
            }
        }
        v.sort_unstable();
        v
    }

    fn apply_multi_edit(&mut self, op: MultiEdit) {
        let Some(doc) = self.current() else { return };
        if doc.read_only {
            return;
        }
        // Typing into a column selection pads short lines with spaces so the inserted text stays
        // aligned at the same column on every line (like Notepad++'s column mode).
        if let Some((l1, l2, c1, c2)) = self.column_block {
            let ins_base: Option<String> = match &op {
                MultiEdit::Insert(s) => Some(s.clone()),
                MultiEdit::Enter => Some("\n".to_string()),
                MultiEdit::Tab => Some(if self.cfg.use_spaces { " ".repeat(self.cfg.tab_size.max(1)) } else { "\t".to_string() }),
                _ => None,
            };
            if let Some(ins) = ins_base {
                let mut edits: Vec<(usize, usize, String)> = Vec::new();
                let l2 = l2.min(doc.line_count().saturating_sub(1));
                for l in l1..=l2 {
                    let ls = doc.line_start(l);
                    let ll = doc.line_end(l) - ls;
                    let a = ls + c1.min(ll);
                    let b = ls + c2.min(ll);
                    let pad = c1.saturating_sub(ll);
                    edits.push((a, b, format!("{}{}", " ".repeat(pad), ins)));
                }
                if !edits.is_empty() {
                    let mut delta: isize = 0;
                    let mut new_pos: Vec<usize> = Vec::with_capacity(edits.len());
                    for (a, b, s) in &edits {
                        let np = ((*a as isize + delta).max(0) as usize) + s.len();
                        new_pos.push(np);
                        delta += s.len() as isize - (*b as isize - *a as isize);
                    }
                    if let Some(doc) = self.current_mut() {
                        doc.apply_multi(&edits);
                        doc.anchor = new_pos[0];
                        doc.caret = new_pos[0];
                    }
                    self.multi = new_pos.iter().skip(1).map(|&p| (p, p)).collect();
                    self.column_block = None;
                    self.editor.reveal();
                }
                return;
            }
        }
        let ranges = self.all_edit_ranges();
        if ranges.is_empty() {
            return;
        }
        let len = doc.text.len();
        let tab_size = self.cfg.tab_size.max(1);
        let use_spaces = self.cfg.use_spaces;
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        for &(a, b) in &ranges {
            let (a, b) = (a.min(len), b.min(len));
            match &op {
                MultiEdit::Insert(s) => edits.push((a, b, s.clone())),
                MultiEdit::Enter => edits.push((a, b, "\n".to_string())),
                MultiEdit::Tab => {
                    let ins = if use_spaces { " ".repeat(tab_size) } else { "\t".to_string() };
                    edits.push((a, b, ins));
                }
                MultiEdit::Backspace => {
                    if b > a {
                        edits.push((a, b, String::new()));
                    } else if a > 0 {
                        let p = doc.prev_char(a);
                        edits.push((p, a, String::new()));
                    }
                }
                MultiEdit::Delete => {
                    if b > a {
                        edits.push((a, b, String::new()));
                    } else if a < len {
                        let n = doc.next_char(a);
                        edits.push((a, n, String::new()));
                    }
                }
            }
        }
        edits.sort_by(|x, y| x.0.cmp(&y.0).then(x.1.cmp(&y.1)));
        let mut merged: Vec<(usize, usize, String)> = Vec::new();
        for e in edits {
            if let Some(last) = merged.last() {
                if e.0 == last.0 || e.0 < last.1 {
                    continue;
                }
            }
            merged.push(e);
        }
        if merged.is_empty() {
            return;
        }
        let mut delta: isize = 0;
        let mut new_pos: Vec<usize> = Vec::with_capacity(merged.len());
        for (a, b, s) in &merged {
            let np = ((*a as isize + delta).max(0) as usize) + s.len();
            new_pos.push(np);
            delta += s.len() as isize - (*b as isize - *a as isize);
        }
        if let Some(doc) = self.current_mut() {
            doc.apply_multi(&merged);
            doc.anchor = new_pos[0];
            doc.caret = new_pos[0];
        }
        self.multi = new_pos.iter().skip(1).map(|&p| (p, p)).collect();
        self.column_block = None;
        self.editor.reveal();
    }

    fn handle_multi_keys(&mut self, ctx: &Context) {
        if self.multi.is_empty() && self.completion.is_none() {
            return;
        }
        if self.multi.is_empty() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            match ev {
                Event::Text(s) => {
                    if !s.is_empty() && !s.contains('\n') && !s.contains('\r') && !s.contains('\t') {
                        self.apply_multi_edit(MultiEdit::Insert(s));
                    }
                }
                Event::Paste(s) => {
                    let s = s.replace("\r\n", "\n").replace('\r', "\n");
                    self.apply_multi_edit(MultiEdit::Insert(s));
                }
                Event::Key { key, pressed: true, modifiers, .. } => match key {
                    Key::Enter => self.apply_multi_edit(MultiEdit::Enter),
                    Key::Backspace => self.apply_multi_edit(MultiEdit::Backspace),
                    Key::Delete => self.apply_multi_edit(MultiEdit::Delete),
                    Key::Tab => self.apply_multi_edit(MultiEdit::Tab),
                    Key::Escape => self.clear_multi(),
                    Key::Z if modifiers.ctrl || modifiers.command => {
                        // let the regular Undo shortcut handle the document; cancel multi mode
                        self.clear_multi();
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn multi_select(&mut self, next: bool, match_case: bool, whole_word: bool) {
        self.focus_pane = 0;
        let Some(doc) = self.current() else { return };
        if doc.read_only {
            return;
        }
        let (range, query) = match doc.sel_range() {
            Some((a, b)) if b > a => ((a, b), doc.text[a..b].to_string()),
            _ => match doc.word_at(doc.caret) {
                Some((a, b)) => ((a, b), doc.text[a..b].to_string()),
                None => {
                    self.set_toast("Select a word or token first");
                    return;
                }
            },
        };
        let opts = SearchOpts { query, match_case, whole_word, wrap: false, mode: SearchMode::Normal, in_selection: false };
        let matches = match search::find_all_range(&doc.text, &opts, (0, doc.text.len()), 5000) {
            Ok(v) => v,
            Err(e) => {
                self.show_message("Multi-select", e);
                return;
            }
        };
        if matches.is_empty() {
            self.set_toast("No matches");
            return;
        }
        if !next {
            let primary = *matches
                .iter()
                .min_by_key(|&&(s, e)| if e <= range.0 { range.0 - e } else if s >= range.1 { s - range.1 } else { 0 })
                .unwrap();
            self.multi.clear();
            self.column_block = None;
            for &m in &matches {
                if m != primary {
                    self.multi.push(m);
                }
            }
            if let Some(doc) = self.current_mut() {
                doc.anchor = primary.0;
                doc.caret = primary.1;
            }
            self.editor.reveal();
            self.set_toast(&format!("{} occurrences selected", matches.len()));
        } else {
            let existing = self.all_edit_ranges();
            let frontier = existing.iter().map(|&(_, e)| e).max().unwrap_or(range.1);
            match matches.iter().copied().find(|&(s, _)| s >= frontier) {
                Some(m) => {
                    if !existing.contains(&m) {
                        if let Some(doc) = self.current_mut() {
                            if doc.sel_range().is_none() {
                                doc.anchor = existing[0].0;
                                doc.caret = existing[0].1;
                            }
                        }
                        self.multi.push(m);
                        self.multi.sort_unstable();
                        self.set_toast(&format!("{} selections", existing.len() + 1));
                    }
                }
                None => self.set_toast("No more matches"),
            }
        }
    }

    fn multi_skip(&mut self) {
        let Some(doc) = self.current() else { return };
        let (a, b) = doc.sel_range().unwrap_or((doc.caret, doc.caret));
        let query = if b > a {
            doc.text[a..b].to_string()
        } else {
            match doc.word_at(doc.caret) {
                Some((x, y)) => doc.text[x..y].to_string(),
                None => {
                    self.set_toast("Select a word or token first");
                    return;
                }
            }
        };
        let opts = SearchOpts { query, match_case: true, whole_word: false, wrap: true, mode: SearchMode::Normal, in_selection: false };
        let all = self.all_edit_ranges();
        let frontier = all.iter().map(|&(_, e)| e).max().unwrap_or(b);
        let m = match search::find_next(&doc.text, &opts, frontier) {
            Ok(Some(x)) => Some(x),
            _ => search::find_next(&doc.text, &opts, 0).ok().flatten(),
        };
        if let Some((s, e)) = m {
            if let Some(doc) = self.current_mut() {
                doc.anchor = s;
                doc.caret = e;
            }
            self.multi.retain(|&r| r != (s, e));
            self.editor.reveal();
        } else {
            self.set_toast("No more matches");
        }
    }

    fn multi_undo(&mut self) {
        if self.multi.pop().is_none() {
            self.set_toast("No multi-selection to undo");
        } else if self.multi.is_empty() {
            self.column_block = None;
        }
    }

    fn column_begin_end(&mut self) {
        self.focus_pane = 0;
        let anchor = self.column_anchor.take();
        let Some(doc) = self.current() else { return };
        if doc.read_only {
            return;
        }
        let line = doc.line_of(doc.caret);
        let col = doc.caret - doc.line_start(line);
        match anchor {
            None => {
                self.column_anchor = Some((line, col));
                self.set_toast("Column anchor set - move the caret, then invoke Begin/End Select in Column Mode again");
            }
            Some((la, ca)) => {
                let (l1, l2) = if la <= line { (la, line) } else { (line, la) };
                let c1 = ca.min(col);
                let c2 = ca.max(col);
                let mut segs: Vec<(usize, usize)> = Vec::new();
                for l in l1..=l2 {
                    let ls = doc.line_start(l);
                    let ll = doc.line_end(l) - ls;
                    let a = ls + c1.min(ll);
                    let b = ls + c2.min(ll);
                    segs.push((a, b));
                }
                if let Some(doc) = self.current_mut() {
                    if let Some(&(a, b)) = segs.first() {
                        doc.anchor = a;
                        doc.caret = b;
                    }
                }
                self.multi = segs.into_iter().skip(1).collect();
                self.column_block = Some((l1, l2, c1, c2));
                self.editor.reveal();
                self.set_toast("Column selection created");
            }
        }
    }

    fn apply_column_editor(&mut self) {
        let Some(doc) = self.current() else { return };
        if doc.read_only {
            return;
        }
        let (l1, l2, col) = if let Some((a, b, c, _)) = self.column_block {
            (a, b, c)
        } else {
            let (a, b) = doc.sel_line_range();
            let cl = doc.line_of(doc.caret);
            (a, b, doc.caret.saturating_sub(doc.line_start(cl)))
        };
        let text = self.col_text.clone();
        let number = self.col_number;
        let start = self.col_start;
        let inc = self.col_inc;
        let leading = self.col_leading;
        let format = self.col_format;
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        for (i, l) in (l1..=l2).enumerate() {
            let ls = doc.line_start(l);
            let ll = doc.line_end(l) - ls;
            let pos = ls + col.min(ll);
            let pad = col.saturating_sub(ll);
            let mut ins = text.clone();
            if number {
                let v = (start + (i as i64) * inc).max(0);
                let mut s = match format {
                    1 => format!("{:X}", v),
                    2 => format!("{:o}", v),
                    3 => format!("{:b}", v),
                    _ => format!("{}", v),
                };
                while s.len() < leading {
                    s.insert(0, '0');
                }
                ins.push_str(&s);
            }
            if !ins.is_empty() {
                edits.push((pos, pos, format!("{}{}", " ".repeat(pad), ins)));
            }
        }
        if let Some(doc) = self.current_mut() {
            doc.apply_multi(&edits);
        }
        self.clear_multi();
        self.dialog = Dialog::None;
        self.focus_editor = true;
        self.editor.reveal();
    }

    fn show_column_editor_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut ok = false;
        let (x, _) = dlg::win_dialog(ctx, dark, "column_editor_dialog", "Column Editor", 460.0, 300.0, [0.0, 0.0], |ui, dp| {
            dlg::wgroup(ui, dp, "Text to Insert", 436.0, 58.0, |ui| {
                ui.horizontal(|ui| {
                    dlg::wlabel(ui, dp, "Text:", 60.0, 26.0);
                    dlg::wfield(ui, dp, &mut self.col_text, 320.0, false, "");
                });
            });
            ui.add_space(8.0);
            dlg::wgroup(ui, dp, "Number to Insert", 436.0, 140.0, |ui| {
                dlg::wcheck(ui, dp, &mut self.col_number, "Insert a number on each line", true);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    dlg::wlabel(ui, dp, "Start:", 50.0, 24.0);
                    ui.add(egui::DragValue::new(&mut self.col_start).speed(1).range(-1_000_000..=1_000_000_000));
                    dlg::wlabel(ui, dp, "Increase by:", 76.0, 24.0);
                    ui.add(egui::DragValue::new(&mut self.col_inc).speed(1).range(-100_000..=100_000));
                    dlg::wlabel(ui, dp, "Leading zeros:", 86.0, 24.0);
                    ui.add(egui::DragValue::new(&mut self.col_leading).speed(1).range(0..=16));
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let labels = ["Dec", "Hex", "Oct", "Bin"];
                    for (i, l) in labels.iter().enumerate() {
                        if dlg::wradio(ui, dp, self.col_format == i as u8, l, true) {
                            self.col_format = i as u8;
                        }
                    }
                });
            });
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if dlg::wbtn(ui, dp, "Cancel", 86.0, 26.0, true, false) {
                    close = true;
                }
                if dlg::wbtn(ui, dp, "OK", 86.0, 26.0, true, true) {
                    ok = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if ok {
            self.apply_column_editor();
        } else if x || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    pub(crate) fn view2_index(&self) -> Option<usize> {
        let id = self.view2_doc?;
        self.docs.iter().position(|d| d.id == id)
    }

    fn move_clone_view(&mut self, mode: u8) {
        let Some(doc) = self.current() else { return };
        let (doc_id, lang, eol, enc, text, path, modified) = (doc.id, doc.lang, doc.eol, doc.encoding, doc.text.clone(), doc.path.clone(), doc.modified);
        match mode {
            0 => {
                // Move to Other View
                self.view2_doc = Some(doc_id);
                if let Some(other) = self.docs.iter().enumerate().find(|(i, d)| *i != self.active && d.id != doc_id).map(|(i, _)| i) {
                    self.active = other;
                } else {
                    self.new_untitled_inner();
                }
                self.focus_pane = 1;
                self.focus_editor = true;
                self.editor2.reveal();
                self.set_toast("Moved the document to the other view");
            }
            1 => {
                // Clone to Other View: shown in the right pane as a separate copy of the buffer
                let id = self.next_id;
                self.next_id += 1;
                let no = self.next_untitled;
                self.next_untitled += 1;
                let mut d = Document::new_untitled(id, no, eol, enc, lang);
                d.text = text;
                d.lines = build_lines(&d.text);
                d.modified = true;
                d.path = path;
                self.docs.push(d);
                self.view2_doc = Some(id);
                self.focus_pane = 1;
                self.focus_editor = true;
                self.editor2.reveal();
                self.set_toast("Cloned the document to the other view");
            }
            2 => {
                // Move to New Instance
                match self.spawn_new_instance(&path, &text) {
                    Ok(()) => {
                        let id = doc_id;
                        if modified && path.is_none() {
                            // content was handed over through a temp file; close without prompting
                            let ids: Vec<u64> = self.docs.iter().map(|d| d.id).collect();
                            if ids.len() == 1 {
                                self.remove_doc_by_id(id);
                            } else {
                                self.docs.retain(|d| d.id != id);
                                self.active = self.active.min(self.docs.len().saturating_sub(1));
                            }
                        } else {
                            self.docs.retain(|d| d.id != id);
                            if self.docs.is_empty() {
                                self.new_untitled_inner();
                            } else if self.active >= self.docs.len() {
                                self.active = self.docs.len() - 1;
                            }
                        }
                        self.editor.clear_cache();
                        self.set_toast("Moved to a new instance");
                    }
                    Err(e) => self.show_message("Move to New Instance", e),
                }
            }
            3 | 4 => {
                // Open in New Instance / Open selected file path in new instance
                let target_text = if mode == 4 {
                    self.current().and_then(|d| d.selected_text()).unwrap_or(text)
                } else {
                    text
                };
                let target_path = if mode == 4 { None } else { path };
                match self.spawn_new_instance(&target_path, &target_text) {
                    Ok(()) => self.set_toast("Opened in a new instance"),
                    Err(e) => self.show_message("Open in New Instance", e),
                }
            }
            _ => {}
        }
    }

    fn spawn_new_instance(&mut self, path: &Option<PathBuf>, text: &str) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let arg: PathBuf = if let Some(p) = path {
            if p.exists() {
                p.clone()
            } else {
                let tmp = std::env::temp_dir().join(format!("notepadx_instance_{}.txt", self.next_id));
                std::fs::write(&tmp, text.as_bytes()).map_err(|e| e.to_string())?;
                tmp
            }
        } else {
            let tmp = std::env::temp_dir().join(format!("notepadx_instance_{}.txt", self.next_id));
            std::fs::write(&tmp, text.as_bytes()).map_err(|e| e.to_string())?;
            tmp
        };
        std::process::Command::new(exe).arg(arg).spawn().map(|_| ()).map_err(|e| e.to_string())
    }

    fn focus_other_view(&mut self) {
        if self.view2_index().is_none() {
            self.set_toast("No second view - use View > Move/Clone Current Document first");
            return;
        }
        self.focus_pane = if self.focus_pane == 0 { 1 } else { 0 };
        self.focus_editor = true;
        if self.focus_pane == 1 {
            self.editor2.reveal();
        } else {
            self.editor.reveal();
        }
    }

    fn sync_scroll_panes(&mut self) {
        if self.view2_index().is_none() {
            return;
        }
        let i1 = self.active;
        let Some(i2) = self.view2_index() else { return };
        if i1 == i2 {
            return;
        }
        let (src, dst) = if self.focus_pane == 1 { (i2, i1) } else { (i1, i2) };
        if self.sync_v {
            self.docs[dst].scroll_y = self.docs[src].scroll_y;
        }
        if self.sync_h {
            self.docs[dst].scroll_x = self.docs[src].scroll_x;
        }
    }

    fn toggle_post_it(&mut self, ctx: &Context) {
        self.post_it = !self.post_it;
        let level = if self.post_it || self.always_on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
        self.set_toast(if self.post_it { "Post-It mode on (always on top)" } else { "Post-It mode off" });
    }

    fn toggle_monitoring(&mut self, ctx: &Context) {
        let Some(doc) = self.current() else { return };
        let Some(path) = doc.path.clone() else {
            self.set_toast("Monitoring requires a file saved on disk");
            return;
        };
        if self.monitoring.as_ref().map(|m| m.0) == Some(doc.id) {
            self.monitoring = None;
            self.set_toast("Monitoring stopped");
            return;
        }
        let md = std::fs::metadata(&path).ok();
        let mt = md.as_ref().and_then(|m| m.modified().ok()).unwrap_or(std::time::UNIX_EPOCH);
        let len = md.map(|m| m.len()).unwrap_or(0);
        self.monitoring = Some((doc.id, mt, len));
        self.set_toast("Monitoring the file for external changes");
        ctx.request_repaint_after(Duration::from_millis(600));
    }

    fn poll_monitoring(&mut self, ctx: &Context) {
        let Some((id, mt, len)) = self.monitoring else { return };
        ctx.request_repaint_after(Duration::from_millis(700));
        let Some(idx) = self.docs.iter().position(|d| d.id == id) else {
            self.monitoring = None;
            return;
        };
        if self.docs[idx].modified {
            return;
        }
        let Some(path) = self.docs[idx].path.clone() else { return };
        let Ok(md) = std::fs::metadata(&path) else { return };
        let new_mt = md.modified().ok().unwrap_or(std::time::UNIX_EPOCH);
        let new_len = md.len();
        if new_mt != mt || new_len != len {
            if let Ok(bytes) = std::fs::read(&path) {
                let (text, enc) = crate::doc::decode_bytes(&bytes);
                let text = text.replace("\r\n", "\n").replace('\r', "\n");
                let d = &mut self.docs[idx];
                d.text = text;
                d.lines = build_lines(&d.text);
                d.encoding = enc;
                d.caret = d.caret.min(d.text.len());
                d.anchor = d.anchor.min(d.text.len());
                d.line_rev = d.line_rev.wrapping_add(1);
                d.wrap_prefix.clear();
                d.block_states.clear();
                d.file_bytes = bytes.len() as u64;
            }
            self.monitoring = Some((id, new_mt, new_len));
            self.editor.clear_cache();
            self.set_toast("File changed on disk - reloaded");
        }
    }

    fn show_editor_pane(&mut self, ui: &mut Ui, pane: u8, pal: &crate::lang::Palette, copied_now: &mut Option<String>) {
        let idx = if pane == 0 { Some(self.active) } else { self.view2_index() };
        let Some(idx) = idx else { return };
        if idx >= self.docs.len() {
            return;
        }
        let mut cfg = self.cfg.clone();
        cfg.completion_open = self.completion.is_some() || (pane == 0 && !self.multi.is_empty());
        cfg.extra_sel = if pane == 0 { self.multi.clone() } else { Vec::new() };
        cfg.column_mode = self.column_mode && (pane == 0 || self.view2_index().is_some());
        let tag = if pane == 0 { "np_editor" } else { "np_editor2" };
        let doc = &mut self.docs[idx];
        let editor = if pane == 0 { &mut self.editor } else { &mut self.editor2 };
        let res = editor.show(ui, doc, &cfg, pal);
        if let Some(s) = res.copy_to_clipboard {
            ui.ctx().copy_text(s.clone());
            *copied_now = Some(s);
        }
        if let Some((l1, l2, c1, c2, extras)) = res.column_sel {
            if pane == 0 {
                self.multi = extras;
                self.column_block = Some((l1, l2, c1, c2));
                self.column_anchor = None;
            } else {
                self.clear_multi();
            }
        }
        if res.zoom_delta != 0 {
            self.zoom_by(res.zoom_delta * 10);
        }
        if ui.memory(|m| m.has_focus(Id::new(tag))) {
            self.focus_pane = pane;
        }
    }

    pub fn handle_shortcuts(&mut self, ctx: &Context) -> Vec<Action> {
        let mut out = Vec::new();
        ctx.input_mut(|i| {
            macro_rules! sc {
                ($m:expr, $k:expr, $a:expr) => {
                    if i.consume_shortcut(&KeyboardShortcut::new($m, $k)) {
                        out.push($a);
                    }
                };
            }
            let ctrl = Modifiers::CTRL;
            let shift = Modifiers::SHIFT;
            let alt = Modifiers::ALT;
            // egui matches shortcuts with Modifiers::matches_logically, which ignores extra
            // Shift/Alt modifiers. More specific combinations must therefore be tested before the
            // plain Ctrl+X / F-key shortcuts they overlap with.
            sc!(ctrl | shift, Key::S, Action::SaveAll);
            sc!(ctrl | alt, Key::S, Action::SaveAs);
            sc!(alt | shift, Key::S, Action::MacroTrimSave);
            sc!(ctrl | alt | shift, Key::F, Action::Fold(FoldCmd::UnfoldCurrentLevel));
            sc!(ctrl | alt, Key::F, Action::Fold(FoldCmd::CurrentLevel));
            sc!(alt | shift, Key::Num0, Action::Fold(FoldCmd::UnfoldAll));
            sc!(alt, Key::Num0, Action::Fold(FoldCmd::All));
            sc!(alt | shift, Key::B, Action::ColumnBeginEnd);
            sc!(alt, Key::H, Action::Fold(FoldCmd::HideLines));
            sc!(alt, Key::C, Action::ColumnEditor);
            sc!(ctrl | shift, Key::W, Action::CloseAll);
            sc!(ctrl | shift, Key::Z, Action::Redo);
            sc!(ctrl | shift, Key::Q, Action::ToggleLineComment);
            sc!(ctrl | shift, Key::U, Action::Case(CaseOp::Upper));
            sc!(ctrl | shift, Key::F, Action::FindInFiles);
            sc!(ctrl | shift, Key::B, Action::BeginEndSelect);
            sc!(ctrl | alt, Key::F3, Action::FindNext);
            sc!(ctrl | shift, Key::F3, Action::SelectFindPrev);
            sc!(ctrl | shift, Key::ArrowUp, Action::MoveLineUp);
            sc!(ctrl | shift, Key::ArrowDown, Action::MoveLineDown);
            sc!(ctrl | shift, Key::P, Action::MacroPlay);
            sc!(ctrl | shift, Key::Tab, Action::SwitchTo(usize::MAX - 1));
            sc!(ctrl | shift, Key::T, Action::RestoreClosed);
            sc!(ctrl | shift, Key::K, Action::UncommentLines);
            sc!(ctrl | alt | shift, Key::F3, Action::FindVolatile(false));
            sc!(ctrl | alt, Key::F3, Action::FindVolatile(true));
            sc!(ctrl | alt, Key::B, Action::SelectBetweenBrackets);
            sc!(ctrl | alt, Key::I, Action::IncrementalSearch);
            sc!(ctrl | shift, Key::PageDown, Action::TabOp(TabOp::MoveForward));
            sc!(ctrl | shift, Key::PageUp, Action::TabOp(TabOp::MoveBackward));
            sc!(ctrl | shift, Key::Num1, Action::JumpStyle(0, false));
            sc!(ctrl | shift, Key::Num2, Action::JumpStyle(1, false));
            sc!(ctrl | shift, Key::Num3, Action::JumpStyle(2, false));
            sc!(ctrl | shift, Key::Num4, Action::JumpStyle(3, false));
            sc!(ctrl | shift, Key::Num5, Action::JumpStyle(4, false));
            sc!(ctrl | shift, Key::Num0, Action::JumpStyle(5, false));

            sc!(ctrl, Key::N, Action::New);
            sc!(ctrl, Key::O, Action::Open);
            sc!(ctrl, Key::S, Action::Save);
            sc!(ctrl, Key::W, Action::Close);
            sc!(ctrl, Key::Z, Action::Undo);
            sc!(ctrl, Key::Y, Action::Redo);
            sc!(ctrl, Key::X, Action::Cut);
            sc!(ctrl, Key::C, Action::Copy);
            sc!(ctrl, Key::A, Action::SelectAll);
            sc!(ctrl, Key::D, Action::DuplicateLine);
            sc!(ctrl, Key::L, Action::DeleteLine);
            sc!(ctrl, Key::Q, Action::ToggleLineComment);
            sc!(ctrl, Key::U, Action::Case(CaseOp::Lower));
            sc!(ctrl, Key::F, Action::Find);
            sc!(ctrl, Key::H, Action::Replace);
            sc!(ctrl, Key::G, Action::Goto);
            sc!(ctrl, Key::B, Action::GotoMatchingBrace);
            sc!(ctrl, Key::F2, Action::ToggleBookmark);
            sc!(ctrl, Key::F3, Action::SelectFindNext);
            sc!(ctrl, Key::Plus, Action::ZoomIn);
            sc!(ctrl, Key::Equals, Action::ZoomIn);
            sc!(ctrl, Key::Minus, Action::ZoomOut);
            sc!(ctrl, Key::Num0, Action::ZoomReset);
            sc!(ctrl, Key::R, Action::Reload);
            sc!(ctrl, Key::Tab, Action::SwitchTo(usize::MAX));
            sc!(ctrl, Key::K, Action::CommentLines);
            sc!(ctrl, Key::PageDown, Action::TabOp(TabOp::Next));
            sc!(ctrl, Key::PageUp, Action::TabOp(TabOp::Prev));
            sc!(ctrl, Key::Num1, Action::SwitchTo(0));
            sc!(ctrl, Key::Num2, Action::SwitchTo(1));
            sc!(ctrl, Key::Num3, Action::SwitchTo(2));
            sc!(ctrl, Key::Num4, Action::SwitchTo(3));
            sc!(ctrl, Key::Num5, Action::SwitchTo(4));
            sc!(ctrl, Key::Num6, Action::SwitchTo(5));
            sc!(ctrl, Key::Num7, Action::SwitchTo(6));
            sc!(ctrl, Key::Num8, Action::SwitchTo(7));
            sc!(ctrl, Key::Num9, Action::SwitchTo(8));

            if i.consume_shortcut(&KeyboardShortcut::new(shift, Key::F3)) {
                out.push(Action::FindPrev);
            }
            if i.consume_shortcut(&KeyboardShortcut::new(shift, Key::F4)) {
                out.push(Action::HitStep(false));
            }
            if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F4)) {
                out.push(Action::HitStep(true));
            }
            if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F7)) {
                out.push(Action::ToggleSearchResults);
            }
            if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F8)) {
                out.push(Action::FocusOtherView);
            }
            if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F12)) {
                out.push(Action::PostIt);
            }
            if i.consume_shortcut(&KeyboardShortcut::new(shift, Key::F2)) {
                out.push(Action::PrevBookmark);
            }
            if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F3)) {
                out.push(Action::FindNext);
            }
            if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F2)) {
                out.push(Action::NextBookmark);
            }
            if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F5)) {
                out.push(Action::Run);
            }
            if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F1)) {
                out.push(Action::About);
            }
            if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::NONE, Key::F11)) {
                out.push(Action::ToggleFullscreen);
            }
        });
        out
    }

    pub fn process_action(&mut self, action: Action, ctx: &Context) {
        match action {
            Action::New => {
                self.new_untitled_inner();
                self.focus_editor = true;
                self.begin_end_select = None;
            }
            Action::Open => self.open_with_dialog(),
            Action::OpenRecent(path) => match self.open_path_inner(&path) {
                Ok(idx) => {
                    self.active = idx;
                    self.focus_editor = true;
                    self.begin_end_select = None;
                }
                Err(e) => self.show_message("Open failed", e),
            },
            Action::OpenAllRecent => {
                let recents = self.recent.clone();
                for p in recents {
                    let _ = self.open_path_inner(&p);
                }
            }
            Action::ClearRecent => self.recent.clear(),
            Action::OpenContainingFolder => self.open_containing_folder(),
            Action::Reload => self.reload_current(),
            Action::Save => {
                let i = self.active;
                self.save_doc(i, false);
            }
            Action::SaveAs => {
                let i = self.active;
                self.save_doc(i, true);
            }
            Action::SaveCopyAs => self.save_copy_as(),
            Action::SaveAll => {
                let mut failed = false;
                for i in 0..self.docs.len() {
                    if self.docs[i].modified && self.docs[i].path.is_some() {
                        if !self.save_doc(i, false) {
                            failed = true;
                            break;
                        }
                    }
                }
                if !failed {
                    self.set_toast("All modified files saved");
                }
            }
            Action::Close => {
                if let Some(id) = self.current().map(|d| d.id) {
                    self.request_close(vec![id], false, ctx);
                }
            }
            Action::CloseAll => {
                let ids: Vec<u64> = self.docs.iter().map(|d| d.id).collect();
                self.request_close(ids, false, ctx);
            }
            Action::CloseOthers => {
                if let Some(id) = self.current().map(|d| d.id) {
                    let ids: Vec<u64> = self.docs.iter().filter(|d| d.id != id).map(|d| d.id).collect();
                    self.request_close(ids, false, ctx);
                }
            }
            Action::Print => {
                self.show_message("Print", "Printing is not available in this build.".to_string());
            }
            Action::Exit => {
                let ids: Vec<u64> = self.docs.iter().map(|d| d.id).collect();
                self.request_close(ids, true, ctx);
            }
            Action::Undo => {
                self.clear_multi();
                if let Some(d) = self.current_mut() {
                    if d.undo() {
                        self.editor.reveal();
                    }
                }
            }
            Action::Redo => {
                self.clear_multi();
                if let Some(d) = self.current_mut() {
                    if d.redo() {
                        self.editor.reveal();
                    }
                }
            }
            Action::Cut => self.copy_selection(ctx, true),
            Action::Copy => self.copy_selection(ctx, false),
            Action::Paste => self.paste_clipboard(),
            Action::Delete => {
                if let Some(d) = self.current_mut() {
                    d.delete_forward();
                }
            }
            Action::SelectAll => {
                if let Some(d) = self.current_mut() {
                    d.anchor = 0;
                    d.caret = d.text.len();
                }
            }
            Action::BeginEndSelect => {
                let prev = self.begin_end_select.take();
                if let Some(d) = self.current_mut() {
                    if let Some(start) = prev {
                        let s = start.min(d.text.len());
                        let c = d.caret.min(d.text.len());
                        d.anchor = s;
                        d.caret = c;
                    } else {
                        self.begin_end_select = Some(d.caret);
                    }
                }
            }
            Action::Eol(eol) => {
                if let Some(d) = self.current_mut() {
                    if d.eol != eol {
                        d.eol = eol;
                        d.modified = true;
                    }
                }
            }
            Action::TrimTrailing => {
                if let Some(d) = self.current_mut() {
                    d.trim_lines(false, true, false);
                }
            }
            Action::TrimLeading => {
                if let Some(d) = self.current_mut() {
                    d.trim_lines(true, false, false);
                }
            }
            Action::TrimBoth => {
                if let Some(d) = self.current_mut() {
                    d.trim_lines(true, true, false);
                }
            }
            Action::EolToSpace => {
                if let Some(d) = self.current_mut() {
                    d.trim_lines(false, false, true);
                }
            }
            Action::TabsToSpaces => {
                let ts = self.cfg.tab_size;
                if let Some(d) = self.current_mut() {
                    d.tabs_to_spaces(ts);
                }
            }
            Action::SpacesToTabsAll => {
                let ts = self.cfg.tab_size;
                if let Some(d) = self.current_mut() {
                    d.spaces_to_tabs(ts, false);
                }
            }
            Action::SpacesToTabsLeading => {
                let ts = self.cfg.tab_size;
                if let Some(d) = self.current_mut() {
                    d.spaces_to_tabs(ts, true);
                }
            }
            Action::DuplicateLine => {
                if let Some(d) = self.current_mut() {
                    d.duplicate_line();
                    self.editor.reveal();
                }
            }
            Action::DeleteLine => {
                if let Some(d) = self.current_mut() {
                    d.delete_lines();
                    self.editor.reveal();
                }
            }
            Action::BlankAbove => {
                if let Some(d) = self.current_mut() {
                    d.insert_blank_line(true);
                    self.editor.reveal();
                }
            }
            Action::BlankBelow => {
                if let Some(d) = self.current_mut() {
                    d.insert_blank_line(false);
                    self.editor.reveal();
                }
            }
            Action::MoveLineUp => {
                if let Some(d) = self.current_mut() {
                    d.move_lines(true);
                    self.editor.reveal();
                }
            }
            Action::MoveLineDown => {
                if let Some(d) = self.current_mut() {
                    d.move_lines(false);
                    self.editor.reveal();
                }
            }
            Action::ReverseLines => {
                if let Some(d) = self.current_mut() {
                    d.sort_lines(SortMode::Reverse);
                    self.editor.reveal();
                }
            }
            Action::Sort(mode) => {
                if let Some(d) = self.current_mut() {
                    d.sort_lines(mode);
                    self.editor.reveal();
                }
            }
            Action::RemoveDupLines => {
                if let Some(d) = self.current_mut() {
                    d.remove_duplicates(false);
                    self.editor.reveal();
                }
            }
            Action::RemoveConsecDup => {
                if let Some(d) = self.current_mut() {
                    d.remove_duplicates(true);
                    self.editor.reveal();
                }
            }
            Action::RemoveEmptyLines => {
                if let Some(d) = self.current_mut() {
                    d.remove_empty_lines(false);
                    self.editor.reveal();
                }
            }
            Action::RemoveEmptyLinesBlank => {
                if let Some(d) = self.current_mut() {
                    d.remove_empty_lines(true);
                    self.editor.reveal();
                }
            }
            Action::JoinLines => {
                if let Some(d) = self.current_mut() {
                    d.join_lines();
                    self.editor.reveal();
                }
            }
            Action::SplitLines => {
                if let Some(d) = self.current_mut() {
                    d.split_lines();
                    self.editor.reveal();
                }
            }
            Action::Case(op) => self.apply_case(op),
            Action::ToggleLineComment => {
                let lc = crate::editor::line_comment_for(self.current().map(|d| d.lang).unwrap_or(Lang::Normal));
                if let Some(d) = self.current_mut() {
                    d.toggle_line_comment(lc);
                    self.editor.reveal();
                }
            }
            Action::ToggleBlockComment => {
                let lang = self.current().map(|d| d.lang).unwrap_or(Lang::Normal);
                let (start, end) = match lang {
                    Lang::C | Lang::Cpp | Lang::CSharp | Lang::Java | Lang::JavaScript | Lang::TypeScript | Lang::Rust | Lang::Go | Lang::Php | Lang::Css => ("/*", "*/"),
                    Lang::Html | Lang::Xml => ("<!--", "-->"),
                    Lang::Sql | Lang::Lua => ("--[[", "]]"),
                    Lang::Python => ("\"\"\"", "\"\"\""),
                    _ => ("/*", "*/"),
                };
                if let Some(d) = self.current_mut() {
                    let comment = !d.selected_text().map(|s| s.trim_start().starts_with(start)).unwrap_or(false);
                    d.block_comment(start, end, comment);
                    self.editor.reveal();
                }
            }
            Action::Find => self.open_find_dialog(false),
            Action::Replace => self.open_find_dialog(true),
            Action::FindNext => {
                self.do_find(true, false);
            }
            Action::FindPrev => {
                self.do_find(false, false);
            }
            Action::SelectFindNext => {
                self.do_find(true, true);
            }
            Action::SelectFindPrev => {
                self.do_find(false, true);
            }
            Action::FindInFiles => {
                if self.fif.dir.is_empty() {
                    let d = self.current().and_then(|d| d.path.as_ref()).and_then(|p| p.parent()).map(|p| p.display().to_string()).unwrap_or_else(|| std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default());
                    self.fif.dir = d;
                }
                self.dialog = Dialog::InFiles;
                self.fif_focus = true;
            }
            Action::Goto => {
                self.goto_input = (self.current().map(|d| d.line_of(d.caret) + 1).unwrap_or(1)).to_string();
                self.dialog = Dialog::Goto;
                self.goto_focus = true;
            }
            Action::GotoMatchingBrace => self.goto_matching_brace(),
            Action::ToggleBookmark => self.toggle_bookmark(),
            Action::NextBookmark => self.jump_bookmark(true),
            Action::PrevBookmark => self.jump_bookmark(false),
            Action::ClearBookmarks => {
                if let Some(d) = self.current_mut() {
                    d.bookmarks.clear();
                }
            }
            Action::ToggleAlwaysOnTop => {
                self.always_on_top = !self.always_on_top;
                let level = if self.always_on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
            }
            Action::ToggleFullscreen => {
                self.fullscreen = !self.fullscreen;
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
            }
            Action::ToggleShowWs => self.cfg.show_ws = !self.cfg.show_ws,
            Action::ToggleShowEol => self.cfg.show_eol = !self.cfg.show_eol,
            Action::ToggleShowAll => self.toggle_show_all(),
            Action::ZoomIn => self.zoom_by(10),
            Action::ZoomOut => self.zoom_by(-10),
            Action::ZoomReset => {
                self.zoom_pct = 100;
                self.sync_cfg();
            }
            Action::ToggleWordWrap => self.cfg.wrap = !self.cfg.wrap,
            Action::NoOp => {}
            Action::ToggleIndentGuide => self.cfg.indent_guide = !self.cfg.indent_guide,
            Action::SetEncoding(enc) => {
                if let Encoding::Codepage(_) = enc {
                    if self.active < self.docs.len() {
                        // Legacy character sets reinterpret the document bytes in the chosen code
                        // page (like Notepad++'s Encoding > Character sets submenu).
                        let bytes = {
                            let d = &self.docs[self.active];
                            if !d.modified {
                                d.path.as_ref().and_then(|p| std::fs::read(p).ok())
                            } else {
                                None
                            }
                        }
                        .unwrap_or_else(|| {
                            let d = &self.docs[self.active];
                            encode_text(&d.text, d.eol, d.encoding)
                        });
                        let decoded = crate::doc::decode_with(&bytes, enc).replace("\r\n", "\n").replace('\r', "\n");
                        {
                            let d = &mut self.docs[self.active];
                            let changed = d.text != decoded;
                            d.text = decoded;
                            d.lines = build_lines(&d.text);
                            d.encoding = enc;
                            if changed {
                                d.modified = true;
                            }
                            d.caret = 0;
                            d.anchor = 0;
                            d.scroll_y = 0.0;
                            d.scroll_x = 0.0;
                            d.styles.clear();
                            d.bookmarks.clear();
                            d.change_marks.clear();
                            d.collapsed.clear();
                            d.undo.clear();
                            d.redo.clear();
                            d.line_rev = d.line_rev.wrapping_add(1);
                            d.wrap_prefix.clear();
                            d.block_states.clear();
                        }
                        self.editor.clear_cache();
                        let label = enc.label().to_string();
                        self.set_toast(&format!("Encoding: {}", label));
                    }
                } else if let Some(d) = self.current_mut() {
                    if d.encoding != enc {
                        d.encoding = enc;
                        d.modified = true;
                        let label = enc.label().to_string();
                        self.set_toast(&format!("Encoding: {}", label));
                    }
                }
            }
            Action::SetLang(lang) => {
                if let Some(d) = self.current_mut() {
                    d.lang = lang;
                    d.block_states.clear();
                    self.editor.clear_cache();
                }
            }
            Action::OpenPreferences => {
                self.dialog = Dialog::Preferences;
            }
            Action::About => {
                self.dialog = Dialog::About;
            }
            Action::MacroStart => self.macro_start(),
            Action::MacroStop => self.macro_stop(),
            Action::MacroPlay => self.macro_play(),
            Action::MacroTrimSave => self.macro_trim_save(ctx),
            Action::Run => {
                self.dialog = Dialog::Run;
                self.run_focus = true;
            }
            Action::IndentLines(indent) => {
                let (ts, sp) = (self.cfg.tab_size, self.cfg.use_spaces);
                if let Some(d) = self.current_mut() {
                    d.indent_lines(indent, ts, sp);
                    self.editor.reveal();
                }
            }
            Action::CommentLines => {
                if let Some(d) = self.current_mut() {
                    let tok = d.lang.line_comment();
                    d.comment_lines(tok);
                    self.editor.reveal();
                }
            }
            Action::UncommentLines => {
                if let Some(d) = self.current_mut() {
                    let tok = d.lang.line_comment();
                    d.uncomment_lines(tok);
                    self.editor.reveal();
                }
            }
            Action::BlockUncomment => {
                if let Some(d) = self.current_mut() {
                    if let Some((a, b)) = d.lang.block_comment() {
                        d.block_comment(a, b, false);
                        self.editor.reveal();
                    }
                }
            }
            Action::TrimBothEolSpace => {
                if let Some(d) = self.current_mut() {
                    d.trim_both_eol_space();
                    self.editor.reveal();
                }
            }
            Action::RandomCase => {
                if let Some(d) = self.current_mut() {
                    d.random_case();
                    self.editor.reveal();
                }
            }
            Action::CopyWhat(w) => self.copy_what(ctx, w),
            Action::ReadOnly(scope) => self.apply_readonly(scope),
            Action::DateTime(kind) => {
                let fmt = match kind {
                    DateTimeKind::Short => "%Y-%m-%d %H:%M".to_string(),
                    DateTimeKind::Long => "%Y-%m-%d %H:%M:%S".to_string(),
                    DateTimeKind::Custom => {
                        self.date_fmt_input = self.date_time_format.clone();
                        self.focus_dlg_field = true;
                        self.dialog = Dialog::DateTimeCustom;
                        return;
                    }
                };
                let s = Self::format_datetime(&fmt);
                self.insert_at_caret(&s);
            }
            Action::CloseMany(mode) => self.close_many(mode, ctx),
            Action::Rename => {
                let Some((has_path, name)) = self.current().map(|d| (d.path.is_some(), d.display_name())) else { return };
                if !has_path {
                    let i = self.active;
                    self.save_doc(i, true);
                } else {
                    self.rename_input = name;
                    self.focus_dlg_field = true;
                    self.dialog = Dialog::Rename;
                }
            }
            Action::RecycleBin => self.recycle_current(),
            Action::RestoreClosed => self.restore_closed(),
            Action::LoadSession => self.begin_load_session(),
            Action::SaveSession => self.begin_save_session(),
            Action::PrintNow => self.print_current_document(),
            Action::OpenFolderWorkspace => self.begin_open_workspace(),
            Action::OpenCmdHere => self.open_cmd_here(),
            Action::OpenDefaultViewer => self.open_default_viewer(),
            Action::ViewInBrowser(w) => self.view_in_browser(w),
            Action::TabOp(op) => self.tab_op(op),
            Action::TabColor(c) => {
                if let Some(d) = self.current_mut() {
                    d.tab_color = c;
                }
            }
            Action::DocSort(m) => self.sort_docs(m),
            Action::WindowsList => {
                self.dialog = Dialog::WindowsList;
            }
            Action::Summary => self.show_message("Summary", self.summary_text()),
            Action::DebugInfo => self.show_message("Debug Info", self.debug_info_text()),
            Action::CmdLineArgs => self.show_message("Command Line Arguments", Self::cmdline_args_text()),
            Action::FindVolatile(f) => self.find_volatile(f),
            Action::IncrementalSearch => {
                if let Some(inc) = self.incremental.take() {
                    if let Some(d) = self.current_mut() {
                        let o = inc.origin.min(d.text.len());
                        d.caret = o;
                        d.anchor = o;
                    }
                    self.focus_editor = true;
                } else {
                    let origin = self.current().map(|d| d.caret).unwrap_or(0);
                    self.incremental = Some(IncrementalState { origin, query: String::new(), focus: true });
                    self.focus_editor = false;
                }
            }
            Action::ToggleSearchResults => self.toggle_panel(PanelKind::SearchResults),
            Action::HitStep(next) => self.hit_step(next),
            Action::SelectBetweenBrackets => {
                if let Some(d) = self.current_mut() {
                    if d.select_between_brackets() {
                        self.editor.reveal();
                    }
                }
            }
            Action::ChangeStep(next) => {
                if let Some(d) = self.current_mut() {
                    if d.jump_change(next) {
                        self.editor.reveal();
                    } else {
                        self.set_toast("No changes recorded");
                    }
                }
            }
            Action::ClearChangeHistory => {
                if let Some(d) = self.current_mut() {
                    d.clear_changes();
                    self.set_toast("Change history cleared");
                }
            }
            Action::MarkDialog => {
                if self.mark_pattern.is_empty() {
                    self.mark_pattern = self.find.query.clone();
                }
                self.focus_dlg_field = true;
                self.dialog = Dialog::Mark;
            }
            Action::StyleToken(idx, all) => self.style_token(idx, all),
            Action::ClearStyle(opt) => {
                if let Some(d) = self.current_mut() {
                    d.clear_style(opt);
                }
            }
            Action::JumpStyle(idx, down) => self.jump_style(idx, down),
            Action::CopyStyled(which) => self.copy_styled(ctx, which),
            Action::Bookmark(op) => self.bookmark_op(ctx, op),
            Action::Hash(algo, src) => self.hash_action(ctx, algo, src),
            Action::MacroSave => {
                self.macro_name = format!("Macro {}", self.macros.len());
                self.focus_dlg_field = true;
                self.dialog = Dialog::MacroSave;
            }
            Action::MacroRunTimes => {
                self.macro_sel = self.macros.len().saturating_sub(1);
                self.dialog = Dialog::MacroRun;
            }
            Action::MacroManage => {
                self.dialog = Dialog::MacroManage;
            }
            Action::Panel(kind) => self.toggle_panel(kind),
            Action::Complete(kind) => self.start_completion(kind, ctx),
            Action::ParamHint => self.compute_param_hint(),
            Action::Fold(cmd) => self.apply_fold(cmd),
            Action::MultiSelect { next, match_case, whole_word } => self.multi_select(next, match_case, whole_word),
            Action::MultiUndo => self.multi_undo(),
            Action::MultiSkip => self.multi_skip(),
            Action::ColumnBeginEnd => self.column_begin_end(),
            Action::ColumnModeToggle => {
                self.column_mode = !self.column_mode;
                self.set_toast(if self.column_mode { "Column mode on" } else { "Column mode off" });
            }
            Action::ColumnEditor => {
                if self.current().is_some() {
                    self.dialog = Dialog::ColumnEditor;
                }
            }
            Action::MoveCloneView(m) => self.move_clone_view(m),
            Action::FocusOtherView => self.focus_other_view(),
            Action::SyncScroll(v) => {
                if v {
                    self.sync_v = !self.sync_v;
                } else {
                    self.sync_h = !self.sync_h;
                }
            }
            Action::OpenInNewInstance => self.move_clone_view(4),
            Action::PostIt => self.toggle_post_it(ctx),
            Action::DistractionFree => {
                self.distraction_free = !self.distraction_free;
                self.set_toast(if self.distraction_free { "Distraction Free Mode on" } else { "Distraction Free Mode off" });
            }
            Action::Monitoring => self.toggle_monitoring(ctx),
            Action::SwitchTo(target) => {
                if target == usize::MAX {
                    if !self.docs.is_empty() {
                        self.active = (self.active + 1) % self.docs.len();
                    }
                } else if target == usize::MAX - 1 {
                    if !self.docs.is_empty() {
                        self.active = (self.active + self.docs.len() - 1) % self.docs.len();
                    }
                } else if target < self.docs.len() {
                    self.active = target;
                }
                self.focus_editor = true;
                self.begin_end_select = None;
            }
            Action::CloseTab(idx) => {
                if let Some(id) = self.docs.get(idx).map(|d| d.id) {
                    self.request_close(vec![id], false, ctx);
                }
            }
        }
    }

    // ------------------------------------------------------------------ dialogs

    pub fn show_dialogs(&mut self, ctx: &Context) -> Vec<Action> {
        let actions: Vec<Action> = Vec::new();
        match self.dialog {
            Dialog::None => {}
            Dialog::Find | Dialog::Replace | Dialog::InFiles => self.show_find_dialog(ctx),
            Dialog::Goto => self.show_goto_dialog(ctx),
            Dialog::Preferences => self.show_preferences_dialog(ctx),
            Dialog::About => self.show_about_dialog(ctx),
            Dialog::Run => self.show_run_dialog(ctx),
            Dialog::Message => self.show_message_dialog(ctx),
            Dialog::ConfirmClose => self.show_confirm_dialog(ctx),
            Dialog::FileDialog => self.show_file_dialog(ctx),
            Dialog::Rename => self.show_rename_dialog(ctx),
            Dialog::DateTimeCustom => self.show_datetime_dialog(ctx),
            Dialog::Mark => self.show_mark_dialog(ctx),
            Dialog::MacroSave => self.show_macro_save_dialog(ctx),
            Dialog::MacroRun => self.show_macro_run_dialog(ctx),
            Dialog::MacroManage => self.show_macro_manage_dialog(ctx),
            Dialog::WindowsList => self.show_windows_dialog(ctx),
            Dialog::ColumnEditor => self.show_column_editor_dialog(ctx),
        }
        actions
    }

    /// Draws the egui file dialog and applies its result to whichever command opened it
    /// (open, save, save a copy, pick a folder for Find in Files, pick a program for Run).
    fn show_file_dialog(&mut self, ctx: &Context) {
        let Some(state) = self.file_dlg.as_mut() else {
            self.dialog = Dialog::None;
            self.focus_editor = true;
            return;
        };
        let outcome = state.show(ctx, self.dark);
        match outcome {
            FileDialogOutcome::None => {}
            FileDialogOutcome::Cancelled => {
                self.file_dlg = None;
                match self.file_dlg_target {
                    FileDialogTarget::PickFolder => {
                        self.dialog = Dialog::InFiles;
                    }
                    FileDialogTarget::PickProgram => {
                        self.dialog = Dialog::Run;
                    }
                    FileDialogTarget::Save { for_close: true, .. } if self.close_prompt.is_some() => {
                        // Cancelled the Save As dialog of a close prompt: go back to the prompt.
                        self.dialog = Dialog::ConfirmClose;
                    }
                    _ => {
                        self.dialog = Dialog::None;
                        self.focus_editor = true;
                    }
                }
            }
            FileDialogOutcome::Accepted(path) => {
                self.file_dlg = None;
                let target = self.file_dlg_target;
                let remember_dir = if path.is_dir() {
                    path.clone()
                } else {
                    path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| path.clone())
                };
                self.last_dialog_dir = Some(remember_dir);
                match target {
                    FileDialogTarget::Open => match self.open_path_inner(&path) {
                        Ok(idx) => {
                            self.active = idx;
                            self.focus_editor = true;
                            self.begin_end_select = None;
                            self.dialog = Dialog::None;
                        }
                        Err(e) => self.show_message("Open failed", e),
                    },
                    FileDialogTarget::Save { doc_id, for_close } => {
                        let idx = self.docs.iter().position(|d| d.id == doc_id);
                        let ok = match idx {
                            Some(i) => self.save_doc_to(i, &path),
                            None => false,
                        };
                        if for_close {
                            if ok && self.close_prompt.is_some() {
                                // Saved the untitled document; resume closing it.
                                self.dialog = Dialog::ConfirmClose;
                                self.resolve_close_prompt(true, ctx);
                            } else if ok {
                                self.dialog = Dialog::None;
                                self.focus_editor = true;
                            } else {
                                // Failed or the document vanished: keep the close prompt available.
                                self.dialog = if self.close_prompt.is_some() { Dialog::ConfirmClose } else { Dialog::None };
                                if self.dialog == Dialog::None {
                                    self.focus_editor = true;
                                }
                            }
                        } else if self.dialog == Dialog::FileDialog {
                            self.dialog = Dialog::None;
                            self.focus_editor = true;
                        }
                    }
                    FileDialogTarget::SaveCopy { doc_id } => {
                        self.dialog = Dialog::None;
                        self.focus_editor = true;
                        if let Some(doc) = self.docs.iter().find(|d| d.id == doc_id) {
                            let bytes = encode_text(&doc.text, doc.eol, doc.encoding);
                            if let Err(e) = std::fs::write(&path, &bytes) {
                                self.show_message("Save failed", format!("{}: {}", path.display(), e));
                            } else {
                                self.set_toast(&format!("Copy saved: {}", path.display()));
                            }
                        }
                    }
                    FileDialogTarget::PickFolder => {
                        self.fif.dir = path.display().to_string();
                        self.dialog = Dialog::InFiles;
                    }
                    FileDialogTarget::PickProgram => {
                        self.run_cmd = format!("\"{}\" \"$(FULL_CURRENT_PATH)\"", path.display());
                        self.dialog = Dialog::Run;
                    }
                    FileDialogTarget::SessionSave => {
                        self.dialog = Dialog::None;
                        self.focus_editor = true;
                        self.write_session(&path);
                    }
                    FileDialogTarget::SessionLoad => {
                        self.dialog = Dialog::None;
                        self.focus_editor = true;
                        self.read_session(&path);
                    }
                    FileDialogTarget::OpenWorkspace => {
                        self.workspace_dir = Some(path.clone());
                        self.panel = Some(PanelKind::FolderWorkspace);
                        self.dialog = Dialog::None;
                        self.focus_editor = true;
                        self.set_toast(&format!("Workspace: {}", path.display()));
                    }
                    FileDialogTarget::HashFile(algo) => {
                        self.dialog = Dialog::None;
                        self.focus_editor = true;
                        match std::fs::read(&path) {
                            Ok(bytes) => {
                                let hex = algo.hex(&bytes);
                                self.set_clipboard(ctx, hex.clone());
                                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                                self.show_message(&format!("{} - {}", algo.label(), name), hex);
                            }
                            Err(e) => self.show_message("Hash failed", format!("{}: {}", path.display(), e)),
                        }
                    }
                }
            }
        }
    }

    /// Find / Replace / Find in Files share one tabbed dialog (original dialog template 1600,
    /// 411x197 dialog units = 617x320 px client area).
    fn show_rename_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut ok = false;
        let focus = self.focus_dlg_field;
        self.focus_dlg_field = false;
        let (x, _) = dlg::win_dialog(ctx, dark, "rename_dialog", "Rename", 430.0, 150.0, [0.0, 0.0], |ui, dp| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                dlg::wlabel(ui, dp, "New name:", 74.0, 27.0);
                let r = dlg::wfield(ui, dp, &mut self.rename_input, 320.0, focus, "");
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    ok = true;
                }
            });
            ui.add_space(18.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if dlg::wbtn(ui, dp, "Cancel", 86.0, 26.0, true, false) {
                    close = true;
                }
                if dlg::wbtn(ui, dp, "Rename", 86.0, 26.0, true, true) {
                    ok = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if ok {
            self.complete_rename();
        } else if x || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_datetime_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut ok = false;
        let focus = self.focus_dlg_field;
        self.focus_dlg_field = false;
        let (x, _) = dlg::win_dialog(ctx, dark, "datetime_dialog", "Date Time (customized)", 480.0, 160.0, [0.0, 0.0], |ui, dp| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                dlg::wlabel(ui, dp, "Format:", 60.0, 27.0);
                let r = dlg::wfield(ui, dp, &mut self.date_fmt_input, 380.0, focus, "");
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    ok = true;
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("%Y year  %m month  %d day  %H hour  %M minute  %S second  %% literal %").color(dp.disabled).font(ui_font(11.0)));
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if dlg::wbtn(ui, dp, "Cancel", 86.0, 26.0, true, false) {
                    close = true;
                }
                if dlg::wbtn(ui, dp, "Insert", 86.0, 26.0, true, true) {
                    ok = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if ok {
            let f = self.date_fmt_input.trim().to_string();
            if !f.is_empty() {
                self.date_time_format = f.clone();
                self.config_dirty = true;
                let s = Self::format_datetime(&f);
                self.insert_at_caret(&s);
            }
            self.dialog = Dialog::None;
            self.focus_editor = true;
        } else if x || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_mark_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut ok = false;
        let focus = self.focus_dlg_field;
        self.focus_dlg_field = false;
        let (x, _) = dlg::win_dialog(ctx, dark, "mark_dialog", "Mark", 560.0, 300.0, [0.0, 0.0], |ui, dp| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                dlg::wlabel(ui, dp, "Mark what:", 78.0, 27.0);
                let r = dlg::wfield(ui, dp, &mut self.mark_pattern, 452.0, focus, "");
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    ok = true;
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                dlg::wcheck(ui, dp, &mut self.mark_match_case, "Match case", true);
                dlg::wcheck(ui, dp, &mut self.mark_whole_word, "Match whole word only", true);
                dlg::wcheck(ui, dp, &mut self.mark_regex, "Regular expression", true);
            });
            ui.add_space(10.0);
            dlg::wgroup(ui, dp, "Style", 536.0, 84.0, |ui| {
                let labels = ["1st Style", "2nd Style", "3rd Style", "4th Style", "5th Style", "Find Mark Style"];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for i in 0..3 {
                        if dlg::wradio(ui, dp, self.mark_style == i as u8, labels[i], true) {
                            self.mark_style = i as u8;
                        }
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for i in 3..6 {
                        if dlg::wradio(ui, dp, self.mark_style == i as u8, labels[i], true) {
                            self.mark_style = i as u8;
                        }
                    }
                });
            });
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if dlg::wbtn(ui, dp, "Cancel", 86.0, 26.0, true, false) {
                    close = true;
                }
                if dlg::wbtn(ui, dp, "Mark", 86.0, 26.0, true, true) {
                    ok = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if ok {
            self.apply_mark_dialog();
        } else if x || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_macro_save_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut ok = false;
        let focus = self.focus_dlg_field;
        self.focus_dlg_field = false;
        let (x, _) = dlg::win_dialog(ctx, dark, "macro_save_dialog", "Save Current Recorded Macro", 450.0, 150.0, [0.0, 0.0], |ui, dp| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                dlg::wlabel(ui, dp, "Macro name:", 86.0, 27.0);
                let r = dlg::wfield(ui, dp, &mut self.macro_name, 330.0, focus, "");
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    ok = true;
                }
            });
            ui.add_space(18.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if dlg::wbtn(ui, dp, "Cancel", 86.0, 26.0, true, false) {
                    close = true;
                }
                if dlg::wbtn(ui, dp, "Save", 86.0, 26.0, true, true) {
                    ok = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if ok {
            self.save_recorded_macro();
        } else if x || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_macro_run_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut run = false;
        let (x, _) = dlg::win_dialog(ctx, dark, "macro_run_dialog", "Run a Macro Multiple Times", 450.0, 320.0, [0.0, 0.0], |ui, dp| {
            ui.label(RichText::new("Macro to run:").font(ui_font(12.5)).color(dp.fg));
            ui.add_space(4.0);
            let names: Vec<String> = self.macros.iter().map(|(n, e)| format!("{}  ({} edit{})", n, e.len(), if e.len() == 1 { "" } else { "s" })).collect();
            egui::ScrollArea::vertical().id_salt("macro_run_list").max_height(112.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
                for (i, name) in names.iter().enumerate() {
                    if dlg::wradio(ui, dp, self.macro_sel == i, name, true) {
                        self.macro_sel = i;
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                dlg::wlabel(ui, dp, "Run this macro", 110.0, 24.0);
                ui.add(egui::DragValue::new(&mut self.macro_times).speed(1).range(1..=1000));
                ui.label(RichText::new("time(s)").font(ui_font(12.0)).color(dp.fg));
            });
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if dlg::wbtn(ui, dp, "Cancel", 86.0, 26.0, true, false) {
                    close = true;
                }
                if dlg::wbtn(ui, dp, "Run", 86.0, 26.0, true, true) {
                    run = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if run {
            let idx = self.macro_sel.min(self.macros.len().saturating_sub(1));
            let times = self.macro_times.clamp(1, 1000);
            self.run_macro_index(idx, times);
            self.dialog = Dialog::None;
            self.focus_editor = true;
        } else if x || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_macro_manage_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut delete: Option<usize> = None;
        let (x, _) = dlg::win_dialog(ctx, dark, "macro_manage_dialog", "Modify Shortcut/Delete Macro", 480.0, 330.0, [0.0, 0.0], |ui, dp| {
            ui.label(RichText::new("Recorded macros (shortcut editing is not available; use Delete to remove):").font(ui_font(11.5)).color(dp.disabled));
            ui.add_space(4.0);
            let names: Vec<String> = self.macros.iter().map(|(n, e)| format!("{}  ({} edit{})", n, e.len(), if e.len() == 1 { "" } else { "s" })).collect();
            egui::ScrollArea::vertical().id_salt("macro_manage_list").max_height(158.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                for (i, name) in names.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let shown = if name.chars().count() > 44 { name.chars().take(41).collect::<String>() + "..." } else { name.clone() };
                        dlg::wlabel(ui, dp, &shown, 340.0, 24.0);
                        if dlg::wbtn(ui, dp, "Delete", 76.0, 24.0, true, false) {
                            delete = Some(i);
                        }
                    });
                }
            });
            ui.add_space(10.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if dlg::wbtn(ui, dp, "Close", 86.0, 26.0, true, false) {
                    close = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if let Some(i) = delete {
            if i < self.macros.len() {
                self.macros.remove(i);
                self.set_toast("Macro deleted");
            }
        } else if x || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_windows_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut pick: Option<usize> = None;
        let rows: Vec<(usize, String, String)> = self
            .docs
            .iter()
            .enumerate()
            .map(|(i, d)| (i, format!("{} {}", i + 1, d.display_name()), d.full_path()))
            .collect();
        let active = self.active;
        let (x, _) = dlg::win_dialog(ctx, dark, "windows_dialog", "Windows", 600.0, 340.0, [0.0, 0.0], |ui, dp| {
            ui.label(RichText::new("Open documents — click one to switch to it:").font(ui_font(11.5)).color(dp.disabled));
            ui.add_space(4.0);
            egui::ScrollArea::vertical().id_salt("windows_list").max_height(196.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 3.0);
                for (i, name, path) in &rows {
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                    let p = ui.painter();
                    if resp.hovered() {
                        p.rect_filled(rect, 2.0, dp.btn_hover);
                    }
                    if *i == active {
                        p.text(pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, "✓", ui_font(13.0), dp.fg);
                    }
                    p.text(pos2(rect.left() + 24.0, rect.center().y), Align2::LEFT_CENTER, name, ui_font(12.5), dp.fg);
                    let shown = if path.chars().count() > 52 { "...".to_string() + &path.chars().skip(path.chars().count() - 49).collect::<String>() } else { path.clone() };
                    p.text(pos2(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, shown, ui_font(11.0), dp.disabled);
                    if resp.clicked() {
                        pick = Some(*i);
                    }
                }
            });
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if dlg::wbtn(ui, dp, "Close", 86.0, 26.0, true, false) {
                    close = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if let Some(i) = pick {
            if i < self.docs.len() {
                self.active = i;
            }
            self.dialog = Dialog::None;
            self.focus_editor = true;
        } else if x || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_find_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let active_tab = match self.dialog {
            Dialog::Replace => 1,
            Dialog::InFiles => 2,
            _ => 0,
        };
        let title = ["Find", "Replace", "Find in Files", "Find in Projects", "Mark"][active_tab];
        let mut switch_to: Option<Dialog> = None;
        let mut close = false;
        let mut do_find_now = false;
        let mut do_fif_now = false;
        let (xclose, _) = dlg::win_dialog(ctx, dark, "find_dialog", title, 617.0, 353.0, [0.0, -40.0], |ui, dp| {
            let tabs = [("Find", true), ("Replace", true), ("Find in Files", true), ("Find in Projects", false), ("Mark", false)];
            if let Some(i) = dlg::wtabs(ui, dp, &tabs, active_tab) {
                match i {
                    0 => switch_to = Some(Dialog::Find),
                    1 => switch_to = Some(Dialog::Replace),
                    2 => {
                        switch_to = Some(Dialog::InFiles);
                        self.fif_focus = true;
                    }
                    _ => {}
                }
            }
            ui.add_space(8.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.allocate_ui_with_layout(vec2(414.0, 258.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(414.0);
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    if active_tab == 2 {
                        // ---------------- Find in Files pane ----------------
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            dlg::wlabel(ui, dp, "Find what:", 92.0, 27.0);
                            let f = self.fif_focus;
                            let r = dlg::wfield(ui, dp, &mut self.fif.query, 286.0, f, "");
                            if f {
                                self.fif_focus = false;
                            }
                            dlg::warrow(ui, dp, 22.0, 27.0);
                            if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                do_fif_now = true;
                            }
                        });
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            dlg::wlabel(ui, dp, "Filters:", 92.0, 27.0);
                            dlg::wfield(ui, dp, &mut self.fif.filter, 286.0, false, "");
                            dlg::warrow(ui, dp, 22.0, 27.0);
                        });
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            dlg::wlabel(ui, dp, "Directory:", 92.0, 27.0);
                            dlg::wfield(ui, dp, &mut self.fif.dir, 250.0, false, "");
                            if dlg::wbtn(ui, dp, "...", 60.0, 27.0, true, false) {
                                // egui folder picker; the chosen folder is written back to fif.dir
                                // when the dialog is accepted.
                                let raw = self.fif.dir.trim().to_string();
                                let init = PathBuf::from(&raw);
                                let init = if !raw.is_empty() && init.is_dir() { Some(init) } else { None };
                                self.begin_file_dialog(
                                    FileDialogKind::SelectFolder,
                                    "Select Folder",
                                    init.as_deref(),
                                    "",
                                    "",
                                    FileDialogTarget::PickFolder,
                                );
                            }
                        });
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 18.0;
                            ui.add_space(8.0);
                            dlg::wcheck(ui, dp, &mut self.fif.recursive, "In all sub-folders", true);
                            dlg::wcheck(ui, dp, &mut self.fif.hidden, "In hidden folders", true);
                        });
                        ui.add_space(5.0);
                        dlg::wgroup(ui, dp, "Search mode", 414.0, 62.0, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 14.0;
                                if dlg::wradio(ui, dp, self.fif.mode == SearchMode::Normal, "Normal", true) {
                                    self.fif.mode = SearchMode::Normal;
                                }
                                if dlg::wradio(ui, dp, self.fif.mode == SearchMode::Extended, "Extended (\\n, \\r, \\t, \\0, \\x...)", true) {
                                    self.fif.mode = SearchMode::Extended;
                                }
                            });
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 14.0;
                                if dlg::wradio(ui, dp, self.fif.mode == SearchMode::Regex, "Regular expression", true) {
                                    self.fif.mode = SearchMode::Regex;
                                }
                                let mut nl = false;
                                dlg::wcheck(ui, dp, &mut nl, ". matches newline", false);
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 22.0;
                            ui.add_space(8.0);
                            dlg::wcheck(ui, dp, &mut self.fif.match_case, "Match case", true);
                            dlg::wcheck(ui, dp, &mut self.fif.whole_word, "Whole word only", true);
                        });
                        ui.add_space(6.0);
                        if !self.fif.status.is_empty() {
                            let c = if self.fif.status.contains("hits") { dp.status_ok } else { dp.status_err };
                            ui.horizontal(|ui| {
                                ui.add_space(4.0);
                                ui.label(RichText::new(&self.fif.status).color(c).font(ui_font(12.0)));
                            });
                        }
                    } else {
                        // ---------------- Find / Replace pane ----------------
                        let replace = active_tab == 1;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            dlg::wlabel(ui, dp, "Find what:", 92.0, 27.0);
                            let f = self.find.focus_query;
                            let r = dlg::wfield(ui, dp, &mut self.find.query, 286.0, f, "");
                            if f {
                                self.find.focus_query = false;
                            }
                            dlg::warrow(ui, dp, 22.0, 27.0);
                            if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                do_find_now = true;
                            }
                        });
                        ui.add_space(5.0);
                        if replace {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                dlg::wlabel(ui, dp, "Replace with:", 92.0, 27.0);
                                dlg::wfield(ui, dp, &mut self.find.replace, 286.0, false, "");
                                dlg::warrow(ui, dp, 22.0, 27.0);
                            });
                            ui.add_space(5.0);
                        }
                        dlg::wgroup(ui, dp, "Search mode", 414.0, 64.0, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                if dlg::wradio(ui, dp, self.find.mode == SearchMode::Normal, "Normal", true) {
                                    self.find.mode = SearchMode::Normal;
                                }
                                if dlg::wradio(ui, dp, self.find.mode == SearchMode::Extended, "Extended (\\n, \\r, \\t, \\0, \\x...)", true) {
                                    self.find.mode = SearchMode::Extended;
                                }
                            });
                            ui.add_space(1.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                if dlg::wradio(ui, dp, self.find.mode == SearchMode::Regex, "Regular expression", true) {
                                    self.find.mode = SearchMode::Regex;
                                }
                                let mut nl = false;
                                dlg::wcheck(ui, dp, &mut nl, ". matches newline", false);
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                            ui.allocate_ui_with_layout(vec2(204.0, 80.0), Layout::top_down(Align::Min), |ui| {
                                ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                                ui.add_space(1.0);
                                let mut backward = !self.find.direction_down;
                                if dlg::wcheck(ui, dp, &mut backward, "Backward direction", true) {
                                    self.find.direction_down = !backward;
                                }
                                dlg::wcheck(ui, dp, &mut self.find.whole_word, "Match whole word only", true);
                                dlg::wcheck(ui, dp, &mut self.find.match_case, "Match case", true);
                                dlg::wcheck(ui, dp, &mut self.find.wrap, "Wrap around", true);
                            });
                            ui.allocate_ui_with_layout(vec2(200.0, 80.0), Layout::top_down(Align::Min), |ui| {
                                ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                                ui.add_space(1.0);
                                dlg::wcheck(ui, dp, &mut self.find.in_selection, "In selection", true);
                            });
                        });
                        ui.add_space(4.0);
                        if !self.find.status.is_empty() {
                            let c = if self.find.status_red { dp.status_err } else { dp.status_ok };
                            ui.horizontal(|ui| {
                                ui.add_space(4.0);
                                ui.label(RichText::new(&self.find.status).color(c).font(ui_font(12.0)));
                            });
                        }
                    }
                });
                ui.add_space(8.0);
                ui.allocate_ui_with_layout(vec2(161.0, 258.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(161.0);
                    ui.spacing_mut().item_spacing = vec2(0.0, 6.0);
                    const BW: f32 = 161.0;
                    const BH: f32 = 27.0;
                    if active_tab == 2 {
                        if dlg::wbtn(ui, dp, "Find All", BW, BH, true, true) {
                            do_fif_now = true;
                        }
                        dlg::wbtn(ui, dp, "Replace in Files", BW, BH, false, false);
                        ui.add_space(200.0 - 2.0 * BH - 6.0);
                        if dlg::wbtn(ui, dp, "Close", BW, BH, true, false) {
                            close = true;
                        }
                    } else if active_tab == 1 {
                        if dlg::wbtn(ui, dp, "Find Next", BW, BH, true, false) {
                            do_find_now = true;
                        }
                        if dlg::wbtn(ui, dp, "Count", BW, BH, true, false) {
                            self.do_count();
                        }
                        if dlg::wbtn(ui, dp, "Find All in Current Document", BW, BH, true, false) {
                            self.find_all_to_doc();
                            close = true;
                        }
                        if dlg::wbtn(ui, dp, "Replace", BW, BH, true, true) {
                            self.do_replace_one();
                        }
                        if dlg::wbtn(ui, dp, "Replace All", BW, BH, true, false) {
                            self.do_replace_all();
                        }
                        ui.add_space(200.0 - 5.0 * BH - 24.0);
                        if dlg::wbtn(ui, dp, "Close", BW, BH, true, false) {
                            close = true;
                        }
                    } else {
                        if dlg::wbtn(ui, dp, "Find Next", BW, BH, true, true) {
                            do_find_now = true;
                        }
                        if dlg::wbtn(ui, dp, "Count", BW, BH, true, false) {
                            self.do_count();
                        }
                        if dlg::wbtn(ui, dp, "Find All in Current Document", BW, BH, true, false) {
                            self.find_all_to_doc();
                            close = true;
                        }
                        dlg::wbtn(ui, dp, "Find All in All Opened Documents", BW, BH, false, false);
                        ui.add_space(200.0 - 4.0 * BH - 18.0);
                        if dlg::wbtn(ui, dp, "Close", BW, BH, true, false) {
                            close = true;
                        }
                    }
                });
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if let Some(d) = switch_to {
            self.dialog = d;
            self.find.focus_query = d == Dialog::Find || d == Dialog::Replace;
            return;
        }
        if active_tab == 2 {
            if do_fif_now {
                self.run_find_in_files();
                return;
            }
        } else if do_find_now {
            let forward = self.find.direction_down;
            self.do_find(forward, false);
        }
        if xclose || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    /// Go to... dialog (original template 2000: 258x75 dialog units = 387x122 px client area).
    fn show_goto_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let max_line = self.current().map(|d| d.line_count()).unwrap_or(1);
        let tab_size = self.cfg.tab_size;
        let here = self
            .current()
            .map(|d| format!("Ln {}, Col {}", d.line_of(d.caret) + 1, d.col_of(d.caret, tab_size) + 1))
            .unwrap_or_else(|| "Ln 1, Col 1".to_string());
        let mut offset_mode = self.goto_offset;
        let mut close = false;
        let mut go = false;
        let (xclose, _) = dlg::win_dialog(ctx, dark, "goto_dialog", "Go To...", 387.0, 155.0, [0.0, -60.0], |ui, dp| {
            // Positions follow the original template (2000, 258x75 dialog units):
            // radio row, "You are here", "You want to go to", "You can't go further than", Go / cancel.
            let base = ui.cursor().min;
            let at = |x: f32, y: f32, w: f32, h: f32| egui::Rect::from_min_size(pos2(base.x + x, base.y + y), vec2(w, h));
            ui.allocate_ui_at_rect(at(4.0, 0.0, 108.0, 22.0), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if dlg::wradio(ui, dp, !offset_mode, "Line", true) {
                    offset_mode = false;
                }
            });
            ui.allocate_ui_at_rect(at(118.0, 0.0, 108.0, 22.0), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if dlg::wradio(ui, dp, offset_mode, "Offset", true) {
                    offset_mode = true;
                }
            });
            ui.allocate_ui_at_rect(at(4.0, 28.0, 98.0, 23.0), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                dlg::wlabel(ui, dp, "You are here:", 98.0, 23.0);
            });
            ui.allocate_ui_at_rect(at(104.0, 28.0, 106.0, 23.0), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                dlg::wstatic(ui, dp, &here, 106.0, 23.0);
            });
            ui.allocate_ui_at_rect(at(2.0, 55.0, 102.0, 25.0), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                dlg::wlabel(ui, dp, "You want to go to:", 102.0, 25.0);
            });
            ui.allocate_ui_at_rect(at(104.0, 55.0, 130.0, 25.0), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let f = self.goto_focus;
                let r = dlg::wfield(ui, dp, &mut self.goto_input, 120.0, f, "");
                if f {
                    self.goto_focus = false;
                }
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    go = true;
                }
            });
            ui.allocate_ui_at_rect(at(244.0, 46.0, 112.0, 24.0), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if dlg::wbtn(ui, dp, "Go", 112.0, 24.0, true, true) {
                    go = true;
                }
            });
            ui.allocate_ui_at_rect(at(244.0, 74.0, 112.0, 24.0), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if dlg::wbtn(ui, dp, "I'm going nowhere", 112.0, 24.0, true, false) {
                    close = true;
                }
            });
            ui.allocate_ui_at_rect(at(4.0, 87.0, 235.0, 15.0), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.label(
                    RichText::new(format!("You can't go further than: {}", max_line))
                        .color(dp.disabled)
                        .font(ui_font(11.5)),
                );
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if go {
            self.goto_offset = offset_mode;
            self.goto_line();
            // an invalid value keeps the dialog open, exactly like the original
        } else if xclose || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_preferences_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut new_dark = self.dark;
        let mut threshold = self.large_threshold_mb;
        let mut base_pt = (self.base_px * 72.0 / DEFAULT_DPI as f32).round() as i32;
        let (xclose, _) = dlg::win_dialog(ctx, dark, "prefs_dialog", "Preferences", 560.0, 536.0, [0.0, -20.0], |ui, dp| {
            dlg::wgroup(ui, dp, "General", 536.0, 206.0, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 7.0);
                ui.horizontal(|ui| {
                    dlg::wlabel(ui, dp, "Theme:", 190.0, 20.0);
                    dlg::wradio(ui, dp, !new_dark, "Light (Default)", true);
                    dlg::wradio(ui, dp, new_dark, "Dark (DarkModeDefault)", true);
                });
                ui.horizontal(|ui| {
                    dlg::wlabel(ui, dp, "Editor font size (pt):", 190.0, 22.0);
                    ui.add(egui::DragValue::new(&mut base_pt).speed(1).range(6..=48).suffix(" pt"));
                });
                ui.horizontal(|ui| {
                    dlg::wlabel(ui, dp, "Tab size:", 190.0, 22.0);
                    ui.add(egui::DragValue::new(&mut self.cfg.tab_size).speed(1).range(1..=16));
                });
                ui.horizontal(|ui| {
                    dlg::wlabel(ui, dp, "Large file restriction:", 190.0, 20.0);
                    dlg::wcheck(ui, dp, &mut self.large_restrict, "Enable Large File Restriction (no syntax highlighting)", true);
                });
                ui.horizontal(|ui| {
                    dlg::wlabel(ui, dp, "", 190.0, 20.0);
                    // FUN_14015d4e0 +0xbf1: true unless config value is exactly "no".
                    dlg::wcheck(ui, dp, &mut self.large_deactivate_word_wrap, "Deactivate Word Wrap globally on large files", true);
                });
                ui.horizontal(|ui| {
                    dlg::wlabel(ui, dp, "Define Large File Size:", 190.0, 22.0);
                    ui.add(egui::DragValue::new(&mut threshold).speed(1).range(LARGE_FILE_MIN_MB..=LARGE_FILE_DIALOG_MAX_MB).suffix(" MB"));
                    ui.label(RichText::new("(1-2046 MB)").color(dp.disabled).font(ui_font(11.5)));
                });
            });
            ui.add_space(8.0);
            dlg::wgroup(ui, dp, "Editor", 536.0, 150.0, |ui| {
                ui.spacing_mut().item_spacing = vec2(18.0, 4.0);
                ui.horizontal(|ui| {
                    dlg::wcheck(ui, dp, &mut self.cfg.wrap, "Word wrap", true);
                    dlg::wcheck(ui, dp, &mut self.cfg.use_spaces, "Replace by space", true);
                    dlg::wcheck(ui, dp, &mut self.cfg.auto_indent, "Auto-indent", true);
                });
                ui.horizontal(|ui| {
                    dlg::wcheck(ui, dp, &mut self.cfg.show_ws, "Show white space and TAB", true);
                    dlg::wcheck(ui, dp, &mut self.cfg.show_eol, "Show End of Line", true);
                    dlg::wcheck(ui, dp, &mut self.cfg.indent_guide, "Show indent guide", true);
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Large files skip syntax highlighting, word wrap and folding so that opening and scrolling stay fast.")
                        .color(dp.disabled)
                        .font(ui_font(11.5)),
                );
            });
            ui.add_space(10.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(4.0);
                if dlg::wbtn(ui, dp, "OK", 86.0, 26.0, true, true) {
                    close = true;
                }
                ui.add_space(6.0);
                if dlg::wbtn(ui, dp, "Cancel", 86.0, 26.0, true, false) {
                    close = true;
                    new_dark = self.dark;
                    threshold = self.large_threshold_mb;
                    base_pt = (self.base_px * 72.0 / DEFAULT_DPI as f32).round() as i32;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
                new_dark = self.dark;
                threshold = self.large_threshold_mb;
                base_pt = (self.base_px * 72.0 / DEFAULT_DPI as f32).round() as i32;
            }
        });
        if new_dark != self.dark {
            self.dark = new_dark;
            self.theme_dirty = true;
        }
        // FUN_14005b160: lfHeight = -MulDiv(pointSize, dpi, 72), rounded to integer px.
        self.base_px = gdi_font_height_px(base_pt.max(1), DEFAULT_DPI) as f32;
        // FUN_140191b40: an empty/zero size field falls back to 200 MB; the dialog caps at 2046 MB.
        if threshold == 0 {
            threshold = DEFAULT_LARGE_MB;
        }
        self.large_threshold_mb = threshold.min(LARGE_FILE_DIALOG_MAX_MB);
        self.sync_cfg();
        if xclose || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_about_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let doc = self.current();
        let stats = doc.map(|d| (d.display_name(), d.line_count(), d.text.len(), d.load_ms, d.large)).unwrap_or_default();
        let (xclose, _) = dlg::win_dialog(ctx, dark, "about_dialog", &format!("About {}", APP_NAME), 480.0, 340.0, [0.0, -30.0], |ui, dp| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(76.0, 76.0), Sense::hover());
                dlg::draw_mark(ui.painter(), r);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.add_space(6.0);
                    ui.label(RichText::new(APP_NAME).size(24.0).strong().color(dp.fg).font(ui_font(24.0)));
                    ui.label(RichText::new(format!("Version {}  -  a fast text editor built with Rust and egui", VERSION)).color(dp.fg).font(ui_font(12.5)));
                });
            });
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(RichText::new("A faithful recreation of the classic Notepad++ workspace:").color(dp.fg).font(ui_font(12.5)));
            ui.label(RichText::new("tabs, syntax highlighting, search & replace, macros, bookmarks, encodings and more.").color(dp.fg).font(ui_font(12.5)));
            ui.add_space(10.0);
            if doc.is_some() {
                dlg::wgroup(ui, dp, "Current document", 456.0, 74.0, |ui| {
                    ui.label(RichText::new(format!("{}  -  {} lines, {} bytes", stats.0, stats.1, stats.2)).color(dp.fg).font(ui_font(12.5)));
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(format!("Loaded in {:.2} ms{}", stats.3, if stats.4 { "  (large file mode)" } else { "" }))
                            .color(dp.fg)
                            .font(ui_font(12.0)),
                    );
                    ui.add_space(2.0);
                });
            }
            ui.with_layout(Layout::bottom_up(Align::Max), |ui| {
                ui.add_space(2.0);
                if dlg::wbtn(ui, dp, "OK", 90.0, 26.0, true, true) {
                    close = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if xclose || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_message_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let (xclose, _) = dlg::win_dialog(ctx, dark, "message_dialog", &self.msg_title.clone(), 460.0, 190.0, [0.0, -20.0], |ui, dp| {
            ScrollArea::vertical().max_height(70.0).show(ui, |ui| {
                ui.label(RichText::new(&self.msg_text).color(dp.fg).font(ui_font(12.5)));
            });
            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                ui.add_space(4.0);
                if dlg::wbtn(ui, dp, "OK", 90.0, 26.0, true, true) {
                    close = true;
                }
            });
            if ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if xclose || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn show_confirm_dialog(&mut self, ctx: &Context) {
        let Some(prompt) = &self.close_prompt else {
            self.dialog = Dialog::None;
            return;
        };
        let id = prompt.ids[0];
        let name = self.docs.iter().find(|d| d.id == id).map(|d| d.display_name()).unwrap_or_default();
        let more = prompt.ids.len() > 1;
        let dark = self.dark;
        let mut xclose = false;
        let mut cancel = false;
        let mut decision: Option<bool> = None; // Some(true)=save, Some(false)=discard
        let (xc, _) = dlg::win_dialog(ctx, dark, "confirm_dialog", "Save", 468.0, 168.0, [0.0, -20.0], |ui, dp| {
            ui.add_space(2.0);
            ui.label(RichText::new(format!("Save changes to \"{}\" before closing?", name)).color(dp.fg).font(ui_font(12.5)));
            if more {
                ui.label(RichText::new("There are more modified files to review afterwards.").color(dp.disabled).font(ui_font(11.5)));
            }
            ui.with_layout(Layout::bottom_up(Align::Max), |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if dlg::wbtn(ui, dp, "Save", 86.0, 26.0, true, true) {
                        decision = Some(true);
                    }
                    if dlg::wbtn(ui, dp, "Don't Save", 90.0, 26.0, true, false) {
                        decision = Some(false);
                    }
                    if dlg::wbtn(ui, dp, "Cancel", 86.0, 26.0, true, false) {
                        cancel = true;
                    }
                });
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                cancel = true;
            }
        });
        xclose = xc;
        if let Some(save) = decision {
            self.resolve_close_prompt(save, ctx);
        } else if xclose || cancel {
            self.close_prompt = None;
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    /// Run... dialog (original template 1900: 402x80 dialog units = 603x130 px client area).
    fn show_run_dialog(&mut self, ctx: &Context) {
        let dark = self.dark;
        let mut close = false;
        let mut run = false;
        let (xclose, _) = dlg::win_dialog(ctx, dark, "run_dialog", "Run...", 603.0, 163.0, [0.0, -30.0], |ui, dp| {
            dlg::wgroup(ui, dp, "The Program to Run", 579.0, 66.0, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let f = self.run_focus;
                    let r = dlg::wfield(ui, dp, &mut self.run_cmd, 486.0, f, "");
                    if f {
                        self.run_focus = false;
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        run = true;
                    }
                    if dlg::wbtn(ui, dp, "...", 30.0, 27.0, true, false) {
                        // egui program picker; the chosen executable is written back to run_cmd.
                        self.begin_file_dialog(
                            FileDialogKind::SelectProgram,
                            "Select program",
                            None,
                            "",
                            "exe",
                            FileDialogTarget::PickProgram,
                        );
                    }
                    dlg::wbtn(ui, dp, "+", 26.0, 27.0, false, false);
                });
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.add_space(140.0);
                ui.spacing_mut().item_spacing.x = 6.0;
                if dlg::wbtn(ui, dp, "Run", 96.0, 25.0, true, true) {
                    run = true;
                }
                dlg::wbtn(ui, dp, "Save...", 96.0, 25.0, false, false);
                if dlg::wbtn(ui, dp, "Cancel", 96.0, 25.0, true, false) {
                    close = true;
                }
            });
            ui.add_space(3.0);
            ui.label(
                RichText::new("$(FULL_CURRENT_PATH) $(CURRENT_DIRECTORY) $(FILE_NAME) $(NAME_PART) $(EXT_PART) $(CURRENT_LINE) $(CURRENT_COLUMN) $(CURRENT_WORD)")
                    .color(dp.disabled)
                    .font(ui_font(10.5)),
            );
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                close = true;
            }
        });
        if run {
            self.execute_run(ctx);
        } else if xclose || close {
            self.dialog = Dialog::None;
            self.focus_editor = true;
        }
    }

    fn run_find_in_files(&mut self) {
        let dir = PathBuf::from(self.fif.dir.trim());
        if !dir.is_dir() {
            self.fif.status = "Directory does not exist.".to_string();
            return;
        }
        if self.fif.query.is_empty() {
            self.fif.status = "Find what is empty.".to_string();
            return;
        }
        let opts = SearchOpts {
            query: self.fif.query.clone(),
            match_case: self.fif.match_case,
            whole_word: self.fif.whole_word,
            wrap: false,
            mode: self.fif.mode,
            in_selection: false,
        };
        let filters: Vec<String> = self.fif.filter.split_whitespace().map(|s| s.to_ascii_lowercase()).collect();
        let mut files: Vec<PathBuf> = Vec::new();
        collect_files(&dir, &filters, 0, self.fif.recursive, self.fif.hidden, &mut files, 4000);
        let mut out = String::new();
        let mut total_hits = 0usize;
        let mut files_with_hits = 0usize;
        let mut hits: Vec<SearchHit> = Vec::new();
        for f in &files {
            if total_hits >= 5000 {
                break;
            }
            let Ok(meta) = std::fs::metadata(f) else { continue };
            if meta.len() > 16 * 1024 * 1024 {
                continue;
            }
            let Ok(bytes) = std::fs::read(f) else { continue };
            if bytes.contains(&0) {
                continue;
            }
            let text = String::from_utf8_lossy(&bytes);
            let text = text.replace("\r\n", "\n").replace('\r', "\n");
            let Ok(matches) = search::find_all_range(&text, &opts, (0, text.len()), 5000 - total_hits) else {
                continue;
            };
            if matches.is_empty() {
                continue;
            }
            files_with_hits += 1;
            out.push_str(&format!("{} ({} hit{}):\n", f.display(), matches.len(), if matches.len() == 1 { "" } else { "s" }));
            for (s, _e) in matches {
                let line = text[..s].bytes().filter(|&b| b == b'\n').count() + 1;
                let ls = text[..s].rfind('\n').map(|p| p + 1).unwrap_or(0);
                let le = text[s..].find('\n').map(|p| s + p).unwrap_or(text.len());
                out.push_str(&format!("  Line {}: {}\n", line, text[ls..le].trim_end()));
                hits.push(SearchHit { path: Some(f.clone()), doc_id: None, pos: 0, line, text: text[ls..le].trim().to_string(), in_file: true });
                total_hits += 1;
            }
            out.push('\n');
        }
        self.search_hits = hits;
        self.search_hit_cur = usize::MAX;
        if out.is_empty() {
            out.push_str(&format!("Search \"{}\" ({} hits in {} files)\n", self.fif.query, 0, 0));
        } else {
            out.insert_str(0, &format!("Search \"{}\" ({} hits in {} files)\n\n", self.fif.query, total_hits, files_with_hits));
        }
        let id = self.next_id;
        self.next_id += 1;
        let no = self.next_untitled;
        self.next_untitled += 1;
        let mut d = Document::new_untitled(id, no, Eol::Crlf, Encoding::Utf8, Lang::Normal);
        d.text = out;
        d.lines = build_lines(&d.text);
        d.modified = false;
        self.docs.push(d);
        self.active = self.docs.len() - 1;
        self.fif.status = format!("{} hits in {} files", total_hits, files_with_hits);
        self.dialog = Dialog::None;
        self.focus_editor = true;
    }
}

// --------------------------------------------------------------------------- helpers

fn chrome_for_popup(dark: bool) -> (Color32, Color32, Color32, Color32) {
    if dark {
        (
            Color32::from_rgb(0x25, 0x25, 0x26),
            Color32::from_rgb(0x55, 0x55, 0x55),
            Color32::from_rgb(0x2A, 0x5A, 0x82),
            Color32::from_rgb(0xDC, 0xDC, 0xCC),
        )
    } else {
        (Color32::WHITE, Color32::from_rgb(0xA0, 0xA0, 0xA0), Color32::from_rgb(0xCC, 0xE8, 0xFF), Color32::BLACK)
    }
}

fn wildcard_match(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    fn rec(p: &[char], n: &[char]) -> bool {
        if p.is_empty() {
            return n.is_empty();
        }
        match p[0] {
            '*' => {
                if rec(&p[1..], n) {
                    return true;
                }
                if !n.is_empty() {
                    return rec(p, &n[1..]);
                }
                false
            }
            '?' => !n.is_empty() && rec(&p[1..], &n[1..]),
            c => !n.is_empty() && n[0].eq_ignore_ascii_case(&c) && rec(&p[1..], &n[1..]),
        }
    }
    rec(&p, &n)
}

fn collect_files(
    dir: &Path,
    filters: &[String],
    depth: usize,
    recursive: bool,
    hidden: bool,
    out: &mut Vec<PathBuf>,
    limit: usize,
) {
    if depth > 12 || out.len() >= limit {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        if out.len() >= limit {
            break;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let Ok(ft) = entry.file_type() else { continue };
        if !hidden && (name.starts_with('.') || (ft.is_dir() && false)) {
            continue;
        }
        if ft.is_dir() {
            if recursive && !(name.starts_with('.') && !hidden) && name != "target" && name != "node_modules" {
                collect_files(&path, filters, depth + 1, recursive, hidden, out, limit);
            }
        } else if ft.is_file() {
            if filters.is_empty() || filters.iter().any(|f| wildcard_match(f, &name)) {
                out.push(path);
            }
        }
    }
}

fn load_font(fonts: &mut FontDefinitions, key: &str, path: &str) -> bool {
    if let Ok(bytes) = std::fs::read(path) {
        fonts.font_data.insert(key.to_string(), FontData::from_owned(bytes));
        true
    } else {
        false
    }
}

pub fn install_fonts(ctx: &Context, dark: bool) {
    let mut fonts = FontDefinitions::default();
    let dir = "C:/Windows/Fonts/";
    if dark {
        load_font(&mut fonts, "ed", &format!("{}consola.ttf", dir));
        load_font(&mut fonts, "ed_b", &format!("{}consolab.ttf", dir));
        load_font(&mut fonts, "ed_i", &format!("{}consolai.ttf", dir));
        load_font(&mut fonts, "ed_bi", &format!("{}consolaz.ttf", dir));
    } else {
        load_font(&mut fonts, "ed", &format!("{}cour.ttf", dir));
        load_font(&mut fonts, "ed_b", &format!("{}courbd.ttf", dir));
        load_font(&mut fonts, "ed_i", &format!("{}couri.ttf", dir));
        load_font(&mut fonts, "ed_bi", &format!("{}courbi.ttf", dir));
    }
    load_font(&mut fonts, "ui", &format!("{}segoeui.ttf", dir));
    load_font(&mut fonts, "ui_b", &format!("{}segoeuib.ttf", dir));
    load_font(&mut fonts, "ui_i", &format!("{}segoeuii.ttf", dir));
    load_font(&mut fonts, "ui_sb", &format!("{}seguisb.ttf", dir));
    load_font(&mut fonts, "msyh", &format!("{}msyh.ttc", dir));
    load_font(&mut fonts, "msyhbd", &format!("{}msyhbd.ttc", dir));
    load_font(&mut fonts, "simsun", &format!("{}simsun.ttc", dir));

    let ed_fallback = vec!["ed".to_string(), "msyh".to_string(), "NotoEmoji-Regular".to_string(), "emoji-icon-font".to_string(), "Hack".to_string()];
    let ed_b_fallback = vec!["ed_b".to_string(), "msyhbd".to_string(), "ed".to_string(), "msyh".to_string(), "Hack".to_string()];
    let ed_i_fallback = vec!["ed_i".to_string(), "msyh".to_string(), "ed".to_string(), "Hack".to_string()];
    let ed_bi_fallback = vec!["ed_bi".to_string(), "msyhbd".to_string(), "ed_b".to_string(), "ed_i".to_string(), "Hack".to_string()];
    fonts.families.insert(FontFamily::Name("ed".into()), ed_fallback);
    fonts.families.insert(FontFamily::Name("ed_b".into()), ed_b_fallback);
    fonts.families.insert(FontFamily::Name("ed_i".into()), ed_i_fallback);
    fonts.families.insert(FontFamily::Name("ed_bi".into()), ed_bi_fallback);

    let ui_fallback = vec!["ui".to_string(), "msyh".to_string(), "NotoEmoji-Regular".to_string(), "emoji-icon-font".to_string(), "Ubuntu-Light".to_string()];
    let ui_b_fallback = vec!["ui_b".to_string(), "ui".to_string(), "msyhbd".to_string(), "msyh".to_string(), "Ubuntu-Light".to_string()];
    let ui_sb_fallback = vec!["ui_sb".to_string(), "ui_b".to_string(), "ui".to_string(), "msyh".to_string(), "Ubuntu-Light".to_string()];
    let ui_i_fallback = vec!["ui_i".to_string(), "ui".to_string(), "msyh".to_string(), "Ubuntu-Light".to_string()];
    fonts.families.insert(FontFamily::Name("ui".into()), ui_fallback.clone());
    fonts.families.insert(FontFamily::Name("ui_b".into()), ui_b_fallback);
    fonts.families.insert(FontFamily::Name("ui_sb".into()), ui_sb_fallback);
    fonts.families.insert(FontFamily::Name("ui_i".into()), ui_i_fallback);
    fonts.families.insert(FontFamily::Proportional, ui_fallback);
    fonts.families.insert(FontFamily::Monospace, vec!["ed".to_string(), "msyh".to_string(), "Hack".to_string()]);
    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &Context, dark: bool) {
    let mut visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let bg = if dark { Color32::from_rgb(0x2D, 0x2D, 0x2D) } else { Color32::from_rgb(0xF0, 0xF0, 0xF0) };
    let input_bg = if dark { Color32::from_rgb(0x1E, 0x1E, 0x1E) } else { Color32::WHITE };
    let fg = if dark { Color32::from_rgb(0xDC, 0xDC, 0xCC) } else { Color32::BLACK };
    visuals.panel_fill = bg;
    visuals.window_fill = if dark { Color32::from_rgb(0x25, 0x25, 0x26) } else { Color32::WHITE };
    visuals.window_stroke = Stroke::new(1.0, if dark { Color32::from_rgb(0x55, 0x55, 0x55) } else { Color32::from_rgb(0xA0, 0xA0, 0xA0) });
    visuals.window_rounding = 0.0.into();
    visuals.menu_rounding = 0.0.into();
    visuals.window_shadow = egui::Shadow { offset: vec2(2.0, 2.0), blur: 6.0, spread: 0.0, color: Color32::from_black_alpha(60) };
    visuals.popup_shadow = visuals.window_shadow;
    visuals.override_text_color = Some(fg);
    visuals.extreme_bg_color = input_bg;
    visuals.faint_bg_color = if dark { Color32::from_rgb(0x35, 0x35, 0x35) } else { Color32::from_rgb(0xF5, 0xF5, 0xF5) };
    visuals.code_bg_color = input_bg;
    visuals.selection.bg_fill = if dark { Color32::from_rgb(0x26, 0x4F, 0x78) } else { Color32::from_rgb(0xCC, 0xE8, 0xFF) };
    visuals.selection.stroke = Stroke::new(1.0, if dark { Color32::from_rgb(0x8F, 0xBF, 0xEA) } else { Color32::from_rgb(0x33, 0x99, 0xFF) });
    visuals.widgets.noninteractive.bg_fill = bg;
    visuals.widgets.noninteractive.weak_bg_fill = bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, if dark { Color32::from_rgb(0x44, 0x44, 0x44) } else { Color32::from_rgb(0xC8, 0xC8, 0xC8) });
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, fg);
    visuals.widgets.noninteractive.rounding = 0.0.into();
    visuals.widgets.inactive.bg_fill = if dark { Color32::from_rgb(0x3A, 0x3A, 0x3A) } else { Color32::from_rgb(0xE1, 0xE1, 0xE1) };
    visuals.widgets.inactive.weak_bg_fill = visuals.widgets.inactive.bg_fill;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, if dark { Color32::from_rgb(0x55, 0x55, 0x55) } else { Color32::from_rgb(0xAD, 0xAD, 0xAD) });
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, fg);
    visuals.widgets.inactive.rounding = 2.0.into();
    visuals.widgets.hovered.bg_fill = if dark { Color32::from_rgb(0x4A, 0x4A, 0x4A) } else { Color32::from_rgb(0xE5, 0xF1, 0xFB) };
    visuals.widgets.hovered.weak_bg_fill = visuals.widgets.hovered.bg_fill;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, if dark { Color32::from_rgb(0x88, 0x88, 0x88) } else { Color32::from_rgb(0x00, 0x78, 0xD7) });
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, fg);
    visuals.widgets.hovered.rounding = 2.0.into();
    visuals.widgets.active.bg_fill = if dark { Color32::from_rgb(0x55, 0x55, 0x55) } else { Color32::from_rgb(0xCC, 0xE4, 0xF7) };
    visuals.widgets.active.weak_bg_fill = visuals.widgets.active.bg_fill;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, if dark { Color32::from_rgb(0x99, 0x99, 0x99) } else { Color32::from_rgb(0x00, 0x78, 0xD7) });
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, fg);
    visuals.widgets.active.rounding = 2.0.into();
    visuals.widgets.open.bg_fill = if dark { Color32::from_rgb(0x45, 0x45, 0x45) } else { Color32::from_rgb(0xCC, 0xE8, 0xFF) };
    visuals.widgets.open.weak_bg_fill = visuals.widgets.open.bg_fill;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, if dark { Color32::from_rgb(0x88, 0x88, 0x88) } else { Color32::from_rgb(0x33, 0x99, 0xFF) });
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, fg);
    visuals.widgets.open.rounding = 2.0.into();
    // Apply the visuals to BOTH theme styles: at start-up egui's active theme may still be the
    // default (Dark) while eframe switches to the system theme a moment later, which used to
    // throw away everything configured here (menu margins, sizes, widget colours).
    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.animation_time = 0.0;
    style.spacing.item_spacing = vec2(5.0, 4.0);
    style.spacing.button_padding = vec2(7.0, 3.0);
    style.spacing.menu_margin = Margin::same(3.0);
    style.spacing.window_margin = Margin::same(4.0);
    style.spacing.interact_size = vec2(32.0, 22.0);
    style.spacing.combo_width = 120.0;
    // Let popup menus measure taller than egui's 400 px default so long menus (View, Language)
    // use the full window height with a scroll area instead of being cut off.
    style.spacing.default_area_size = vec2(900.0, 712.0);
    style.text_styles.insert(TextStyle::Body, FontId::new(12.5, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Button, FontId::new(12.5, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Small, FontId::new(11.0, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Heading, FontId::new(14.0, FontFamily::Name("ui_sb".into())));
    style.text_styles.insert(TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace));
    ctx.all_styles_mut(|s| *s = style.clone());
}

pub fn ui_font(px: f32) -> FontId {
    FontId::new(px, FontFamily::Name("ui".into()))
}
pub fn ui_bold(px: f32) -> FontId {
    FontId::new(px, FontFamily::Name("ui_b".into()))
}
pub fn ui_semibold(px: f32) -> FontId {
    FontId::new(px, FontFamily::Name("ui_sb".into()))
}

// --------------------------------------------------------------------------- eframe::App

impl eframe::App for NotepadX {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.frames += 1;
        let screenshot_mode = self.screenshot_path.is_some();
        // egui-winit reads the system clipboard on Ctrl+V and delivers it as Event::Paste; keep
        // the latest text so the toolbar/menu Paste command (and dialogs) can use it too.
        let pasted: Option<String> = ctx.input(|i| {
            i.events.iter().rev().find_map(|e| match e {
                Event::Paste(s) => Some(s.clone()),
                _ => None,
            })
        });
        if let Some(s) = pasted {
            self.remember_clipboard(&s);
        }
        if self.param_hint.is_some() && ctx.input(|i| !i.events.is_empty() || i.pointer.any_click()) {
            self.param_hint = None;
        }
        if screenshot_mode {
            ctx.request_repaint();
            let shots: Vec<Arc<egui::ColorImage>> = ctx.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        Event::Screenshot { image, .. } => Some(image.clone()),
                        _ => None,
                    })
                    .collect()
            });
            if let Some(img) = shots.last() {
                if !self.shot_saved {
                    if let Some(path) = self.screenshot_path.clone() {
                        if let Some(parent) = path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let [w, h] = img.size;
                        let mut bytes = Vec::with_capacity(w * h * 4);
                        for p in &img.pixels {
                            let a = p.to_array();
                            bytes.extend_from_slice(&a);
                        }
                        let _ = image::save_buffer(&path, &bytes, w as u32, h as u32, image::ColorType::Rgba8);
                        self.shot_saved = true;
                    }
                }
            }
            if !self.shot_requested && self.frames >= 24 {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot);
                self.shot_requested = true;
            }
            if self.frames >= 130 {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
        if self.theme_dirty {
            self.theme_dirty = false;
            self.apply_theme(ctx);
        }
        self.sync_cfg();

        // window title
        let title = match self.current() {
            Some(d) => format!("{} - {}", d.display_name(), APP_NAME),
            None => format!("new 1 - {}", APP_NAME),
        };
        if title != self.last_title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }

        // Insert toggles insert/overwrite mode while editing (no dialog open).
        if self.dialog == Dialog::None && ctx.input(|i| i.key_pressed(Key::Insert)) {
            self.cfg.overwrite = !self.cfg.overwrite;
        }

        // global shortcuts (only while no dialog is open)
        if self.dialog == Dialog::None {
            let acts = self.handle_shortcuts(ctx);
            for a in acts {
                self.process_action(a, ctx);
            }
        }

        let mut actions: Vec<Action> = Vec::new();
        let ch = chrome(self.dark);
        let menu_bg = ch.chrome_bg;

        egui::TopBottomPanel::top("np_menubar")
            .exact_height(25.0)
            .frame(Frame::none().fill(menu_bg).inner_margin(Margin { left: 4.0, right: 4.0, top: 1.0, bottom: 1.0 }))
            .show(ctx, |ui| {
                self.menu_bar(ui, &mut actions);
            });
        if !self.distraction_free {
            egui::TopBottomPanel::top("np_toolbar")
                .exact_height(33.0)
                .frame(Frame::none().fill(menu_bg).inner_margin(Margin { left: 4.0, right: 4.0, top: 2.0, bottom: 2.0 }))
                .show(ctx, |ui| {
                    self.toolbar(ui, &mut actions);
                });
            egui::TopBottomPanel::top("np_tabs")
                .exact_height(27.0)
                .frame(Frame::none().fill(ch.tab_strip_bg))
                .show(ctx, |ui| {
                    self.tabs(ui, &mut actions);
                });
            egui::TopBottomPanel::bottom("np_status")
                .exact_height(23.0)
                .frame(Frame::none().fill(ch.status_bg))
                .show(ctx, |ui| {
                    self.status_bar(ui);
                });
        }

        if self.panel.is_some() {
            let side_bg = if self.dark { Color32::from_rgb(0x25, 0x25, 0x26) } else { Color32::from_rgb(0xF7, 0xF7, 0xF7) };
            let side_border = if self.dark { Color32::from_rgb(0x44, 0x44, 0x44) } else { Color32::from_rgb(0xC8, 0xC8, 0xC8) };
            egui::SidePanel::right("np_side_panel")
                .exact_width(300.0)
                .resizable(false)
                .frame(Frame::none().fill(side_bg).stroke(Stroke::new(1.0_f32, side_border)).inner_margin(Margin::same(0.0)))
                .show(ctx, |ui| {
                    self.show_side_panel(ui, ctx);
                });
        }

        if !self.multi.is_empty()
            && self.completion.is_none()
            && self.dialog == Dialog::None
            && ctx.input(|i| (i.pointer.primary_pressed() || i.pointer.secondary_pressed()) && !(self.column_mode || i.modifiers.alt))
        {
            self.clear_multi();
        }
        let pal = palette(self.dark);
        let mut copied_now: Option<String> = None;
        let pane_focus_req = if self.focus_editor {
            Some(if self.focus_pane == 1 && self.view2_index().is_some() { "np_editor2" } else { "np_editor" })
        } else {
            None
        };
        egui::CentralPanel::default()
            .frame(Frame::none().fill(pal.bg))
            .show(ctx, |ui| {
                if let Some(tag) = pane_focus_req {
                    ui.memory_mut(|m| m.request_focus(Id::new(tag)));
                    self.focus_editor = false;
                }
                if self.view2_index().is_some() {
                    let avail = ui.available_size();
                    let half = ((avail.x - 5.0) * 0.5).max(120.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        ui.allocate_ui_with_layout(vec2(half, avail.y), Layout::top_down(Align::Min), |ui| {
                            ui.set_width(half);
                            ui.set_height(avail.y);
                            self.show_editor_pane(ui, 0, &pal, &mut copied_now);
                        });
                        let (dr, _) = ui.allocate_exact_size(vec2(5.0, avail.y), Sense::hover());
                        ui.painter().rect_filled(dr, 0.0, if self.dark { Color32::from_rgb(0x44, 0x44, 0x44) } else { Color32::from_rgb(0xC8, 0xC8, 0xC8) });
                        ui.allocate_ui_with_layout(vec2(half, avail.y), Layout::top_down(Align::Min), |ui| {
                            ui.set_width(half);
                            ui.set_height(avail.y);
                            self.show_editor_pane(ui, 1, &pal, &mut copied_now);
                        });
                    });
                    self.sync_scroll_panes();
                } else {
                    self.show_editor_pane(ui, 0, &pal, &mut copied_now);
                }
                self.window_rect = Some(ui.max_rect());
            });
        if let Some(s) = copied_now {
            self.remember_clipboard(&s);
        }
        self.handle_multi_keys(ctx);
        self.poll_monitoring(ctx);

        // process menu / toolbar / tab actions
        let acts = std::mem::take(&mut actions);
        for a in acts {
            self.process_action(a, ctx);
        }
        if self.dialog == Dialog::None && self.incremental.is_none() && self.screenshot_path.is_none() {
            // After a toolbar / menu / tab click, give the keyboard back to the editor.
            self.focus_editor = true;
        }
        self.show_completion_popup(ctx);
        self.show_incremental_bar(ctx);
        self.show_param_hint(ctx);
        let _ = self.show_dialogs(ctx);
        if self.config_dirty {
            self.save_config();
        }

        // transient toast near the bottom right
        if let Some((msg, since)) = self.toast.clone() {
            let now = ctx.input(|i| i.time);
            if since == 0.0 {
                self.toast = Some((msg.clone(), now));
            }
            let shown_since = self.toast.as_ref().map(|(_, t)| *t).unwrap_or(now);
            if now - shown_since > 2.4 {
                self.toast = None;
            } else {
                let area = egui::Area::new(Id::new("np_toast"))
                    .order(egui::Order::Foreground)
                    .anchor(Align2::RIGHT_BOTTOM, [-14.0, -30.0]);
                area.show(ctx, |ui| {
                    Frame::none()
                        .fill(if self.dark { Color32::from_rgb(0x3A, 0x3A, 0x3A) } else { Color32::from_rgb(0xFF, 0xFF, 0xE1) })
                        .stroke(Stroke::new(1.0, if self.dark { Color32::from_rgb(0x66, 0x66, 0x66) } else { Color32::from_rgb(0x80, 0x80, 0x80) }))
                        .inner_margin(Margin::symmetric(10.0, 5.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(msg).size(12.0));
                        });
                });
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
    }
}

#[cfg(test)]
mod mechanics_tests {
    use super::*;

    #[test]
    fn font_height_uses_windows_muldiv_rounding() {
        // FUN_14005b160: lfHeight = -MulDiv(pointSize, dpi, 72)
        assert_eq!(gdi_font_height_px(10, 96), 13); // 960 / 72 = 13.33 -> 13
        assert_eq!(gdi_font_height_px(11, 96), 15); // 1056 / 72 = 14.67 -> 15
        assert_eq!(gdi_font_height_px(10, 120), 17); // 1200 / 72 = 16.67 -> 17
        assert_eq!(BASE_PX, 13.0);
    }

    #[test]
    fn large_file_constants_match_decompiled_dialog_and_config() {
        // FUN_140191b40 and FUN_14015d4e0
        assert_eq!(DEFAULT_LARGE_MB, 200);
        assert_eq!(LARGE_FILE_DIALOG_MAX_MB, 0x7FE);
        assert_eq!(LARGE_FILE_MIN_MB, 1);
        assert_eq!(LARGE_FILE_MAX_MB, 0x1000);
        assert_eq!(DEFAULT_LARGE_MB << 20, 200 * 1024 * 1024);
    }
}

#[cfg(test)]
mod menu_tests {
    use super::*;
    use crate::menus::{MenuNode, TOP_MENUS};

    fn walk(nodes: &[MenuNode], items: &mut usize, seps: &mut usize, subs: &mut usize, langs: &mut usize) {
        for n in nodes {
            match n {
                MenuNode::Item { cmd, label, .. } => {
                    *items += 1;
                    assert_ne!(*cmd, 0, "command 0 must not appear as an item");
                    assert!(!label.is_empty(), "empty label for command {cmd}");
                    if (46002..=46093).contains(cmd) {
                        *langs += 1;
                    }
                }
                MenuNode::Sep => *seps += 1,
                MenuNode::Sub { label, items: sub_items, .. } => {
                    *subs += 1;
                    assert!(!label.is_empty(), "empty submenu label");
                    walk(sub_items, items, seps, subs, langs);
                }
            }
        }
    }

    #[test]
    fn menu_tree_matches_original_resource() {
        let names: Vec<&str> = TOP_MENUS.iter().map(|(l, _, _)| *l).collect();
        assert_eq!(
            names,
            vec!["File", "Edit", "Search", "View", "Encoding", "Language", "Settings", "Tools", "Macro", "Run", "Plugins", "Window", "?"]
        );
        let (mut items, mut seps, mut subs, mut langs) = (0, 0, 0, 0);
        for (_, nodes, _) in TOP_MENUS {
            walk(nodes, &mut items, &mut seps, &mut subs, &mut langs);
        }
        assert_eq!((items, seps, subs), (483, 46, 56), "menu tree size drifted from the RT_MENU 1500 sheet");
        assert_eq!(langs, 92, "flat Language menu should list 92 languages");
        // Spot-check names and shortcuts recovered from the original.
        let find_file = TOP_MENUS[0].1;
        match &find_file[0] {
            MenuNode::Item { cmd, label, shortcut } => {
                assert_eq!((*cmd, *label, *shortcut), (41001, "New", "Ctrl+N"));
            }
            _ => panic!("first File item must be New"),
        }
        let search = TOP_MENUS[2].1;
        match &search[0] {
            MenuNode::Item { cmd, label, shortcut } => {
                assert_eq!((*cmd, *label, *shortcut), (43001, "Find...", "Ctrl+F"));
            }
            _ => panic!("first Search item must be Find..."),
        }
    }

    #[test]
    fn supported_language_commands_map_to_languages() {
        use crate::chrome::lang_for_cmd;
        assert_eq!(lang_for_cmd(46016), Some(Lang::Normal));
        assert_eq!(lang_for_cmd(46003), Some(Lang::Cpp));
        assert_eq!(lang_for_cmd(46080), Some(Lang::Rust));
        assert_eq!(lang_for_cmd(46093), None); // ErrorList is not a NotepadX language
    }
}


#[cfg(test)]
mod phase3_tests {
    use super::*;

    fn app_with(text: &str) -> NotepadX {
        let ctx = Context::default();
        let mut app = NotepadX::new_for_test(&ctx);
        let d = &mut app.docs[0];
        d.text = text.to_string();
        d.lines = build_lines(&d.text);
        d.caret = 0;
        d.anchor = 0;
        app
    }

    #[test]
    fn column_mode_typing_pads_short_lines_and_stays_aligned() {
        let mut app = app_with("abcdef\nab\nabcdef\n");
        // two-step column selection from line 0 col 3 to line 2 col 6
        app.docs[0].caret = 3;
        app.docs[0].anchor = 3;
        app.column_begin_end();
        assert!(app.column_anchor.is_some());
        let l2 = app.docs[0].line_start(2);
        app.docs[0].caret = l2 + 6;
        app.column_begin_end();
        assert_eq!(app.column_block, Some((0, 2, 3, 6)));
        assert_eq!(app.multi.len(), 2);
        // typing replaces the selected columns on every line and pads the short line with spaces
        app.apply_multi_edit(MultiEdit::Insert("X".to_string()));
        assert_eq!(app.docs[0].text, "abcX\nab X\nabcX\n");
        // all three carets sit at the same visual column after the inserted text
        let (a0, b0) = app.docs[0].sel_range().unwrap_or((app.docs[0].caret, app.docs[0].caret));
        assert_eq!((a0, b0), (4, 4));
        let cols: Vec<usize> = app.multi.iter().map(|&(p, _)| p - app.docs[0].line_start(app.docs[0].line_of(p))).collect();
        assert_eq!(cols, vec![4, 4]);
        // typing a second character continues at all three carets
        app.apply_multi_edit(MultiEdit::Insert("Y".to_string()));
        assert_eq!(app.docs[0].text, "abcXY\nab XY\nabcXY\n");
    }

    #[test]
    fn column_editor_inserts_text_and_numbers_with_alignment() {
        let mut app = app_with("aa\nbb\ncc\n");
        app.docs[0].caret = 2; // end of line 0
        app.docs[0].anchor = 0;
        // rectangle starting at column 3 on lines 0..=2 (every line is shorter than the column)
        app.column_block = Some((0, 2, 3, 3));
        app.col_text = "n".to_string();
        app.col_number = true;
        app.col_start = 1;
        app.col_inc = 1;
        app.col_leading = 2;
        app.col_format = 0;
        app.apply_column_editor();
        // lines shorter than column 3 are padded with spaces so the inserted text aligns
        assert_eq!(app.docs[0].text, "aa n01\nbb n02\ncc n03\n");
        assert!(app.column_block.is_none() && app.multi.is_empty());
    }

    #[test]
    fn multi_select_all_then_typing_replaces_every_occurrence() {
        let mut app = app_with("foo bar foo baz foo");
        app.docs[0].caret = 3;
        app.docs[0].anchor = 0; // "foo" selected
        app.multi_select(false, true, false);
        assert_eq!(app.multi.len(), 2, "three occurrences -> primary + 2 extra ranges");
        app.apply_multi_edit(MultiEdit::Insert("qux".to_string()));
        assert_eq!(app.docs[0].text, "qux bar qux baz qux");
        assert_eq!(app.multi.len(), 2);
        app.clear_multi();
        assert!(app.multi.is_empty());
    }

    #[test]
    fn multi_undo_removes_latest_selection() {
        let mut app = app_with("a a a a");
        app.docs[0].caret = 1;
        app.docs[0].anchor = 0;
        app.multi_select(false, true, false);
        assert_eq!(app.multi.len(), 3);
        app.multi_undo();
        assert_eq!(app.multi.len(), 2);
    }

    #[test]
    fn move_to_other_view_keeps_two_different_panes() {
        let mut app = app_with("one");
        app.new_untitled_inner();
        let id_active = app.docs[app.active].id;
        app.move_clone_view(0);
        assert_eq!(app.view2_doc, Some(id_active));
        let i2 = app.view2_index().unwrap();
        assert_ne!(i2, app.active, "primary pane must show a different document than the moved one");
    }

    #[test]
    fn clone_to_other_view_creates_a_copy_in_the_second_pane() {
        let mut app = app_with("clone me");
        let primary = app.docs[app.active].id;
        app.move_clone_view(1);
        let i2 = app.view2_index().unwrap();
        assert_ne!(app.docs[i2].id, primary);
        assert_eq!(app.docs[i2].text, "clone me");
        assert_eq!(app.docs[app.active].text, "clone me");
    }
}
