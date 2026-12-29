// NotepadX - a fast, familiar desktop text editor written in Rust with eframe/egui.
//
// Usage:
//   notepadx [files...]                 open the editor
//   notepadx --screenshot out.png [files...]
//                                       start unfocused/always-on-bottom, render ~120 frames,
//                                       save a PNG of the window and exit.
#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod app;
mod charsets;
mod chrome;
mod dlg;
mod doc;
mod editor;
mod filedlg;
mod hashes;
mod keywords;
mod lang;
mod menus;
mod panels;
mod search;

use app::{NotepadX, Startup};
use eframe::egui;
use std::path::PathBuf;

fn make_icon() -> egui::IconData {
    // A small vector-drawn "page with a pen nib" icon; no third-party artwork.
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    let mut put = |x: i32, y: i32, c: [u8; 4]| {
        if x >= 0 && y >= 0 && (x as usize) < size && (y as usize) < size {
            let i = ((y as usize) * size + (x as usize)) * 4;
            rgba[i..i + 4].copy_from_slice(&c);
        }
    };
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            // rounded background
            let cx = (fx - 16.0).abs();
            let cy = (fy - 16.0).abs();
            let dx = (cx - 11.5).max(0.0);
            let dy = (cy - 11.5).max(0.0);
            let inside = dx * dx + dy * dy <= 3.6 * 3.6;
            if !inside {
                continue;
            }
            let mut c = [0x2F, 0x6F, 0xC0, 0xFF];
            // white page
            if fx >= 9.0 && fx <= 23.0 && fy >= 6.0 && fy <= 26.0 {
                c = [0xFF, 0xFF, 0xFF, 0xFF];
                // folded corner
                if fx > 19.0 && fy < 10.0 && (fx - 19.0) + (10.0 - fy) > 4.0 {
                    c = [0xC8, 0xD8, 0xEC, 0xFF];
                }
                // text lines
                if fy >= 13.0 && fy <= 22.5 && (fy as i32 % 3) != 0 && fx >= 11.5 && fx <= 20.5 && !(fy > 16.0 && fy < 18.5 && fx > 16.0) {
                    c = [0x3A, 0x4A, 0x5A, 0xFF];
                }
            }
            // orange accent bar
            if fx >= 9.0 && fx <= 23.0 && fy >= 24.5 && fy <= 26.0 {
                c = [0xFA, 0xAA, 0x3C, 0xFF];
            }
            put(x, y, c);
        }
    }
    egui::IconData { rgba, width: size as u32, height: size as u32 }
}

fn parse_args() -> Startup {
    let mut startup = Startup { screenshot: None, files: Vec::new() };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--screenshot" || a == "-screenshot" || a == "/screenshot" {
            if i + 1 < args.len() {
                startup.screenshot = Some(PathBuf::from(&args[i + 1]));
                i += 2;
                continue;
            }
        } else if let Some(rest) = a.strip_prefix("--screenshot=") {
            startup.screenshot = Some(PathBuf::from(rest));
            i += 1;
            continue;
        } else if a == "--help" || a == "-h" || a == "/?" {
            println!("NotepadX - fast text editor");
            println!("Usage: notepadx [files...]");
            println!("       notepadx --screenshot <out.png> [files...]");
            std::process::exit(0);
        } else if a.starts_with('-') && a.len() > 1 && !PathBuf::from(a).exists() {
            // Ignore unknown switches so the editor can be used as a file handler.
        } else {
            startup.files.push(PathBuf::from(a));
        }
        i += 1;
    }
    startup
}

fn main() -> eframe::Result<()> {
    let startup = parse_args();
    let screenshot = startup.screenshot.is_some();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("new 1 - NotepadX")
        .with_inner_size([1120.0, 720.0])
        .with_min_inner_size([520.0, 320.0])
        .with_icon(std::sync::Arc::new(make_icon()))
        .with_app_id("notepadx");
    if screenshot {
        // Start without taking focus and keep the window at the bottom so it does not cover the
        // screen while the automated capture is running.
        viewport = viewport.with_active(false).with_window_level(egui::WindowLevel::AlwaysOnBottom);
    } else {
        viewport = viewport.with_active(true);
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "NotepadX",
        options,
        Box::new(move |cc| Ok(Box::new(NotepadX::new(cc, startup)))),
    )
}
