//! Checks only (`MDM_TEST_SHOT=<file.png>`): the main window's own picture, as it was drawn, saved
//! a few seconds after the start (`MDM_TEST_SHOT_AFTER`, seconds) and logged. For looks at a
//! window where the screen can't be captured (macOS without the Screen Recording permission).
//! `MDM_TEST_SHOT_ROW=<n>` selects a row of the list first. Nothing without the variable.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

struct Ask {
    file: std::path::PathBuf,
    at: Instant,
}

fn ask() -> Option<&'static Ask> {
    static ASK: OnceLock<Option<Ask>> = OnceLock::new();
    ASK.get_or_init(|| {
        let file = std::env::var_os("MDM_TEST_SHOT")?.into();
        let after = std::env::var("MDM_TEST_SHOT_AFTER")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(4);
        let at = Instant::now() + Duration::from_secs(after);
        Some(Ask { file, at })
    })
    .as_ref()
}

/// The row of the list to select, once.
pub fn row() -> Option<usize> {
    static TAKEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let ask = ask()?;
    let row = std::env::var("MDM_TEST_SHOT_ROW").ok()?.parse().ok()?;
    let soon = ask.at.saturating_duration_since(Instant::now()) < Duration::from_secs(3);
    (soon && !TAKEN.swap(true, std::sync::atomic::Ordering::Relaxed)).then_some(row)
}

/// Each frame of the main window. `MDM_TEST_SHOT_EMBED=1`: the dialogs are drawn inside it, so
/// that they are in its picture (a dialog's own window can't be read back).
pub fn step(ctx: &egui::Context) {
    let Some(ask) = ask() else { return };
    if std::env::var_os("MDM_TEST_SHOT_EMBED").is_some() {
        ctx.set_embed_viewports(true);
    }
    let id = egui::Id::unique("test-shot");
    if ctx.data(|d| d.get_temp::<bool>(id)) == Some(true) {
        return;
    }
    let left = ask.at.saturating_duration_since(Instant::now());
    if !left.is_zero() {
        ctx.request_repaint_after(left);
        return;
    }
    ctx.data_mut(|d| d.insert_temp(id, true));
    let saved = egui::ScreenshotCallback::new(|p| {
        let [w, h] = p.size;
        let bytes: Vec<u8> = p.pixels.iter().flat_map(|c| c.to_array()).collect();
        let kind = image::ColorType::Rgba8;
        let saved = image::save_buffer(&ask.file, &bytes, w as u32, h as u32, kind);
        tracing::info!("test shot: {w} × {h}: {saved:?}");
    });
    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(saved));
    ctx.request_repaint();
}
