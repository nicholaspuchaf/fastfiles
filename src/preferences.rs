use crate::ui::design::{Theme, ROW_HEIGHTS};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub theme: Theme,
    pub collapsed: bool,
    pub density: usize,
    pub details: bool,
    pub grid: bool,
    pub opaque: bool,
    pub reduce_motion: bool,
}

fn path() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|dirs| dirs.config_dir().join("rustfiles/preferences.json"))
}

impl Preferences {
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
            theme: Theme::Dark,
            collapsed: true,
            density: 2,
            details: true,
            grid: true,
            opaque: true,
            reduce_motion: true,
        }
        .save(&file)
        .unwrap();
        let read = Preferences::read(&file);
        assert!(read.theme == Theme::Dark && read.collapsed && read.details);
        assert_eq!(read.density, 2);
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
        assert_eq!(read.density, 0);
    }
}
