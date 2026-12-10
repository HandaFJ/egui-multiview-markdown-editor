// Windows のリリースビルドではコンソール窓を出さない
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod fonts;
mod preview;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([405.0, 720.0]) // 9:16 の縦型
            .with_min_inner_size([320.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "MultiView Markdown Editor",
        options,
        Box::new(|cc| {
            fonts::install_japanese(&cc.egui_ctx);
            Ok(Box::new(app::EditorApp::default()))
        }),
    )
}
