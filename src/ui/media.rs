use super::*;
use image::{Frame, ImageFormat, ImageReader, Limits};
use rustfiles::listing::Entry;
use std::{
    collections::{HashMap, VecDeque},
    fs::OpenOptions,
    io::{Cursor, Read},
    os::unix::fs::OpenOptionsExt,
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
}

impl Key {
    fn new(entry: &Entry, preview: bool) -> Self {
        Self {
            path: entry.path.clone(),
            modified: entry.modified,
            size: entry.size,
            preview,
        }
    }
}

#[derive(Clone)]
enum Content {
    Picture(Arc<RenderImage>),
    Text(SharedString),
    Unavailable,
}

#[derive(Default)]
pub(crate) struct Media {
    cache: HashMap<Key, Content>,
    thumbnails: VecDeque<Key>,
    previews: VecDeque<Key>,
    pending: Vec<Key>,
}

impl Media {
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
            if let Some(Content::Picture(image)) = self.cache.remove(&oldest) {
                return Some(image);
            }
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
    let mut pixels = if image.width().max(image.height()) > side {
        image.thumbnail(side, side).into_rgba8()
    } else {
        image.into_rgba8()
    };
    // O GPUI recebe os canais na ordem BGRA.
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    let frame = Frame::new(pixels);
    Some(Content::Picture(Arc::new(RenderImage::new(vec![frame]))))
}

fn read_content(key: &Key) -> Option<Content> {
    // Mesmo se o arquivo virar um link ou FIFO após a listagem, não seguimos nem bloqueamos.
    use rustix::fs::OFlags;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32)
        .open(&key.path)
        .ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() != key.size || metadata.modified().ok() != key.modified
    {
        return None;
    }
    let mut bytes = Vec::new();
    if let Some(format) = image_format(&key.path) {
        if key.size > IMAGE_BYTES {
            return None;
        }
        file.take(IMAGE_BYTES + 1).read_to_end(&mut bytes).ok()?;
        if bytes.len() as u64 > IMAGE_BYTES {
            return None;
        }
        return decode(bytes, format, if key.preview { 960 } else { 64 });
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
        "Arquivo vazio".into()
    } else {
        text.to_owned()
    };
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
        if entry.is_dir || entry.size > IMAGE_BYTES || image_format(&entry.path).is_none() {
            return None;
        }
        let Content::Picture(image) = self.request_media(Key::new(entry, false), cx)? else {
            return None;
        };
        let side = if self.prefs.density == 1 { 17. } else { 20. };
        Some(
            img(image)
                .size(px(side))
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
            return panel.child("Selecione um arquivo").into_any_element();
        };
        let data = if entry.is_dir {
            Some(Content::Unavailable)
        } else {
            self.request_media(Key::new(&entry, true), cx)
        };
        let body = div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .text_color(rgb(self.style.secondary));
        let content = match data {
            Some(Content::Picture(image)) => {
                body.child(img(image).size_full().object_fit(ObjectFit::Contain))
            }
            Some(Content::Text(text)) => body.child(
                div()
                    .id("preview-text")
                    .size_full()
                    .overflow_scroll()
                    .child(text),
            ),
            Some(Content::Unavailable) => body.child("Prévia indisponível"),
            None => body.child("Carregando…"),
        };
        panel
            .child(div().truncate().child(entry.name))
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
            .filter(|entry| !entry.is_dir && image_format(&entry.path).is_some())
            .map(|entry| Key::new(entry, false))
            .collect::<Vec<_>>();
        if let Some(entry) = self.preview_entry().filter(|entry| !entry.is_dir) {
            if self.preview {
                keys.push(Key::new(entry, true));
            }
            if image_format(&entry.path).is_some() {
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
