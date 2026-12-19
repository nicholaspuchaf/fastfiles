mod controls;
mod documents;
mod player;
mod rich;
use super::*;
pub(crate) use controls::Control;
use image::{Frame, ImageFormat, ImageReader, Limits};
use rustfiles::listing::Entry;
use rustfiles::locale::tr;
use std::{
    collections::{HashMap, VecDeque},
    fs::OpenOptions,
    io::{Cursor, Read},
    path::Path,
    sync::Arc,
    time::SystemTime,
};

const IMAGE_BYTES: u64 = 16 * 1024 * 1024;
const TEXT_BYTES: u64 = 8192;
const THUMBNAILS: usize = 256;

#[derive(Clone, Eq, PartialEq, Hash)]
struct Key {
    path: PathBuf,
    modified: Option<SystemTime>,
    size: u64,
    preview: bool,
    page: u32,
}

impl Key {
    fn new(entry: &Entry, preview: bool) -> Self {
        Self {
            path: entry.path.clone(),
            modified: entry.modified,
            size: entry.size,
            page: 1,
            preview,
        }
    }
}

#[derive(Clone)]
enum Content {
    Picture(Arc<RenderImage>),
    Pdf(Arc<RenderImage>, u32),
    Photo(Arc<RenderImage>, String),
    Clip(player::Clip),
    Rich(Arc<rich::Document>),
    Missing(&'static str),
    Text(SharedString),
    Unavailable,
}

#[derive(Default)]
pub(crate) struct Media {
    direct: controls::Direct,
    cache: HashMap<Key, Content>,
    thumbnails: VecDeque<Key>,
    previews: VecDeque<Key>,
    pending: Vec<Key>,
    frame_thumbnails: usize,
}

impl Media {
    pub(super) fn begin_frame(&mut self) {
        self.frame_thumbnails = 0;
    }

    fn insert(&mut self, key: Key, content: Content) -> Option<Arc<RenderImage>> {
        let (queue, capacity) = if key.preview {
            (&mut self.previews, 3)
        } else {
            (&mut self.thumbnails, THUMBNAILS)
        };
        queue.push_back(key.clone());
        self.cache.insert(key, content);
        if queue.len() > capacity {
            let oldest = queue.pop_front()?;
            return match self.cache.remove(&oldest)? {
                Content::Picture(image) | Content::Photo(image, _) | Content::Pdf(image, _) => {
                    Some(image)
                }
                Content::Clip(clip) => clip.poster,
                _ => None,
            };
        }
        None
    }
}

fn image_format(path: &Path) -> Option<ImageFormat> {
    ImageFormat::from_path(path).ok().filter(|format| {
        matches!(
            format,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif | ImageFormat::WebP
        )
    })
}

fn decode(bytes: Vec<u8>, format: ImageFormat, side: u32) -> Option<Content> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    let image = reader.decode().ok()?;
    let pixels = if image.width().max(image.height()) > side {
        image.thumbnail(side, side).into_rgba8()
    } else {
        image.into_rgba8()
    };
    Some(picture(pixels))
}
fn picture(mut pixels: image::RgbaImage) -> Content {
    // O GPUI recebe os canais na ordem BGRA.
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    let frame = Frame::new(pixels);
    Content::Picture(Arc::new(RenderImage::new(vec![frame])))
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}
fn is_image(path: &Path) -> bool {
    image_format(path).is_some() || extension(path) == "svg"
}
fn has_thumbnail(entry: &Entry) -> bool {
    if entry.is_dir {
        return false;
    }
    let ext = extension(&entry.path);
    ext == "pdf" || player::video(&ext) || (entry.size <= IMAGE_BYTES && is_image(&entry.path))
}

fn open_regular(key: &Key) -> Option<std::fs::File> {
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use rustix::fs::OFlags;
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(0x00200000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let file = opts.open(&key.path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() != key.size || metadata.modified().ok() != key.modified
    {
        return None;
    }
    Some(file)
}

// Uma falha de parser em um arquivo não deve prender a fila das outras prévias.
fn read_content(key: &Key) -> Option<Content> {
    std::panic::catch_unwind(|| load_content(key))
        .ok()
        .flatten()
}

fn load_content(key: &Key) -> Option<Content> {
    let file = open_regular(key)?;
    let ext = extension(&key.path);
    let side = if key.preview { 1600 } else { 160 };
    let mut bytes = Vec::new();
    match ext.as_str() {
        "pdf" => {
            return documents::pdf(&file, key).or(Some(Content::Missing(
                "PDF indisponível · verifique o Poppler",
            )))
        }
        "svg" | "ttf" | "otf" => {
            let limit = if ext == "svg" { 2 << 20 } else { IMAGE_BYTES };
            if key.size > limit {
                return None;
            }
            file.take(limit + 1).read_to_end(&mut bytes).ok()?;
            if bytes.len() as u64 > limit {
                return None;
            }
            return if ext == "svg" {
                documents::svg(&bytes, side)
            } else {
                documents::font(bytes)
            };
        }
        _ if player::supports(&ext) => {
            return player::inspect(&file, key, &ext).or(Some(Content::Missing(
                "Mídia indisponível · verifique FFmpeg e FFprobe",
            )))
        }
        _ => {}
    }
    if let Some(format) = image_format(&key.path) {
        if key.size > IMAGE_BYTES {
            return None;
        }
        file.take(IMAGE_BYTES + 1).read_to_end(&mut bytes).ok()?;
        if bytes.len() as u64 > IMAGE_BYTES {
            return None;
        }
        let exif = if key.preview
            && matches!(
                format,
                ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Png
            ) {
            documents::exif(&bytes)
        } else {
            String::new()
        };
        let content = decode(bytes, format, side)?;
        return match content {
            Content::Picture(image) if !exif.is_empty() => Some(Content::Photo(image, exif)),
            other => Some(other),
        };
    }
    if !key.preview {
        return None;
    }
    file.take(TEXT_BYTES).read_to_end(&mut bytes).ok()?;
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(error) if error.error_len().is_none() && key.size > TEXT_BYTES => {
            std::str::from_utf8(&bytes[..error.valid_up_to()]).ok()?
        }
        _ => return None,
    };
    if text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
    {
        return None;
    }
    let text = if key.size > TEXT_BYTES {
        format!("{text}\n…")
    } else if text.is_empty() {
        tr("Arquivo vazio").into()
    } else {
        text.to_owned()
    };
    if let Some(doc) = rich::parse(&text, &ext) {
        return Some(Content::Rich(Arc::new(doc)));
    }
    Some(Content::Text(text.into()))
}

impl Explorer {
    fn request_media(&mut self, key: Key, cx: &mut Context<Self>) -> Option<Content> {
        if let Some(content) = self.media.cache.get(&key) {
            return Some(content.clone());
        }
        // Novos pedidos só entram se a linha ainda estiver visível no próximo desenho.
        let limit = if key.preview { 1 } else { 2 };
        let pending = &mut self.media.pending;
        if pending.contains(&key)
            || pending.iter().filter(|k| k.preview == key.preview).count() >= limit
        {
            return None;
        }
        pending.push(key.clone());
        let task = cx.background_executor().spawn(async move {
            let result = read_content(&key).unwrap_or(Content::Unavailable);
            (key, result)
        });
        cx.spawn(async move |view, cx| {
            let (key, content) = task.await;
            let _ = view.update(cx, |app, cx| {
                app.media.pending.retain(|other| other != &key);
                if let Some(image) = app.media.insert(key, content) {
                    cx.drop_image(image, None);
                }
                cx.notify();
            });
        })
        .detach();
        None
    }

    pub(crate) fn thumbnail(
        &mut self,
        entry: &Entry,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !has_thumbnail(entry) {
            return None;
        }
        // Uma janela enorme não deve desalojar e recarregar as mesmas imagens a cada quadro.
        if self.media.frame_thumbnails >= THUMBNAILS {
            return None;
        }
        self.media.frame_thumbnails += 1;
        let Content::Picture(image) = self.request_media(Key::new(entry, false), cx)? else {
            return None;
        };
        Some(
            img(image)
                .size_full()
                .flex_shrink_0()
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
        )
    }

    fn preview_entry(&self) -> Option<&Entry> {
        let page = &self.pages[self.active];
        let path = page.selected.as_ref()?;
        page.tab
            .listing
            .entries
            .iter()
            .find(|item| &item.path == path)
    }

    pub(crate) fn preview_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let panel = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(self.style.surface))
            .text_color(rgb(self.style.text));
        let Some(entry) = self.preview_entry().cloned() else {
            return panel.child(tr("Selecione um arquivo")).into_any_element();
        };
        let mut key = Key::new(&entry, true);
        self.sync_preview(&key, cx);
        key.page = self.media.direct.page;
        let data = if entry.is_dir {
            Some(Content::Unavailable)
        } else {
            self.request_media(key, cx)
        };
        let body = div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .text_color(rgb(self.style.secondary));
        let content = match data {
            Some(Content::Picture(image)) => self.canvas(image, None, is_image(&entry.path), cx),
            Some(Content::Photo(image, info)) => self
                .canvas(image, None, true, cx)
                .child(div().text_xs().truncate().child(info)),
            Some(Content::Pdf(image, pages)) => self.canvas(image, Some(pages), false, cx),
            Some(Content::Clip(clip)) => self.clip_view(clip, cx),
            Some(Content::Rich(doc)) => body.child(doc.view()),
            Some(Content::Missing(reason)) => body.child(tr(reason)),
            Some(Content::Text(text)) => body.child(
                div()
                    .id("preview-text")
                    .size_full()
                    .overflow_scroll()
                    .child(text),
            ),
            Some(Content::Unavailable) => body.child(tr("Prévia indisponível")),
            None => body.child(tr("Carregando…")),
        };
        panel
            .child(div().pr_8().truncate().child(entry.name))
            .child(content)
            .into_any_element()
    }

    #[cfg(feature = "screenshot")]
    pub(crate) fn preload_media(&mut self) {
        let entries = &self.pages[self.active].tab.listing.entries;
        let mut keys = self
            .visible
            .iter()
            .take(64)
            .map(|&index| &entries[index])
            .filter(|entry| has_thumbnail(entry))
            .map(|entry| Key::new(entry, false))
            .collect::<Vec<_>>();
        if let Some(entry) = self.preview_entry().filter(|entry| !entry.is_dir) {
            if self.preview {
                keys.push(Key::new(entry, true));
            }
            if has_thumbnail(entry) {
                keys.push(Key::new(entry, false));
            }
        }
        for key in keys {
            if !self.media.cache.contains_key(&key) && !self.media.pending.contains(&key) {
                let content = read_content(&key).unwrap_or(Content::Unavailable);
                self.media.insert(key, content);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{read_content, Content, Key, Media, Path, TEXT_BYTES, THUMBNAILS};

    fn key(path: &Path) -> Key {
        let metadata = path.metadata().unwrap();
        Key {
            path: path.to_path_buf(),
            modified: metadata.modified().ok(),
            size: metadata.len(),
            page: 1,
            preview: true,
        }
    }

    #[test]
    fn thumbnail_is_bgra_and_scaled() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("sample.png");
        image::RgbImage::from_pixel(320, 160, image::Rgb([32, 64, 128]))
            .save(&path)
            .unwrap();
        let mut request = key(&path);
        request.preview = false;
        let Some(Content::Picture(image)) = read_content(&request) else {
            panic!("expected thumbnail");
        };
        let bytes = image.as_bytes(0).unwrap();
        assert_eq!(bytes.len(), 160 * 80 * 4);
        assert_eq!(&bytes[..4], &[128, 64, 32, 255]);
    }

    #[test]
    fn preview_truncates_on_character_boundary_and_skips_binary_and_links() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("sample");
        let prefix = "a".repeat(TEXT_BYTES as usize - 1);
        std::fs::write(&path, format!("{prefix}á")).unwrap();
        let request = key(&path);
        let Some(Content::Text(text)) = read_content(&request) else {
            panic!("expected text");
        };
        assert_eq!(&*text, format!("{prefix}\n…"));
        #[cfg(unix)]
        {
            let link = temp.path().join("link");
            std::os::unix::fs::symlink(&path, &link).unwrap();
            assert!(read_content(&key(&link)).is_none());
        }
        std::fs::write(&path, b"abc\0").unwrap();
        assert!(read_content(&key(&path)).is_none());
        assert!(read_content(&request).is_none());
    }

    #[test]
    fn cache_limits_are_independent() {
        let mut media = Media::default();
        for i in 0..THUMBNAILS + 5 {
            for preview in [true, false] {
                let key = Key {
                    path: i.to_string().into(),
                    modified: None,
                    size: 0,
                    page: 1,
                    preview,
                };
                media.insert(key, Content::Unavailable);
            }
        }
        assert_eq!(media.cache.len(), THUMBNAILS + 3);
    }
    #[test]
    fn svg_and_damaged_files_are_isolated() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("image.SVG");
        std::fs::write(&path,r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10" fill="red"/></svg>"#).unwrap();
        let mut request = key(&path);
        request.preview = false;
        let Some(Content::Picture(image)) = read_content(&request) else {
            panic!("no SVG")
        };
        assert_eq!(image.as_bytes(0).unwrap().len(), 160 * 80 * 4);
        for name in ["bad.svg", "bad.ttf", "bad.png"] {
            let path = folder.path().join(name);
            std::fs::write(&path, "corrupt").unwrap();
            assert!(read_content(&key(&path)).is_none());
        }
        assert!(super::documents::run(
            &std::fs::File::open(path).unwrap(),
            &mut std::process::Command::new("rustfiles-no-such-decoder"),
            1024
        )
        .is_none());
    }

    fn installed(name: &str) -> bool {
        std::process::Command::new(name)
            .arg("-version")
            .output()
            .is_ok()
    }

    #[test]
    fn video_thumbnail_and_stream() {
        if !installed("ffmpeg") || !installed("ffprobe") {
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("clip.mp4");
        assert!(std::process::Command::new("ffmpeg")
            .args([
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=160x90:rate=24",
                "-t",
                "1",
                "-c:v",
                "mpeg4"
            ])
            .arg(&path)
            .status()
            .unwrap()
            .success());
        let mut request = key(&path);
        request.preview = false;
        assert!(matches!(read_content(&request), Some(Content::Picture(_))));
        request.preview = true;
        let Some(Content::Clip(clip)) = read_content(&request) else {
            panic!("no video")
        };
        assert!(clip.video && !clip.audio);
        let mut play = super::player::Playback::start(&request, &clip, 0., 0).unwrap();
        while play.frame().is_none() {
            assert!(!play.failed() && play.position() < 5.);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    #[test]
    fn pdf_pages_and_thumbnail() {
        if !installed("pdftoppm") || !installed("pdfinfo") {
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("pages.pdf");
        std::fs::write(&path, include_bytes!("media/test-pages.pdf")).unwrap();
        let mut request = key(&path);
        request.preview = false;
        assert!(matches!(read_content(&request), Some(Content::Picture(_))));
        request.preview = true;
        let Some(Content::Pdf(first, 2)) = read_content(&request) else {
            panic!("no first page")
        };
        request.page = 2;
        let Some(Content::Pdf(second, 2)) = read_content(&request) else {
            panic!("no second page")
        };
        assert_ne!(
            first.as_bytes(0).unwrap().len(),
            second.as_bytes(0).unwrap().len()
        );
    }

    #[test]
    fn audio_probe_and_playback_with_dummy_device() {
        if !["ffmpeg", "ffprobe", "ffplay"].into_iter().all(installed) {
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("audio.wav");
        assert!(std::process::Command::new("ffmpeg")
            .args([
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=420:duration=2"
            ])
            .arg(&path)
            .status()
            .unwrap()
            .success());
        let request = key(&path);
        let Some(Content::Clip(clip)) = read_content(&request) else {
            panic!("no audio")
        };
        assert!(clip.audio && !clip.video);
        let mut play = super::player::Playback::start(&request, &clip, 0.5, 40).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(150));
        assert!(!play.failed());
        assert!(play.position() > 0.5);
    }
}
