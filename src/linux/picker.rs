//! O seletor apenas devolve URIs depois de uma confirmação explícita.
// O programa solicitante é responsável pela gravação.
use super::*;
#[derive(PartialEq)]
pub enum Mode {
    File,
    Files,
    Folder,
    Folders,
    Save,
}
pub struct Picker {
    pub mode: Mode,
    pub name: String,
    pub typing: bool,
    pub overwrite: Option<PathBuf>,
}

impl Picker {
    pub fn parse(arg: &str) -> Option<Self> {
        let mode = match arg {
            "--pick-open" => Mode::File,
            "--pick-many" => Mode::Files,
            "--pick-folder" => Mode::Folder,
            "--pick-folders" => Mode::Folders,
            "--pick-save" => Mode::Save,
            _ => return None,
        };
        Some(Self {
            typing: mode == Mode::Save,
            mode,
            name: String::new(),
            overwrite: None,
        })
    }

    fn paths(&mut self, page: &Page, mut paths: Vec<PathBuf>) -> Result<Vec<PathBuf>, String> {
        let folder = &page.tab.path;
        if page.tab.listing.archive.is_some() || !folder.is_dir() {
            return Err(tr("Pasta inexistente.").into());
        }
        if self.mode == Mode::Save {
            if self.name.is_empty()
                || self.name.contains(['/', '\0', '\r', '\n'])
                || matches!(self.name.as_str(), "." | "..")
            {
                return Err(tr("Digite um nome válido, sem barras.").into());
            }
            let path = folder.join(&self.name);
            let metadata = match path.symlink_metadata() {
                Ok(meta) => Some(meta),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => return Err(e.to_string()),
            };
            if let Some(meta) = metadata {
                if !meta.is_file() {
                    return Err(tr("Caminho inválido.").into());
                }
                if self.overwrite.as_ref() != Some(&path) {
                    self.overwrite = Some(path);
                    return Err(tr("Já existe. Confirme para substituir.").into());
                }
            }
            return Ok(vec![path]);
        }
        let directory = matches!(self.mode, Mode::Folder | Mode::Folders);
        if directory && paths.is_empty() {
            paths.push(folder.clone())
        }
        if paths.is_empty()
            || (!matches!(self.mode, Mode::Files | Mode::Folders) && paths.len() != 1)
            || paths
                .iter()
                .any(|p| if directory { !p.is_dir() } else { !p.is_file() })
        {
            return Err(tr("Confira o tipo e a quantidade de itens.").into());
        }
        Ok(paths)
    }
}

impl Explorer {
    pub fn picker_command(&mut self, command: Cmd, cx: &mut Context<Self>) {
        let paths = self.selected_paths();
        let Some(picker) = &mut self.linux.picker else {
            return;
        };
        match command {
            Cmd::Cancel => cx.quit(),
            Cmd::Name => {
                self.editing = None;
                picker.typing = true;
            }
            Cmd::Accept => match picker.paths(&self.pages[self.active], paths) {
                Err(e) => self.message = e,
                Ok(paths) => {
                    for path in paths {
                        if let Ok(uri) = Url::from_file_path(path) {
                            println!("{uri}")
                        }
                    }
                    cx.quit();
                }
            },
            _ => {}
        }
        cx.notify()
    }

    pub fn picker_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let Some(picker) = &mut self.linux.picker else {
            return false;
        };
        if self.editing.is_some() {
            return false;
        }
        let key = &event.keystroke;
        match key.key.as_str() {
            "escape" => cx.quit(),
            "enter" if event.is_held => {}
            "enter" if picker.typing || key.modifiers.control => {
                self.picker_command(Cmd::Accept, cx)
            }
            "l" | "f" if key.modifiers.control => {
                picker.typing = false;
                return false;
            }
            _ if !picker.typing => return false,
            _ => {
                picker.overwrite = None;
                match key.key.as_str() {
                    "backspace" => {
                        picker.name.pop();
                    }
                    "u" if key.modifiers.control => picker.name.clear(),
                    "v" if key.modifiers.control => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|i| i.text()) {
                            picker.name.push_str(&text)
                        }
                    }
                    "space" => picker.name.push(' '),
                    _ if !key.modifiers.control && !key.modifiers.alt => {
                        if let Some(s) = &key.key_char {
                            picker.name.push_str(s)
                        }
                    }
                    _ => return false,
                }
            }
        }
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Page, Picker};
    #[test]
    fn save_rejects_escape_and_requires_overwrite_confirmation() {
        let dir = tempfile::tempdir().unwrap();
        let page = Page::new(dir.path().to_owned(), false);
        let mut p = Picker::parse("--pick-save").unwrap();
        p.name = "../outside".into();
        assert!(p.paths(&page, vec![]).is_err());
        p.name = "file".into();
        let target = dir.path().join("file");
        std::fs::write(&target, "old").unwrap();
        assert!(p.paths(&page, vec![]).is_err());
        assert_eq!(
            p.paths(&page, vec![]).unwrap(),
            std::slice::from_ref(&target)
        );
        assert_eq!(std::fs::read(target).unwrap(), b"old");
    }

    #[test]
    fn modes_enforce_count_and_type() {
        let root = tempfile::tempdir().unwrap();
        let page = Page::new(root.path().to_owned(), false);
        let files = vec![root.path().join("a"), root.path().join("b")];
        for file in &files {
            std::fs::write(file, "ok").unwrap()
        }
        assert!(Picker::parse("--pick-open")
            .unwrap()
            .paths(&page, files.clone())
            .is_err());
        assert_eq!(
            Picker::parse("--pick-many")
                .unwrap()
                .paths(&page, files.clone())
                .unwrap(),
            files
        );
        let mut folder = Picker::parse("--pick-folder").unwrap();
        assert!(folder.paths(&page, files).is_err());
        assert_eq!(folder.paths(&page, vec![]).unwrap(), [root.path()]);
    }
}
