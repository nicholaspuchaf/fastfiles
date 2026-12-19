use crate::ui::design::{Theme, ROW_HEIGHTS};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub quality: crate::ui::design::Quality,
    pub accent: Option<u32>,
    pub folder_icons: std::collections::HashMap<PathBuf, usize>,
    pub silent: bool,
    pub language: rustfiles::locale::Language,
    pub tags: std::collections::HashMap<PathBuf, u32>,
    pub bindings: std::collections::HashMap<String, String>,
    pub theme: Theme,
    pub collapsed: bool,
    pub density: usize,
    pub details: bool,
    pub grid: bool,
    pub opaque: bool,
    pub reduce_motion: bool,
    pub favorites: Vec<PathBuf>,
    pub zoom: i8,
    pub widths: ColumnWidths,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct ColumnWidths {
    pub date: f32,
    pub kind: f32,
    pub size: f32,
}

impl Default for ColumnWidths {
    fn default() -> Self {
        Self {
            date: 160.,
            kind: 140.,
            size: 100.,
        }
    }
}

impl ColumnWidths {
    pub fn clamp(&mut self) {
        self.date = self.date.clamp(95., 300.);
        self.kind = self.kind.clamp(70., 260.);
        self.size = self.size.clamp(72., 210.);
    }
}

fn path() -> Option<PathBuf> {
    rustfiles::profile_dir()
        .or_else(|| directories::BaseDirs::new().map(|dirs| dirs.config_dir().join("rustfiles")))
        .map(|dir| dir.join("preferences.json"))
}

impl Preferences {
    pub fn flat(&self) -> bool {
        self.opaque || self.quality == crate::ui::design::Quality::Fast
    }
    pub fn still(&self) -> bool {
        self.reduce_motion || self.quality == crate::ui::design::Quality::Fast
    }

    pub fn custom_theme() -> Option<crate::ui::design::Palette> {
        let bytes = fs::read(path()?.with_file_name("theme.json")).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn load() -> Self {
        path().as_deref().map(Self::read).unwrap_or_default()
    }

    fn read(file: &Path) -> Self {
        let mut prefs: Self = fs::read(file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        if prefs.density >= ROW_HEIGHTS.len() {
            prefs.density = 0;
        }
        prefs.zoom = prefs.zoom.clamp(-2, 4);
        prefs.widths.clamp();
        prefs
    }

    fn save(&self, file: &Path) -> io::Result<()> {
        let parent = file.parent().unwrap();
        fs::create_dir_all(parent)?;
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(&mut temp, self)?;
        temp.persist(file)?;
        Ok(())
    }
}

// Um único escritor mantém a ordem das alterações rápidas e evita I/O na renderização.
pub fn writer() -> std::sync::mpsc::Sender<Preferences> {
    let (tx, rx) = std::sync::mpsc::channel::<Preferences>();
    std::thread::spawn(move || {
        let Some(file) = path() else { return };
        for prefs in rx {
            if let Err(error) = prefs.save(&file) {
                eprintln!("Erro ao salvar preferências: {error}");
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_last_saved_preferences() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("config/preferences.json");
        Preferences::default().save(&file).unwrap();
        Preferences {
            quality: crate::ui::design::Quality::Fast,
            accent: Some(0x34d399),
            folder_icons: [(PathBuf::from("/tmp"), 2)].into(),
            silent: false,
            theme: Theme::Dark,
            language: rustfiles::locale::Language::English,
            tags: Default::default(),
            bindings: Default::default(),
            collapsed: true,
            density: 2,
            details: true,
            grid: true,
            opaque: true,
            reduce_motion: true,
            favorites: vec!["/tmp/projetos".into(), "/tmp/viagens".into()],
            zoom: 2,
            widths: ColumnWidths {
                size: 150.,
                ..Default::default()
            },
        }
        .save(&file)
        .unwrap();
        let read = Preferences::read(&file);
        assert!(read.quality == crate::ui::design::Quality::Fast);
        assert_eq!(read.accent, Some(0x34d399));
        assert_eq!(read.folder_icons[Path::new("/tmp")], 2);
        assert_eq!(read.language, rustfiles::locale::Language::English);
        assert!(read.theme == Theme::Dark && read.collapsed && read.details);
        assert_eq!(read.density, 2);
        assert_eq!(
            read.favorites,
            [
                PathBuf::from("/tmp/projetos"),
                PathBuf::from("/tmp/viagens")
            ]
        );
        assert_eq!(read.zoom, 2);
        assert_eq!(read.widths.size, 150.);
        assert!(read.grid && read.opaque && read.reduce_motion);
    }

    #[test]
    fn invalid_or_partial_preferences_use_defaults() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("prefs.json");
        fs::write(&file, "{").unwrap();
        assert!(Preferences::read(&file).theme == Theme::System);
        fs::write(&file, r#"{"density":99,"details":true}"#).unwrap();
        let read = Preferences::read(&file);
        assert!(read.details);
        assert!(read.quality == crate::ui::design::Quality::Balanced);
        assert_eq!(read.accent, None);
        assert!(read.folder_icons.is_empty());
        assert_eq!(read.language, rustfiles::locale::Language::System);
        assert_eq!(read.density, 0);
        assert_eq!(read.widths, ColumnWidths::default());
        assert!(read.favorites.is_empty());
    }
}
