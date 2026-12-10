use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontTweak};

/// egui の標準フォントには日本語がないため、OS のフォントを代替として追加する
pub fn install_japanese(ctx: &Context) {
    const CANDIDATES: &[&str] = &[
        "C:/Windows/Fonts/YuGothM.ttc",
        "C:/Windows/Fonts/meiryo.ttc",
        "C:/Windows/Fonts/msgothic.ttc",
        "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
    ];

    let Some(bytes) = CANDIDATES.iter().find_map(|p| std::fs::read(p).ok()) else {
        eprintln!("日本語フォントが見つかりません");
        return;
    };

    let data = FontData::from_owned(bytes).tweak(FontTweak {
        y_offset_factor: 0.225, // 正の値で下へ。文字サイズに対する比率
        ..Default::default()
    });

    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("jp".to_owned(), data.into());

    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.entry(family).or_default().push("jp".to_owned());
    }

    ctx.set_fonts(fonts);
}