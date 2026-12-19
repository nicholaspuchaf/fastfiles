//! Adaptadores para PDF, SVG, fontes e fotografias. No Linux não abrimos o caminho
//! novamente em um programa externo: ele recebe o arquivo já validado.
use super::{decode, picture, Content, ImageFormat, Key};
use image::{Rgba, RgbaImage};
use resvg::{tiny_skia, usvg};
use std::{
    fs::File,
    io::{Cursor, Read},
    process::{Command, Stdio},
    sync::OnceLock,
    time::{Duration, Instant},
};

pub(super) fn command(name: &str) -> Command {
    let mut cmd = Command::new(name);
    cmd.env("LC_ALL", "C");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd
}

pub(super) fn input(key: &Key) -> &std::ffi::OsStr {
    if cfg!(target_os = "linux") {
        std::ffi::OsStr::new("/proc/self/fd/0")
    } else {
        key.path.as_os_str()
    }
}

pub(super) fn run(file: &File, command: &mut Command, limit: usize) -> Option<Vec<u8>> {
    let mut child = command
        .stdin(file.try_clone().ok()?)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    let read = std::thread::Builder::new().spawn(move || {
        let mut bytes = Vec::new();
        stdout.take(limit as u64 + 1).read_to_end(&mut bytes).ok()?;
        (bytes.len() <= limit).then_some(bytes)
    });
    let Ok(read) = read else {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    };
    let start = Instant::now();
    let ok = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if start.elapsed() < Duration::from_secs(10) => {
                std::thread::sleep(Duration::from_millis(8))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };
    let data = read.join().ok()??;
    ok.then_some(data)
}

pub(super) fn pdf(file: &File, key: &Key) -> Option<Content> {
    let page = key.page.to_string();
    let side = if key.preview { 1600 } else { 160 };
    let bytes = run(
        file,
        command("pdftoppm")
            .args([
                "-png",
                "-singlefile",
                "-f",
                &page,
                "-l",
                &page,
                "-scale-to",
                &side.to_string(),
            ])
            .arg(input(key)),
        12 << 20,
    )?;
    let Content::Picture(image) = decode(bytes, ImageFormat::Png, side)? else {
        return None;
    };
    if !key.preview {
        return Some(Content::Picture(image));
    }
    let Some(info) = run(file, command("pdfinfo").arg(input(key)), 65536) else {
        // Ainda é possível ler a primeira página quando só há pdftoppm.
        return Some(Content::Picture(image));
    };
    let pages = String::from_utf8_lossy(&info)
        .lines()
        .find_map(|line| line.strip_prefix("Pages:")?.trim().parse::<u32>().ok())?;
    Some(Content::Pdf(image, pages))
}

pub(super) fn svg(bytes: &[u8], side: u32) -> Option<Content> {
    // Proibir referências a arquivos vizinhos, URLs e imagens embutidas.
    static FONTS: OnceLock<std::sync::Arc<usvg::fontdb::Database>> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let mut db = usvg::fontdb::Database::new();
        db.load_system_fonts();
        std::sync::Arc::new(db)
    });
    let opts = usvg::Options {
        fontdb: fonts.clone(),
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            resolve_data: Box::new(|_, _, _| None),
        },
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(std::str::from_utf8(bytes).ok()?, &opts).ok()?;
    let size = tree.size();
    let scale = side as f32 / size.width().max(size.height());
    let w = (size.width() * scale).round().max(1.) as u32;
    let h = (size.height() * scale).round().max(1.) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(w, h)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut rgba = RgbaImage::from_raw(w, h, pixmap.take())?;
    for pixel in rgba.pixels_mut() {
        let a = u16::from(pixel[3]).max(1);
        for channel in &mut pixel.0[..3] {
            *channel = (*channel as u16 * 255 / a) as u8;
        }
    }
    Some(picture(rgba))
}

pub(super) fn font(bytes: Vec<u8>) -> Option<Content> {
    let face = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()?;
    let mut canvas = RgbaImage::from_pixel(1350, 670, Rgba([248, 248, 250, 255]));
    for (text, px, baseline) in [
        ("Aa  Rustfiles", 149., 186),
        ("ABCDEFGHIJKLMNOPQRSTUVWXYZ", 65., 312),
        ("abcdefghijklmnopqrstuvwxyz", 70., 408),
        ("0123456789   ! ? @ # % & *", 62., 507),
        ("Á É Í Ó Ú   Ã Õ Ç   á é í ó ú   ã õ ç", 55., 607),
    ] {
        let mut x = 54.;
        for ch in text.chars() {
            let (m, bitmap) = face.rasterize(ch, px);
            for (index, alpha) in bitmap.into_iter().enumerate() {
                let left = x as i32 + m.xmin + (index % m.width) as i32;
                let top = baseline - m.ymin - m.height as i32 + (index / m.width) as i32;
                if let Some(p) = canvas.get_pixel_mut_checked(left as u32, top as u32) {
                    let v = 248 - (alpha as u16 * 220 / 255) as u8;
                    *p = Rgba([v, v, v, 255]);
                }
            }
            x += m.advance_width;
        }
    }
    Some(picture(canvas))
}

pub(super) fn exif(bytes: &[u8]) -> String {
    use exif::{In, Tag};
    let Ok(data) = exif::Reader::new().read_from_container(&mut Cursor::new(bytes)) else {
        return String::new();
    };
    [
        Tag::Make,
        Tag::Model,
        Tag::DateTimeOriginal,
        Tag::FNumber,
        Tag::ExposureTime,
        Tag::PhotographicSensitivity,
        Tag::FocalLength,
    ]
    .iter()
    .filter_map(|tag| {
        let field = data.get_field(*tag, In::PRIMARY)?;
        let value = field.display_value().with_unit(&data).to_string();
        Some(
            value
                .chars()
                .filter(|c| !c.is_control())
                .take(80)
                .collect::<String>(),
        )
    })
    .collect::<Vec<_>>()
    .join("   ·   ")
}
