use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, ViewportCommand};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};

use crate::preview::{self, PreviewState};

/// 入力がこの時間止まったらプレビューを更新する
const DEBOUNCE: Duration = Duration::from_millis(150);

pub struct EditorApp {
    markdown_text: String,
    file_path: Option<PathBuf>,
    is_dirty: bool,
    show_preview: bool,
    font_size: f32,
    wrap: bool,
    error: Option<String>,
    preview: Arc<Mutex<PreviewState>>,
    last_edit: Option<Instant>,
}

impl Default for EditorApp {
    fn default() -> Self {
        Self {
            markdown_text: String::new(),
            file_path: None,
            is_dirty: false,
            show_preview: false,
            font_size: 16.0,
            wrap: true,
            error: None,
            preview: Default::default(),
            last_edit: None,
        }
    }
}

fn markdown_dialog() -> FileDialog {
    FileDialog::new()
        .add_filter("Markdown", &["md", "markdown"])
        .add_filter("すべて", &["*"])
}

impl EditorApp {
    fn file_name(&self) -> String {
        self.file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "無題".to_owned())
    }

    /// 未保存の変更を捨ててよい状態なら true
    fn confirm_discard(&mut self) -> bool {
        if !self.is_dirty {
            return true;
        }
        let answer = MessageDialog::new()
            .set_title("未保存の変更")
            .set_description(format!("{} の変更を保存しますか？", self.file_name()))
            .set_buttons(MessageButtons::YesNoCancel)
            .show();
        match answer {
            MessageDialogResult::Yes => self.save(false),
            MessageDialogResult::No => true,
            _ => false,
        }
    }

    fn new_file(&mut self) {
        if self.confirm_discard() {
            self.markdown_text.clear();
            self.last_edit = None;
            self.file_path = None;
            self.is_dirty = false;
        }
    }

    fn open(&mut self) {
        if !self.confirm_discard() {
            return;
        }
        let Some(path) = markdown_dialog().pick_file() else {
            return;
        };
        match fs::read_to_string(&path) {
            Ok(text) => {
                self.markdown_text = text;
                self.last_edit = None;
                self.file_path = Some(path);
                self.is_dirty = false;
                self.error = None;
            }
            Err(e) => self.error = Some(format!("読み込み失敗（UTF-8 のみ対応）: {e}")),
        }
    }

    /// 保存できたら true。save_as が true なら常に保存先を尋ねる
    fn save(&mut self, save_as: bool) -> bool {
        let current = self.file_path.clone().filter(|_| !save_as);
        let Some(path) = current.or_else(|| {
            markdown_dialog()
                .set_file_name(match &self.file_path {
                    Some(_) => self.file_name(),
                    None => "untitled.md".to_owned(),
                })
                .save_file()
        }) else {
            return false;
        };
        match fs::write(&path, &self.markdown_text) {
            Ok(()) => {
                self.file_path = Some(path);
                self.is_dirty = false;
                self.error = None;
                true
            }
            Err(e) => {
                self.error = Some(format!("保存失敗: {e}"));
                false
            }
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let pressed = |mods, key| {
            ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(mods, key)))
        };
        // Shift 付きを先に判定する
        if pressed(Modifiers::COMMAND | Modifiers::SHIFT, Key::S) {
            self.save(true);
        } else if pressed(Modifiers::COMMAND, Key::S) {
            self.save(false);
        }
        if pressed(Modifiers::COMMAND, Key::O) {
            self.open();
        }
        if pressed(Modifiers::COMMAND, Key::N) {
            self.new_file();
        }
        if pressed(Modifiers::COMMAND, Key::P) {
            self.show_preview = !self.show_preview;
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.menu_button("ファイル", |ui| {
                if ui.button("新規").clicked() {
                    self.new_file();
                }
                if ui.button("開く").clicked() {
                    self.open();
                }
                if ui.button("上書き保存").clicked() {
                    self.save(false);
                }
                if ui.button("名前を付けて保存").clicked() {
                    self.save(true);
                }
            });
            let label = if self.show_preview {
                "プレビューを閉じる"
            } else {
                "プレビューを開く"
            };
            if ui.button(label).clicked() {
                self.show_preview = !self.show_preview;
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::Slider::new(&mut self.font_size, 10.0..=36.0).text("文字サイズ"));
            ui.checkbox(&mut self.wrap, "折り返し");
        });
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let mark = if self.is_dirty { " *" } else { "" };
            ui.label(format!("{}{mark}", self.file_name()));
            ui.separator();
            ui.label(format!(
                "{} 文字 / {} 行",
                self.markdown_text.chars().filter(|&c| c != '\n' && c != '\r').count(),
                self.markdown_text.split('\n').count()
            ));
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        });
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        let (size, wrap) = (self.font_size, self.wrap);
        let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, width: f32| -> Arc<egui::Galley> {
            let job = egui::text::LayoutJob::simple(
                buf.as_str().to_owned(),
                egui::FontId::monospace(size),
                ui.visuals().text_color(),
                if wrap { width } else { f32::INFINITY },
            );
            ui.fonts_mut(|f| f.layout_job(job))
        };
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let edit = egui::TextEdit::multiline(&mut self.markdown_text)
                    .desired_width(f32::INFINITY)
                    .desired_rows(30)
                    .lock_focus(true)
                    .layouter(&mut layouter);
                if ui.add(edit).changed() {
                    self.is_dirty = true;
                    self.last_edit = Some(Instant::now());
                }
            });
    }

    fn preview_window(&mut self, ctx: &egui::Context) {
        let id = egui::ViewportId::from_hash_of("preview");
        {
            let mut state = self.preview.lock().unwrap();
            if std::mem::take(&mut state.close_requested) {
                self.show_preview = false;
                ctx.request_repaint(); // ボタン表示を更新
                return;
            }
            let mut changed = state.font_size != self.font_size;
            state.font_size = self.font_size;
            if *state.text != *self.markdown_text {
                let wait = self
                    .last_edit
                    .map_or(Duration::ZERO, |t| DEBOUNCE.saturating_sub(t.elapsed()));
                if wait.is_zero() {
                    state.text = self.markdown_text.as_str().into();
                    changed = true;
                } else {
                    ctx.request_repaint_after(wait);
                }
            }
            if changed {
                ctx.request_repaint_of(id);
            }
        } // ここでロックを解放してから子ビューポートを登録する

        let shared = Arc::clone(&self.preview);
        ctx.show_viewport_deferred(
            id,
            egui::ViewportBuilder::default()
                .with_title(format!("プレビュー - {}", self.file_name()))
                .with_inner_size([405.0, 720.0])
                .with_min_inner_size([320.0, 480.0]),
            move |ui, _class| preview::show(ui, &shared),
        );
    }
}

impl eframe::App for EditorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // メイン窓を閉じるとき、未保存なら確認する
        if ctx.input(|i| i.viewport().close_requested()) && !self.confirm_discard() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        } else if ctx.input(|i| i.viewport().close_requested()) {
            self.is_dirty = false;
        }

        self.shortcuts(&ctx);

        egui::Panel::top("toolbar").show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status").show(ui, |ui| self.status_bar(ui));
        egui::CentralPanel::default().show(ui, |ui| self.editor(ui));

        if self.show_preview {
            self.preview_window(&ctx);
        }
    }
}
