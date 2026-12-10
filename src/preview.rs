use std::sync::{Arc, Mutex};

use eframe::egui::{self, FontFamily, FontId, TextStyle, ViewportId};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

/// エディタとプレビュー窓の共有状態
#[derive(Default)]
pub struct PreviewState {
    /// 本文のスナップショット（変更があったときだけ作り直す）
    pub text: Arc<str>,
    pub font_size: f32,
    pub close_requested: bool,
    /// 描画キャッシュ（構文定義やテーマを保持するので使い回す）
    cache: CommonMarkCache,
}

pub fn show(ui: &mut egui::Ui, shared: &Mutex<PreviewState>) {
    let mut guard = shared.lock().unwrap();
    let state = &mut *guard;

    if ui.input(|i| i.viewport().close_requested()) {
        state.close_requested = true;
        ui.ctx().request_repaint_of(ViewportId::ROOT);
    }

    egui::CentralPanel::default().show(ui, |ui| {
        use FontFamily::{Monospace, Proportional};
        for (style, scale, family) in [
            (TextStyle::Body, 1.0, Proportional),
            (TextStyle::Button, 1.0, Proportional),
            (TextStyle::Small, 0.8, Proportional),
            (TextStyle::Heading, 1.8, Proportional),
            (TextStyle::Monospace, 0.9, Monospace),
        ] {
            ui.style_mut()
                .text_styles
                .insert(style, FontId::new(state.font_size * scale, family));
        }
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                CommonMarkViewer::new()
                    .syntax_theme_dark("base16-ocean.dark")
                    .syntax_theme_light("InspiredGitHub")
                    .show(ui, &mut state.cache, &state.text);
            });
    });
}
