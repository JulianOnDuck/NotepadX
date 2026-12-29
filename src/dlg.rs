// Windows-style dialog chrome and controls used by every NotepadX dialog so they share one
// visual standard (title bar, borders, button sizes, colours, tabs).
use crate::app::ui_font;
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, Context, Frame, Id, Layout, Margin, Pos2, Rect, Response, RichText, Sense, Stroke,
    TextEdit, Ui, Window,
};

#[derive(Clone, Copy)]
pub struct DlgPal {
    pub bg: Color32,
    pub title_bg: Color32,
    pub title_fg: Color32,
    pub fg: Color32,
    pub disabled: Color32,
    pub btn_bg: Color32,
    pub btn_hover: Color32,
    pub btn_pressed: Color32,
    pub btn_border: Color32,
    pub accent: Color32,
    pub input_bg: Color32,
    pub input_border: Color32,
    pub tab_bg: Color32,
    pub tab_active: Color32,
    pub tab_border: Color32,
    pub sep: Color32,
    pub check_bg: Color32,
    pub status_ok: Color32,
    pub status_err: Color32,
    pub dark: bool,
}

impl DlgPal {
    pub fn new(dark: bool) -> Self {
        if dark {
            DlgPal {
                bg: Color32::from_rgb(0x2D, 0x2D, 0x2D),
                title_bg: Color32::from_rgb(0x20, 0x20, 0x20),
                title_fg: Color32::from_rgb(0xDC, 0xDC, 0xCC),
                fg: Color32::from_rgb(0xDC, 0xDC, 0xCC),
                disabled: Color32::from_rgb(0x7A, 0x7A, 0x7A),
                btn_bg: Color32::from_rgb(0x3A, 0x3A, 0x3A),
                btn_hover: Color32::from_rgb(0x4A, 0x4A, 0x4A),
                btn_pressed: Color32::from_rgb(0x2A, 0x5A, 0x82),
                btn_border: Color32::from_rgb(0x55, 0x55, 0x55),
                accent: Color32::from_rgb(0x60, 0x9A, 0xD0),
                input_bg: Color32::from_rgb(0x1E, 0x1E, 0x1E),
                input_border: Color32::from_rgb(0x5A, 0x5A, 0x5A),
                tab_bg: Color32::from_rgb(0x33, 0x33, 0x33),
                tab_active: Color32::from_rgb(0x3F, 0x3F, 0x3F),
                tab_border: Color32::from_rgb(0x55, 0x55, 0x55),
                sep: Color32::from_rgb(0x45, 0x45, 0x45),
                check_bg: Color32::from_rgb(0x1E, 0x1E, 0x1E),
                status_ok: Color32::from_rgb(0x9C, 0xD0, 0x9C),
                status_err: Color32::from_rgb(0xE0, 0x6A, 0x6A),
                dark,
            }
        } else {
            DlgPal {
                bg: Color32::from_rgb(0xF0, 0xF0, 0xF0),
                title_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                title_fg: Color32::BLACK,
                fg: Color32::BLACK,
                disabled: Color32::from_rgb(0x9A, 0x9A, 0x9A),
                btn_bg: Color32::from_rgb(0xE1, 0xE1, 0xE1),
                btn_hover: Color32::from_rgb(0xE5, 0xF1, 0xFB),
                btn_pressed: Color32::from_rgb(0xCC, 0xE4, 0xF7),
                btn_border: Color32::from_rgb(0xAD, 0xAD, 0xAD),
                accent: Color32::from_rgb(0x00, 0x78, 0xD7),
                input_bg: Color32::WHITE,
                input_border: Color32::from_rgb(0x7A, 0x7A, 0x7A),
                tab_bg: Color32::from_rgb(0xE6, 0xE6, 0xE6),
                tab_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                tab_border: Color32::from_rgb(0xAD, 0xAD, 0xAD),
                sep: Color32::from_rgb(0xD0, 0xD0, 0xD0),
                check_bg: Color32::WHITE,
                status_ok: Color32::from_rgb(0x00, 0x60, 0x00),
                status_err: Color32::from_rgb(0xD0, 0x20, 0x20),
                dark,
            }
        }
    }
}

/// Draws a dialog window with a left-aligned title, a close button at the right and a fixed body
/// area. Returns (close_requested, body_result).
pub fn win_dialog<R>(
    ctx: &Context,
    dark: bool,
    id: &str,
    title: &str,
    w: f32,
    h: f32,
    offset: [f32; 2],
    add: impl FnOnce(&mut Ui, &DlgPal) -> R,
) -> (bool, R) {
    let dp = DlgPal::new(dark);
    let mut close = false;
    let resp = Window::new(title)
        .id(Id::new(id))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .fixed_size(vec2(w, h))
        .anchor(Align2::CENTER_CENTER, offset)
        .frame(Frame::none().fill(dp.bg).stroke(Stroke::new(1.0, dp.tab_border)).inner_margin(Margin::same(0.0)))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let (bar_rect, _) = ui.allocate_exact_size(vec2(w - 2.0, 31.0), Sense::hover());
            let p = ui.painter();
            p.rect_filled(bar_rect, 0.0, dp.title_bg);
            p.line_segment(
                [pos2(bar_rect.left(), bar_rect.bottom() - 0.5), pos2(bar_rect.right(), bar_rect.bottom() - 0.5)],
                Stroke::new(1.0, dp.sep),
            );
            p.text(pos2(bar_rect.left() + 11.0, bar_rect.center().y), Align2::LEFT_CENTER, title, ui_font(13.0), dp.title_fg);
            let x_rect = Rect::from_min_max(pos2(bar_rect.right() - 46.0, bar_rect.top()), bar_rect.max);
            let x_resp = ui.interact(x_rect, ui.id().with("dlg_close"), Sense::click());
            let p = ui.painter();
            if x_resp.hovered() {
                p.rect_filled(x_rect, 0.0, Color32::from_rgb(0xE8, 0x11, 0x23));
            }
            let c = x_rect.center();
            let xc = if x_resp.hovered() { Color32::WHITE } else { dp.title_fg };
            let st = Stroke::new(1.25, xc);
            p.line_segment([pos2(c.x - 4.5, c.y - 4.5), pos2(c.x + 4.5, c.y + 4.5)], st);
            p.line_segment([pos2(c.x - 4.5, c.y + 4.5), pos2(c.x + 4.5, c.y - 4.5)], st);
            if x_resp.clicked() {
                close = true;
            }
            let inner = Frame::none()
                .inner_margin(Margin { left: 12.0, right: 12.0, top: 10.0, bottom: 10.0 })
                .show(ui, |ui| {
                    ui.set_width(w - 2.0 - 24.0);
                    ui.set_height(h - 2.0 - 31.0 - 20.0);
                    add(ui, &dp)
                });
            inner.inner
        });
    let value = resp.and_then(|r| r.inner).unwrap_or_else(|| panic!("dialog {id} closed unexpectedly"));
    (close, value)
}

/// Standard push button (23-25 px high in the original dialogs).
pub fn wbtn(ui: &mut Ui, dp: &DlgPal, label: &str, w: f32, h: f32, enabled: bool, primary: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    let hovered = enabled && resp.hovered();
    let pressed = enabled && resp.is_pointer_button_down_on();
    let bg = if !enabled {
        dp.btn_bg
    } else if pressed {
        dp.btn_pressed
    } else if hovered {
        dp.btn_hover
    } else {
        dp.btn_bg
    };
    let border = if enabled && (hovered || pressed || primary) { dp.accent } else { dp.btn_border };
    p.rect_filled(rect, 2.0, bg);
    p.rect_stroke(rect, 2.0, Stroke::new(1.0, border));
    if primary && enabled && !pressed {
        let inner = rect.shrink(2.5);
        let soft = Color32::from_rgba_unmultiplied(dp.accent.r(), dp.accent.g(), dp.accent.b(), 110);
        p.rect_stroke(inner, 1.5, Stroke::new(1.0, soft));
    }
    let fg = if enabled { dp.fg } else { dp.disabled };
    let tw = ui.fonts(|f| f.layout_no_wrap(label.to_string(), ui_font(12.0), fg).size().x);
    let font_px = if tw > w - 10.0 { (12.0 * (w - 10.0) / tw).max(9.5) } else { 12.0 };
    p.text(rect.center(), Align2::CENTER_CENTER, label, ui_font(font_px), fg);
    enabled && resp.clicked()
}

/// Check box drawn in the classic Windows style. Returns true when toggled.
pub fn wcheck(ui: &mut Ui, dp: &DlgPal, checked: &mut bool, label: &str, enabled: bool) -> bool {
    let font = ui_font(12.5);
    let tw = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), dp.fg).size().x);
    let w = tw + 22.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 19.0), if enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    let hovered = enabled && resp.hovered();
    let box_r = Rect::from_min_size(pos2(rect.left() + 1.0, rect.center().y - 6.5), vec2(13.0, 13.0));
    p.rect_filled(box_r, 1.0, dp.check_bg);
    p.rect_stroke(box_r, 1.0, Stroke::new(1.0, if hovered { dp.accent } else if enabled { Color32::from_rgb(0x5A, 0x5A, 0x5A) } else { dp.btn_border }));
    if *checked {
        let st = Stroke::new(1.7, if enabled { dp.fg } else { dp.disabled });
        p.line_segment([pos2(box_r.left() + 2.6, box_r.center().y + 0.2), pos2(box_r.left() + 5.4, box_r.center().y + 3.2)], st);
        p.line_segment([pos2(box_r.left() + 5.4, box_r.center().y + 3.2), pos2(box_r.left() + 10.4, box_r.center().y - 3.2)], st);
    }
    let fg = if enabled { dp.fg } else { dp.disabled };
    p.text(pos2(rect.left() + 19.0, rect.center().y), Align2::LEFT_CENTER, label, font, fg);
    if enabled && resp.clicked() {
        *checked = !*checked;
        true
    } else {
        false
    }
}

/// Radio button drawn in the classic Windows style. Returns true when clicked.
pub fn wradio(ui: &mut Ui, dp: &DlgPal, selected: bool, label: &str, enabled: bool) -> bool {
    let font = ui_font(12.5);
    let tw = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), dp.fg).size().x);
    let w = tw + 22.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 19.0), if enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    let hovered = enabled && resp.hovered();
    let c = pos2(rect.left() + 7.5, rect.center().y);
    p.circle_filled(c, 6.5, dp.check_bg);
    p.circle_stroke(c, 6.5, Stroke::new(1.0, if hovered { dp.accent } else if enabled { Color32::from_rgb(0x5A, 0x5A, 0x5A) } else { dp.btn_border }));
    if selected {
        p.circle_filled(c, 3.0, if enabled { dp.fg } else { dp.disabled });
    }
    let fg = if enabled { dp.fg } else { dp.disabled };
    p.text(pos2(rect.left() + 19.0, rect.center().y), Align2::LEFT_CENTER, label, font, fg);
    enabled && resp.clicked()
}

/// Tab strip. `tabs` holds (label, enabled); returns the clicked tab index, if any.
pub fn wtabs(ui: &mut Ui, dp: &DlgPal, tabs: &[(&str, bool)], active: usize) -> Option<usize> {
    let font = ui_font(12.5);
    let h = 26.0;
    let mut widths: Vec<f32> = Vec::new();
    for (label, _) in tabs {
        let tw = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), dp.fg).size().x);
        widths.push(tw + 26.0);
    }
    let total: f32 = widths.iter().sum::<f32>() + 2.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let p = ui.painter();
    // baseline under inactive tabs
    p.line_segment([pos2(rect.left(), rect.bottom() - 0.5), pos2(rect.left() + total.max(rect.width()), rect.bottom() - 0.5)], Stroke::new(1.0, dp.tab_border));
    let mut x = rect.left() + 1.0;
    let mut clicked = None;
    for (i, (label, enabled)) in tabs.iter().enumerate() {
        let w = widths[i];
        let is_active = i == active;
        let top = if is_active { rect.top() } else { rect.top() + 2.0 };
        let tab_rect = Rect::from_min_max(pos2(x, top), pos2(x + w, rect.bottom()));
        let resp = ui.interact(tab_rect, ui.id().with(("wtab", i, label)), if *enabled { Sense::click() } else { Sense::hover() });
        let hovered = *enabled && !is_active && resp.hovered();
        p.rect_filled(tab_rect, 0.0, if is_active { dp.tab_active } else if hovered { dp.btn_hover } else { dp.tab_bg });
        let st = Stroke::new(1.0, if is_active { dp.accent } else { dp.tab_border });
        // top + side borders
        p.line_segment([pos2(tab_rect.left() + 0.5, tab_rect.top()), pos2(tab_rect.right() - 0.5, tab_rect.top())], Stroke::new(if is_active { 2.0 } else { 1.0 }, if is_active { Color32::from_rgb(0xFA, 0xAA, 0x3C) } else { st.color }));
        p.line_segment([pos2(tab_rect.left() + 0.5, tab_rect.top()), pos2(tab_rect.left() + 0.5, tab_rect.bottom())], st);
        p.line_segment([pos2(tab_rect.right() - 0.5, tab_rect.top()), pos2(tab_rect.right() - 0.5, tab_rect.bottom())], st);
        if is_active {
            // cover the baseline below the active tab
            p.line_segment([pos2(tab_rect.left() + 1.5, tab_rect.bottom() - 0.5), pos2(tab_rect.right() - 1.5, tab_rect.bottom() - 0.5)], Stroke::new(1.5, dp.tab_active));
        }
        let fg = if !*enabled { dp.disabled } else { dp.fg };
        p.text(pos2(tab_rect.center().x, tab_rect.center().y + 0.5), Align2::CENTER_CENTER, *label, font.clone(), fg);
        if *enabled && resp.clicked() {
            clicked = Some(i);
        }
        x += w;
    }
    clicked
}

/// Label with fixed width so field columns line up.
pub fn wlabel(ui: &mut Ui, dp: &DlgPal, text: &str, w: f32, h: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, text, ui_font(12.5), dp.fg);
    rect
}

/// Single-line text field with the dialog palette applied.
pub fn wfield(ui: &mut Ui, dp: &DlgPal, value: &mut String, w: f32, focus: bool, hint: &str) -> Response {
    let mut st = (**ui.style()).clone();
    st.visuals.extreme_bg_color = dp.input_bg;
    st.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, dp.input_border);
    st.visuals.widgets.inactive.bg_fill = dp.input_bg;
    st.visuals.widgets.inactive.weak_bg_fill = dp.input_bg;
    st.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, dp.accent);
    st.visuals.widgets.active.bg_stroke = Stroke::new(1.0, dp.accent);
    st.visuals.widgets.inactive.rounding = 0.0.into();
    st.visuals.widgets.hovered.rounding = 0.0.into();
    st.visuals.widgets.active.rounding = 0.0.into();
    st.visuals.override_text_color = Some(dp.fg);
    st.visuals.selection.bg_fill = Color32::from_rgb(0xCC, 0xE8, 0xFF);
    st.visuals.selection.stroke = Stroke::new(1.0, Color32::from_rgb(0x33, 0x99, 0xFF));
    let resp = ui
        .scope(|ui| {
            ui.set_style(st);
            let te = TextEdit::singleline(value)
                .desired_width(w)
                .font(ui_font(13.0))
                .margin(Margin::symmetric(4.0, 3.0))
                .hint_text(RichText::new(hint).color(dp.disabled));
            ui.add(te)
        })
        .inner;
    if focus {
        resp.request_focus();
    }
    resp
}

/// Small dropdown button (history arrow) drawn next to the find/replace fields.
pub fn warrow(ui: &mut Ui, dp: &DlgPal, w: f32, h: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let p = ui.painter();
    let hovered = resp.hovered();
    p.rect_filled(rect, 0.0, if hovered { dp.btn_hover } else { dp.btn_bg });
    p.rect_stroke(rect, 0.0, Stroke::new(1.0, if hovered { dp.accent } else { dp.btn_border }));
    let c = rect.center();
    let st = Stroke::new(1.4, dp.fg);
    p.line_segment([pos2(c.x - 3.5, c.y - 1.5), pos2(c.x, c.y + 2.0)], st);
    p.line_segment([pos2(c.x, c.y + 2.0), pos2(c.x + 3.5, c.y - 1.5)], st);
    resp.clicked()
}

/// A horizontal row helper: lays out children left to right with zero extra spacing, vertically
/// centered within the row height.
pub fn wrow<R>(ui: &mut Ui, height: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(vec2(ui.available_width(), height), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        add(ui)
    })
    .inner
}

/// Group box with an etched border and a caption sitting on the top border.
pub fn wgroup<R>(ui: &mut Ui, dp: &DlgPal, title: &str, w: f32, h: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let font = ui_font(12.0);
    let tw = ui.fonts(|f| f.layout_no_wrap(title.to_string(), font.clone(), dp.fg).size().x);
    let resp = Frame::none()
        .stroke(Stroke::new(1.0, dp.tab_border))
        .rounding(2.0)
        .inner_margin(Margin { left: 8.0, right: 8.0, top: 8.0, bottom: 6.0 })
        .show(ui, |ui| {
            ui.set_width((w - 18.0).max(10.0));
            ui.set_height((h - 16.0).max(10.0));
            add(ui)
        });
    let r = resp.response.rect;
    let p = ui.painter();
    p.rect_filled(Rect::from_min_size(pos2(r.left() + 6.0, r.top() - 7.0), vec2(tw + 6.0, 14.0)), 0.0, dp.bg);
    p.text(pos2(r.left() + 9.0, r.top()), Align2::LEFT_CENTER, title, font, dp.fg);
    resp.inner
}

/// Read-only value box (e.g. "You are here" in Go To).
pub fn wstatic(ui: &mut Ui, dp: &DlgPal, text: &str, w: f32, h: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 0.0, dp.input_bg);
    p.rect_stroke(rect, 0.0, Stroke::new(1.0, dp.input_border));
    p.text(pos2(rect.left() + 5.0, rect.center().y), Align2::LEFT_CENTER, text, ui_font(12.5), dp.fg);
    rect
}

/// Draws the NotepadX mark (a neutral page-and-pen glyph, no third-party artwork).
pub fn draw_mark(p: &egui::Painter, r: Rect) {
    let c = r.center();
    let s = r.width().min(r.height());
    let bg = Rect::from_center_size(c, vec2(s * 0.46, s * 0.46));
    p.rect_filled(bg, s * 0.16, Color32::from_rgb(0x2F, 0x6F, 0xC0));
    let page = Rect::from_center_size(pos2(c.x - s * 0.03, c.y), vec2(s * 0.24, s * 0.30));
    p.rect_filled(page, 2.0, Color32::WHITE);
    for i in 0..3 {
        let y = page.top() + page.height() * (0.30 + 0.16 * i as f32);
        let x2 = page.right() - page.width() * (0.20 + if i == 2 { 0.28 } else { 0.0 });
        p.line_segment([pos2(page.left() + page.width() * 0.16, y), pos2(x2, y)], Stroke::new(s * 0.022, Color32::from_rgb(0x3A, 0x4A, 0x5A)));
    }
    p.rect_filled(Rect::from_min_size(pos2(page.left(), page.bottom() - s * 0.035), vec2(page.width(), s * 0.035)), 0.0, Color32::from_rgb(0xFA, 0xAA, 0x3C));
}

pub fn _unused(_: Pos2) {}
