// Menu bar, toolbar, document tabs and status bar drawn to match the classic Notepad++ chrome.
use crate::app::{
    ui_bold, ui_font, ui_semibold, Action, BookmarkOp, CaseOp, CloseMany, CompletionKind, CopyWhat, DateTimeKind, DocSort, FoldCmd,
    HashSource, NotepadX, PanelKind, ReadOnlyScope, TabOp, APP_NAME,
};
use crate::doc::{Encoding, Eol, SortMode};
use crate::hashes::HashAlgo;
use crate::lang::Lang;
use crate::menus::{MenuNode, TOP_MENUS};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, FontFamily, FontId, Frame, Id, Key, Layout, Margin, Modifiers, Painter, Pos2, Rect,
    Response, RichText, Sense, Shape, Stroke, Ui,
};

pub struct Chrome {
    pub dark: bool,
    pub chrome_bg: Color32,
    pub text: Color32,
    pub disabled: Color32,
    pub hover: Color32,
    pub hover_border: Color32,
    pub sep: Color32,
    pub tab_strip_bg: Color32,
    pub tab_inactive_bg: Color32,
    pub tab_inactive_fg: Color32,
    pub tab_hover_bg: Color32,
    pub tab_active_bg: Color32,
    pub tab_active_fg: Color32,
    pub tab_indicator: Color32,
    pub tab_sep: Color32,
    pub status_bg: Color32,
    pub status_fg: Color32,
    pub status_sep: Color32,
    pub popup_bg: Color32,
    pub popup_border: Color32,
    pub popup_hover: Color32,
    pub popup_fg: Color32,
    pub popup_disabled: Color32,
    pub popup_shortcut: Color32,
    pub tool_hover: Color32,
    pub tool_hover_border: Color32,
    pub tool_active: Color32,
}

pub fn chrome(dark: bool) -> Chrome {
    if dark {
        Chrome {
            dark,
            chrome_bg: Color32::from_rgb(0x2D, 0x2D, 0x2D),
            text: Color32::from_rgb(0xDC, 0xDC, 0xCC),
            disabled: Color32::from_rgb(0x77, 0x77, 0x77),
            hover: Color32::from_rgb(0x4A, 0x4A, 0x4A),
            hover_border: Color32::from_rgb(0x6A, 0x6A, 0x6A),
            sep: Color32::from_rgb(0x45, 0x45, 0x45),
            tab_strip_bg: Color32::from_rgb(0x25, 0x25, 0x25),
            tab_inactive_bg: Color32::from_rgb(0x30, 0x30, 0x30),
            tab_inactive_fg: Color32::from_rgb(0x9A, 0x9A, 0x9A),
            tab_hover_bg: Color32::from_rgb(0x3B, 0x3B, 0x3B),
            tab_active_bg: Color32::from_rgb(0x3F, 0x3F, 0x3F),
            tab_active_fg: Color32::from_rgb(0xDC, 0xDC, 0xCC),
            tab_indicator: Color32::from_rgb(0x80, 0xD4, 0xB2),
            tab_sep: Color32::from_rgb(0x1E, 0x1E, 0x1E),
            status_bg: Color32::from_rgb(0x2D, 0x2D, 0x2D),
            status_fg: Color32::from_rgb(0xDC, 0xDC, 0xCC),
            status_sep: Color32::from_rgb(0x4A, 0x4A, 0x4A),
            popup_bg: Color32::from_rgb(0x25, 0x25, 0x26),
            popup_border: Color32::from_rgb(0x55, 0x55, 0x55),
            popup_hover: Color32::from_rgb(0x3E, 0x5A, 0x6A),
            popup_fg: Color32::from_rgb(0xDC, 0xDC, 0xCC),
            popup_disabled: Color32::from_rgb(0x77, 0x77, 0x77),
            popup_shortcut: Color32::from_rgb(0xB0, 0xB0, 0xB0),
            tool_hover: Color32::from_rgb(0x45, 0x45, 0x45),
            tool_hover_border: Color32::from_rgb(0x70, 0x70, 0x70),
            tool_active: Color32::from_rgb(0x4E, 0x5A, 0x60),
        }
    } else {
        Chrome {
            dark,
            chrome_bg: Color32::from_rgb(0xF0, 0xF0, 0xF0),
            text: Color32::BLACK,
            disabled: Color32::from_rgb(0xA0, 0xA0, 0xA0),
            hover: Color32::from_rgb(0xCC, 0xE8, 0xFF),
            hover_border: Color32::from_rgb(0x7E, 0xB4, 0xEA),
            sep: Color32::from_rgb(0xC8, 0xC8, 0xC8),
            tab_strip_bg: Color32::from_rgb(0xC0, 0xC0, 0xC0),
            tab_inactive_bg: Color32::from_rgb(0xC0, 0xC0, 0xC0),
            tab_inactive_fg: Color32::from_rgb(0x60, 0x60, 0x60),
            tab_hover_bg: Color32::from_rgb(0xD4, 0xD4, 0xD4),
            tab_active_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            tab_active_fg: Color32::BLACK,
            tab_indicator: Color32::from_rgb(0xFA, 0xAA, 0x3C),
            tab_sep: Color32::from_rgb(0xA8, 0xA8, 0xA8),
            status_bg: Color32::from_rgb(0xF0, 0xF0, 0xF0),
            status_fg: Color32::BLACK,
            status_sep: Color32::from_rgb(0xD0, 0xD0, 0xD0),
            popup_bg: Color32::WHITE,
            popup_border: Color32::from_rgb(0xA0, 0xA0, 0xA0),
            popup_hover: Color32::from_rgb(0xCC, 0xE8, 0xFF),
            popup_fg: Color32::BLACK,
            popup_disabled: Color32::from_rgb(0xA0, 0xA0, 0xA0),
            popup_shortcut: Color32::from_rgb(0x40, 0x40, 0x40),
            tool_hover: Color32::from_rgb(0xD8, 0xED, 0xF8),
            tool_hover_border: Color32::from_rgb(0x7E, 0xB4, 0xEA),
            tool_active: Color32::from_rgb(0xC4, 0xE0, 0xF5),
        }
    }
}

const MENU_W: f32 = 276.0;
const MENU_SCROLL_H: f32 = 646.0;
const MENU_STATE_ID: &str = "np_menu_hover_state";
const MENU_ROW_H: f32 = 22.0;
const MENU_LABEL_X: f32 = 25.0;
const MENU_ARROW_X: f32 = 12.0;
const RECENT_W: f32 = 250.0;

/// State of the open dropdown menu and its fly-out submenus, kept in egui's temporary memory
/// between frames so hover handling and fly-out positions survive repaints.
#[derive(Clone)]
struct MenuHoverState {
    /// Index of the open top-level menu (TOP_MENUS).
    open: Option<usize>,
    /// Open submenu indices, one per nesting level (path[0] is the first fly-out).
    path: Vec<usize>,
    /// Screen rectangles of the fly-outs drawn last frame (flyouts[d] belongs to path[d]).
    flyouts: Vec<Rect>,
    /// Screen rectangle of the top-level dropdown drawn last frame.
    root_rect: Rect,
    /// Incremented every time a different top-level menu opens (or the same one is reopened).
    /// It is part of the popup Areas' ids so each opening starts with a fresh, correctly sized
    /// Area and a fresh scroll position instead of inheriting the previous menu's geometry.
    generation: u64,
    /// Top-level menu that was opened by a mouse click on its bar label. Clicking that same
    /// label again closes the menu; a menu that was only reached by hovering the bar stays open
    /// when it is clicked (so "click File, slide to Edit, click Edit" leaves Edit open).
    click_armed: Option<usize>,
}

impl Default for MenuHoverState {
    fn default() -> Self {
        MenuHoverState {
            open: None,
            path: Vec::new(),
            flyouts: Vec::new(),
            root_rect: Rect::NOTHING,
            generation: 0,
            click_armed: None,
        }
    }
}

/// Scratch state used while drawing one open top-level menu and its fly-outs.
struct MenuSession {
    root: usize,
    generation: u64,
    path: Vec<usize>,
    prev_rects: Vec<Rect>,
    rects_next: Vec<Rect>,
    close: bool,
}

/// Computes the popup width for a list of menu nodes from its labels and shortcut hints.
fn menu_width(ui: &Ui, items: &[MenuNode], ch: &Chrome) -> f32 {
    let font = ui_font(12.5);
    let sc_font = ui_font(12.0);
    let mut w = 220.0f32;
    for n in items {
        match n {
            MenuNode::Item { label, shortcut, .. } => {
                let lw = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), ch.popup_fg).size().x);
                let sw = if shortcut.is_empty() {
                    0.0
                } else {
                    ui.fonts(|f| f.layout_no_wrap(shortcut.to_string(), sc_font.clone(), ch.popup_shortcut).size().x) + 22.0
                };
                w = w.max(lw + sw + 48.0);
            }
            MenuNode::Sub { label, .. } => {
                let lw = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), ch.popup_fg).size().x);
                w = w.max(lw + 58.0);
            }
            MenuNode::Sep => {}
        }
    }
    w.ceil().clamp(220.0, 420.0)
}

/// Resets the widget spacing of a popup menu body; every row is custom painted so the egui
/// button style (grey framed labels) never shows up inside menus.
fn style_menu_popup(ui: &mut Ui) {
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    ui.spacing_mut().interact_size.y = MENU_ROW_H;
}

fn draw_menu_check(p: &Painter, rect: Rect, ch: &Chrome) {
    let c = pos2(rect.left() + 12.0, rect.center().y + 0.5);
    let stroke = Stroke::new(1.7_f32, ch.popup_fg);
    p.line_segment([pos2(c.x - 4.0, c.y), pos2(c.x - 1.0, c.y + 3.0)], stroke);
    p.line_segment([pos2(c.x - 1.0, c.y + 3.0), pos2(c.x + 4.5, c.y - 3.5)], stroke);
}

fn draw_menu_arrow(p: &Painter, rect: Rect, color: Color32) {
    let c = pos2(rect.right() - MENU_ARROW_X, rect.center().y);
    p.add(Shape::convex_polygon(
        vec![pos2(c.x - 2.2, c.y - 3.6), pos2(c.x + 2.4, c.y), pos2(c.x - 2.2, c.y + 3.6)],
        color,
        Stroke::NONE,
    ));
}

/// One leaf row: optional check mark, label, right-aligned shortcut hint.
fn menu_row(ui: &mut Ui, label: &str, shortcut: &str, enabled: bool, checked: bool, width: f32, ch: &Chrome) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, MENU_ROW_H), sense);
    let hovered = enabled && resp.hovered();
    let p = ui.painter();
    if hovered {
        p.rect_filled(rect, 0.0, ch.popup_hover);
    }
    let fg = if enabled { ch.popup_fg } else { ch.popup_disabled };
    if checked {
        draw_menu_check(p, rect, ch);
    }
    let font = ui_font(12.5);
    p.text(pos2(rect.left() + MENU_LABEL_X, rect.center().y), Align2::LEFT_CENTER, label, font.clone(), fg);
    if !shortcut.is_empty() {
        let sc_color = if enabled { ch.popup_shortcut } else { ch.popup_disabled };
        p.text(pos2(rect.right() - 10.0, rect.center().y), Align2::RIGHT_CENTER, shortcut, font, sc_color);
    }
    enabled && resp.clicked()
}

/// Maximum height of a scrollable menu column for the current window (never taller than the space
/// between the menu bar and the bottom edge).
fn menu_scroll_h(ui: &Ui) -> f32 {
    (ui.ctx().screen_rect().height() - 25.0 - 14.0).clamp(120.0, MENU_SCROLL_H)
}

/// Estimated height of a menu column, used to keep fly-outs inside the window.
fn menu_estimated_h(items: &[MenuNode], recent: bool) -> f32 {
    if recent {
        return 120.0;
    }
    let mut h = 0.0;
    for n in items {
        h += match n {
            MenuNode::Sep => 7.0,
            _ => MENU_ROW_H,
        };
    }
    h
}

/// One submenu parent row ("Insert", "Recent Files", ...): drawn exactly like a leaf row (same
/// indent, same full-width hover/open highlight) plus a right-pointing arrow in the shortcut column.
fn menu_sub_row(ui: &mut Ui, label: &str, open: bool, width: f32, ch: &Chrome) -> (Rect, Response) {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, MENU_ROW_H), Sense::click());
    let hovered = resp.hovered();
    let p = ui.painter();
    if hovered || open {
        p.rect_filled(rect, 0.0, ch.popup_hover);
    }
    p.text(
        pos2(rect.left() + MENU_LABEL_X, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        ui_font(12.5),
        ch.popup_fg,
    );
    draw_menu_arrow(p, rect, ch.popup_fg);
    (rect, resp)
}

fn menu_sep(ui: &mut Ui, width: f32, ch: &Chrome) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 7.0), Sense::hover());
    ui.painter().line_segment(
        [pos2(rect.left() + 6.0, rect.center().y), pos2(rect.right() - 6.0, rect.center().y)],
        Stroke::new(1.0_f32, if ch.dark { Color32::from_rgb(0x4A, 0x4A, 0x4A) } else { Color32::from_rgb(0xD8, 0xD8, 0xD8) }),
    );
}

impl NotepadX {
    pub(crate) fn menu_bar(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let ch = chrome(self.dark);
        let ctx = ui.ctx().clone();
        let prev: MenuHoverState = ctx
            .data_mut(|d| d.get_temp::<MenuHoverState>(Id::new(MENU_STATE_ID)))
            .unwrap_or_default();
        let was_open = prev.open;
        let (ptr, pressed) = ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed()));
        let esc = was_open.is_some() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));

        let mut open = if esc { None } else { prev.open };
        let mut armed = if open.is_some() { prev.click_armed } else { None };

        // ---- menu bar labels -------------------------------------------------------------
        // While a dropdown is open a transparent full-screen blocker sits above the panels, so
        // the bar labels are then driven by raw pointer position / press events instead of egui
        // widget responses (this also switches menus on hover, like a classic Windows menu bar).
        let mut bar_rects: Vec<Rect> = Vec::with_capacity(TOP_MENUS.len());
        let mut clicked_bar: Option<usize> = None;
        let bar_h = 23.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(1.0, 0.0);
            for (i, &(label, _, _)) in TOP_MENUS.iter().enumerate() {
                let font = ui_font(12.5);
                let tw = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), ch.text).size().x);
                let w = (tw + 17.0).ceil();
                let sense = if was_open.is_some() { Sense::hover() } else { Sense::click() };
                let (rect, resp) = ui.allocate_exact_size(vec2(w, bar_h), sense);
                bar_rects.push(rect);
                let is_open = open == Some(i);
                let hovered = if was_open.is_some() {
                    ptr.map(|p| rect.contains(p)).unwrap_or(false)
                } else {
                    resp.hovered()
                };
                let p = ui.painter();
                if is_open || hovered {
                    p.rect_filled(rect, 0.0, ch.hover);
                    if is_open {
                        p.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, ch.hover_border));
                    }
                }
                p.text(rect.center(), Align2::CENTER_CENTER, label, font, ch.text);
                if resp.clicked() {
                    clicked_bar = Some(i);
                }
            }
        });

        if was_open.is_none() {
            if let Some(i) = clicked_bar {
                open = Some(i);
                armed = Some(i);
            }
        } else {
            // Hovering another top-level label switches to that menu immediately (and forgets
            // which label was originally clicked, since the pointer moved on).
            if !pressed && !esc {
                if let Some(p) = ptr {
                    if let Some(j) = bar_rects.iter().position(|r| r.contains(p)) {
                        if open != Some(j) {
                            open = Some(j);
                            armed = None;
                        }
                    }
                }
            }
            // Pressing a bar label either closes the click-opened menu or switches to that menu;
            // pressing anywhere else outside the dropdown (or its fly-outs) closes the menu.
            if pressed {
                if let Some(p) = ptr {
                    if let Some(j) = bar_rects.iter().position(|r| r.contains(p)) {
                        if open == Some(j) && armed == Some(j) {
                            open = None;
                            armed = None;
                        } else {
                            open = Some(j);
                            armed = Some(j);
                        }
                    } else if !prev.root_rect.contains(p) && !prev.flyouts.iter().any(|r| r.contains(p)) {
                        open = None;
                        armed = None;
                    }
                }
            }
        }

        // ---- transparent click blocker + popup rendering ---------------------------------
        // The blocker is kept for the frame in which an open menu gets dismissed so the click
        // that dismissed it is not delivered to the toolbar / tabs underneath.
        if was_open.is_some() {
            let screen = ctx.screen_rect();
            // Middle order: above every panel/widget of the window (all Background) but below the
            // Foreground popups rendered afterwards.
            egui::Area::new(Id::new("np_menu_blocker"))
                .order(egui::Order::Middle)
                .fixed_pos(screen.left_top())
                .show(&ctx, |ui| {
                    ui.allocate_exact_size(screen.size(), Sense::click());
                });
        }

        let mut next = MenuHoverState::default();
        if let Some(k) = open {
            let generation = if prev.open == Some(k) { prev.generation } else { prev.generation.wrapping_add(1) };
            let (_, items, hint) = TOP_MENUS[k];
            let w = self.menu_total_width(ui, items, hint, &ch);
            let anchor = bar_rects
                .get(k)
                .copied()
                .unwrap_or(Rect::from_min_size(pos2(4.0, 0.0), vec2(40.0, 24.0)));
            // Positioned explicitly and not constrained by egui: during the sizing pass an Area
            // still has its (large) default size, which would make egui shift it away from the bar.
            let screen = ctx.screen_rect();
            let pos = pos2((anchor.left() - 1.0).min(screen.right() - w - 10.0).max(screen.left()), anchor.bottom() + 1.0);
            let base = if prev.open == Some(k) { (prev.path.clone(), prev.flyouts.clone()) } else { (Vec::new(), Vec::new()) };
            let mut sess = MenuSession { root: k, generation, path: base.0, prev_rects: base.1, rects_next: Vec::new(), close: false };
            let area = egui::Area::new(Id::new(("np_menu_root", k, generation)))
                .order(egui::Order::Foreground)
                .fixed_pos(pos)
                .constrain(false)
                .show(&ctx, |ui| {
                    Frame::menu(ui.style()).show(ui, |ui| {
                        style_menu_popup(ui);
                        ui.set_min_width(w);
                        self.menu_popup_content(ui, k, items, hint, w, &ch, &mut sess, actions, &[]);
                    });
                });
            if sess.close {
                // An item was chosen: the menu closes and the action runs this frame.
                next = MenuHoverState::default();
            } else {
                next = MenuHoverState {
                    open: Some(k),
                    path: sess.path,
                    flyouts: sess.rects_next,
                    root_rect: area.response.rect,
                    generation,
                    click_armed: if armed == Some(k) { Some(k) } else { None },
                };
            }
        }
        ctx.data_mut(|d| d.insert_temp(Id::new(MENU_STATE_ID), next));

        // Capture aid for visual QA only: with NOTEPADX_SHOT_MENU=<top-level label> (or
        // "<top-level label>><submenu label>[>...]") the chosen menu is drawn as an open popup at
        // the menu bar's drop position using the same rendering code as the live menu.
        if let Ok(want) = std::env::var("NOTEPADX_SHOT_MENU") {
            let parts: Vec<&str> = want.split('>').collect();
            let top_label = parts.first().copied().unwrap_or("");
            let sub_want: &[&str] = if parts.len() > 1 { &parts[1..] } else { &[] };
            if let Some((ti, &(_, items, hint))) = TOP_MENUS.iter().enumerate().find(|(_, (l, _, _))| *l == top_label) {
                let w = self.menu_total_width(ui, items, hint, &ch);
                let mut sess =
                    MenuSession { root: ti, generation: 0, path: Vec::new(), prev_rects: Vec::new(), rects_next: Vec::new(), close: false };
                egui::Area::new(Id::new("np_forced_menu"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(pos2(3.0, 26.0))
                    .constrain(false)
                    .show(&ctx, |ui| {
                        Frame::menu(ui.style()).show(ui, |ui| {
                            style_menu_popup(ui);
                            ui.set_min_width(w);
                            self.menu_popup_content(ui, ti, items, hint, w, &ch, &mut sess, actions, sub_want);
                        });
                    });
            }
        }
    }
    /// Width of a top-level popup, extended so the open-document entries of the Window menu fit.
    fn menu_total_width(&self, ui: &Ui, items: &[MenuNode], hint: &str, ch: &Chrome) -> f32 {
        let mut w = menu_width(ui, items, ch);
        if hint == "windows" {
            for (i, d) in self.docs.iter().enumerate() {
                let name = format!("{} {}", i + 1, d.display_name());
                let tw = ui.fonts(|f| f.layout_no_wrap(name, ui_font(12.5), ch.popup_fg).size().x);
                w = w.max((tw + 52.0).ceil());
            }
            w = w.min(520.0);
        }
        w
    }

    /// Body of one top-level dropdown (the Window menu gets the open-document list first).
    fn menu_popup_content(
        &self,
        ui: &mut Ui,
        top: usize,
        items: &[MenuNode],
        hint: &str,
        width: f32,
        ch: &Chrome,
        sess: &mut MenuSession,
        actions: &mut Vec<Action>,
        force_sub: &[&str],
    ) {
        if hint == "windows" {
            for (i, d) in self.docs.iter().enumerate() {
                let name = format!("{} {}", i + 1, d.display_name());
                if menu_row(ui, &name, "", true, i == self.active, width, ch) {
                    actions.push(Action::SwitchTo(i));
                    sess.close = true;
                }
            }
            if !items.is_empty() {
                menu_sep(ui, width, ch);
            }
            let end = if matches!(items.last(), Some(MenuNode::Sep)) { items.len().saturating_sub(1) } else { items.len() };
            self.menu_list_rows(ui, &items[..end], 0, width, ch, sess, actions, force_sub);
        } else {
            let max_h = menu_scroll_h(ui);
            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                self.menu_list_rows(ui, items, 0, width, ch, sess, actions, force_sub);
            });
        }
        let _ = top;
    }

    /// Draws one menu column and, when a submenu row is hovered / still engaged, its fly-out.
    fn menu_list_rows(
        &self,
        ui: &mut Ui,
        items: &[MenuNode],
        depth: usize,
        width: f32,
        ch: &Chrome,
        sess: &mut MenuSession,
        actions: &mut Vec<Action>,
        force_sub: &[&str],
    ) {
        let ptr = ui.ctx().pointer_hover_pos();
        let mut hovered_sub: Option<usize> = None;
        let mut clicked_sub: Option<usize> = None;
        let mut sub_rects: Vec<(usize, Rect)> = Vec::new();

        for (idx, node) in items.iter().enumerate() {
            match node {
                MenuNode::Sep => menu_sep(ui, width, ch),
                MenuNode::Item { cmd, label, shortcut } => {
                    let (action, enabled, checked) = self.cmd_state(*cmd);
                    if menu_row(ui, label, shortcut, enabled, checked, width, ch) {
                        if let Some(a) = action {
                            actions.push(a);
                        }
                        sess.close = true;
                    }
                }
                MenuNode::Sub { label, .. } => {
                    let is_open = sess.path.get(depth) == Some(&idx);
                    let (rect, resp) = menu_sub_row(ui, label, is_open, width, ch);
                    sub_rects.push((idx, rect));
                    if resp.hovered() {
                        hovered_sub = Some(idx);
                    }
                    if resp.clicked() {
                        clicked_sub = Some(idx);
                    }
                }
            }
        }

        if let Some(&name) = force_sub.get(depth) {
            if let Some(&(idx, _)) = sub_rects.iter().find(|(idx, _)| {
                matches!(items.get(*idx), Some(MenuNode::Sub { label, .. }) if *label == name)
            }) {
                hovered_sub = Some(idx);
            }
        }

        let old_open = sess.path.get(depth).copied();
        // Keep the current fly-out open only while the pointer is inside it; hovering any other
        // row (or leaving the menu) closes it so two submenus are never open side by side.
        // (Any fly-out of a deeper level counts too, so a chain of open submenus stays open while
        // the pointer travels through the nested fly-outs.)
        let kept = old_open.filter(|_| {
            ptr.map(|p| sess.prev_rects.iter().skip(depth).any(|r| r.contains(p)))
                .unwrap_or(false)
        });
        let mut open_now = hovered_sub.or(kept);
        if let Some(c) = clicked_sub {
            open_now = Some(c);
        }
        sess.path.truncate(depth);
        let Some(open_idx) = open_now else { return };
        let Some(&(_, row_rect)) = sub_rects.iter().find(|(i, _)| *i == open_idx) else { return };
        let Some(MenuNode::Sub { items: sub_items, hint: sub_hint, .. }) = items.get(open_idx) else { return };
        sess.path.push(open_idx);

        let (fw, is_recent) = if *sub_hint == "recent" {
            (RECENT_W, true)
        } else {
            (menu_width(ui, sub_items, ch), false)
        };
        let screen = ui.ctx().input(|i| i.screen_rect());
        // Fly-out sits right next to its parent row, overlapping the popup frame by a few pixels
        // so no gap appears while the pointer travels into it.
        let mut pos = pos2(row_rect.right() - 1.0, row_rect.top() - 3.0);
        if pos.x + fw + 8.0 > screen.right() {
            pos.x = (row_rect.left() + 3.0 - fw - 6.0).max(screen.left() + 2.0);
        }
        let est_h = (menu_estimated_h(sub_items, is_recent) + 6.0).min(menu_scroll_h(ui) + 6.0);
        if pos.y + est_h > screen.bottom() - 2.0 {
            pos.y = (screen.bottom() - 2.0 - est_h).max(screen.top() + 2.0);
        }
        let ctx = ui.ctx().clone();
        while sess.rects_next.len() <= depth {
            sess.rects_next.push(Rect::NOTHING);
        }
        let area = egui::Area::new(Id::new(("np_menu_flyout", sess.root, sess.generation, depth, open_idx)))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .constrain(false)
            .show(&ctx, |ui| {
                Frame::menu(ui.style()).show(ui, |ui| {
                    style_menu_popup(ui);
                    ui.set_min_width(fw);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.set_min_width(fw);
                        style_menu_popup(ui);
                        if is_recent {
                            self.menu_recent_rows(ui, sub_items, fw, ch, sess, actions);
                        } else {
                            let max_h = menu_scroll_h(ui);
                            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                                self.menu_list_rows(ui, sub_items, depth + 1, fw, ch, sess, actions, force_sub);
                            });
                        }
                    });
                });
            });
        sess.rects_next[depth] = area.response.rect;
    }

    /// Contents of the "Recent Files" fly-out: the recent paths when there are any, otherwise the
    /// two placeholder commands (disabled), exactly like the original menu.
    fn menu_recent_rows(
        &self,
        ui: &mut Ui,
        items: &[MenuNode],
        width: f32,
        ch: &Chrome,
        sess: &mut MenuSession,
        actions: &mut Vec<Action>,
    ) {
        if self.recent.is_empty() {
            for node in items {
                if let MenuNode::Item { label, .. } = node {
                    menu_row(ui, label, "", false, false, width, ch);
                }
            }
            return;
        }
        let recents = self.recent.clone();
        for (i, p) in recents.iter().enumerate() {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.display().to_string());
            if menu_row(ui, &format!("&{}  {}", i + 1, name), "", true, false, width, ch) {
                actions.push(Action::OpenRecent(p.clone()));
                sess.close = true;
            }
        }
        menu_sep(ui, width, ch);
        if menu_row(ui, "Open All Recent Files", "", true, false, width, ch) {
            actions.push(Action::OpenAllRecent);
            sess.close = true;
        }
        if menu_row(ui, "Empty Recent Files List", "", true, false, width, ch) {
            actions.push(Action::ClearRecent);
            sess.close = true;
        }
    }
    /// Returns (action, enabled, checked) for a command id from the original menu resource.
    fn cmd_state(&self, cmd: u32) -> (Option<Action>, bool, bool) {
        let doc = self.current();
        let has_doc = doc.is_some();
        let has_path = doc.map(|d| d.path.is_some()).unwrap_or(false);
        let can_undo = doc.map(|d| !d.undo.is_empty()).unwrap_or(false);
        let can_redo = doc.map(|d| !d.redo.is_empty()).unwrap_or(false);
        let has_sel = doc.map(|d| d.sel_range().is_some()).unwrap_or(false);
        let cur_lang = doc.map(|d| d.lang).unwrap_or(Lang::Normal);
        let cur_enc = doc.map(|d| d.encoding).unwrap_or(Encoding::Utf8);
        let cur_eol = doc.map(|d| d.eol).unwrap_or(Eol::Crlf);
        let recording = self.macro_rec.is_some();
        let can_play = self.macros.iter().any(|(_, e)| !e.is_empty());
        match cmd {
            // File
            41001 => (Some(Action::New), true, false),
            41002 => (Some(Action::Open), true, false),
            41019 => (Some(Action::OpenContainingFolder), has_path, false),
            41020 => (Some(Action::OpenCmdHere), has_path, false),
            41025 => (Some(Action::OpenFolderWorkspace), has_path, false),
            41023 => (Some(Action::OpenDefaultViewer), has_path, false),
            41026 => (Some(Action::CloseMany(CloseMany::ButPinned)), true, false),
            41009 => (Some(Action::CloseMany(CloseMany::ToLeft)), self.active > 0, false),
            41018 => (Some(Action::CloseMany(CloseMany::ToRight)), self.active + 1 < self.docs.len(), false),
            41024 => (Some(Action::CloseMany(CloseMany::Unchanged)), self.docs.iter().any(|d| !d.modified), false),
            41022 => (Some(Action::OpenFolderWorkspace), true, false),
            41017 => (Some(Action::Rename), has_doc, false),
            41016 => (Some(Action::RecycleBin), has_path, false),
            41012 => (Some(Action::LoadSession), true, false),
            41013 => (Some(Action::SaveSession), true, false),
            1001 => (Some(Action::PrintNow), has_doc, false),
            41021 => (Some(Action::RestoreClosed), !self.closed_recent.is_empty(), false),
            41014 => (Some(Action::Reload), has_path, false),
            41006 => (Some(Action::Save), true, false),
            41008 => (Some(Action::SaveAs), true, false),
            41015 => (Some(Action::SaveCopyAs), true, false),
            41007 => (Some(Action::SaveAll), true, false),
            41003 => (Some(Action::Close), true, false),
            41004 => (Some(Action::CloseAll), true, false),
            41005 => (Some(Action::CloseOthers), self.docs.len() > 1, false),
            41010 => (Some(Action::Print), true, false),
            41011 => (Some(Action::Exit), true, false),
            // Edit
            42003 => (Some(Action::Undo), can_undo, false),
            42004 => (Some(Action::Redo), can_redo, false),
            42001 => (Some(Action::Cut), has_sel, false),
            42002 => (Some(Action::Copy), has_sel, false),
            42005 => (Some(Action::Paste), true, false),
            42006 => (Some(Action::Delete), has_doc, false),
            42007 => (Some(Action::SelectAll), has_doc, false),
            42020 => (Some(Action::BeginEndSelect), true, self.begin_end_select.is_some()),
            42016 => (Some(Action::Case(CaseOp::Upper)), true, false),
            42017 => (Some(Action::Case(CaseOp::Lower)), true, false),
            42067 | 42068 => (Some(Action::Case(CaseOp::Proper)), true, false),
            42069 | 42070 => (Some(Action::Case(CaseOp::Sentence)), true, false),
            42071 => (Some(Action::Case(CaseOp::Invert)), true, false),
            42010 => (Some(Action::DuplicateLine), true, false),
            42079 => (Some(Action::RemoveDupLines), true, false),
            42077 => (Some(Action::RemoveConsecDup), true, false),
            42012 => (Some(Action::SplitLines), true, false),
            42013 => (Some(Action::JoinLines), true, false),
            42014 => (Some(Action::MoveLineUp), true, false),
            42015 => (Some(Action::MoveLineDown), true, false),
            42055 => (Some(Action::RemoveEmptyLines), true, false),
            42056 => (Some(Action::RemoveEmptyLinesBlank), true, false),
            42057 => (Some(Action::BlankAbove), true, false),
            42058 => (Some(Action::BlankBelow), true, false),
            42083 => (Some(Action::ReverseLines), true, false),
            42059 => (Some(Action::Sort(SortMode::Asc)), true, false),
            42060 => (Some(Action::Sort(SortMode::Desc)), true, false),
            42061 => (Some(Action::Sort(SortMode::IntAsc)), true, false),
            42062 => (Some(Action::Sort(SortMode::IntDesc)), true, false),
            42104 => (Some(Action::Sort(SortMode::LenAsc)), true, false),
            42105 => (Some(Action::Sort(SortMode::LenDesc)), true, false),
            42022 => (Some(Action::ToggleLineComment), true, false),
            42023 => (Some(Action::ToggleBlockComment), true, false),
            45001 => (Some(Action::Eol(Eol::Crlf)), true, cur_eol == Eol::Crlf),
            45002 => (Some(Action::Eol(Eol::Lf)), true, cur_eol == Eol::Lf),
            45003 => (Some(Action::Eol(Eol::Cr)), true, cur_eol == Eol::Cr),
            42024 => (Some(Action::TrimTrailing), true, false),
            42042 => (Some(Action::TrimLeading), true, false),
            42043 => (Some(Action::TrimBoth), true, false),
            42044 => (Some(Action::EolToSpace), true, false),
            42046 => (Some(Action::TabsToSpaces), true, false),
            42054 => (Some(Action::SpacesToTabsAll), true, false),
            42053 => (Some(Action::SpacesToTabsLeading), true, false),
            // Search
            43001 => (Some(Action::Find), true, false),
            43013 => (Some(Action::FindInFiles), true, false),
            43002 => (Some(Action::FindNext), true, false),
            43010 => (Some(Action::FindPrev), true, false),
            43048 => (Some(Action::SelectFindNext), true, false),
            43049 => (Some(Action::SelectFindPrev), true, false),
            43003 => (Some(Action::Replace), true, false),
            43004 => (Some(Action::Goto), true, false),
            43009 => (Some(Action::GotoMatchingBrace), true, false),
            43005 => (Some(Action::ToggleBookmark), true, false),
            43006 => (Some(Action::NextBookmark), true, false),
            43007 => (Some(Action::PrevBookmark), true, false),
            43008 => (Some(Action::ClearBookmarks), true, false),
            // View
            44034 => (Some(Action::ToggleAlwaysOnTop), true, self.always_on_top),
            44032 => (Some(Action::ToggleFullscreen), true, self.fullscreen),
            44025 => (Some(Action::ToggleShowWs), true, self.cfg.show_ws),
            44026 => (Some(Action::ToggleShowEol), true, self.cfg.show_eol),
            44019 => (Some(Action::ToggleShowAll), true, self.cfg.show_ws && self.cfg.show_eol),
            44020 => (Some(Action::ToggleIndentGuide), true, self.cfg.indent_guide),
            44023 => (Some(Action::ZoomIn), true, false),
            44024 => (Some(Action::ZoomOut), true, false),
            44033 => (Some(Action::ZoomReset), true, self.zoom_pct == 100),
            44022 => (Some(Action::ToggleWordWrap), true, self.cfg.wrap),
            // Edit (phase 1+2 additions)
            42084 => (Some(Action::DateTime(DateTimeKind::Short)), has_doc, false),
            42085 => (Some(Action::DateTime(DateTimeKind::Long)), has_doc, false),
            42086 => (Some(Action::DateTime(DateTimeKind::Custom)), has_doc, false),
            42029 => (Some(Action::CopyWhat(CopyWhat::FullPath)), has_path, false),
            42030 => (Some(Action::CopyWhat(CopyWhat::FileName)), has_doc, false),
            42031 => (Some(Action::CopyWhat(CopyWhat::DirPath)), has_path, false),
            42087 => (Some(Action::CopyWhat(CopyWhat::AllNames)), !self.docs.is_empty(), false),
            42088 => (Some(Action::CopyWhat(CopyWhat::AllPaths)), !self.docs.is_empty(), false),
            42008 => (Some(Action::IndentLines(true)), has_doc, false),
            42009 => (Some(Action::IndentLines(false)), has_doc, false),
            42072 => (Some(Action::RandomCase), has_doc, false),
            42078 => (Some(Action::Sort(SortMode::Random)), has_doc, false),
            42080 | 42100 => (Some(Action::Sort(SortMode::Asc)), has_doc, false),
            42081 | 42101 => (Some(Action::Sort(SortMode::Desc)), has_doc, false),
            42063 => (Some(Action::Sort(SortMode::DecimalCommaAsc)), has_doc, false),
            42064 => (Some(Action::Sort(SortMode::DecimalCommaDesc)), has_doc, false),
            42065 => (Some(Action::Sort(SortMode::DecimalAsc)), has_doc, false),
            42066 => (Some(Action::Sort(SortMode::DecimalDesc)), has_doc, false),
            42035 => (Some(Action::CommentLines), has_doc, false),
            42036 => (Some(Action::UncommentLines), has_doc, false),
            42047 => (Some(Action::BlockUncomment), has_doc, false),
            42045 => (Some(Action::TrimBothEolSpace), has_doc, false),
            50000 => (Some(Action::Complete(CompletionKind::Function)), has_doc, false),
            50001 => (Some(Action::Complete(CompletionKind::Word)), has_doc, false),
            50006 => (Some(Action::Complete(CompletionKind::Path)), has_doc, false),
            50002 | 50010 | 50011 => (Some(Action::ParamHint), has_doc, false),
            42028 => (Some(Action::ReadOnly(ReadOnlyScope::Current)), has_doc, doc.map(|d| d.read_only).unwrap_or(false)),
            42102 => (Some(Action::ReadOnly(ReadOnlyScope::All)), has_doc, false),
            42103 => (Some(Action::ReadOnly(ReadOnlyScope::ClearAll)), has_doc, false),
            42033 => (Some(Action::ReadOnly(ReadOnlyScope::WindowsAttr)), has_path, false),
            42051 => (Some(Action::Panel(PanelKind::CharPanel)), true, self.panel == Some(PanelKind::CharPanel)),
            42052 => (Some(Action::Panel(PanelKind::ClipHistory)), true, self.panel == Some(PanelKind::ClipHistory)),
            42073 => (Some(Action::Open), true, false),
            42074 => (Some(Action::OpenContainingFolder), has_path, false),
            // Search (phase 1+2 additions)
            43014 => (Some(Action::FindVolatile(true)), true, false),
            43015 => (Some(Action::FindVolatile(false)), true, false),
            43011 => (Some(Action::IncrementalSearch), has_doc, self.incremental.is_some()),
            43045 => (Some(Action::ToggleSearchResults), true, self.panel == Some(PanelKind::SearchResults)),
            43046 => (Some(Action::HitStep(true)), !self.search_hits.is_empty(), false),
            43047 => (Some(Action::HitStep(false)), !self.search_hits.is_empty(), false),
            43053 => (Some(Action::SelectBetweenBrackets), has_doc, false),
            43054 => (Some(Action::MarkDialog), has_doc, false),
            43067 => (Some(Action::ChangeStep(true)), has_doc, false),
            43068 => (Some(Action::ChangeStep(false)), has_doc, false),
            43069 => (Some(Action::ClearChangeHistory), doc.map(|d| !d.change_marks.is_empty()).unwrap_or(false), false),
            43022 => (Some(Action::StyleToken(0, true)), has_doc, false),
            43024 => (Some(Action::StyleToken(1, true)), has_doc, false),
            43026 => (Some(Action::StyleToken(2, true)), has_doc, false),
            43028 => (Some(Action::StyleToken(3, true)), has_doc, false),
            43030 => (Some(Action::StyleToken(4, true)), has_doc, false),
            43062 => (Some(Action::StyleToken(0, false)), has_doc, false),
            43063 => (Some(Action::StyleToken(1, false)), has_doc, false),
            43064 => (Some(Action::StyleToken(2, false)), has_doc, false),
            43065 => (Some(Action::StyleToken(3, false)), has_doc, false),
            43066 => (Some(Action::StyleToken(4, false)), has_doc, false),
            43023 => (Some(Action::ClearStyle(Some(0))), has_doc, false),
            43025 => (Some(Action::ClearStyle(Some(1))), has_doc, false),
            43027 => (Some(Action::ClearStyle(Some(2))), has_doc, false),
            43029 => (Some(Action::ClearStyle(Some(3))), has_doc, false),
            43031 => (Some(Action::ClearStyle(Some(4))), has_doc, false),
            43032 => (Some(Action::ClearStyle(None)), has_doc, false),
            43033 => (Some(Action::JumpStyle(0, false)), has_doc, false),
            43034 => (Some(Action::JumpStyle(1, false)), has_doc, false),
            43035 => (Some(Action::JumpStyle(2, false)), has_doc, false),
            43036 => (Some(Action::JumpStyle(3, false)), has_doc, false),
            43037 => (Some(Action::JumpStyle(4, false)), has_doc, false),
            43038 => (Some(Action::JumpStyle(5, false)), has_doc, false),
            43039 => (Some(Action::JumpStyle(0, true)), has_doc, false),
            43040 => (Some(Action::JumpStyle(1, true)), has_doc, false),
            43041 => (Some(Action::JumpStyle(2, true)), has_doc, false),
            43042 => (Some(Action::JumpStyle(3, true)), has_doc, false),
            43043 => (Some(Action::JumpStyle(4, true)), has_doc, false),
            43044 => (Some(Action::JumpStyle(5, true)), has_doc, false),
            43055 => (Some(Action::CopyStyled(0)), has_doc, false),
            43056 => (Some(Action::CopyStyled(1)), has_doc, false),
            43057 => (Some(Action::CopyStyled(2)), has_doc, false),
            43058 => (Some(Action::CopyStyled(3)), has_doc, false),
            43059 => (Some(Action::CopyStyled(4)), has_doc, false),
            43060 => (Some(Action::CopyStyled(6)), has_doc, false),
            43061 => (Some(Action::CopyStyled(5)), has_doc, false),
            43018 => (Some(Action::Bookmark(BookmarkOp::Cut)), has_doc, false),
            43019 => (Some(Action::Bookmark(BookmarkOp::Copy)), has_doc, false),
            43020 => (Some(Action::Bookmark(BookmarkOp::Paste)), has_doc, false),
            43021 => (Some(Action::Bookmark(BookmarkOp::Remove)), has_doc, false),
            43051 => (Some(Action::Bookmark(BookmarkOp::RemoveNon)), has_doc, false),
            43050 => (Some(Action::Bookmark(BookmarkOp::Inverse)), has_doc, false),
            // View (phase 1+2 additions)
            44100 => (Some(Action::ViewInBrowser(0)), has_path, false),
            44101 => (Some(Action::ViewInBrowser(1)), has_path, false),
            44102 => (Some(Action::ViewInBrowser(2)), has_path, false),
            44103 => (Some(Action::ViewInBrowser(3)), has_path, false),
            44086 => (Some(Action::SwitchTo(0)), !self.docs.is_empty(), self.active == 0),
            44087 => (Some(Action::SwitchTo(1)), self.docs.len() > 1, self.active == 1),
            44088 => (Some(Action::SwitchTo(2)), self.docs.len() > 2, self.active == 2),
            44089 => (Some(Action::SwitchTo(3)), self.docs.len() > 3, self.active == 3),
            44090 => (Some(Action::SwitchTo(4)), self.docs.len() > 4, self.active == 4),
            44091 => (Some(Action::SwitchTo(5)), self.docs.len() > 5, self.active == 5),
            44092 => (Some(Action::SwitchTo(6)), self.docs.len() > 6, self.active == 6),
            44093 => (Some(Action::SwitchTo(7)), self.docs.len() > 7, self.active == 7),
            44094 => (Some(Action::SwitchTo(8)), self.docs.len() > 8, self.active == 8),
            44116 => (Some(Action::TabOp(TabOp::First)), self.active > 0, false),
            44117 => (Some(Action::TabOp(TabOp::Last)), self.active + 1 < self.docs.len(), false),
            44095 => (Some(Action::TabOp(TabOp::Next)), self.docs.len() > 1, false),
            44096 => (Some(Action::TabOp(TabOp::Prev)), self.docs.len() > 1, false),
            44098 => (Some(Action::TabOp(TabOp::MoveForward)), self.active + 1 < self.docs.len(), false),
            44099 => (Some(Action::TabOp(TabOp::MoveBackward)), self.active > 0, false),
            44111 => (Some(Action::TabColor(Some(0))), has_doc, doc.map(|d| d.tab_color == Some(0)).unwrap_or(false)),
            44112 => (Some(Action::TabColor(Some(1))), has_doc, doc.map(|d| d.tab_color == Some(1)).unwrap_or(false)),
            44113 => (Some(Action::TabColor(Some(2))), has_doc, doc.map(|d| d.tab_color == Some(2)).unwrap_or(false)),
            44114 => (Some(Action::TabColor(Some(3))), has_doc, doc.map(|d| d.tab_color == Some(3)).unwrap_or(false)),
            44115 => (Some(Action::TabColor(Some(4))), has_doc, doc.map(|d| d.tab_color == Some(4)).unwrap_or(false)),
            44110 => (Some(Action::TabColor(None)), has_doc, false),
            44049 => (Some(Action::Summary), has_doc, false),
            44085 => (Some(Action::Panel(PanelKind::FolderWorkspace)), true, self.panel == Some(PanelKind::FolderWorkspace)),
            44080 => (Some(Action::Panel(PanelKind::DocMap)), true, self.panel == Some(PanelKind::DocMap)),
            44070 => (Some(Action::Panel(PanelKind::DocList)), true, self.panel == Some(PanelKind::DocList)),
            44084 => (Some(Action::Panel(PanelKind::FuncList)), true, self.panel == Some(PanelKind::FuncList)),
            // Tools (hashes)
            48501 => (Some(Action::Hash(HashAlgo::Md5, HashSource::Doc)), has_doc, false),
            48502 => (Some(Action::Hash(HashAlgo::Md5, HashSource::File)), true, false),
            48503 => (Some(Action::Hash(HashAlgo::Md5, HashSource::Selection)), has_doc, false),
            48507 => (Some(Action::Hash(HashAlgo::Sha1, HashSource::Doc)), has_doc, false),
            48508 => (Some(Action::Hash(HashAlgo::Sha1, HashSource::File)), true, false),
            48509 => (Some(Action::Hash(HashAlgo::Sha1, HashSource::Selection)), has_doc, false),
            48504 => (Some(Action::Hash(HashAlgo::Sha256, HashSource::Doc)), has_doc, false),
            48505 => (Some(Action::Hash(HashAlgo::Sha256, HashSource::File)), true, false),
            48506 => (Some(Action::Hash(HashAlgo::Sha256, HashSource::Selection)), has_doc, false),
            48510 => (Some(Action::Hash(HashAlgo::Sha512, HashSource::Doc)), has_doc, false),
            48511 => (Some(Action::Hash(HashAlgo::Sha512, HashSource::File)), true, false),
            48512 => (Some(Action::Hash(HashAlgo::Sha512, HashSource::Selection)), has_doc, false),
            // Macro / Window / Help additions
            42025 => (Some(Action::MacroSave), true, false),
            42032 => (Some(Action::MacroRunTimes), !self.macros.is_empty(), false),
            48016 => (Some(Action::MacroManage), !self.macros.is_empty(), false),
            11002 => (Some(Action::DocSort(DocSort::NameAsc)), self.docs.len() > 1, false),
            11003 => (Some(Action::DocSort(DocSort::NameDesc)), self.docs.len() > 1, false),
            11004 => (Some(Action::DocSort(DocSort::PathAsc)), self.docs.len() > 1, false),
            11005 => (Some(Action::DocSort(DocSort::PathDesc)), self.docs.len() > 1, false),
            11006 => (Some(Action::DocSort(DocSort::TypeAsc)), self.docs.len() > 1, false),
            11007 => (Some(Action::DocSort(DocSort::TypeDesc)), self.docs.len() > 1, false),
            11008 => (Some(Action::DocSort(DocSort::LenAsc)), self.docs.len() > 1, false),
            11009 => (Some(Action::DocSort(DocSort::LenDesc)), self.docs.len() > 1, false),
            11010 => (Some(Action::DocSort(DocSort::TimeAsc)), self.docs.len() > 1, false),
            11011 => (Some(Action::DocSort(DocSort::TimeDesc)), self.docs.len() > 1, false),
            11001 => (Some(Action::WindowsList), !self.docs.is_empty(), false),
            47010 => (Some(Action::CmdLineArgs), true, false),
            47012 => (Some(Action::DebugInfo), true, false),
            // Phase 3: folding, multi-select, column editing, split view, view extras
            44010 => (Some(Action::Fold(FoldCmd::All)), has_doc, false),
            44029 => (Some(Action::Fold(FoldCmd::UnfoldAll)), has_doc, false),
            44030 => (Some(Action::Fold(FoldCmd::CurrentLevel)), has_doc, false),
            44031 => (Some(Action::Fold(FoldCmd::UnfoldCurrentLevel)), has_doc, false),
            44042 => (Some(Action::Fold(FoldCmd::HideLines)), has_doc, false),
            44051..=44058 => (Some(Action::Fold(FoldCmd::Level((cmd - 44050) as usize))), has_doc, false),
            44061..=44068 => (Some(Action::Fold(FoldCmd::UnfoldLevel((cmd - 44060) as usize))), has_doc, false),
            42090 => (Some(Action::MultiSelect { next: false, match_case: false, whole_word: true }), has_doc, false),
            42091 => (Some(Action::MultiSelect { next: false, match_case: true, whole_word: false }), has_doc, false),
            42092 => (Some(Action::MultiSelect { next: false, match_case: false, whole_word: true }), has_doc, false),
            42093 => (Some(Action::MultiSelect { next: false, match_case: true, whole_word: true }), has_doc, false),
            42094 => (Some(Action::MultiSelect { next: true, match_case: false, whole_word: true }), has_doc, false),
            42095 => (Some(Action::MultiSelect { next: true, match_case: true, whole_word: false }), has_doc, false),
            42096 => (Some(Action::MultiSelect { next: true, match_case: false, whole_word: true }), has_doc, false),
            42097 => (Some(Action::MultiSelect { next: true, match_case: true, whole_word: true }), has_doc, false),
            42098 => (Some(Action::MultiUndo), !self.multi.is_empty(), false),
            42099 => (Some(Action::MultiSkip), has_doc, false),
            42089 => (Some(Action::ColumnBeginEnd), has_doc, self.column_anchor.is_some()),
            42037 => (Some(Action::ColumnModeToggle), has_doc, self.column_mode),
            42034 => (Some(Action::ColumnEditor), has_doc, false),
            10001 => (Some(Action::MoveCloneView(0)), has_doc, false),
            10002 => (Some(Action::MoveCloneView(1)), has_doc, false),
            10003 => (Some(Action::MoveCloneView(2)), has_doc, false),
            10004 => (Some(Action::MoveCloneView(3)), has_doc, false),
            90013 => (Some(Action::OpenInNewInstance), has_doc, false),
            44072 => (Some(Action::FocusOtherView), self.view2_doc.is_some(), false),
            44035 => (Some(Action::SyncScroll(true)), self.view2_doc.is_some(), self.sync_v),
            44036 => (Some(Action::SyncScroll(false)), self.view2_doc.is_some(), self.sync_h),
            44009 => (Some(Action::PostIt), true, self.post_it),
            44011 => (Some(Action::DistractionFree), true, self.distraction_free),
            44097 => (Some(Action::Monitoring), has_path, self.monitoring.as_ref().map(|m| m.0) == doc.map(|d| d.id)),
            // Encoding
            45004 => (Some(Action::SetEncoding(Encoding::Ansi)), true, cur_enc == Encoding::Ansi),
            45008 => (Some(Action::SetEncoding(Encoding::Utf8)), true, cur_enc == Encoding::Utf8),
            45005 => (Some(Action::SetEncoding(Encoding::Utf8Bom)), true, cur_enc == Encoding::Utf8Bom),
            45006 => (Some(Action::SetEncoding(Encoding::Utf16Be)), true, cur_enc == Encoding::Utf16Be),
            45007 => (Some(Action::SetEncoding(Encoding::Utf16Le)), true, cur_enc == Encoding::Utf16Le),
            45009 => (Some(Action::SetEncoding(Encoding::Ansi)), true, false),
            45010 => (Some(Action::SetEncoding(Encoding::Utf8)), true, false),
            45011 => (Some(Action::SetEncoding(Encoding::Utf8Bom)), true, false),
            45012 => (Some(Action::SetEncoding(Encoding::Utf16Be)), true, false),
            45013 => (Some(Action::SetEncoding(Encoding::Utf16Le)), true, false),
            // Settings / Macro / Run / Help
            48011 | 46001 => (Some(Action::OpenPreferences), true, false),
            42018 => (Some(Action::MacroStart), !recording, false),
            42019 => (Some(Action::MacroStop), recording, false),
            42021 => (Some(Action::MacroPlay), can_play, false),
            90001 => (Some(Action::MacroTrimSave), true, false),
            49000 => (Some(Action::Run), true, false),
            47000 => (Some(Action::About), true, false),
            other => {
                if let Some(cp) = crate::charsets::charset_cmd(other) {
                    let enc = Encoding::Codepage(cp);
                    return (Some(Action::SetEncoding(enc)), true, cur_enc == enc);
                }
                match lang_for_cmd(other) {
                    Some(lang) => (Some(Action::SetLang(lang)), true, cur_lang == lang),
                    None => (None, false, false),
                }
            }
        }
    }

    pub(crate) fn toolbar(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let ch = chrome(self.dark);
        let doc = self.current();
        let can_undo = doc.map(|d| !d.undo.is_empty()).unwrap_or(false);
        let can_redo = doc.map(|d| !d.redo.is_empty()).unwrap_or(false);
        let has_sel = doc.map(|d| d.sel_range().is_some()).unwrap_or(false);
        let can_save = doc.map(|d| d.modified || d.path.is_none()).unwrap_or(false);
        let can_save_all = self.docs.iter().any(|d| d.modified || d.path.is_none());
        let wrap = self.cfg.wrap;
        let show_all = self.cfg.show_ws || self.cfg.show_eol;
        let recording = self.macro_rec.is_some();
        let can_play = self.macros.iter().any(|(_, e)| !e.is_empty());

        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let mut tb = |ui: &mut Ui, enabled: bool, active: bool, tip: &str, action: Action, draw: fn(&Painter, Rect, bool, bool)| {
                toolbar_btn(ui, &ch, enabled, active, tip, action, actions, draw);
            };
            tb(ui, true, false, "New (Ctrl+N)", Action::New, icon_new);
            tb(ui, true, false, "Open (Ctrl+O)", Action::Open, icon_open);
            tb(ui, can_save, false, "Save (Ctrl+S)", Action::Save, icon_save);
            tb(ui, can_save_all, false, "Save All (Ctrl+Shift+S)", Action::SaveAll, icon_save_all);
            tb(ui, true, false, "Close (Ctrl+W)", Action::Close, icon_close);
            tb(ui, true, false, "Close All (Ctrl+Shift+W)", Action::CloseAll, icon_close_all);
            tb(ui, true, false, "Print (Ctrl+P)", Action::Print, icon_print);
            toolbar_sep(ui, &ch);
            tb(ui, has_sel, false, "Cut (Ctrl+X)", Action::Cut, icon_cut);
            tb(ui, has_sel, false, "Copy (Ctrl+C)", Action::Copy, icon_copy);
            tb(ui, true, false, "Paste (Ctrl+V)", Action::Paste, icon_paste);
            toolbar_sep(ui, &ch);
            tb(ui, can_undo, false, "Undo (Ctrl+Z)", Action::Undo, icon_undo);
            tb(ui, can_redo, false, "Redo (Ctrl+Y)", Action::Redo, icon_redo);
            toolbar_sep(ui, &ch);
            tb(ui, true, false, "Find (Ctrl+F)", Action::Find, icon_find);
            tb(ui, true, false, "Replace (Ctrl+H)", Action::Replace, icon_replace);
            toolbar_sep(ui, &ch);
            tb(ui, true, false, "Zoom In (Ctrl+Num +)", Action::ZoomIn, icon_zoom_in);
            tb(ui, true, false, "Zoom Out (Ctrl+Num -)", Action::ZoomOut, icon_zoom_out);
            toolbar_sep(ui, &ch);
            tb(ui, true, false, "Synchronize Vertical Scrolling", Action::NoOp, icon_sync_v);
            tb(ui, true, false, "Synchronize Horizontal Scrolling", Action::NoOp, icon_sync_h);
            toolbar_sep(ui, &ch);
            tb(ui, true, wrap, "Word Wrap", Action::ToggleWordWrap, icon_wrap);
            tb(ui, true, show_all, "Show All Characters", Action::ToggleShowAll, icon_pilcrow);
            toolbar_sep(ui, &ch);
            tb(ui, !recording, false, "Start Recording Macro", Action::MacroStart, icon_record);
            tb(ui, recording, false, "Stop Recording Macro", Action::MacroStop, icon_stop);
            tb(ui, can_play, false, "Playback Macro", Action::MacroPlay, icon_play);
        });
    }

    pub(crate) fn tabs(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let ch = chrome(self.dark);
        let rect = ui.max_rect();
        let p_bg = ui.painter_at(rect);
        p_bg.rect_filled(rect, 0.0, ch.tab_strip_bg);
        let font = ui_font(12.5);
        let h = rect.height();
        let n = self.docs.len();
        let plus_w = 28.0;
        let avail = (rect.width() - plus_w - 4.0).max(50.0);

        let mut widths: Vec<f32> = Vec::with_capacity(n);
        for d in &self.docs {
            let name = d.display_name();
            let tw = ui.fonts(|f| f.layout_no_wrap(name, font.clone(), ch.tab_active_fg).size().x);
            let w = (tw + 14.0 + 16.0 + 26.0 + 10.0).clamp(112.0, 250.0);
            widths.push(w);
        }
        let total: f32 = widths.iter().sum();
        if total > avail && n > 0 {
            let scale = (avail / total).max(0.35);
            for w in &mut widths {
                *w = (*w * scale).max(72.0);
            }
        }
        let mut x = rect.left() + 2.0;
        let mut geoms: Vec<(usize, Rect)> = Vec::new();
        for i in 0..n {
            let w = widths[i];
            if x + w > rect.right() - plus_w {
                break;
            }
            geoms.push((i, Rect::from_min_size(pos2(x, rect.top()), vec2(w, h))));
            x += w;
        }
        let plus_rect = Rect::from_min_size(pos2(x + 2.0, rect.top() + 3.0), vec2(22.0, h - 6.0));

        let mut clicks: Vec<Action> = Vec::new();
        for (i, tab_rect) in &geoms {
            let d = &self.docs[*i];
            let active = *i == self.active;
            let resp = ui.interact(*tab_rect, Id::new(("np_tab", d.id)), Sense::click());
            let hovered = resp.hovered();
            let p = ui.painter_at(*tab_rect);
            let bg = if active { ch.tab_active_bg } else if hovered { ch.tab_hover_bg } else { ch.tab_inactive_bg };
            p.rect_filled(*tab_rect, 0.0, bg);
            if active {
                p.rect_filled(Rect::from_min_size(tab_rect.min, vec2(tab_rect.width(), 2.0)), 0.0, ch.tab_indicator);
            } else {
                p.line_segment(
                    [pos2(tab_rect.right() - 0.5, tab_rect.top() + 3.0), pos2(tab_rect.right() - 0.5, tab_rect.bottom() - 3.0)],
                    Stroke::new(1.0, ch.tab_sep),
                );
            }
            if let Some(c) = d.tab_color {
                const TAB_COLORS: [Color32; 5] = [
                    Color32::from_rgb(0xE8, 0xB8, 0x20),
                    Color32::from_rgb(0x4C, 0xAF, 0x50),
                    Color32::from_rgb(0x42, 0xA5, 0xF5),
                    Color32::from_rgb(0xEF, 0x53, 0x50),
                    Color32::from_rgb(0xAB, 0x47, 0xBC),
                ];
                if let Some(col) = TAB_COLORS.get(c as usize) {
                    p.rect_filled(Rect::from_min_size(tab_rect.min, vec2(tab_rect.width(), 3.0)), 0.0, *col);
                }
            }
            let icon_rect = Rect::from_center_size(pos2(tab_rect.left() + 16.0, tab_rect.center().y + 1.0), vec2(14.0, 14.0));
            draw_file_icon(&p, icon_rect, d.lang, self.dark);
            let text_left = tab_rect.left() + 27.0;
            let show_close = true;
            let close_rect = Rect::from_center_size(pos2(tab_rect.right() - 12.0, tab_rect.center().y), vec2(15.0, 15.0));
            let right_reserve = 22.0;
            let max_text_w = (tab_rect.right() - right_reserve - text_left).max(8.0);
            let label = elide(ui, &d.display_name(), &font, max_text_w);
            let color = if active { ch.tab_active_fg } else { ch.tab_inactive_fg };
            let galley = ui.fonts(|f| f.layout_no_wrap(label, font.clone(), color));
            let text_clip = Rect::from_min_max(pos2(text_left, tab_rect.top()), pos2(tab_rect.right() - right_reserve, tab_rect.bottom()));
            ui.painter_at(text_clip).galley(
                pos2(text_left, tab_rect.center().y - galley.size().y * 0.5 + 0.5),
                galley,
                color,
            );
            if d.modified {
                let cx = if show_close { tab_rect.right() - 25.0 } else { tab_rect.right() - 9.0 };
                p.circle_filled(pos2(cx, tab_rect.center().y), 3.2, Color32::from_rgb(0xE8, 0x50, 0x30));
            }
            if show_close {
                let xc = if hovered { Color32::from_rgb(0xD0, 0x30, 0x30) } else { ch.tab_inactive_fg };
                draw_x(&p, close_rect, xc, 1.4);
            }
            if resp.clicked() {
                let pointer = ui.input(|inp| inp.pointer.interact_pos());
                let on_close = pointer.map(|pt| show_close && close_rect.contains(pt)).unwrap_or(false);
                if on_close {
                    clicks.push(Action::CloseTab(*i));
                } else {
                    clicks.push(Action::SwitchTo(*i));
                }
            } else if resp.middle_clicked() {
                clicks.push(Action::CloseTab(*i));
            }
        }

        // "+" new tab button
        let plus_resp = ui.interact(plus_rect, Id::new("np_tab_plus"), Sense::click());
        let pp = ui.painter_at(plus_rect);
        if plus_resp.hovered() {
            pp.rect_filled(plus_rect, 2.0, ch.hover);
            pp.rect_stroke(plus_rect, 2.0, Stroke::new(1.0, ch.hover_border));
        }
        let pc = plus_rect.center();
        let plus_color = if plus_resp.hovered() { ch.text } else { if self.dark { Color32::from_rgb(0xB0, 0xB0, 0xB0) } else { Color32::from_rgb(0x50, 0x50, 0x50) } };
        pp.line_segment([pos2(pc.x - 4.5, pc.y), pos2(pc.x + 4.5, pc.y)], Stroke::new(1.6, plus_color));
        pp.line_segment([pos2(pc.x, pc.y - 4.5), pos2(pc.x, pc.y + 4.5)], Stroke::new(1.6, plus_color));
        if plus_resp.clicked() {
            clicks.push(Action::New);
        }
        plus_resp.on_hover_text("New tab");

        // bottom hairline
        let p_all = ui.painter_at(rect);
        p_all.line_segment([pos2(rect.left(), rect.bottom() - 0.5), pos2(rect.right(), rect.bottom() - 0.5)], Stroke::new(1.0, ch.tab_sep));

        actions.extend(clicks);
    }

    pub(crate) fn status_bar(&self, ui: &mut Ui) {
        let ch = chrome(self.dark);
        let rect = ui.max_rect();
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 0.0, ch.status_bg);
        p.line_segment([pos2(rect.left(), rect.top() + 0.5), pos2(rect.right(), rect.top() + 0.5)], Stroke::new(1.0, ch.status_sep));
        let font = ui_font(12.0);
        let mut segs: Vec<(String, f32)> = Vec::new();
        if let Some(doc) = self.current() {
            let line = doc.line_of(doc.caret);
            let col = doc.col_of(doc.caret, self.cfg.tab_size);
            let pos_text = if let Some((l1, l2, c1, c2)) = self.column_block {
                let lines = l2.saturating_sub(l1) + 1;
                let cols = c2.saturating_sub(c1).max(1);
                format!("Sel: {} | {}", cols * lines, lines)
            } else if !self.multi.is_empty() {
                let ranges = self.all_edit_ranges();
                let chars: usize = ranges.iter().map(|&(a, b)| b.saturating_sub(a)).sum();
                format!("Sel: {} | {}", chars.max(1), ranges.len())
            } else {
                match doc.selection_summary() {
                    Some((chars, lines)) => format!("Sel: {} | {}", chars, lines),
                    None => format!("Pos: {}", doc.caret + 1),
                }
            };
            let items = vec![
                doc.lang.description().to_string(),
                format!("length: {}    lines: {}", doc.scintilla_length(), doc.line_count()),
                format!("Ln: {}    Col: {}", line + 1, col + 1),
                pos_text,
                doc.eol.label().to_string(),
                doc.encoding.label().to_string(),
                if self.cfg.overwrite { "OVR".to_string() } else { "INS".to_string() },
            ];
            for s in items {
                let w = ui.fonts(|f| f.layout_no_wrap(s.clone(), font.clone(), ch.status_fg).size().x);
                segs.push((s, w + 22.0));
            }
        }
        if segs.is_empty() {
            return;
        }
        let total: f32 = segs.iter().map(|(_, w)| *w).sum();
        let extra = (rect.width() - total).max(0.0);
        segs[0].1 += extra;
        let mut x = rect.left();
        for (i, (text, w)) in segs.iter().enumerate() {
            let seg_rect = Rect::from_min_size(pos2(x, rect.top()), vec2(*w, rect.height()));
            let clip = ui.painter_at(seg_rect);
            clip.text(pos2(x + 11.0, rect.center().y + 0.5), Align2::LEFT_CENTER, text, font.clone(), ch.status_fg);
            if i + 1 < segs.len() {
                p.line_segment([pos2(x + *w - 0.5, rect.top() + 4.0), pos2(x + *w - 0.5, rect.bottom() - 4.0)], Stroke::new(1.0, ch.status_sep));
            }
            x += *w;
        }
    }
}


/// Maps the original Language menu command ids to the languages NotepadX supports.
pub(crate) fn lang_for_cmd(cmd: u32) -> Option<Lang> {
    Some(match cmd {
        46016 => Lang::Normal,
        46002 => Lang::C,
        46003 => Lang::Cpp,
        46023 => Lang::CSharp,
        46010 => Lang::Css,
        46005 => Lang::Html,
        46006 => Lang::Xml,
        46004 => Lang::Java,
        46007 => Lang::JavaScript,
        46057 => Lang::Json,
        46089 => Lang::Go,
        46024 => Lang::Lua,
        46008 => Lang::Php,
        46012 => Lang::Python,
        46037 => Lang::Ruby,
        46080 => Lang::Rust,
        46020 => Lang::Sql,
        46084 => Lang::TypeScript,
        46049 => Lang::Yaml,
        46027 => Lang::Bash,
        46022 => Lang::Batch,
        46019 => Lang::Ini,
        46013 => Lang::Perl,
        46018 => Lang::MakeFile,
        46053 => Lang::PowerShell,
        46054 => Lang::R,
        46046 => Lang::Haskell,
        46051 => Lang::D,
        46026 => Lang::Fortran,
        46050 => Lang::COBOL,
        46073 => Lang::LaTeX,
        46034 => Lang::Diff,
        46048 => Lang::CMake,
        46056 => Lang::CoffeeScript,
        46087 => Lang::GDScript,
        46091 => Lang::TOML,
        46035 => Lang::Properties,
        46021 => Lang::VisualBasic,
        46030 => Lang::Tcl,
        46032 => Lang::Scheme,
        46039 => Lang::Vhdl,
        46043 => Lang::Verilog,
        46079 => Lang::Registry,
        46031 => Lang::Lisp,
        _ => return None,
    })
}

fn elide(ui: &Ui, text: &str, font: &FontId, max_w: f32) -> String {
    let full_w = ui.fonts(|f| f.layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE).size().x);
    if full_w <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let s: String = chars[..mid].iter().collect::<String>() + "…";
        let w = ui.fonts(|f| f.layout_no_wrap(s, font.clone(), Color32::WHITE).size().x);
        if w <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut s: String = chars[..lo].iter().collect();
    s.push('…');
    s
}

fn toolbar_sep(ui: &mut Ui, ch: &Chrome) {
    let (rect, _) = ui.allocate_exact_size(vec2(7.0, 28.0), Sense::hover());
    ui.painter().line_segment(
        [pos2(rect.center().x, rect.top() + 5.0), pos2(rect.center().x, rect.bottom() - 5.0)],
        Stroke::new(1.0, ch.sep),
    );
}

fn toolbar_btn(
    ui: &mut Ui,
    ch: &Chrome,
    enabled: bool,
    active: bool,
    tip: &str,
    action: Action,
    actions: &mut Vec<Action>,
    draw: fn(&Painter, Rect, bool, bool),
) {
    let (rect, resp) = ui.allocate_exact_size(vec2(29.0, 28.0), Sense::click());
    let hovered = enabled && resp.hovered();
    let p = ui.painter();
    if enabled && (hovered || active) {
        let r = rect.shrink(1.5);
        p.rect_filled(r, 2.0, if active && !hovered { ch.tool_active } else { ch.tool_hover });
        if hovered {
            p.rect_stroke(r, 2.0, Stroke::new(1.0, ch.tool_hover_border));
        }
    }
    let icon_rect = Rect::from_center_size(rect.center(), vec2(18.0, 18.0));
    draw(p, icon_rect, enabled, ch.dark);
    if enabled && resp.clicked() {
        actions.push(action);
    }
    if enabled {
        resp.on_hover_text(tip);
    } else {
        resp.on_hover_text(format!("{} (unavailable)", tip));
    }
}

fn draw_x(p: &Painter, r: Rect, color: Color32, width: f32) {
    let c = r.center();
    let s = r.width() * 0.24;
    let st = Stroke::new(width, color);
    p.line_segment([pos2(c.x - s, c.y - s), pos2(c.x + s, c.y + s)], st);
    p.line_segment([pos2(c.x - s, c.y + s), pos2(c.x + s, c.y - s)], st);
}

fn lang_color(lang: Lang) -> Color32 {
    match lang {
        Lang::Normal => Color32::from_rgb(0x9A, 0x9A, 0x9A),
        Lang::C | Lang::Cpp => Color32::from_rgb(0x3B, 0x7B, 0xD8),
        Lang::CSharp => Color32::from_rgb(0x68, 0x2A, 0x8A),
        Lang::Css => Color32::from_rgb(0x2E, 0x86, 0xC1),
        Lang::Html | Lang::Xml => Color32::from_rgb(0xE0, 0x6C, 0x20),
        Lang::Java => Color32::from_rgb(0xC0, 0x3A, 0x2A),
        Lang::JavaScript | Lang::TypeScript => Color32::from_rgb(0xE8, 0xB8, 0x20),
        Lang::Json => Color32::from_rgb(0x3A, 0x9A, 0x4A),
        Lang::Go => Color32::from_rgb(0x00, 0x8C, 0xB8),
        Lang::Lua => Color32::from_rgb(0x2A, 0x4A, 0xA0),
        Lang::Markdown => Color32::from_rgb(0x40, 0x60, 0x90),
        Lang::Php => Color32::from_rgb(0x70, 0x50, 0xA0),
        Lang::Python => Color32::from_rgb(0x3A, 0x7A, 0xB0),
        Lang::Ruby => Color32::from_rgb(0xC8, 0x30, 0x30),
        Lang::Rust => Color32::from_rgb(0xB8, 0x5A, 0x20),
        Lang::Sql => Color32::from_rgb(0xE0, 0x80, 0x20),
        Lang::Yaml => Color32::from_rgb(0xC0, 0x40, 0x60),
        Lang::Bash => Color32::from_rgb(0x3A, 0x8A, 0x4A),
        Lang::Batch => Color32::from_rgb(0x70, 0x70, 0x70),
        Lang::Ini => Color32::from_rgb(0x80, 0x80, 0x60),
        Lang::Perl => Color32::from_rgb(0x30, 0x60, 0xA0),
        Lang::MakeFile => Color32::from_rgb(0x60, 0x80, 0x40),
        Lang::PowerShell | Lang::Tcl | Lang::CMake => Color32::from_rgb(0x2A, 0x6A, 0x9A),
        Lang::R | Lang::GDScript => Color32::from_rgb(0x3A, 0x7A, 0xB0),
        Lang::Haskell | Lang::Scheme | Lang::Lisp => Color32::from_rgb(0x7A, 0x50, 0xA0),
        Lang::D | Lang::Fortran | Lang::COBOL | Lang::VisualBasic | Lang::Vhdl | Lang::Verilog => Color32::from_rgb(0xB0, 0x55, 0x30),
        Lang::LaTeX => Color32::from_rgb(0x40, 0x80, 0x50),
        Lang::Diff => Color32::from_rgb(0x60, 0x70, 0x80),
        Lang::CoffeeScript | Lang::TOML | Lang::Properties => Color32::from_rgb(0x80, 0x70, 0x40),
        Lang::Registry => Color32::from_rgb(0x70, 0x70, 0x90),
    }
}

fn draw_file_icon(p: &Painter, r: Rect, lang: Lang, dark: bool) {
    let x = |v: f32| r.left() + v * r.width() / 14.0;
    let y = |v: f32| r.top() + v * r.height() / 14.0;
    let page = Color32::from_rgb(0xFF, 0xFF, 0xFF);
    let border = if dark { Color32::from_rgb(0x80, 0x80, 0x80) } else { Color32::from_rgb(0x60, 0x60, 0x60) };
    let body = Rect::from_min_max(pos2(x(2.0), y(1.0)), pos2(x(11.5), y(13.0)));
    p.rect_filled(body, 0.0, page);
    p.rect_stroke(body, 0.0, Stroke::new(1.0, border));
    // folded corner
    let fold = Shape::convex_polygon(
        vec![pos2(x(8.5), y(1.0)), pos2(x(11.5), y(4.0)), pos2(x(8.5), y(4.0))],
        Color32::from_rgb(0xDC, 0xDC, 0xDC),
        Stroke::new(0.8, border),
    );
    p.add(fold);
    // text lines
    let lc = Color32::from_rgb(0xA8, 0xA8, 0xA8);
    for yy in [6.0, 8.0, 10.0] {
        p.line_segment([pos2(x(4.0), y(yy)), pos2(x(9.0), y(yy))], Stroke::new(0.9, lc));
    }
    if lang != Lang::Normal {
        let c = lang_color(lang);
        let badge = Rect::from_min_max(pos2(x(7.0), y(9.0)), pos2(x(13.5), y(13.5)));
        p.rect_filled(badge, 1.0, c);
        p.rect_stroke(badge, 1.0, Stroke::new(0.7, Color32::from_rgba_unmultiplied(0, 0, 0, 90)));
    }
}

// --------------------------------------------------------------------------- toolbar icons

fn palette(enabled: bool, dark: bool) -> (Color32, Color32, Color32, Color32, Color32, Color32, Color32) {
    let _ = dark;
    if enabled {
        (
            Color32::from_rgb(0x50, 0x50, 0x50),
            Color32::from_rgb(0x2F, 0x6F, 0xC0),
            Color32::from_rgb(0xF2, 0xC0, 0x3A),
            Color32::from_rgb(0xD0, 0x40, 0x40),
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            Color32::from_rgb(0x3A, 0x9A, 0x4A),
            Color32::from_rgb(0x8C, 0xC8, 0xF0),
        )
    } else {
        (
            Color32::from_rgb(0xB0, 0xB0, 0xB0),
            Color32::from_rgb(0xB8, 0xC4, 0xD4),
            Color32::from_rgb(0xE0, 0xD8, 0xB8),
            Color32::from_rgb(0xD8, 0xB8, 0xB8),
            Color32::from_rgb(0xF4, 0xF4, 0xF4),
            Color32::from_rgb(0xB8, 0xCF, 0xB8),
            Color32::from_rgb(0xD0, 0xE0, 0xF0),
        )
    }
}

fn page_icon(p: &Painter, r: Rect, g: Color32, white: Color32) {
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let body = Rect::from_min_max(pos2(x(3.5), y(1.5)), pos2(x(12.5), y(16.5)));
    p.rect_filled(body, 0.0, white);
    p.rect_stroke(body, 0.0, Stroke::new(1.2, g));
    let fold = Shape::convex_polygon(
        vec![pos2(x(9.5), y(1.5)), pos2(x(12.5), y(4.5)), pos2(x(9.5), y(4.5))],
        Color32::from_rgb(0xE0, 0xE0, 0xE0),
        Stroke::new(0.8, g),
    );
    p.add(fold);
    for yy in [8.0, 10.5, 13.0] {
        p.line_segment([pos2(x(5.5), y(yy)), pos2(x(10.5), y(yy))], Stroke::new(1.0, Color32::from_rgb(0x9A, 0x9A, 0x9A)));
    }
}

fn icon_new(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, _y, _r, white, _gr, _l) = palette(en, dark);
    page_icon(p, r, g, white);
}

fn icon_open(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, yel, _r, _w, _gr, _l) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let back = Rect::from_min_max(pos2(x(1.5), y(4.0)), pos2(x(13.5), y(11.0)));
    p.rect_filled(back, 1.0, yel);
    p.rect_stroke(back, 1.0, Stroke::new(1.0, Color32::from_rgb(0xA8, 0x80, 0x20)));
    let tab = Rect::from_min_max(pos2(x(1.5), y(2.5)), pos2(x(7.0), y(4.5)));
    p.rect_filled(tab, 0.5, yel);
    let front = Shape::convex_polygon(
        vec![pos2(x(2.5), y(6.5)), pos2(x(17.0), y(6.5)), pos2(x(15.0), y(15.5)), pos2(x(1.0), y(15.5))],
        Color32::from_rgb(0xFF, 0xDA, 0x70),
        Stroke::new(1.1, Color32::from_rgb(0xA8, 0x80, 0x20)),
    );
    p.add(front);
    let _ = g;
}

fn draw_save(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, b, _y, _r, white, _gr, _l) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let body = Rect::from_min_max(pos2(x(1.5), y(1.5)), pos2(x(16.5), y(16.5)));
    p.rect_filled(body, 1.0, b);
    p.rect_stroke(body, 1.0, Stroke::new(1.1, Color32::from_rgb(0x1F, 0x4E, 0x8C)));
    let top = Rect::from_min_max(pos2(x(5.0), y(2.0)), pos2(x(13.0), y(7.0)));
    p.rect_filled(top, 0.0, white);
    p.rect_stroke(top, 0.0, Stroke::new(0.8, g));
    let bottom = Rect::from_min_max(pos2(x(4.0), y(9.0)), pos2(x(14.0), y(16.0)));
    p.rect_filled(bottom, 0.0, white);
    p.rect_stroke(bottom, 0.0, Stroke::new(0.8, g));
    for yy in [11.5, 13.5] {
        p.line_segment([pos2(x(6.0), y(yy)), pos2(x(12.0), y(yy))], Stroke::new(1.0, g));
    }
}

fn icon_save(p: &Painter, r: Rect, en: bool, dark: bool) {
    draw_save(p, r, en, dark);
}

fn icon_save_all(p: &Painter, r: Rect, en: bool, dark: bool) {
    let back = Rect::from_min_max(pos2(r.left() + 4.0, r.top() + 4.0), pos2(r.right() - 1.0, r.bottom() - 1.0));
    draw_save(p, back, en, dark);
    let front = Rect::from_min_max(pos2(r.left() + 1.0, r.top() + 1.0), pos2(r.right() - 4.0, r.bottom() - 4.0));
    draw_save(p, front, en, dark);
}

fn draw_close_page(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, _y, red, white, _gr, _l) = palette(en, dark);
    page_icon(p, r, g, white);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let st = Stroke::new(1.8, red);
    p.line_segment([pos2(x(9.0), y(8.0)), pos2(x(14.5), y(14.0))], st);
    p.line_segment([pos2(x(9.0), y(14.0)), pos2(x(14.5), y(8.0))], st);
}

fn icon_close(p: &Painter, r: Rect, en: bool, dark: bool) {
    draw_close_page(p, r, en, dark);
}

fn icon_close_all(p: &Painter, r: Rect, en: bool, dark: bool) {
    let back = Rect::from_min_max(pos2(r.left() + 4.0, r.top() + 1.0), pos2(r.right() - 1.0, r.bottom() - 2.0));
    draw_close_page(p, back, en, dark);
    let front = Rect::from_min_max(pos2(r.left() + 1.0, r.top() + 2.0), pos2(r.right() - 4.0, r.bottom() - 1.0));
    draw_close_page(p, front, en, dark);
}

fn icon_print(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, _y, _r, white, gr, _l) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let top_paper = Rect::from_min_max(pos2(x(4.5), y(1.5)), pos2(x(13.0), y(6.0)));
    p.rect_filled(top_paper, 0.0, white);
    p.rect_stroke(top_paper, 0.0, Stroke::new(1.0, g));
    let body = Rect::from_min_max(pos2(x(1.5), y(6.0)), pos2(x(16.5), y(13.0)));
    p.rect_filled(body, 1.5, Color32::from_rgb(0xC4, 0xC4, 0xC4));
    p.rect_stroke(body, 1.5, Stroke::new(1.1, g));
    p.circle_filled(pos2(x(14.0), y(8.2)), 1.1, gr);
    let out = Rect::from_min_max(pos2(x(4.0), y(10.0)), pos2(x(13.5), y(17.0)));
    p.rect_filled(out, 0.0, white);
    p.rect_stroke(out, 0.0, Stroke::new(1.0, g));
    for yy in [12.5, 14.5] {
        p.line_segment([pos2(x(6.0), y(yy)), pos2(x(11.5), y(yy))], Stroke::new(0.9, Color32::from_rgb(0x90, 0x90, 0x90)));
    }
}

fn icon_cut(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, b, _y, _r, _w, _gr, _l) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let st = Stroke::new(1.6, g);
    p.line_segment([pos2(x(4.0), y(1.5)), pos2(x(11.5), y(11.0))], st);
    p.line_segment([pos2(x(14.0), y(1.5)), pos2(x(6.5), y(11.0))], st);
    p.circle_stroke(pos2(x(4.8), y(13.6)), 2.6, Stroke::new(1.6, b));
    p.circle_stroke(pos2(x(13.2), y(13.6)), 2.6, Stroke::new(1.6, b));
}

fn icon_copy(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, _y, _r, white, _gr, _l) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let back = Rect::from_min_max(pos2(x(5.0), y(1.5)), pos2(x(15.5), y(12.5)));
    p.rect_filled(back, 0.0, white);
    p.rect_stroke(back, 0.0, Stroke::new(1.2, g));
    let front = Rect::from_min_max(pos2(x(2.5), y(5.0)), pos2(x(13.0), y(16.5)));
    p.rect_filled(front, 0.0, white);
    p.rect_stroke(front, 0.0, Stroke::new(1.2, g));
    for yy in [8.5, 10.8, 13.0] {
        p.line_segment([pos2(x(4.5), y(yy)), pos2(x(11.0), y(yy))], Stroke::new(1.0, Color32::from_rgb(0x90, 0x90, 0x90)));
    }
}

fn icon_paste(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, _y, _r, white, _gr, _l) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let board = Rect::from_min_max(pos2(x(2.5), y(3.0)), pos2(x(15.5), y(16.5)));
    p.rect_filled(board, 1.5, Color32::from_rgb(0xC8, 0x9A, 0x5A));
    p.rect_stroke(board, 1.5, Stroke::new(1.1, Color32::from_rgb(0x8A, 0x5A, 0x20)));
    let clip = Rect::from_min_max(pos2(x(6.0), y(1.5)), pos2(x(12.0), y(4.5)));
    p.rect_filled(clip, 1.0, Color32::from_rgb(0xA8, 0xA8, 0xA8));
    p.rect_stroke(clip, 1.0, Stroke::new(1.0, g));
    let paper = Rect::from_min_max(pos2(x(5.0), y(6.5)), pos2(x(13.0), y(14.5)));
    p.rect_filled(paper, 0.0, white);
    p.rect_stroke(paper, 0.0, Stroke::new(1.0, Color32::from_rgb(0xA0, 0xA0, 0xA0)));
    for yy in [9.0, 11.0, 13.0] {
        p.line_segment([pos2(x(6.5), y(yy)), pos2(x(11.5), y(yy))], Stroke::new(0.9, Color32::from_rgb(0x90, 0x90, 0x90)));
    }
}

fn draw_undo_redo(p: &Painter, r: Rect, en: bool, dark: bool, mirror: bool) {
    let (g, b, _y, _r, _w, _gr, _l) = palette(en, dark);
    let _ = g;
    let x = |v: f32| {
        let vv = if mirror { 18.0 - v } else { v };
        r.left() + vv * r.width() / 18.0
    };
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let st = Stroke::new(2.0, b);
    p.add(Shape::line(vec![pos2(x(15.0), y(12.5)), pos2(x(13.5), y(8.0)), pos2(x(9.5), y(5.8)), pos2(x(4.8), y(7.8))], st));
    p.line_segment([pos2(x(8.2), y(3.6)), pos2(x(4.2), y(8.0))], st);
    p.line_segment([pos2(x(4.2), y(8.0)), pos2(x(9.2), y(11.2))], st);
}

fn icon_undo(p: &Painter, r: Rect, en: bool, dark: bool) {
    draw_undo_redo(p, r, en, dark, false);
}
fn icon_redo(p: &Painter, r: Rect, en: bool, dark: bool) {
    draw_undo_redo(p, r, en, dark, true);
}

fn draw_find(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, _y, _r, _w, _gr, lens) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let body = if en { Color32::from_rgb(0x4A, 0x4A, 0x4A) } else { Color32::from_rgb(0xB8, 0xB8, 0xB8) };
    let st = Stroke::new(1.0, g);
    // eyepieces
    p.rect_filled(Rect::from_min_max(pos2(x(2.5), y(2.0)), pos2(x(7.0), y(6.5))), 1.2, body);
    p.rect_filled(Rect::from_min_max(pos2(x(11.0), y(2.0)), pos2(x(15.5), y(6.5))), 1.2, body);
    // barrels
    p.rect_filled(Rect::from_min_max(pos2(x(1.8), y(6.0)), pos2(x(8.0), y(14.5))), 2.2, body);
    p.rect_filled(Rect::from_min_max(pos2(x(10.0), y(6.0)), pos2(x(16.2), y(14.5))), 2.2, body);
    // bridge
    p.rect_filled(Rect::from_min_max(pos2(x(7.5), y(8.0)), pos2(x(10.5), y(10.8))), 0.0, body);
    // lenses
    p.circle_filled(pos2(x(4.9), y(13.0)), 2.1, lens);
    p.circle_filled(pos2(x(13.1), y(13.0)), 2.1, lens);
    p.circle_stroke(pos2(x(4.9), y(13.0)), 2.1, st);
    p.circle_stroke(pos2(x(13.1), y(13.0)), 2.1, st);
}

fn icon_find(p: &Painter, r: Rect, en: bool, dark: bool) {
    draw_find(p, r, en, dark);
}

fn icon_replace(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, y, _r, _w, _gr, _l) = palette(en, dark);
    let small = Rect::from_min_max(pos2(r.left() - 1.5, r.top() - 1.5), pos2(r.right() - 4.0, r.bottom() - 4.0));
    draw_find(p, small, en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let yy = |v: f32| r.top() + v * r.height() / 18.0;
    let st = Stroke::new(3.0, y);
    p.line_segment([pos2(x(10.0), yy(15.5)), pos2(x(16.0), yy(9.5))], st);
    p.line_segment([pos2(x(16.5), yy(9.0)), pos2(x(16.5), yy(11.5))], Stroke::new(2.2, g));
}

fn draw_zoom(p: &Painter, r: Rect, en: bool, dark: bool, plus: bool) {
    let (g, b, _y, _r, _w, _gr, lens) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    p.circle_filled(pos2(x(7.8), y(7.8)), 5.4, lens);
    p.circle_stroke(pos2(x(7.8), y(7.8)), 5.4, Stroke::new(1.8, b));
    p.line_segment([pos2(x(11.8), y(11.8)), pos2(x(16.2), y(16.2))], Stroke::new(2.6, Color32::from_rgb(0x7A, 0x4A, 0x20)));
    let st = Stroke::new(1.8, g);
    p.line_segment([pos2(x(5.4), y(7.8)), pos2(x(10.2), y(7.8))], st);
    if plus {
        p.line_segment([pos2(x(7.8), y(5.4)), pos2(x(7.8), y(10.2))], st);
    }
}

fn icon_zoom_in(p: &Painter, r: Rect, en: bool, dark: bool) {
    draw_zoom(p, r, en, dark, true);
}
fn icon_zoom_out(p: &Painter, r: Rect, en: bool, dark: bool) {
    draw_zoom(p, r, en, dark, false);
}

fn icon_sync_v(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, b, _y, _r, white, _gr, _l) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let st = Stroke::new(1.0, g);
    for (a, bb) in [(1.5, 7.0), (11.0, 16.5)] {
        let rr = Rect::from_min_max(pos2(x(a), y(2.0)), pos2(x(bb), y(9.5)));
        p.rect_filled(rr, 0.0, white);
        p.rect_stroke(rr, 0.0, st);
    }
    let bst = Stroke::new(1.8, b);
    p.line_segment([pos2(x(9.0), y(10.0)), pos2(x(9.0), y(16.0))], bst);
    p.line_segment([pos2(x(6.8), y(12.2)), pos2(x(9.0), y(10.0))], bst);
    p.line_segment([pos2(x(11.2), y(12.2)), pos2(x(9.0), y(10.0))], bst);
    p.line_segment([pos2(x(6.8), y(13.8)), pos2(x(9.0), y(16.0))], bst);
    p.line_segment([pos2(x(11.2), y(13.8)), pos2(x(9.0), y(16.0))], bst);
}

fn icon_sync_h(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, b, _y, _r, white, _gr, _l) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let st = Stroke::new(1.0, g);
    for (a, bb) in [(1.5, 9.0), (10.0, 17.0)] {
        let rr = Rect::from_min_max(pos2(x(a), y(1.5)), pos2(x(bb), y(7.0)));
        p.rect_filled(rr, 0.0, white);
        p.rect_stroke(rr, 0.0, st);
    }
    let bst = Stroke::new(1.8, b);
    p.line_segment([pos2(x(2.5), y(13.0)), pos2(x(15.5), y(13.0))], bst);
    p.line_segment([pos2(x(4.7), y(10.8)), pos2(x(2.5), y(13.0))], bst);
    p.line_segment([pos2(x(4.7), y(15.2)), pos2(x(2.5), y(13.0))], bst);
    p.line_segment([pos2(x(13.3), y(10.8)), pos2(x(15.5), y(13.0))], bst);
    p.line_segment([pos2(x(13.3), y(15.2)), pos2(x(15.5), y(13.0))], bst);
}

fn icon_wrap(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, b, _y, _r, _w, _gr, _l) = palette(en, dark);
    let x = |v: f32| r.left() + v * r.width() / 18.0;
    let y = |v: f32| r.top() + v * r.height() / 18.0;
    let st = Stroke::new(1.8, b);
    p.line_segment([pos2(x(2.0), y(4.0)), pos2(x(16.0), y(4.0))], st);
    p.line_segment([pos2(x(2.0), y(8.0)), pos2(x(12.0), y(8.0))], st);
    p.add(Shape::line(vec![pos2(x(12.0), y(8.0)), pos2(x(15.5), y(10.5)), pos2(x(15.5), y(13.0)), pos2(x(12.5), y(15.0)), pos2(x(8.0), y(15.0))], st));
    p.line_segment([pos2(x(10.2), y(12.8)), pos2(x(8.0), y(15.0))], st);
    p.line_segment([pos2(x(10.2), y(17.2)), pos2(x(8.0), y(15.0))], st);
    let _ = g;
}

fn icon_pilcrow(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, _y, _r, _w, _gr, _l) = palette(en, dark);
    let color = if en { if dark { Color32::from_rgb(0xD0, 0xD0, 0xC0) } else { Color32::from_rgb(0x40, 0x40, 0x70) } } else { g };
    p.text(r.center(), Align2::CENTER_CENTER, "¶", ui_bold(16.0), color);
}

fn icon_record(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (_g, _b, _y, red, _w, _gr, _l) = palette(en, dark);
    p.circle_filled(r.center(), 5.4, red);
    p.circle_stroke(r.center(), 5.4, Stroke::new(1.0, Color32::from_rgb(0x80, 0x20, 0x20)));
}

fn icon_stop(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (g, _b, _y, _r, _w, _gr, _l) = palette(en, dark);
    let sq = Rect::from_center_size(r.center(), vec2(10.0, 10.0));
    p.rect_filled(sq, 1.0, g);
    p.rect_stroke(sq, 1.0, Stroke::new(1.0, if en { Color32::from_rgb(0x30, 0x30, 0x30) } else { g }));
}

fn icon_play(p: &Painter, r: Rect, en: bool, dark: bool) {
    let (_g, _b, _y, _r, _w, gr, _l) = palette(en, dark);
    let c = r.center();
    let tri = Shape::convex_polygon(
        vec![pos2(c.x - 4.0, c.y - 5.5), pos2(c.x + 5.5, c.y), pos2(c.x - 4.0, c.y + 5.5)],
        gr,
        Stroke::new(1.0, Color32::from_rgb(0x20, 0x60, 0x30)),
    );
    p.add(tri);
}

#[cfg(test)]
mod menu_tests {
    use super::*;
    use crate::app::NotepadX;
    use eframe::egui::{self, pos2, vec2, Event, Frame, PointerButton, Pos2, RawInput, Rect};

    struct Harness {
        ctx: egui::Context,
        app: NotepadX,
        time: f64,
    }

    impl Harness {
        fn new() -> Self {
            let ctx = egui::Context::default();
            let app = NotepadX::new_for_test(&ctx);
            // One extra frame so fonts/styles are laid out.
            let mut h = Harness { ctx, app, time: 0.0 };
            h.frame(vec![]);
            h
        }

        fn frame(&mut self, events: Vec<Event>) -> Vec<Action> {
            self.time += 0.02;
            #[allow(deprecated)]
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1120.0, 720.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let mut actions: Vec<Action> = Vec::new();
            let app = &self.app;
            let _ = self.ctx.run(input, |ctx| {
                egui::TopBottomPanel::top("np_menubar")
                    .exact_height(25.0)
                    .frame(Frame::none().fill(Color32::from_rgb(0xF0, 0xF0, 0xF0)).inner_margin(Margin {
                        left: 4.0,
                        right: 4.0,
                        top: 1.0,
                        bottom: 1.0,
                    }))
                    .show(ctx, |ui| {
                        app.menu_bar(ui, &mut actions);
                    });
            });
            actions
        }

        fn move_to(&mut self, x: f32, y: f32) {
            self.frame(vec![Event::PointerMoved(pos2(x, y))]);
        }

        fn click(&mut self, x: f32, y: f32) -> Vec<Action> {
            self.frame(vec![Event::PointerMoved(pos2(x, y))]);
            let mut acts = self.frame(vec![Event::PointerButton {
                pos: pos2(x, y),
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }]);
            acts.extend(self.frame(vec![Event::PointerButton {
                pos: pos2(x, y),
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }]));
            acts
        }

        fn state(&self) -> MenuHoverState {
            self.ctx
                .data_mut(|d| d.get_temp::<MenuHoverState>(Id::new(MENU_STATE_ID)))
                .unwrap_or_default()
        }

        /// X centres of the top-level labels, computed the same way the menu bar lays them out.
        fn bar_centers(&self) -> Vec<f32> {
            let mut out = Vec::new();
            let mut x = 4.0;
            for &(label, _, _) in TOP_MENUS {
                let tw = self
                    .ctx
                    .fonts(|f| f.layout_no_wrap(label.to_string(), ui_font(12.5), Color32::BLACK).size().x);
                let w = (tw + 17.0).ceil();
                out.push(x + w / 2.0);
                x += w + 1.0;
            }
            out
        }
    }

    fn rows_height(items: &[MenuNode]) -> f32 {
        items
            .iter()
            .map(|n| match n {
                MenuNode::Sep => 7.0,
                _ => 22.0,
            })
            .sum()
    }

    #[test]
    fn menu_opens_closes_and_runs_leaf_actions() {
        let mut h = Harness::new();
        // Click "File" in the menu bar.
        h.click(20.0, 12.0);
        let st = h.state();
        assert_eq!(st.open, Some(0), "File menu should be open");
        assert!(st.root_rect.width() > 100.0);

        // Click "New" (first row of the File dropdown).
        let acts = h.click(st.root_rect.left() + 60.0, st.root_rect.top() + 14.0);
        assert!(acts.iter().any(|a| matches!(a, Action::New)), "clicking New should emit Action::New, got {:?}", acts);
        assert_eq!(h.state().open, None, "menu closes after choosing an item");
    }

    #[test]
    fn submenu_flies_out_on_hover_stays_open_and_runs_its_items() {
        let mut h = Harness::new();
        h.click(20.0, 12.0);
        let root = h.state().root_rect;
        assert_eq!(h.state().open, Some(0));

        // Row 2 of the File menu is "Open Containing Folder" (a submenu parent).
        let row_y = root.top() + 3.0 + 2.0 * 22.0 + 11.0;
        h.move_to(root.left() + 100.0, row_y);
        let st = h.state();
        assert_eq!(st.path, vec![2], "hovering the submenu row opens its fly-out");
        assert_eq!(st.flyouts.len(), 1);
        let fly = st.flyouts[0];
        assert!(fly.width() > 50.0);

        // Moving into the fly-out keeps it open (even though the parent row is no longer hovered).
        h.move_to(fly.center().x, row_y);
        assert_eq!(h.state().path, vec![2], "fly-out stays open while the pointer is inside it");
        // Moving to a blank spot inside the dropdown closes the fly-out again.
        h.move_to(root.left() + 100.0, root.bottom() - 8.0);
        assert!(h.state().path.is_empty(), "fly-out closes when another row is hovered");
    }

    /// Y centre of the row called `label` inside a popup whose frame rect is `root`, plus its
    /// index among the items (separators are 7 px high, rows 22 px).
    fn row_center(items: &[MenuNode], label: &str, root: Rect) -> (f32, usize) {
        let mut y = root.top() + 3.0;
        for (idx, node) in items.iter().enumerate() {
            match node {
                MenuNode::Sep => y += 7.0,
                MenuNode::Item { label: l, .. } | MenuNode::Sub { label: l, .. } => {
                    if *l == label {
                        return (y + 11.0, idx);
                    }
                    y += 22.0;
                }
            }
        }
        panic!("menu row {:?} not found", label);
    }

    #[test]
    fn flyout_item_click_runs_action_and_closes_menu() {
        let mut h = Harness::new();
        // Open the View menu (fourth top-level label) and hover its "Zoom" submenu row.
        h.click(150.0, 12.0);
        let st = h.state();
        assert_eq!(st.open, Some(3), "View menu should be open");
        let root = st.root_rect;
        let (zoom_y, zoom_idx) = row_center(TOP_MENUS[3].1, "Zoom", root);
        h.move_to(root.left() + 60.0, zoom_y);
        let st = h.state();
        assert_eq!(st.path, vec![zoom_idx], "hovering Zoom opens its fly-out");
        let fly = st.flyouts[0];
        // Move into the fly-out and click its first item ("Zoom In").
        h.move_to(fly.left() + 40.0, zoom_y);
        assert_eq!(h.state().path, vec![zoom_idx], "Zoom fly-out stays open under the pointer");
        let acts = h.click(fly.left() + 40.0, zoom_y);
        assert!(acts.iter().any(|a| matches!(a, Action::ZoomIn)), "clicking Zoom In should emit Action::ZoomIn, got {:?}", acts);
        assert_eq!(h.state().open, None, "menu closes after choosing a fly-out item");
    }

    #[test]
    fn escape_click_outside_and_bar_clicks_close_the_menu() {
        let mut h = Harness::new();
        // Escape closes.
        h.click(20.0, 12.0);
        assert_eq!(h.state().open, Some(0));
        h.frame(vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        assert_eq!(h.state().open, None, "Escape closes the menu");

        // Clicking far away closes, and does not run any menu action.
        h.click(20.0, 12.0);
        let acts = h.click(600.0, 400.0);
        assert!(acts.is_empty());
        assert_eq!(h.state().open, None, "clicking outside closes the menu");

        // Clicking the open label again toggles it closed.
        h.click(20.0, 12.0);
        assert_eq!(h.state().open, Some(0));
        h.click(20.0, 12.0);
        assert_eq!(h.state().open, None, "clicking the open menu label closes it");

        // Hovering another label while open switches menus immediately.
        h.click(20.0, 12.0);
        h.move_to(150.0, 12.0);
        assert_eq!(h.state().open, Some(3), "hovering another menu label switches to it");
    }

    #[test]
    fn every_dropdown_sizes_to_its_own_content_without_clipping() {
        // Regression: all dropdowns shared one Area id, so each menu inherited the previous
        // menu's remembered size, got squeezed into a shorter viewport and showed a scrollbar
        // (e.g. opening "?" right after the short "Window" menu).
        let mut h = Harness::new();
        let centers = h.bar_centers();
        assert_eq!(centers.len(), TOP_MENUS.len());
        let max_viewport = MENU_SCROLL_H; // menu_scroll_h() clamps to 646 px at 1120x720
        for (i, &cx) in centers.iter().enumerate() {
            h.click(cx, 12.0);
            let st = h.state();
            assert_eq!(st.open, Some(i), "menu {} should open", i);
            let (_, items, hint) = TOP_MENUS[i];
            let rows = if hint == "windows" {
                let end = if matches!(items.last(), Some(MenuNode::Sep)) { items.len() - 1 } else { items.len() };
                // one open-document row + separator + the static items
                rows_height(&items[..end]) + 22.0 + 7.0
            } else {
                rows_height(items)
            };
            let expected = (rows + 6.0).min(max_viewport + 6.0);
            let got = st.root_rect.height();
            assert!(
                (got - expected).abs() <= 2.5,
                "menu {} ({:?}) popup height {} does not match its content ({}); a wrong size means clipping / scrollbar",
                i,
                TOP_MENUS[i].0,
                got,
                expected
            );
            // Close it again via the same label.
            h.click(cx, 12.0);
            assert_eq!(h.state().open, None, "menu {} should close", i);
        }
    }

    #[test]
    fn reopening_a_short_menu_then_a_long_one_does_not_leak_sizes() {
        let mut h = Harness::new();
        let centers = h.bar_centers();
        // "Window" (short) then "?" (Help) — the exact sequence that showed a stray scrollbar.
        let window = TOP_MENUS.iter().position(|(l, _, _)| *l == "Window").unwrap();
        let help = TOP_MENUS.iter().position(|(l, _, _)| *l == "?").unwrap();
        h.click(centers[window], 12.0);
        assert_eq!(h.state().open, Some(window));
        h.click(centers[help], 12.0); // press on another bar label switches directly
        let st = h.state();
        assert_eq!(st.open, Some(help), "pressing the ? label switches to the Help menu");
        let expected = rows_height(TOP_MENUS[help].1) + 6.0;
        assert!(
            (st.root_rect.height() - expected).abs() <= 2.5,
            "Help menu height {} != {}",
            st.root_rect.height(),
            expected
        );
    }
}
