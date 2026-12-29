// The virtualised code editor widget: only the visible lines are laid out and painted, which is
// what makes very large files open and scroll quickly.
use crate::doc::Document;
use crate::lang::{tokenize, Lang, Palette, Tok};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CursorIcon, Event, EventFilter, FontFamily, FontId, Key, Modifiers, Pos2, Rect, Sense,
    Stroke, Ui, Vec2,
};
use eframe::egui::{Galley, TextFormat};
use eframe::egui::text::{CCursor, LayoutJob};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontKind {
    Regular,
    Bold,
    Italic,
    BoldItalic,
}

pub fn font_family(kind: FontKind) -> FontFamily {
    match kind {
        FontKind::Regular => FontFamily::Name("ed".into()),
        FontKind::Bold => FontFamily::Name("ed_b".into()),
        FontKind::Italic => FontFamily::Name("ed_i".into()),
        FontKind::BoldItalic => FontFamily::Name("ed_bi".into()),
    }
}

pub fn font_id(px: f32, kind: FontKind) -> FontId {
    FontId::new(px, font_family(kind))
}

#[derive(Clone)]
pub struct EditorCfg {
    pub font_px: f32,
    pub wrap: bool,
    pub show_ws: bool,
    pub show_eol: bool,
    pub indent_guide: bool,
    pub tab_size: usize,
    pub use_spaces: bool,
    pub auto_indent: bool,
    pub highlight: bool,
    pub dark: bool,
    pub overwrite: bool,
    pub read_only: bool,
    pub large_restrict: bool,
    /// `largeFileRestriction/deactivateWordWrap` in the original config
    /// (FUN_14015d4e0, offset +0xbf1): default true unless the setting is `no`.
    pub large_deactivate_word_wrap: bool,
    /// True while the completion popup or a multi-cursor edit is active: the editor stops
    /// consuming keys so they can be handled at the application level.
    pub completion_open: bool,
    /// Additional multi-selection ranges (byte ranges) drawn in the selection colour.
    pub extra_sel: Vec<(usize, usize)>,
    /// Column mode: mouse drags select a rectangle instead of a linear range (Alt+drag always does).
    pub column_mode: bool,
}

impl Default for EditorCfg {
    fn default() -> Self {
        EditorCfg {
            font_px: 13.3333,
            wrap: false,
            show_ws: false,
            show_eol: false,
            indent_guide: false,
            tab_size: 4,
            use_spaces: false,
            auto_indent: true,
            highlight: true,
            dark: false,
            overwrite: false,
            read_only: false,
            large_restrict: true,
            large_deactivate_word_wrap: true,
            completion_open: false,
            extra_sel: Vec::new(),
            column_mode: false,
        }
    }
}

#[derive(Default)]
pub struct EditorResult {
    pub changed: bool,
    pub zoom_delta: i32,
    pub copy_to_clipboard: Option<String>,
    /// Set while a column-mode drag is in progress: (first line, last line, start column, end column,
    /// extra per-line ranges for lines after the first).
    pub column_sel: Option<(usize, usize, usize, usize, Vec<(usize, usize)>)>,
}

struct CachedLine {
    rev: u64,
    galley: Arc<Galley>,
    disp: String,
}

pub struct RenderCache {
    lines: HashMap<u32, CachedLine>,
    sig: u64,
    max_cols: (u64, u64, usize, f32), // (doc id, rev, tab size, max cols)
}

impl Default for RenderCache {
    fn default() -> Self {
        RenderCache { lines: HashMap::new(), sig: 0, max_cols: (0, 0, 0, 0.0) }
    }
}

pub struct EditorView {
    cache: RenderCache,
    dragging: bool,
    want_scroll_caret: bool,
    pub force_caret: bool,
    /// egui widget id of this view ("np_editor" for the main pane, "np_editor2" for the split pane).
    pub view_tag: &'static str,
    /// Anchor (line, byte column) of an in-progress column-mode mouse drag.
    col_drag: Option<(usize, usize)>,
}

impl Default for EditorView {
    fn default() -> Self {
        EditorView {
            cache: RenderCache::default(),
            dragging: false,
            want_scroll_caret: false,
            force_caret: false,
            view_tag: "np_editor",
            col_drag: None,
        }
    }
}

impl EditorView {
    pub fn with_tag(tag: &'static str) -> EditorView {
        EditorView { view_tag: tag, ..EditorView::default() }
    }
    pub fn reveal(&mut self) {
        self.want_scroll_caret = true;
    }
    pub fn clear_cache(&mut self) {
        self.cache.lines.clear();
    }
}

fn doc_style_color(idx: u8, dark: bool) -> Color32 {
    let rgb: [u8; 3] = match idx {
        0 => [0xFF, 0xF5, 0x9D],
        1 => [0xB9, 0xF6, 0xCA],
        2 => [0x90, 0xCA, 0xF9],
        3 => [0xF8, 0xBB, 0xD0],
        4 => [0xFF, 0xCC, 0x80],
        _ => [0xD1, 0xC4, 0xE9],
    };
    let f = |v: u8| -> u8 { if dark { ((v as f32) * 0.42) as u8 } else { v } };
    Color32::from_rgb(f(rgb[0]), f(rgb[1]), f(rgb[2]))
}

fn row_to_line_of(wrap: bool, pref: &[u32], row: u32, nlines: usize) -> usize {
    if wrap {
        pref.partition_point(|&r| r <= row).saturating_sub(1).min(nlines.saturating_sub(1))
    } else {
        (row as usize).min(nlines.saturating_sub(1))
    }
}

fn line_y_of(wrap: bool, pref: &[u32], line: usize, top: f32, line_h: f32, scroll_y: f32) -> f32 {
    if wrap {
        top + pref.get(line).copied().unwrap_or(0) as f32 * line_h - scroll_y
    } else {
        top + line as f32 * line_h - scroll_y
    }
}

fn char_byte(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

fn to_galley_idx(orig: &str, disp: &str, idx: usize) -> usize {
    if orig.len() == disp.len() {
        return idx.min(disp.len());
    }
    let ci = orig[..idx.min(orig.len())].chars().count();
    char_byte(disp, ci)
}

fn from_galley_idx(orig: &str, disp: &str, gidx: usize) -> usize {
    if orig.len() == disp.len() {
        return gidx.min(orig.len());
    }
    let ci = disp[..gidx.min(disp.len())].chars().count();
    char_byte(orig, ci)
}

fn selection_rects(galley: &Galley, s: usize, e: usize) -> Vec<Rect> {
    let ps = galley.pos_from_ccursor(CCursor::new(s));
    let pe = galley.pos_from_ccursor(CCursor::new(e));
    if (ps.min.y - pe.min.y).abs() < 0.5 {
        let r = Rect::from_min_max(pos2(ps.min.x, ps.min.y), pos2(pe.min.x.max(ps.min.x), ps.max.y));
        return vec![r];
    }
    let mut out = Vec::new();
    for row in &galley.rows {
        let rr = row.rect;
        if rr.max.y <= ps.min.y + 0.5 || rr.min.y >= pe.min.y - 0.5 {
            continue;
        }
        let x0 = if (rr.min.y - ps.min.y).abs() < rr.height() * 0.5 { ps.min.x.max(rr.min.x) } else { rr.min.x };
        let x1 = if (rr.max.y - pe.max.y).abs() < rr.height() * 0.5 { pe.min.x.min(rr.max.x) } else { rr.max.x };
        if x1 > x0 {
            out.push(Rect::from_min_max(pos2(x0, rr.min.y), pos2(x1, rr.max.y)));
        }
    }
    if out.is_empty() {
        out.push(Rect::from_min_max(pos2(ps.min.x, ps.min.y), pos2(pe.min.x.max(ps.min.x), pe.max.y)));
    }
    out
}

fn word_left(text: &str, pos: usize) -> usize {
    let b = text.as_bytes();
    let mut p = pos.min(b.len());
    while p > 0 && (b[p - 1] as char).is_whitespace() {
        p -= 1;
    }
    while p > 0 && !(b[p - 1] as char).is_whitespace() {
        p -= 1;
    }
    p
}

fn word_right(text: &str, pos: usize) -> usize {
    let b = text.as_bytes();
    let mut p = pos.min(b.len());
    while p < b.len() && !(b[p] as char).is_whitespace() {
        p += 1;
    }
    while p < b.len() && (b[p] as char).is_whitespace() {
        p += 1;
    }
    p
}

impl EditorView {
    fn build_line(&mut self, ui: &Ui, doc: &mut Document, line: usize, cfg: &EditorCfg, pal: &Palette, wrap: bool, wrap_w: f32) -> CachedLine {
        let raw = doc.line_text(line).to_string();
        let disp: String = if cfg.show_ws {
            raw.chars()
                .map(|c| match c {
                    ' ' => '\u{00B7}',
                    '\t' => '\u{2192}',
                    _ => c,
                })
                .collect()
        } else {
            raw.clone()
        };
        let reg = font_id(cfg.font_px, FontKind::Regular);
        let mut job = LayoutJob::default();
        job.wrap.max_width = if wrap { wrap_w.max(20.0) } else { f32::INFINITY };
        job.wrap.break_anywhere = true;
        if cfg.highlight && doc.lang != Lang::Normal && !(doc.large && cfg.large_restrict) {
            let in_block = doc.block_state(line, doc.lang);
            let (spans, _) = tokenize(doc.lang, &raw, in_block);
            let mut cursor = 0usize;
            for sp in spans {
                let ds = if cfg.show_ws { to_galley_idx(&raw, &disp, sp.start) } else { sp.start };
                let de = if cfg.show_ws { to_galley_idx(&raw, &disp, sp.end) } else { sp.end };
                if de <= ds || de > disp.len() {
                    continue;
                }
                // Never drop a gap: anything between the previous span and this one is shown as
                // plain text (e.g. whitespace the tokenizer skipped).
                if ds > cursor {
                    let fmt_plain = TextFormat { font_id: reg.clone(), color: pal.fg, ..Default::default() };
                    job.append(&disp[cursor..ds], 0.0, fmt_plain);
                }
                let ds = ds.max(cursor);
                if de <= ds {
                    continue;
                }
                let mut bold = false;
                let mut italic = false;
                match sp.kind {
                    Tok::Keyword | Tok::Preprocessor | Tok::Tag => bold = pal.bold_keywords,
                    Tok::Comment => italic = cfg.dark,
                    _ => {}
                }
                let kind = match (bold, italic) {
                    (true, true) => FontKind::BoldItalic,
                    (true, false) => FontKind::Bold,
                    (false, true) => FontKind::Italic,
                    (false, false) => FontKind::Regular,
                };
                let fmt = TextFormat {
                    font_id: font_id(cfg.font_px, kind),
                    color: pal.color(sp.kind),
                    ..Default::default()
                };
                job.append(&disp[ds..de], 0.0, fmt);
                cursor = de;
            }
            if cursor < disp.len() {
                let fmt_plain = TextFormat { font_id: reg.clone(), color: pal.fg, ..Default::default() };
                job.append(&disp[cursor..], 0.0, fmt_plain);
            }
        } else {
            job.append(
                &disp,
                0.0,
                TextFormat { font_id: reg.clone(), color: pal.fg, ..Default::default() },
            );
        }
        if raw.is_empty() {
            job.append(" ", 0.0, TextFormat { font_id: reg.clone(), color: pal.fg, ..Default::default() });
        }
        let galley = ui.fonts(|f| f.layout_job(job));
        CachedLine { rev: doc.line_rev, galley, disp }
    }

    fn get_line(&mut self, ui: &Ui, doc: &mut Document, line: usize, cfg: &EditorCfg, pal: &Palette, wrap: bool, wrap_w: f32) -> CachedLine {
        let rev = doc.line_rev;
        if let Some(c) = self.cache.lines.get(&(line as u32)) {
            if c.rev == rev {
                return CachedLine { rev: c.rev, galley: c.galley.clone(), disp: c.disp.clone() };
            }
        }
        if self.cache.lines.len() > 6000 {
            self.cache.lines.clear();
        }
        let cl = self.build_line(ui, doc, line, cfg, pal, wrap, wrap_w);
        self.cache.lines.insert(
            line as u32,
            CachedLine { rev: cl.rev, galley: cl.galley.clone(), disp: cl.disp.clone() },
        );
        cl
    }

    fn max_cols(&mut self, doc: &Document, tab_size: usize) -> f32 {
        let tab_size = tab_size.max(1);
        if self.cache.max_cols.0 == doc.id
            && self.cache.max_cols.1 == doc.line_rev
            && self.cache.max_cols.2 == tab_size
        {
            return self.cache.max_cols.3;
        }
        let mut maxc = 0usize;
        if doc.large {
            maxc = 400;
        } else {
            for l in 0..doc.line_count() {
                let t = doc.line_text(l);
                let mut col = 0usize;
                for c in t.chars() {
                    if c == '\t' {
                        col += tab_size - (col % tab_size);
                    } else {
                        col += 1;
                    }
                }
                if col > maxc {
                    maxc = col;
                }
            }
        }
        self.cache.max_cols = (doc.id, doc.line_rev, tab_size, maxc as f32);
        maxc as f32
    }

    pub fn show(&mut self, ui: &mut Ui, doc: &mut Document, cfg: &EditorCfg, pal: &Palette) -> EditorResult {
        let mut result = EditorResult::default();
        let avail = ui.available_size();
        if avail.x < 60.0 || avail.y < 30.0 {
            return result;
        }
        let (rect, _) = ui.allocate_exact_size(avail, Sense::hover());
        let id = egui::Id::new(self.view_tag);
        let resp = ui.interact(rect, id, Sense::click_and_drag());
        let (pressed, down, pointer_pos, shift_down, raw_scroll, zoom_delta, time) = ui.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.latest_pos(),
                i.modifiers.shift,
                i.raw_scroll_delta,
                i.zoom_delta(),
                i.time,
            )
        });
        // Layer-aware: a dropdown menu / dialog above the editor must not hand it focus or move
        // the caret when the user clicks a menu entry that happens to lie over the editor area.
        if pressed && ui.rect_contains_pointer(rect) {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let focused = ui.memory(|m| m.has_focus(id));
        if focused {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(id, EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: false })
            });
        }

        // layout signature: invalidate galley cache when any of these change
        let sig = {
            let mut h: u64 = 1469598103934665603;
            let mut mix = |v: u64| {
                h ^= v;
                h = h.wrapping_mul(1099511628211);
            };
            mix(cfg.font_px.to_bits() as u64);
            mix(cfg.wrap as u64);
            mix(cfg.show_ws as u64);
            mix(cfg.highlight as u64);
            mix(cfg.dark as u64);
            mix(cfg.tab_size as u64);
            mix(cfg.large_restrict as u64);
            mix(cfg.large_deactivate_word_wrap as u64);
            mix(doc.lang as u64);
            h
        };
        if self.cache.sig != sig {
            self.cache.lines.clear();
            self.cache.sig = sig;
        }

        let reg_font = font_id(cfg.font_px, FontKind::Regular);
        let (cell_w, line_h) = ui.fonts(|f| (f.glyph_width(&reg_font, 'M').max(4.0), f.row_height(&reg_font).max(8.0)));
        let nlines = doc.line_count();
        let digits = nlines.to_string().len().max(1);
        let num_w = (digits as f32 * cell_w + 16.0).max(44.0);
        let fold_w = 16.0;
        let bm_w = 12.0;
        let gutter_w = bm_w + num_w + fold_w;
        let sb_w = 14.0;
        let text_left = rect.left() + gutter_w;
        let text_right = rect.right() - sb_w;
        let text_w = (text_right - text_left).max(20.0);
        let view_h = rect.height();
        let sb_rect = Rect::from_min_max(pos2(rect.right() - sb_w, rect.top()), rect.max);
        let text_rect = Rect::from_min_max(pos2(text_left, rect.top()), pos2(text_right, rect.bottom()));
        let bm_rect = Rect::from_min_max(rect.left_top(), pos2(rect.left() + bm_w, rect.bottom()));
        let num_rect = Rect::from_min_max(pos2(rect.left() + bm_w, rect.top()), pos2(rect.left() + bm_w + num_w, rect.bottom()));
        let fold_rect = Rect::from_min_max(pos2(rect.left() + bm_w + num_w, rect.top()), pos2(rect.left() + gutter_w, rect.bottom()));

        // ---- code folding / hidden lines (View > Fold / Hide Lines) ----
        let mut hidden_mask = doc.hidden_mask();
        let mut has_hidden = hidden_mask.iter().any(|&b| b);
        let mut vis: Vec<usize> = if has_hidden { (0..nlines).filter(|&l| !hidden_mask[l]).collect() } else { Vec::new() };
        // clicking a fold box in the gutter toggles the block of that header line
        if pressed {
            if let Some(p) = pointer_pos {
                if fold_rect.contains(p) {
                    let row = ((p.y - rect.top() + doc.scroll_y).max(0.0) / line_h).floor() as usize;
                    let line = if has_hidden { vis.get(row).copied() } else if row < nlines { Some(row) } else { None };
                    if let Some(line) = line {
                        let headers = doc.fold_headers();
                        if headers.binary_search(&(line as u32)).is_ok() {
                            doc.toggle_fold(line as u32);
                            hidden_mask = doc.hidden_mask();
                            has_hidden = hidden_mask.iter().any(|&b| b);
                            vis = if has_hidden { (0..nlines).filter(|&l| !hidden_mask[l]).collect() } else { Vec::new() };
                            let cl = doc.line_of(doc.caret);
                            if hidden_mask.get(cl).copied().unwrap_or(false) {
                                let target = vis.iter().rev().copied().find(|&l| l < cl).unwrap_or(0);
                                let le = doc.line_end(target);
                                doc.caret = le.min(doc.text.len());
                                doc.anchor = doc.caret;
                            }
                        }
                    }
                }
            }
        }
        let wrap = cfg.wrap && !has_hidden && !(doc.large && cfg.large_restrict && cfg.large_deactivate_word_wrap);
        let wrap_w = text_w - 10.0;
        let cols = (wrap_w / cell_w).floor().max(8.0) as usize;
        let mut total_rows: f32 = if has_hidden { vis.len() as f32 } else { nlines as f32 };
        if wrap {
            doc.ensure_wrap_prefix(cols, cfg.tab_size);
            total_rows = *doc.wrap_prefix.last().unwrap_or(&(nlines as u32)) as f32;
        }
        let total_h = total_rows * line_h;
        let max_scroll_y = (total_h - view_h).max(0.0);
        let max_cols = self.max_cols(doc, cfg.tab_size);
        let max_scroll_x = if wrap { 0.0 } else { (max_cols * cell_w + 30.0 - text_w).max(0.0) };

        // wheel scrolling / zoom
        let hovering = resp.hovered();
        if hovering {
            let (ctrl, shift) = ui.input(|i| (i.modifiers.ctrl || i.modifiers.command, i.modifiers.shift));
            if zoom_delta > 1.01 {
                result.zoom_delta += 1;
            } else if zoom_delta < 0.99 {
                result.zoom_delta -= 1;
            } else if !ctrl {
                if shift || raw_scroll.x.abs() > 0.01 {
                    let dx = if shift { raw_scroll.y } else { raw_scroll.x };
                    doc.scroll_x -= dx;
                } else {
                    doc.scroll_y -= raw_scroll.y;
                }
            }
        }
        doc.scroll_y = doc.scroll_y.clamp(0.0, max_scroll_y);
        doc.scroll_x = doc.scroll_x.clamp(0.0, max_scroll_x);
        let scroll_x = doc.scroll_x;

        // ---------------- mouse interaction ----------------
        // Pointer position -> (line, byte column inside that line)
        let hit_loc = |this: &mut Self, p: Pos2, doc: &mut Document| -> (usize, usize) {
            let rel_y = p.y - rect.top() + doc.scroll_y;
            let row = (rel_y / line_h).floor().max(0.0) as u32;
            let (line, ly) = if has_hidden {
                let r = row as usize;
                let ln = vis.get(r).copied().unwrap_or_else(|| *vis.last().unwrap_or(&0));
                (ln, rect.top() + r as f32 * line_h - doc.scroll_y)
            } else {
                let ln = row_to_line_of(wrap, &doc.wrap_prefix, row, nlines);
                (ln, line_y_of(wrap, &doc.wrap_prefix, ln, rect.top(), line_h, doc.scroll_y))
            };
            let cl = this.get_line(ui, doc, line, cfg, pal, wrap, wrap_w);
            let raw = doc.line_text(line).to_string();
            let lx = (p.x - (text_left - scroll_x)).max(0.0);
            let cur = cl.galley.cursor_from_pos(vec2(lx, (p.y - ly).max(0.0)));
            let gidx = cur.ccursor.index;
            let oidx = from_galley_idx(&raw, &cl.disp, gidx);
            (line, oidx.min(raw.len()))
        };
        let hit = |this: &mut Self, p: Pos2, doc: &mut Document| -> usize {
            let (line, oidx) = hit_loc(this, p, doc);
            doc.line_start(line) + oidx
        };
        let alt_down = ui.input(|i| i.modifiers.alt);
        let in_text_press = hovering
            && pressed
            && rect.contains(pointer_pos.unwrap_or(Pos2::ZERO))
            && text_rect.contains(pointer_pos.unwrap_or(Pos2::ZERO))
            && pointer_pos.map(|p| p.x < sb_rect.left()).unwrap_or(false);
        // Column mode (menu toggle) or Alt+drag starts a rectangular selection.
        if in_text_press && (cfg.column_mode || alt_down) {
            let p = pointer_pos.unwrap();
            let (line, oidx) = hit_loc(self, p, doc);
            self.col_drag = Some((line, oidx));
            self.dragging = false;
            let ls = doc.line_start(line);
            doc.anchor = ls + oidx;
            doc.caret = doc.anchor;
            result.column_sel = Some((line, line, oidx, oidx, Vec::new()));
        } else if in_text_press {
            let p = pointer_pos.unwrap();
            let pos = hit(self, p, doc);
            if resp.double_clicked() {
                if let Some((s, e)) = doc.word_at(pos) {
                    doc.anchor = s;
                    doc.caret = e;
                } else {
                    doc.caret = pos;
                    doc.anchor = pos;
                }
            } else {
                doc.caret = pos;
                if !shift_down {
                    doc.anchor = pos;
                }
            }
            self.dragging = true;
            self.col_drag = None;
        }
        if let Some((la, ca)) = self.col_drag {
            if let Some(p) = pointer_pos {
                let py = p.y.clamp(text_rect.top() + 1.0, text_rect.bottom() - 1.0);
                let (line2, col2) = hit_loc(self, pos2(p.x, py), doc);
                let (l1, l2) = if la <= line2 { (la, line2) } else { (line2, la) };
                let c1 = ca.min(col2);
                let c2 = ca.max(col2);
                let mut segs: Vec<(usize, usize)> = Vec::new();
                for l in l1..=l2 {
                    let ls = doc.line_start(l);
                    let ll = doc.line_end(l) - ls;
                    let a = ls + c1.min(ll);
                    let b = ls + c2.min(ll);
                    segs.push((a, b));
                }
                if let Some(&(a, b)) = segs.first() {
                    doc.anchor = a;
                    doc.caret = b;
                }
                let extras: Vec<(usize, usize)> = segs.into_iter().skip(1).collect();
                result.column_sel = Some((l1, l2, c1, c2, extras));
            }
            if !down {
                self.col_drag = None;
            }
        } else if self.dragging && down {
            if let Some(p) = pointer_pos {
                if p.y >= text_rect.top() && p.y <= text_rect.bottom() {
                    let pos = hit(self, p, doc);
                    doc.caret = pos;
                } else if p.y < text_rect.top() {
                    doc.scroll_y = (doc.scroll_y - line_h).max(0.0);
                    let pos = hit(self, pos2(p.x, text_rect.top() + 1.0), doc);
                    doc.caret = pos;
                } else if p.y > text_rect.bottom() {
                    doc.scroll_y = (doc.scroll_y + line_h).min(max_scroll_y);
                    let pos = hit(self, pos2(p.x, text_rect.bottom() - 1.0), doc);
                    doc.caret = pos;
                }
            }
        }
        if !down {
            self.dragging = false;
        }
        if hovering && pointer_pos.map(|p| p.x < sb_rect.left() && !resp.dragged()).unwrap_or(false) {
            ui.output_mut(|o| {
                o.cursor_icon = if cfg.column_mode || alt_down || self.col_drag.is_some() { CursorIcon::Crosshair } else { CursorIcon::Text }
            });
        }
        // ---------------- keyboard input ----------------
        if focused && !cfg.completion_open {
            let events = ui.input(|i| i.events.clone());
            let mut changed = false;
            for ev in events {
                match ev {
                    Event::Text(s) => {
                        if !cfg.read_only && !s.contains('\t') && !s.contains('\n') && !s.contains('\r') {
                            if cfg.overwrite {
                                if let Some((a, b)) = doc.sel_range() {
                                    doc.apply_edit(a, b, &s, true);
                                    doc.caret = a + s.len();
                                    doc.anchor = doc.caret;
                                } else if doc.caret < doc.line_end(doc.line_of(doc.caret)) {
                                    let n = doc.next_char(doc.caret);
                                    doc.apply_edit(doc.caret, n, &s, true);
                                    doc.caret += s.len();
                                    doc.anchor = doc.caret;
                                } else {
                                    doc.insert_text(&s);
                                }
                            } else {
                                doc.insert_text(&s);
                            }
                            changed = true;
                        }
                    }
                    Event::Paste(s) => {
                        if !cfg.read_only {
                            let s = s.replace("\r\n", "\n").replace('\r', "\n");
                            doc.insert_text(&s);
                            changed = true;
                        }
                    }
                    Event::Key { key, pressed: true, modifiers, .. } => {
                        if self.handle_key(ui, doc, cfg, pal, key, modifiers, &mut result, wrap, line_h, view_h, text_w, max_scroll_y) {
                            changed = true;
                        }
                    }
                    _ => {}
                }
            }
            if changed {
                result.changed = true;
                self.want_scroll_caret = true;
            }
        }

        // scroll caret into view after movement / typing
        if self.want_scroll_caret || (focused && pressed) {
            let caret_line = doc.line_of(doc.caret);
            let (y0, y1) = if has_hidden {
                let vr = vis.partition_point(|&l| l < caret_line).min(vis.len().saturating_sub(1));
                (vr as f32 * line_h, (vr + 1) as f32 * line_h)
            } else if wrap {
                let p0 = doc.wrap_prefix.get(caret_line).copied().unwrap_or(0) as f32 * line_h;
                let p1 = doc.wrap_prefix.get(caret_line + 1).copied().unwrap_or(0) as f32 * line_h;
                (p0, p1.max(p0 + line_h))
            } else {
                (caret_line as f32 * line_h, (caret_line + 1) as f32 * line_h)
            };
            if y0 < doc.scroll_y {
                doc.scroll_y = y0;
            } else if y1 > doc.scroll_y + view_h {
                doc.scroll_y = y1 - view_h;
            }
            // horizontal: keep caret visible
            if !wrap {
                let cl = self.get_line(ui, doc, caret_line, cfg, pal, wrap, wrap_w);
                let raw = doc.line_text(caret_line).to_string();
                let off = doc.caret - doc.line_start(caret_line);
                let gidx = to_galley_idx(&raw, &cl.disp, off);
                let cx = cl.galley.pos_from_ccursor(CCursor::new(gidx)).min.x;
                if cx - scroll_x < 0.0 {
                    doc.scroll_x = cx - cell_w * 2.0;
                } else if cx - scroll_x > text_w - cell_w * 2.0 {
                    doc.scroll_x = cx - text_w + cell_w * 4.0;
                }
            }
            doc.scroll_y = doc.scroll_y.clamp(0.0, max_scroll_y);
            doc.scroll_x = doc.scroll_x.clamp(0.0, max_scroll_x);
            if !self.dragging {
                self.want_scroll_caret = false;
            }
        }
        let scroll_x = doc.scroll_x;

        // ---------------- paint ----------------
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, pal.bg);
        let bm_painter = ui.painter_at(bm_rect);
        let num_painter = ui.painter_at(num_rect);
        let fold_painter = ui.painter_at(fold_rect);
        let text_painter = ui.painter_at(text_rect);
        bm_painter.rect_filled(bm_rect, 0.0, pal.gutter_bg);
        num_painter.rect_filled(num_rect, 0.0, pal.gutter_bg);
        fold_painter.rect_filled(fold_rect, 0.0, pal.fold_margin_bg);

        let caret_line = doc.line_of(doc.caret);
        let sel = doc.sel_range();
        let first_line = if wrap {
            let top_row = (doc.scroll_y / line_h).floor().max(0.0) as u32;
            row_to_line_of(wrap, &doc.wrap_prefix, top_row, nlines)
        } else if has_hidden {
            let r = ((doc.scroll_y / line_h).floor().max(0.0) as usize).min(vis.len().saturating_sub(1));
            vis.get(r).copied().unwrap_or(0)
        } else {
            ((doc.scroll_y / line_h).floor().max(0.0) as usize).min(nlines - 1)
        };
        let mut laid: Vec<(usize, f32, f32, CachedLine)> = Vec::new();
        let bottom = rect.bottom() + line_h;
        if has_hidden {
            let top_row = (doc.scroll_y / line_h).floor().max(0.0) as usize;
            let mut r = top_row.min(vis.len().saturating_sub(1));
            while r < vis.len() {
                let y = rect.top() + r as f32 * line_h - doc.scroll_y;
                if y >= bottom {
                    break;
                }
                let line = vis[r];
                let cl = self.get_line(ui, doc, line, cfg, pal, false, wrap_w);
                laid.push((line, y, line_h, cl));
                r += 1;
            }
        } else {
            let mut line = first_line;
            let mut y = line_y_of(wrap, &doc.wrap_prefix, first_line, rect.top(), line_h, doc.scroll_y);
            while line < nlines && y < bottom {
                let cl = self.get_line(ui, doc, line, cfg, pal, wrap, wrap_w);
                let h = if wrap { cl.galley.size().y.max(line_h) } else { line_h };
                laid.push((line, y, h, cl));
                y += h;
                line += 1;
            }
        }
        let fold_headers = doc.fold_headers();

        let num_font = font_id(cfg.font_px.min(12.5), FontKind::Regular);
        let eol_font = font_id((cfg.font_px * 0.85).max(8.0), FontKind::Regular);
        for (line, ly, lh, cl) in &laid {
            let line = *line;
            let ly = *ly;
            let lh = *lh;
            let ls = doc.line_start(line);
            let le = doc.line_end(line);
            let raw = &doc.text[ls..le];

            // current line background
            if line == caret_line {
                text_painter.rect_filled(Rect::from_min_max(pos2(text_left, ly), pos2(text_right, ly + lh)), 0.0, pal.line_bg);
            }
            // indent guides
            if cfg.indent_guide && !raw.is_empty() {
                let leading: usize = raw.chars().take_while(|c| *c == ' ' || *c == '\t').count();
                let mut col = 0usize;
                for c in raw.chars().take(leading) {
                    if c == '\t' {
                        col += cfg.tab_size - (col % cfg.tab_size);
                    } else {
                        col += 1;
                    }
                    if col % cfg.tab_size == 0 && col < leading {
                        let gx = text_left - scroll_x + col as f32 * cell_w;
                        if gx > text_left - 1.0 && gx < text_right {
                            text_painter.line_segment([pos2(gx, ly), pos2(gx, ly + lh)], Stroke::new(1.0, pal.indent_guide));
                        }
                    }
                }
            }
            // search styles (1st..5th Style and Find Mark style)
            if !doc.styles.is_empty() {
                for &(ss, se, idx) in doc.styles.iter() {
                    if se <= ls || ss >= le + 1 {
                        continue;
                    }
                    let s = ss.max(ls) - ls;
                    let e = se.min(le) - ls;
                    if e <= s {
                        continue;
                    }
                    let gs = to_galley_idx(raw, &cl.disp, s);
                    let ge = to_galley_idx(raw, &cl.disp, e);
                    let color = doc_style_color(idx, cfg.dark);
                    for r in selection_rects(&cl.galley, gs, ge) {
                        text_painter.rect_filled(r.translate(vec2(text_left - scroll_x, ly)), 0.0, color);
                    }
                }
            }
            // search marks
            for (mi, (ms, me)) in doc.marks.iter().enumerate() {
                if *me <= ls || *ms >= le + 1 {
                    continue;
                }
                let s = (*ms).max(ls) - ls;
                let e = (*me).min(le) - ls;
                if e <= s {
                    continue;
                }
                let gs = to_galley_idx(raw, &cl.disp, s);
                let ge = to_galley_idx(raw, &cl.disp, e);
                let color = if doc.cur_mark == Some(mi) { pal.mark_cur_bg } else { pal.mark_bg };
                for r in selection_rects(&cl.galley, gs, ge) {
                    text_painter.rect_filled(r.translate(vec2(text_left - scroll_x, ly)), 0.0, color);
                }
            }
            // extra multi-selection ranges
            if !cfg.extra_sel.is_empty() {
                for &(ss, se) in cfg.extra_sel.iter() {
                    if se <= ls || ss >= le + 1 {
                        continue;
                    }
                    let s = ss.max(ls) - ls;
                    let e = (se.min(le + 1) - ls).min(raw.len());
                    if e > s {
                        let gs = to_galley_idx(raw, &cl.disp, s);
                        let ge = to_galley_idx(raw, &cl.disp, e);
                        for r in selection_rects(&cl.galley, gs, ge) {
                            text_painter.rect_filled(r.translate(vec2(text_left - scroll_x, ly)), 0.0, pal.sel_bg);
                        }
                    }
                }
            }
            // selection
            if let Some((a, b)) = sel {
                if b > ls && a < le + 1 {
                    let s = a.max(ls) - ls;
                    let e = (b.min(le) - ls).min(raw.len());
                    if e > s {
                        let gs = to_galley_idx(raw, &cl.disp, s);
                        let ge = to_galley_idx(raw, &cl.disp, e);
                        for r in selection_rects(&cl.galley, gs, ge) {
                            text_painter.rect_filled(r.translate(vec2(text_left - scroll_x, ly)), 0.0, pal.sel_bg);
                        }
                    } else if a <= le && b > le {
                        // the newline at the end of this line is selected: draw a small block
                        let gs = to_galley_idx(raw, &cl.disp, raw.len());
                        let p = cl.galley.pos_from_ccursor(CCursor::new(gs));
                        text_painter.rect_filled(
                            Rect::from_min_max(pos2(text_left - scroll_x + p.min.x, ly), pos2(text_left - scroll_x + p.min.x + cell_w * 0.6, ly + lh)),
                            0.0,
                            pal.sel_bg,
                        );
                    }
                }
            }
            // text
            text_painter.galley(pos2(text_left - scroll_x, ly), cl.galley.clone(), pal.fg);
            // end of line marker
            if cfg.show_eol && !wrap {
                let ex = text_left - scroll_x + cl.galley.size().x + 4.0;
                if ex < text_right - 20.0 {
                    text_painter.text(pos2(ex, ly + (lh - eol_font.size) * 0.5), Align2::LEFT_TOP, doc.eol.short(), eol_font.clone(), pal.eol_fg);
                }
            }
            // line number
            let is_cur = line == caret_line;
            let num_color = if is_cur { pal.gutter_line_fg } else { pal.gutter_fg };
            num_painter.text(pos2(num_rect.right() - 7.0, ly + (line_h - num_font.size) * 0.5), Align2::RIGHT_TOP, format!("{}", line + 1), num_font.clone(), num_color);
            // fold marker: minus when expanded, plus when the block is collapsed
            if fold_headers.binary_search(&(line as u32)).is_ok() {
                let folded = doc.collapsed.contains(&(line as u32));
                let c = pos2(fold_rect.center().x, ly + lh * 0.5);
                let r = Rect::from_center_size(c, vec2(9.0, 9.0));
                fold_painter.rect_filled(r, 0.0, pal.fold_bg);
                fold_painter.rect_stroke(r, 0.0, Stroke::new(1.0_f32, pal.fold_fg));
                fold_painter.line_segment([pos2(c.x - 2.5, c.y), pos2(c.x + 2.5, c.y)], Stroke::new(1.0_f32, pal.fold_fg));
                if folded {
                    fold_painter.line_segment([pos2(c.x, c.y - 2.5), pos2(c.x, c.y + 2.5)], Stroke::new(1.0_f32, pal.fold_fg));
                }
            }
            if doc.bookmarks.contains(&(line as u32)) {
                let c = pos2(bm_rect.center().x, ly + lh * 0.5);
                bm_painter.circle_filled(c, 4.0, pal.bookmark);
            }
        }

        // caret
        if focused || self.force_caret {
            let blink_on = self.force_caret || ((time * 1.6) as i64) % 2 == 0;
            if blink_on || result.changed || pressed {
                if let Some((_, ly, lh, cl)) = laid.iter().find(|(l, _, _, _)| *l == caret_line) {
                    let raw = doc.line_text(caret_line);
                    let off = doc.caret.saturating_sub(doc.line_start(caret_line)).min(raw.len());
                    let gidx = to_galley_idx(raw, &cl.disp, off);
                    let pr = cl.galley.pos_from_ccursor(CCursor::new(gidx));
                    let cx = text_left - scroll_x + pr.min.x;
                    let cy = *ly + pr.min.y;
                    if cx >= text_left - 2.0 && cx <= text_right + 2.0 {
                        if cfg.overwrite {
                            let ch = raw[off..].chars().next();
                            let w = ch.map(|c| if c == '\t' { cell_w * 4.0 } else { cell_w }).unwrap_or(cell_w);
                            text_painter.rect_filled(Rect::from_min_max(pos2(cx, cy), pos2(cx + w, cy + pr.height().max(line_h))), 0.0, pal.sel_bg);
                        } else {
                            text_painter.line_segment([pos2(cx, cy), pos2(cx, cy + pr.height().max(line_h))], Stroke::new(2.0, pal.caret));
                        }
                    }
                }
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
        }

        // vertical scrollbar
        painter.rect_filled(sb_rect, 0.0, if cfg.dark { Color32::from_rgb(0x2A, 0x2A, 0x2A) } else { Color32::from_rgb(0xF0, 0xF0, 0xF0) });
        if total_h > view_h + 0.5 {
            let thumb_h = (view_h * view_h / total_h).max(28.0);
            let travel = (view_h - thumb_h).max(0.0);
            let t = if max_scroll_y > 0.0 { (doc.scroll_y / max_scroll_y).clamp(0.0, 1.0) } else { 0.0 };
            let thumb = Rect::from_min_size(pos2(sb_rect.left() + 2.0, sb_rect.top() + t * travel), vec2(sb_w - 4.0, thumb_h));
            painter.rect_filled(thumb, 3.0, if cfg.dark { Color32::from_rgb(0x68, 0x68, 0x68) } else { Color32::from_rgb(0xC0, 0xC0, 0xC0) });
            let sb_resp = ui.interact(sb_rect, id.with("vsb"), Sense::click_and_drag());
            if sb_resp.dragged() || sb_resp.clicked() {
                if let Some(p) = pointer_pos {
                    let nt = ((p.y - sb_rect.top() - thumb_h * 0.5) / travel.max(1.0)).clamp(0.0, 1.0);
                    doc.scroll_y = nt * max_scroll_y;
                }
            }
        } else {
            let _ = ui.interact(sb_rect, id.with("vsb"), Sense::hover());
        }
        // horizontal scrollbar (non-wrapped)
        if !wrap && max_scroll_x > 0.0 {
            let hb_h = 12.0;
            let hb_rect = Rect::from_min_max(pos2(text_left, rect.bottom() - hb_h), pos2(text_right, rect.bottom()));
            painter.rect_filled(hb_rect, 0.0, if cfg.dark { Color32::from_rgb(0x2A, 0x2A, 0x2A) } else { Color32::from_rgb(0xF0, 0xF0, 0xF0) });
            let content_w = max_cols * cell_w + 30.0;
            let thumb_w = (text_w * text_w / content_w).max(28.0);
            let travel = (text_w - thumb_w).max(0.0);
            let t = (doc.scroll_x / max_scroll_x).clamp(0.0, 1.0);
            let thumb = Rect::from_min_size(pos2(hb_rect.left() + t * travel, hb_rect.top() + 2.0), vec2(thumb_w, hb_h - 4.0));
            painter.rect_filled(thumb, 3.0, if cfg.dark { Color32::from_rgb(0x68, 0x68, 0x68) } else { Color32::from_rgb(0xC0, 0xC0, 0xC0) });
        }

        result
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_key(
        &mut self,
        ui: &Ui,
        doc: &mut Document,
        cfg: &EditorCfg,
        pal: &Palette,
        key: Key,
        modifiers: Modifiers,
        result: &mut EditorResult,
        wrap: bool,
        line_h: f32,
        view_h: f32,
        text_w: f32,
        max_scroll_y: f32,
    ) -> bool {
        let shift = modifiers.shift;
        let ctrl = modifiers.ctrl || modifiers.command;
        let extend = shift;
        let mut changed = false;
        let text_len = doc.text.len();
        let move_to = |doc: &mut Document, pos: usize, extend: bool| {
            let p = doc.clamp_pos(pos);
            doc.caret = p;
            if !extend {
                doc.anchor = p;
            }
        };
        // helper to get a galley for a given line for cursor x computations
        let reg_font = font_id(cfg.font_px, FontKind::Regular);
        let (cell_w, real_line_h) = ui.fonts(|f| (f.glyph_width(&reg_font, 'M').max(4.0), f.row_height(&reg_font).max(8.0)));
        let wrap_w = text_w - 10.0;
        let _ = (line_h, view_h);

        match key {
            Key::Enter => {
                if !cfg.read_only {
                    let extra = matches!(
                        doc.lang,
                        Lang::C | Lang::Cpp | Lang::CSharp | Lang::Java | Lang::JavaScript | Lang::TypeScript | Lang::Rust | Lang::Go | Lang::Php
                    );
                    doc.insert_newline_auto(cfg.auto_indent, extra);
                    changed = true;
                }
            }
            Key::Tab => {
                if !cfg.read_only {
                    let multi = doc.sel_range().map(|(a, b)| doc.line_of(a) != doc.line_of(b.saturating_sub(1).max(a))).unwrap_or(false);
                    if multi {
                        doc.indent_lines(true, cfg.tab_size, cfg.use_spaces);
                    } else {
                        let s = if cfg.use_spaces { " ".repeat(cfg.tab_size) } else { "\t".to_string() };
                        doc.insert_text(&s);
                    }
                    changed = true;
                }
            }
            Key::Backspace => {
                if !cfg.read_only {
                    if ctrl {
                        let (a, b) = doc.sel_range().unwrap_or((doc.caret, doc.caret));
                        if a != b {
                            doc.replace_selection("");
                        } else {
                            let line = doc.line_of(doc.caret);
                            let ls = doc.line_start(line);
                            let p = word_left(&doc.text[ls..doc.caret], doc.caret - ls) + ls;
                            doc.apply_edit(p, doc.caret, "", true);
                            doc.caret = p;
                            doc.anchor = p;
                        }
                    } else {
                        doc.backspace();
                    }
                    changed = true;
                }
            }
            Key::Delete => {
                if !cfg.read_only {
                    if ctrl {
                        let (a, b) = doc.sel_range().unwrap_or((doc.caret, doc.caret));
                        if a != b {
                            doc.replace_selection("");
                        } else {
                            let line = doc.line_of(doc.caret);
                            let le = doc.line_end(line);
                            let p = word_right(&doc.text[..le], doc.caret) + 0;
                            let p = p.max(doc.caret);
                            let p = if p == doc.caret && doc.caret < text_len { doc.next_char(doc.caret) } else { p };
                            doc.apply_edit(doc.caret, p, "", true);
                            doc.anchor = doc.caret;
                        }
                    } else {
                        doc.delete_forward();
                    }
                    changed = true;
                }
            }
            Key::ArrowLeft => {
                let pos = if shift && !ctrl && doc.sel_range().is_some() && doc.caret > doc.anchor && false {
                    doc.caret
                } else if ctrl {
                    let line = doc.line_of(doc.caret);
                    let ls = doc.line_start(line);
                    if doc.caret == ls && ls > 0 {
                        let pl = doc.line_of(ls - 1);
                        doc.line_end(pl)
                    } else {
                        word_left(&doc.text[ls..doc.caret], doc.caret - ls) + ls
                    }
                } else if let Some((a, _)) = doc.sel_range() {
                    if !shift {
                        a
                    } else {
                        doc.prev_char(doc.caret)
                    }
                } else {
                    doc.prev_char(doc.caret)
                };
                move_to(doc, pos, extend);
            }
            Key::ArrowRight => {
                let pos = if ctrl {
                    let line = doc.line_of(doc.caret);
                    let le = doc.line_end(line);
                    if doc.caret == le && le < text_len {
                        doc.next_char(le)
                    } else {
                        word_right(&doc.text[..le], doc.caret) + 0
                    }
                } else if let Some((_, b)) = doc.sel_range() {
                    if !shift {
                        b
                    } else {
                        doc.next_char(doc.caret)
                    }
                } else {
                    doc.next_char(doc.caret)
                };
                move_to(doc, pos, extend);
            }
            Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown => {
                let up = matches!(key, Key::ArrowUp | Key::PageUp);
                let page = matches!(key, Key::PageUp | Key::PageDown);
                let caret_line = doc.line_of(doc.caret);
                let cl = self.get_line(ui, doc, caret_line, cfg, pal, wrap, wrap_w);
                let raw = doc.line_text(caret_line).to_string();
                let off = doc.caret - doc.line_start(caret_line);
                let gidx = to_galley_idx(&raw, &cl.disp, off);
                let pr = cl.galley.pos_from_ccursor(CCursor::new(gidx));
                let cx = pr.min.x;
                let gh = cl.galley.size().y.max(real_line_h);
                let page_rows = ((view_h / real_line_h).floor() as i64 - 1).max(1);
                if !wrap {
                    let delta: i64 = if page { page_rows } else { 1 };
                    let target = if up { caret_line as i64 - delta } else { caret_line as i64 + delta };
                    if page {
                        doc.scroll_y = (doc.scroll_y + if up { -delta as f32 } else { delta as f32 } * real_line_h).clamp(0.0, max_scroll_y);
                    }
                    let target = target.clamp(0, doc.line_count() as i64 - 1) as usize;
                    let tl = self.get_line(ui, doc, target, cfg, pal, wrap, wrap_w);
                    let traw = doc.line_text(target).to_string();
                    let cur = tl.galley.cursor_from_pos(vec2(cx, 0.0));
                    let oidx = from_galley_idx(&traw, &tl.disp, cur.ccursor.index);
                    move_to(doc, doc.line_start(target) + oidx.min(traw.len()), extend);
                } else {
                    // wrapped: move by visual rows inside / across lines
                    let delta: i64 = if page { page_rows } else { 1 };
                    let mut ty = pr.min.y + delta as f32 * real_line_h * if up { -1.0 } else { 1.0 };
                    let mut target = caret_line;
                    if ty < 0.0 {
                        if target > 0 {
                            target -= 1;
                            let tl = self.get_line(ui, doc, target, cfg, pal, wrap, wrap_w);
                            let th = tl.galley.size().y.max(real_line_h);
                            ty = (ty + th + real_line_h).max(0.0).min(th - real_line_h);
                            let traw = doc.line_text(target).to_string();
                            let cur = tl.galley.cursor_from_pos(vec2(cx, ty));
                            let oidx = from_galley_idx(&traw, &tl.disp, cur.ccursor.index);
                            move_to(doc, doc.line_start(target) + oidx.min(traw.len()), extend);
                        }
                    } else if ty >= gh {
                        if target + 1 < doc.line_count() {
                            target += 1;
                            let tl = self.get_line(ui, doc, target, cfg, pal, wrap, wrap_w);
                            let traw = doc.line_text(target).to_string();
                            let cur = tl.galley.cursor_from_pos(vec2(cx, (ty - gh).max(0.0)));
                            let oidx = from_galley_idx(&traw, &tl.disp, cur.ccursor.index);
                            move_to(doc, doc.line_start(target) + oidx.min(traw.len()), extend);
                        }
                    } else {
                        let cur = cl.galley.cursor_from_pos(vec2(cx, ty));
                        let oidx = from_galley_idx(&raw, &cl.disp, cur.ccursor.index);
                        move_to(doc, doc.line_start(caret_line) + oidx.min(raw.len()), extend);
                    }
                    if page {
                        doc.scroll_y = (doc.scroll_y + delta as f32 * real_line_h * if up { -1.0 } else { 1.0 }).clamp(0.0, max_scroll_y);
                    }
                }
                let _ = cell_w;
            }
            Key::Home => {
                let pos = if ctrl {
                    0
                } else {
                    let line = doc.line_of(doc.caret);
                    let ls = doc.line_start(line);
                    let le = doc.line_end(line);
                    let t = &doc.text[ls..le];
                    let first_nonws = ls + (t.len() - t.trim_start_matches(|c| c == ' ' || c == '\t').len());
                    if doc.caret == ls {
                        first_nonws
                    } else {
                        ls
                    }
                };
                move_to(doc, pos, extend);
            }
            Key::End => {
                let pos = if ctrl {
                    text_len
                } else {
                    let line = doc.line_of(doc.caret);
                    doc.line_end(line)
                };
                move_to(doc, pos, extend);
            }
            Key::A if ctrl => {
                doc.anchor = 0;
                doc.caret = text_len;
            }
            Key::C if ctrl => {
                if let Some(s) = doc.selected_text() {
                    result.copy_to_clipboard = Some(s);
                }
            }
            Key::X if ctrl => {
                if !cfg.read_only {
                    if let Some(s) = doc.selected_text() {
                        result.copy_to_clipboard = Some(s);
                        doc.replace_selection("");
                        changed = true;
                    }
                }
            }
            Key::Z if ctrl && !shift => {
                if doc.undo() {
                    changed = true;
                }
            }
            Key::Y if ctrl => {
                if doc.redo() {
                    changed = true;
                }
            }
            Key::Z if ctrl && shift => {
                if doc.redo() {
                    changed = true;
                }
            }
            Key::D if ctrl => {
                doc.duplicate_line();
                changed = true;
            }
            Key::ArrowUp if ctrl && shift => {
                doc.move_lines(true);
                changed = true;
            }
            Key::ArrowDown if ctrl && shift => {
                doc.move_lines(false);
                changed = true;
            }
            Key::Q if ctrl => {
                let lc = line_comment_for(doc.lang);
                doc.toggle_line_comment(lc);
                changed = true;
            }
            _ => {}
        }
        changed
    }
}

pub fn line_comment_for(lang: Lang) -> &'static str {
    match lang {
        Lang::C | Lang::Cpp | Lang::CSharp | Lang::Java | Lang::JavaScript | Lang::TypeScript | Lang::Rust | Lang::Go | Lang::Php => "//",
        Lang::Python | Lang::Bash | Lang::Yaml | Lang::Ruby | Lang::Perl | Lang::MakeFile => "#",
        Lang::Sql | Lang::Lua => "--",
        Lang::Batch => "REM",
        Lang::Ini => ";",
        _ => "",
    }
}
