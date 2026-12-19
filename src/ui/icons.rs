// Cada camada tem uma única cor para que o GPUI reutilize a máscara SVG em qualquer escala.
use super::design::{glyph, icon};
use gpui::{prelude::*, *};
use std::path::Path;

const BACK: &[u8] = include_bytes!("../../assets/rustfiles/back.svg");
const FRONT: &[u8] = include_bytes!("../../assets/rustfiles/front.svg");
const PAPER: &[u8] = include_bytes!("../../assets/rustfiles/paper.svg");
const FOLD: &[u8] = include_bytes!("../../assets/rustfiles/fold.svg");

fn format_style(ext: &str) -> (&'static [u8], u32) {
    match ext {
        "xlsx" | "xls" | "csv" | "ods" => (icon!("file-spreadsheet"), 0x168556),
        "pdf" => (icon!("file-text"), 0xd73744),
        "doc" | "docx" => (icon!("file-text"), 0x2865cf),
        "ppt" | "pptx" => (icon!("file-text"), 0xd36020),
        "txt" | "md" => (icon!("file-text"), 0x576b86),
        "jpg" | "jpeg" => (icon!("file-image"), 0x00866e),
        "png" | "psd" => (icon!("file-image"), 0x007db5),
        "gif" | "svg" | "webp" => (icon!("file-image"), 0x8b42d5),
        "mp4" | "mkv" | "webm" => (icon!("file-video"), 0x6241c8),
        "mp3" | "flac" | "wav" => (icon!("file-audio"), 0xb33495),
        "zip" | "tar" | "gz" | "rar" | "7z" | "iso" | "zst" | "tgz" | "tzst" => {
            (icon!("file-archive"), 0xb07b15)
        }
        "rs" | "html" => (icon!("file-code"), 0xb35128),
        "py" | "css" => (icon!("file-code"), 0x357eb5),
        "js" | "json" | "toml" => (icon!("file-code"), 0x987514),
        _ => (icon!("file"), 0x5c687e),
    }
}

// Índices persistidos nas preferências. Novos desenhos vão ao fim.
pub(super) const FOLDERS: [(&str, &[u8], u32); 5] = [
    ("Padrão", icon!("folder"), 0xffc542),
    (
        "Código",
        include_bytes!("../../assets/rustfiles/code.svg"),
        0x86b9ff,
    ),
    (
        "Imagens",
        include_bytes!("../../assets/rustfiles/photos.svg"),
        0x64d7a3,
    ),
    (
        "Música",
        include_bytes!("../../assets/rustfiles/sound.svg"),
        0xe499e9,
    ),
    (
        "Vídeo",
        include_bytes!("../../assets/rustfiles/play.svg"),
        0xff937f,
    ),
];
impl crate::Explorer {
    pub(super) fn item_icon(&self, path: &Path, folder: bool, size: f32) -> Div {
        let base = div().relative().size(px(size)).flex_shrink_0();
        let layer = |data, color| {
            glyph(data, size)
                .absolute()
                .top_0()
                .left_0()
                .text_color(rgb(color))
        };
        if folder {
            let preset = self
                .prefs
                .folder_icons
                .get(path)
                .and_then(|&i| FOLDERS.get(i));
            let (_, mark, color) = preset.copied().unwrap_or(FOLDERS[0]);
            return base
                .child(layer(BACK, color))
                .child(
                    div()
                        .absolute()
                        .top(px(size * 0.29))
                        .left(px(size * 0.12))
                        .w(px(size * 0.76))
                        .h(px(size * 0.18))
                        .bg(rgb(0xfff9e7)),
                )
                .child(layer(FRONT, color))
                .child(layer(
                    include_bytes!("../../assets/rustfiles/shine.svg"),
                    0xffffff,
                ))
                .when(preset.is_some(), |d| d.child(layer(mark, 0x252241)));
        }
        let ext = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let (symbol, color) = format_style(&ext);
        let badge = div()
            .absolute()
            .left_0()
            .top(px(size * 0.42))
            .h(px(size * 0.41))
            .w(px(size * 0.95))
            .rounded(px(size * 0.07))
            .bg(rgb(color))
            .flex()
            .justify_center()
            .items_center();
        // Em tamanho pequeno, uma marca gráfica substitui a sigla quando ela ficaria ilegível.
        let badge = if size >= 20.
            && !ext.is_empty()
            && ext.len() <= 5
            && ext.chars().all(|c| c.is_ascii_alphanumeric())
        {
            badge
                .text_size(px(if size < 36. {
                    if ext.len() <= 3 {
                        7.
                    } else {
                        6.
                    }
                } else {
                    size * 0.22
                }))
                .line_height(px(size * 0.41))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0xffffff))
                .child(ext.to_ascii_uppercase())
        } else {
            badge.child(glyph(symbol, size * 0.37).text_color(rgb(0xffffff)))
        };
        base.child(layer(PAPER, 0xc8d1df))
            .child(layer(FOLD, 0x75839a))
            .child(badge)
    }
}
