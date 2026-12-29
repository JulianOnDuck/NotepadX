// Docked side panels: Folder as Workspace, Document List, Document Map, Character Panel,
// Clipboard History, Function List and Search Results, plus the incremental-search bar.
use crate::app::{ui_font, NotepadX, PanelKind};
use crate::doc::Document;
use crate::lang::Lang;
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, Context, Frame, Id, Key, Layout, Margin, Rect, RichText, Sense, Stroke, Ui,
};
use std::path::{Path, PathBuf};

pub struct FuncItem {
    pub name: String,
    pub line: u32,
    pub depth: u8,
}

const CTRL_KEYWORDS: &[&str] = &[
    "if", "for", "while", "switch", "return", "else", "catch", "sizeof", "foreach", "using", "lock", "fixed", "checked", "when", "match", "new",
    "delete", "throw", "case", "do", "try", "elif", "with", "assert", "print", "and", "or", "not", "in", "is", "as", "typeof", "await", "yield",
    "unsafe", "defer", "go", "select", "range", "loop", "unless", "until", "rescue", "ensure", "begin", "end",
];

fn ident_before(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut i = 0usize;
    let mut best: Option<(usize, usize)> = None;
    while i < b.len() {
        if b[i] == b'(' {
            let mut j = i;
            while j > 0 && (b[j - 1].is_ascii_alphanumeric() || b[j - 1] == b'_' || b[j - 1] == b'!' || b[j - 1] == b'?') {
                j -= 1;
            }
            if j < i && (b[j].is_ascii_alphabetic() || b[j] == b'_') {
                best = Some((j, i));
            }
            break;
        }
        i += 1;
    }
    let (s0, e0) = best?;
    let name = s[s0..e0].trim_end_matches(|c| c == '!' || c == '?').to_string();
    if name.len() < 2 || CTRL_KEYWORDS.contains(&name.as_str()) {
        return None;
    }
    Some(name)
}

/// Heuristic function / class outline for the Function List panel (C-like, Rust, Python, Go,
/// JavaScript, Java, C#, PHP, Ruby, PowerShell, D, GDScript ...).
pub fn function_list(doc: &Document) -> Vec<FuncItem> {
    let mut out: Vec<FuncItem> = Vec::new();
    let lang = doc.lang;
    if doc.large || doc.line_count() > 200_000 {
        return out;
    }
    let python_like = matches!(lang, Lang::Python | Lang::CoffeeScript | Lang::GDScript | Lang::Yaml | Lang::TOML);
    let hash_defs = matches!(lang, Lang::Ruby | Lang::Perl | Lang::Bash | Lang::PowerShell | Lang::Php);
    let mut brace_depth: i32 = 0;
    for l in 0..doc.line_count() {
        let raw = doc.line_text(l);
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#') && !python_like && !hash_defs {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        let mut found: Option<(String, u8)> = None;
        if python_like {
            for kw in ["def ", "class ", "async def ", "func ", "static func "] {
                if let Some(rest) = trimmed.strip_prefix(kw) {
                    let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if !name.is_empty() {
                        found = Some((name, (indent / 4).min(4) as u8));
                    }
                }
            }
        } else if hash_defs {
            for kw in ["def ", "defp ", "defmodule ", "class ", "module ", "function ", "sub ", "proc ", "func ", "filter "] {
                let lower = trimmed.to_ascii_lowercase();
                if lower.starts_with(kw) || (kw == "function " && lower.starts_with("function ")) || (kw.starts_with("def ") && lower.starts_with("def ")) {
                    let rest = trimmed[kw.len()..].trim_start();
                    let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':' || *c == '!' || *c == '?').collect();
                    if !name.is_empty() {
                        found = Some((name, (brace_depth.max(0) as u8).min(4)));
                    }
                    break;
                }
            }
        } else {
            // class-like declarations
            for kw in ["class ", "struct ", "enum ", "trait ", "interface ", "namespace ", "union ", "protocol ", "record "] {
                let with_pub = trimmed
                    .strip_prefix("pub ")
                    .or_else(|| trimmed.strip_prefix("pub(crate) "))
                    .or_else(|| trimmed.strip_prefix("export "))
                    .or_else(|| trimmed.strip_prefix("public "))
                    .or_else(|| trimmed.strip_prefix("abstract "))
                    .or_else(|| trimmed.strip_prefix("sealed "))
                    .unwrap_or(trimmed)
                    .trim_start();
                let _ = with_pub;
                if let Some(pos) = trimmed.find(kw) {
                    if pos == 0 || trimmed[..pos].trim().split_whitespace().all(|w| matches!(w, "pub" | "export" | "public" | "private" | "protected" | "internal" | "abstract" | "final" | "sealed" | "static" | "data" | "open" | "unsafe")) {
                        let rest = &trimmed[pos + kw.len()..];
                        let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                        if name.len() >= 2 {
                            found = Some((name, (brace_depth.max(0) as u8).min(4)));
                        }
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            if found.is_none() {
                let first_word: String = trimmed.chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '=' || *c == '!').collect();
                let ctrl = CTRL_KEYWORDS.contains(&first_word.as_str())
                    || matches!(first_word.as_str(), "else" | "try" | "catch" | "finally" | "match" | "loop" | "elseif" | "foreach" | "constructor");
                if lang == Lang::Rust {
                    // Rust only: a function is a line containing the "fn " keyword.
                    if let Some(pos) = trimmed.find("fn ") {
                        let rest = trimmed[pos + 3..].trim_start();
                        if let Some(name) = ident_before(rest) {
                            found = Some((name, (brace_depth.max(0) as u8).min(4)));
                        }
                    }
                } else if !ctrl {
                    let looks_like_def = trimmed.ends_with('{')
                        || trimmed.starts_with("func ")
                        || trimmed.starts_with("def ")
                        || trimmed.starts_with("defp ");
                    if looks_like_def {
                        if let Some(name) = ident_before(trimmed) {
                            let before_paren = trimmed.split('(').next().unwrap_or("");
                            if !before_paren.contains('=') && !before_paren.trim_end().ends_with('.') && !before_paren.trim_end().ends_with("::") {
                                found = Some((name, (brace_depth.max(0) as u8).min(4)));
                            }
                        }
                    }
                }
            }
        }
        if let Some((name, depth)) = found {
            out.push(FuncItem { name, line: l as u32 + 1, depth });
            if out.len() >= 5000 {
                break;
            }
        }
        if !python_like {
            let opens = raw.bytes().filter(|&b| b == b'{').count() as i32;
            let closes = raw.bytes().filter(|&b| b == b'}').count() as i32;
            brace_depth = (brace_depth + opens - closes).max(0);
        }
    }
    out
}

fn elide(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        text.chars().take(max_chars.saturating_sub(3)).collect::<String>() + "..."
    }
}

fn panel_row(ui: &mut Ui, text: &str, right: &str, active: bool, fg: Color32, dim: Color32, hover: Color32, height: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    ui.painter().rect_filled(rect, 0.0, if active { hover } else if resp.hovered() { hover } else { Color32::TRANSPARENT });
    let font = ui_font(12.0);
    let tw = if right.is_empty() { rect.width() - 12.0 } else { rect.width() - 64.0 };
    let maxc = ((tw / 7.0).max(6.0)) as usize;
    ui.painter().text(pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, elide(text, maxc), font.clone(), fg);
    if !right.is_empty() {
        ui.painter().text(pos2(rect.right() - 6.0, rect.center().y), Align2::RIGHT_CENTER, right, ui_font(11.0), dim);
    }
    resp.clicked()
}

impl NotepadX {
    pub(crate) fn insert_char_at_caret(&mut self, s: &str) {
        let mut ok = false;
        if let Some(doc) = self.current_mut() {
            if !doc.read_only {
                doc.insert_text(s);
                ok = true;
            }
        }
        if ok {
            self.editor.reveal();
        }
    }

    pub(crate) fn show_side_panel(&mut self, ui: &mut Ui, ctx: &Context) {
        let Some(kind) = self.panel else { return };
        let dark = self.dark;
        let fg = if dark { Color32::from_rgb(0xDC, 0xDC, 0xCC) } else { Color32::BLACK };
        let dim = if dark { Color32::from_rgb(0x90, 0x90, 0x90) } else { Color32::from_rgb(0x6A, 0x6A, 0x6A) };
        let hover = if dark { Color32::from_rgb(0x3A, 0x3A, 0x3A) } else { Color32::from_rgb(0xE5, 0xF1, 0xFB) };
        let sep = if dark { Color32::from_rgb(0x44, 0x44, 0x44) } else { Color32::from_rgb(0xD0, 0xD0, 0xD0) };
        let title = match kind {
            PanelKind::FolderWorkspace => "Folder as Workspace",
            PanelKind::DocList => "Document List",
            PanelKind::DocMap => "Document Map",
            PanelKind::CharPanel => "Character Panel",
            PanelKind::ClipHistory => "Clipboard History",
            PanelKind::FuncList => "Function List",
            PanelKind::SearchResults => "Search Results",
        };
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::hover());
        ui.painter().text(pos2(hr.left() + 10.0, hr.center().y), Align2::LEFT_CENTER, title, ui_font(12.5), fg);
        let xr = Rect::from_min_max(pos2(hr.right() - 26.0, hr.top() + 2.0), pos2(hr.right() - 4.0, hr.bottom() - 2.0));
        let xresp = ui.interact(xr, ui.id().with("np_panel_close"), Sense::click());
        ui.painter().text(xr.center(), Align2::CENTER_CENTER, "×", ui_font(15.0), if xresp.hovered() { fg } else { dim });
        if xresp.clicked() {
            self.panel = None;
            return;
        }
        ui.painter().line_segment([pos2(hr.left(), hr.bottom() - 0.5), pos2(hr.right(), hr.bottom() - 0.5)], Stroke::new(1.0_f32, sep));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - 12.0).max(80.0));
                match kind {
                    PanelKind::FolderWorkspace => self.panel_workspace(ui, fg, dim, hover),
                    PanelKind::DocList => self.panel_doc_list(ui, fg, dim, hover),
                    PanelKind::DocMap => self.panel_doc_map(ui, dark, fg, dim),
                    PanelKind::CharPanel => self.panel_char_panel(ui, fg, dim, dark),
                    PanelKind::ClipHistory => self.panel_clip_history(ui, fg, dim, hover),
                    PanelKind::FuncList => self.panel_func_list(ui, fg, dim, hover),
                    PanelKind::SearchResults => self.panel_search_results(ui, fg, dim, hover),
                }
            });
        });
        let _ = ctx;
    }

    fn panel_workspace(&mut self, ui: &mut Ui, fg: Color32, dim: Color32, hover: Color32) {
        let Some(root) = self.workspace_dir.clone() else {
            ui.label(RichText::new("No folder is open as a workspace.").font(ui_font(12.0)).color(dim));
            ui.add_space(8.0);
            if ui.add(egui::Button::new(RichText::new("Open Folder...").font(ui_font(12.0)))).clicked() {
                self.begin_open_workspace();
            }
            return;
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(elide(&root.display().to_string(), 36)).font(ui_font(11.0)).color(dim));
        });
        ui.add_space(2.0);
        egui::ScrollArea::both().id_salt("np_ws_tree").auto_shrink([false, false]).show(ui, |ui| {
            self.workspace_rows(ui, &root, 0, fg, dim, hover);
        });
    }

    fn workspace_rows(&mut self, ui: &mut Ui, dir: &Path, depth: usize, fg: Color32, dim: Color32, hover: Color32) {
        if depth > 8 {
            return;
        }
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut entries: Vec<(String, PathBuf, bool)> = Vec::new();
        for e in rd.flatten().take(2000) {
            let name = e.file_name().to_string_lossy().into_owned();
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            entries.push((name, e.path(), is_dir));
        }
        entries.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
        for (name, path, is_dir) in entries {
            let expanded = self.workspace_expanded.contains(&path);
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(rect, 0.0, hover);
            }
            let x0 = rect.left() + 2.0 + depth as f32 * 12.0;
            let p = ui.painter();
            if is_dir {
                p.text(pos2(x0, rect.center().y), Align2::LEFT_CENTER, if expanded { "▾" } else { "▸" }, ui_font(11.0), dim);
            }
            let color = if is_dir { fg } else { dim };
            let maxc = (((rect.right() - x0 - 20.0) / 7.0).max(6.0)) as usize;
            p.text(pos2(x0 + 13.0, rect.center().y), Align2::LEFT_CENTER, elide(&name, maxc), ui_font(12.0), color);
            if resp.clicked() {
                if is_dir {
                    if expanded {
                        self.workspace_expanded.remove(&path);
                    } else {
                        self.workspace_expanded.insert(path.clone());
                    }
                } else {
                    match self.open_path_inner(&path) {
                        Ok(i) => {
                            self.active = i;
                            self.focus_editor = true;
                        }
                        Err(e) => self.show_message("Open failed", e),
                    }
                }
            }
            if is_dir && expanded {
                self.workspace_rows(ui, &path, depth + 1, fg, dim, hover);
            }
        }
    }

    fn panel_doc_list(&mut self, ui: &mut Ui, fg: Color32, dim: Color32, hover: Color32) {
        let rows: Vec<(String, String)> = self.docs.iter().map(|d| (d.display_name(), d.full_path())).collect();
        let active = self.active;
        let mut pick: Option<usize> = None;
        egui::ScrollArea::vertical().id_salt("np_doc_list").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
            for (i, (name, path)) in rows.iter().enumerate() {
                if panel_row(ui, name, "", i == active, fg, dim, hover, 22.0) {
                    pick = Some(i);
                }
                let _ = path;
            }
        });
        if let Some(i) = pick {
            if i < self.docs.len() {
                self.active = i;
                self.focus_editor = true;
            }
        }
    }

    fn panel_doc_map(&mut self, ui: &mut Ui, dark: bool, fg: Color32, dim: Color32) {
        let Some(doc) = self.current() else { return };
        let n = doc.line_count();
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), (ui.available_height() - 4.0).max(80.0)), Sense::click());
        let bg = if dark { Color32::from_rgb(0x1E, 0x1E, 0x1E) } else { Color32::WHITE };
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 0.0, bg);
        p.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, dim));
        let line_h = 20.0_f32;
        let total_px = (n as f32 * line_h).max(1.0);
        let scroll_y = doc.scroll_y;
        let view_h = 420.0_f32;
        let map_h = rect.height() - 6.0;
        let max_lines = 2600usize;
        let step = (n / max_lines).max(1);
        let bar = if dark { Color32::from_rgb(0x8A, 0x8A, 0x8A) } else { Color32::from_rgb(0x9A, 0x9A, 0x9A) };
        let maxw = rect.width() - 14.0;
        let mut l = 0usize;
        while l < n {
            let raw = doc.line_text(l);
            let len = raw.trim_end().chars().count().min(100);
            if len > 0 {
                let y = rect.top() + 3.0 + (l as f32 / n as f32) * map_h;
                let w = (len as f32 / 100.0) * maxw;
                p.rect_filled(Rect::from_min_size(pos2(rect.left() + 6.0, y), vec2(w.max(2.0), 1.5)), 0.0, bar);
            }
            l += step;
        }
        // viewport indicator
        let y0 = rect.top() + 3.0 + (scroll_y / total_px) * map_h;
        let hh = ((view_h / total_px) * map_h).clamp(8.0, map_h);
        let vr = Rect::from_min_size(pos2(rect.left() + 2.0, y0.min(rect.bottom() - 4.0 - hh)), vec2(rect.width() - 4.0, hh));
        p.rect_stroke(vr, 2.0, Stroke::new(1.0_f32, if dark { Color32::from_rgb(0x6C, 0xA8, 0xDC) } else { Color32::from_rgb(0x2F, 0x6F, 0xC0) }));
        if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let ratio = ((pos.y - rect.top() - 3.0) / map_h).clamp(0.0, 1.0);
                let target = (ratio * total_px - view_h * 0.5).max(0.0);
                let _ = fg;
                if let Some(d) = self.current_mut() {
                    d.scroll_y = target;
                }
                self.editor.reveal();
            }
        }
    }

    fn panel_char_panel(&mut self, ui: &mut Ui, fg: Color32, dim: Color32, dark: bool) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Code:").font(ui_font(12.0)).color(fg));
            ui.add(egui::TextEdit::singleline(&mut self.char_code_input).desired_width(84.0).hint_text("U+00E9").font(ui_font(12.5)));
            if ui.add(egui::Button::new(RichText::new("Insert").font(ui_font(12.0)))).clicked() {
                let raw = self.char_code_input.trim().trim_start_matches("U+").trim_start_matches("u+").trim_start_matches("0x").trim_start_matches("0X");
                let code = u32::from_str_radix(raw, 16).ok().or_else(|| raw.parse::<u32>().ok());
                if let Some(ch) = code.and_then(char::from_u32) {
                    let s = ch.to_string();
                    self.insert_char_at_caret(&s);
                } else {
                    self.set_toast("Invalid character code");
                }
            }
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Latin-1 characters (click to insert):").font(ui_font(11.0)).color(dim));
        ui.add_space(2.0);
        let _ = (fg, dark);
        egui::ScrollArea::vertical().id_salt("np_char_panel").auto_shrink([false, false]).show(ui, |ui| {
            let mut inserted: Option<char> = None;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
                for code in 0x20u32..0x100 {
                    if code == 0x7F {
                        continue;
                    }
                    if let Some(ch) = char::from_u32(code) {
                        let text = if ch == ' ' { "␣".to_string() } else { ch.to_string() };
                        if ui.add(egui::Button::new(RichText::new(text).font(ui_font(13.0))).min_size(vec2(24.0, 22.0))).on_hover_text(format!("U+{:04X}", code)).clicked() {
                            inserted = Some(ch);
                        }
                    }
                }
            });
            if let Some(ch) = inserted {
                let s = ch.to_string();
                self.insert_char_at_caret(&s);
            }
        });
    }

    fn panel_clip_history(&mut self, ui: &mut Ui, fg: Color32, dim: Color32, hover: Color32) {
        if self.clipboard_history.is_empty() {
            ui.label(RichText::new("Clipboard entries you copy or paste in NotepadX will appear here.").font(ui_font(12.0)).color(dim));
            return;
        }
        let items = self.clipboard_history.clone();
        let mut insert: Option<String> = None;
        egui::ScrollArea::vertical().id_salt("np_clip_history").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            for it in &items {
                let one_line = it.replace("\r\n", " ").replace('\n', " ").replace('\r', " ");
                if panel_row(ui, &one_line, "", false, fg, dim, hover, 22.0) {
                    insert = Some(it.clone());
                }
            }
        });
        if let Some(t) = insert {
            let norm = t.replace("\r\n", "\n").replace('\r', "\n");
            self.insert_char_at_caret(&norm);
        }
    }

    fn panel_func_list(&mut self, ui: &mut Ui, fg: Color32, dim: Color32, hover: Color32) {
        let items = match self.current() {
            Some(d) => function_list(d),
            None => Vec::new(),
        };
        if items.is_empty() {
            ui.label(RichText::new("No functions were detected in the current document.").font(ui_font(12.0)).color(dim));
            return;
        }
        let mut pick: Option<u32> = None;
        egui::ScrollArea::vertical().id_salt("np_func_list").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
            for it in &items {
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 21.0), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(rect, 0.0, hover);
                }
                let x = rect.left() + 6.0 + it.depth as f32 * 12.0;
                let right = format!("{}", it.line);
                let maxc = (((rect.width() - x + rect.left() - 46.0) / 7.0).max(6.0)) as usize;
                ui.painter().text(pos2(x, rect.center().y), Align2::LEFT_CENTER, elide(&it.name, maxc), ui_font(12.0), fg);
                ui.painter().text(pos2(rect.right() - 6.0, rect.center().y), Align2::RIGHT_CENTER, right, ui_font(11.0), dim);
                if resp.clicked() {
                    pick = Some(it.line);
                }
            }
        });
        if let Some(line) = pick {
            if let Some(doc) = self.current_mut() {
                let l = (line as usize).saturating_sub(1).min(doc.line_count().saturating_sub(1));
                let pos = doc.line_start(l);
                doc.caret = pos;
                doc.anchor = pos;
            }
            self.focus_editor = true;
            self.editor.reveal();
        }
    }

    fn panel_search_results(&mut self, ui: &mut Ui, fg: Color32, dim: Color32, hover: Color32) {
        if self.search_hits.is_empty() {
            ui.label(
                RichText::new("No search results yet. Run Find, Find All in Current Document or Find in Files; F4 / Shift+F4 step through the hits.")
                    .font(ui_font(12.0))
                    .color(dim),
            );
            return;
        }
        let hits = self.search_hits.clone();
        let cur = self.search_hit_cur;
        let mut pick: Option<usize> = None;
        egui::ScrollArea::vertical().id_salt("np_search_results").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
            for (i, h) in hits.iter().enumerate() {
                let loc = if h.in_file {
                    let name = h.path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    format!("{}:{}", name, h.line)
                } else {
                    format!("Ln {}", h.line)
                };
                let text = format!("{}  {}", loc, h.text);
                if panel_row(ui, &text, "", i == cur, fg, dim, hover, 22.0) {
                    pick = Some(i);
                }
            }
        });
        if let Some(i) = pick {
            self.jump_to_hit(i);
        }
    }

    pub(crate) fn show_incremental_bar(&mut self, ctx: &Context) {
        if self.incremental.is_none() {
            return;
        }
        let Some(mut inc) = self.incremental.take() else { return };
        let dark = self.dark;
        let bg = if dark { Color32::from_rgb(0x2D, 0x2D, 0x2D) } else { Color32::from_rgb(0xFF, 0xFF, 0xE1) };
        let fg = if dark { Color32::from_rgb(0xDC, 0xDC, 0xCC) } else { Color32::BLACK };
        let dim = if dark { Color32::from_rgb(0x99, 0x99, 0x99) } else { Color32::from_rgb(0x70, 0x70, 0x70) };
        let border = if dark { Color32::from_rgb(0x66, 0x66, 0x66) } else { Color32::from_rgb(0x80, 0x80, 0x80) };
        let mut changed = false;
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
        let mut next = ctx.input(|i| i.key_pressed(Key::Enter));
        egui::Area::new(Id::new("np_incremental_bar"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_TOP, [0.0, 34.0])
            .show(ctx, |ui| {
                Frame::none().fill(bg).stroke(Stroke::new(1.0_f32, border)).inner_margin(Margin::symmetric(10.0, 6.0)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(RichText::new("Incremental search:").font(ui_font(12.0)).color(fg));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut inc.query)
                                .desired_width(220.0)
                                .font(ui_font(13.0))
                                .text_color(fg)
                                .hint_text(RichText::new("type to search from the caret").color(dim)),
                        );
                        if inc.focus {
                            r.request_focus();
                            inc.focus = false;
                        }
                        changed = r.changed();
                        ui.label(RichText::new("Enter: next   Esc: close").font(ui_font(10.5)).color(dim));
                    });
                });
            });
        if close {
            if let Some(doc) = self.current_mut() {
                let o = inc.origin.min(doc.text.len());
                doc.caret = o;
                doc.anchor = o;
            }
            self.focus_editor = true;
            return;
        }
        self.incremental = Some(inc);
        if changed {
            self.incremental_update();
        }
        if next {
            self.incremental_step();
        }
        let _ = Layout::top_down(Align::Min);
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Document, Encoding, Eol};

    fn doc(name: &str, text: &str, lang: Lang) -> Document {
        let mut d = Document::from_text(1, name, text, lang);
        d.lines = crate::doc::build_lines(&d.text);
        d
    }

    #[test]
    fn function_list_finds_rust_functions_and_types() {
        let text = "struct Record {\n    name: String,\n}\n\nfn average(values: &[f64]) -> f64 {\n    let total = values.len() as f64;\n    total\n}\n\npub fn main() {\n    println!(\"hi\");\n}\n";
        let d = doc("s.rs", text, Lang::Rust);
        let names: Vec<String> = function_list(&d).into_iter().map(|f| f.name).collect();
        assert!(names.contains(&"Record".to_string()), "{:?}", names);
        assert!(names.contains(&"average".to_string()), "{:?}", names);
        assert!(names.contains(&"main".to_string()), "{:?}", names);
        assert!(!names.iter().any(|n| n == "println" || n == "if"), "{:?}", names);
    }

    #[test]
    fn function_list_finds_python_defs_with_depth() {
        let text = "class Greeter:\n    def hello(self):\n        print('hi')\n\ndef top_level():\n    return 1\n";
        let d = doc("a.py", text, Lang::Python);
        let items = function_list(&d);
        let names: Vec<(String, u32)> = items.iter().map(|f| (f.name.clone(), f.line)).collect();
        assert!(names.contains(&("Greeter".to_string(), 1)), "{:?}", names);
        assert!(names.contains(&("hello".to_string(), 2)), "{:?}", names);
        assert!(names.contains(&("top_level".to_string(), 5)), "{:?}", names);
        assert!(items.iter().find(|f| f.name == "hello").unwrap().depth >= 1);
    }

    #[test]
    fn function_list_ignores_plain_calls_in_c() {
        let text = "int add(int a, int b) {\n    return a + b;\n}\n\nint main(void) {\n    int x = add(1, 2);\n    return x;\n}\n";
        let d = doc("m.c", text, Lang::C);
        let names: Vec<String> = function_list(&d).into_iter().map(|f| f.name).collect();
        assert!(names.contains(&"add".to_string()));
        assert!(names.contains(&"main".to_string()));
        assert_eq!(names.iter().filter(|n| *n == "add").count(), 1, "{:?}", names);
    }

    #[test]
    fn sample_document_still_formats_encoding_types() {
        let d = doc("x.txt", "a\nb", Lang::Normal);
        assert_eq!(d.encoding, Encoding::Utf8);
        assert_eq!(d.eol, Eol::Lf);
    }
}