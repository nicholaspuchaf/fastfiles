// Cada camada tem uma única cor para que o GPUI reutilize a máscara SVG em qualquer escala.
use super::design::{glyph, icon};
use gpui::{prelude::*, *};
use std::path::Path;

const BACK:&[u8]=br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M1 6Q1 3 4 3H9L12 6H20Q23 6 23 9V18Q23 21 20 21H4Q1 21 1 18Z"/></svg>"#;
const FRONT:&[u8]=br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M1 10Q1 8 3 8H21Q23 8 23 10V18Q23 21 20 21H4Q1 21 1 18Z"/></svg>"#;
const PAPER:&[u8]=br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 3Q4 1 6 1H14L21 8V21Q21 23 19 23H6Q4 23 4 21Z"/></svg>"#;
const FOLD:&[u8]=br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M14 1V7Q14 8 15 8H21Z"/></svg>"#;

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

pub fn item_icon(path: &Path, folder: bool, size: f32) -> Div {
    let base = div().relative().size(px(size)).flex_shrink_0();
    let layer = |data, color| {
        glyph(data, size)
            .absolute()
            .top_0()
            .left_0()
            .text_color(rgb(color))
    };
    if folder {
        return base
            .child(layer(BACK, 0xe1941c))
            .child(
                div()
                    .absolute()
                    .top(px(size * 0.29))
                    .left(px(size * 0.12))
                    .w(px(size * 0.76))
                    .h(px(size * 0.18))
                    .bg(rgb(0xffedb4)),
            )
            .child(layer(FRONT, 0xffc542));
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
