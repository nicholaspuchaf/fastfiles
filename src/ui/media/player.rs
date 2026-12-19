//! O FFmpeg fornece somente pixels. O GPUI desenha os quadros e o FFplay toca o áudio.
use super::{
    decode,
    documents::{command, input, run},
    open_regular, Content, ImageFormat, Key,
};
use gpui::RenderImage;
use std::{
    fs::File,
    io::Read,
    process::{Child, Command, Stdio},
    sync::{
        mpsc::{sync_channel, Receiver},
        Arc,
    },
    time::Instant,
};

#[derive(Clone)]
pub(super) struct Clip {
    pub poster: Option<Arc<RenderImage>>,
    pub duration: f64,
    pub video: bool,
    pub audio: bool,
}
pub(super) fn video(ext: &str) -> bool {
    matches!(
        ext,
        "mp4" | "mkv" | "mov" | "webm" | "avi" | "m4v" | "mpeg" | "mpg" | "ogv"
    )
}
pub(super) fn supports(ext: &str) -> bool {
    video(ext)
        || matches!(
            ext,
            "mp3" | "flac" | "aac" | "ogg" | "opus" | "m4a" | "wav" | "aiff"
        )
}

// Não interpretar playlists ou abrir URLs referenciadas por um arquivo.
fn tool(name: &str) -> Command {
    let mut cmd = command(name);
    #[cfg(test)]
    cmd.env("SDL_AUDIODRIVER", "dummy");
    cmd.args([
        "-loglevel",
        "error",
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        "mov,mp4,m4a,3gp,3g2,mj2,matroska,webm,avi,mpeg,ogg,mp3,flac,aac,wav,aiff",
    ]);
    cmd
}
pub(super) fn inspect(file: &File, key: &Key, ext: &str) -> Option<Content> {
    let poster = if video(ext) {
        let side = if key.preview { 960 } else { 160 };
        let scale = format!("scale={side}:{side}:force_original_aspect_ratio=decrease");
        let bytes = run(
            file,
            tool("ffmpeg")
                .args(["-nostdin", "-threads", "2", "-i"])
                .arg(input(key))
                .args([
                    "-frames:v",
                    "1",
                    "-vf",
                    &scale,
                    "-f",
                    "image2pipe",
                    "-vcodec",
                    "png",
                    "pipe:1",
                ]),
            5 << 20,
        );
        match bytes.and_then(|b| decode(b, ImageFormat::Png, side)) {
            Some(Content::Picture(image)) => Some(image),
            _ => None,
        }
    } else {
        None
    };
    if !key.preview {
        return poster.map(Content::Picture);
    }
    let Some(bytes) = run(
        file,
        tool("ffprobe")
            .args([
                "-show_entries",
                "format=duration:stream=codec_type",
                "-of",
                "json",
            ])
            .arg(input(key)),
        65536,
    ) else {
        return poster.map(Content::Picture);
    };
    let info: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let duration: f64 = info["format"]["duration"].as_str()?.parse().ok()?;
    let streams = info["streams"].as_array()?;
    let has = |kind: &str| streams.iter().any(|s| s["codec_type"] == kind);
    let video = video(ext) && has("video");
    let audio = has("audio");
    if (!audio && !video) || !duration.is_finite() || duration <= 0. {
        return None;
    }
    Some(Content::Clip(Clip {
        poster,
        duration,
        video,
        audio,
    }))
}

pub(super) const FPS: f64 = 24.;
const WIDTH: u32 = 854;
const HEIGHT: u32 = 480;
struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn spawn(key: &Key, cmd: &mut Command) -> Option<Process> {
    cmd.stdin(open_regular(key)?)
        .stderr(Stdio::null())
        .spawn()
        .ok()
        .map(Process)
}
pub(super) struct Playback {
    video: Option<Process>,
    audio: Option<Process>,
    frames: Option<Receiver<image::RgbaImage>>,
    next: u64,
    start: Instant,
    offset: f64,
    pub muted: bool,
}
impl Playback {
    pub fn start(key: &Key, clip: &Clip, offset: f64, volume: u8) -> Option<Self> {
        let mut video = None;
        let mut audio = None;
        let mut frames = None;
        let time = offset.to_string();
        if clip.video {
            let scale=format!("fps={FPS},scale={WIDTH}:{HEIGHT}:force_original_aspect_ratio=decrease,pad={WIDTH}:{HEIGHT}:(ow-iw)/2:(oh-ih)/2");
            let mut child = spawn(
                key,
                tool("ffmpeg")
                    .args(["-nostdin", "-ss", &time, "-threads", "2", "-i"])
                    .arg(input(key))
                    .args([
                        "-an", "-vf", &scale, "-pix_fmt", "bgra", "-f", "rawvideo", "pipe:1",
                    ])
                    .stdout(Stdio::piped()),
            )?;
            let mut output = child.0.stdout.take()?;
            video = Some(child);
            let (tx, rx) = sync_channel(2);
            std::thread::Builder::new()
                .spawn(move || loop {
                    let mut pixels = image::RgbaImage::new(WIDTH, HEIGHT);
                    if output.read_exact(pixels.as_mut()).is_err() || tx.send(pixels).is_err() {
                        break;
                    }
                })
                .ok()?;
            frames = Some(rx);
        }
        let mut muted = false;
        if clip.audio && (volume > 0 || !clip.video) {
            if let Some(child) = spawn(
                key,
                tool("ffplay")
                    .args([
                        "-nodisp",
                        "-vn",
                        "-autoexit",
                        "-ss",
                        &time,
                        "-volume",
                        &volume.to_string(),
                    ])
                    .arg(input(key))
                    .stdout(Stdio::null()),
            ) {
                audio = Some(child)
            } else if clip.video {
                muted = true
            } else {
                return None;
            }
        }
        Some(Self {
            video,
            audio,
            frames,
            next: 0,
            start: Instant::now(),
            offset,
            muted,
        })
    }
    pub fn position(&self) -> f64 {
        self.offset + self.start.elapsed().as_secs_f64()
    }
    pub fn failed(&mut self) -> bool {
        let exited_with_error =
            |p: &mut Process| matches!(p.0.try_wait(),Ok(Some(status)) if !status.success());
        if self.audio.as_mut().is_some_and(exited_with_error) {
            if self.video.is_none() {
                return true;
            }
            self.audio = None;
            self.muted = true;
        }
        self.video.as_mut().is_some_and(exited_with_error)
    }
    pub fn frame(&mut self) -> Option<Arc<RenderImage>> {
        let rx = self.frames.as_ref()?;
        let target = (self.start.elapsed().as_secs_f64() * FPS) as u64;
        let mut latest = None;
        while self.next <= target {
            let Ok(frame) = rx.try_recv() else { break };
            latest = Some(frame);
            self.next += 1;
        }
        latest.map(|image| Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
    }
}
