use super::{Action, Explorer, Field};
use crate::transfers::Command as Job;
use gpui::{Context, KeyDownEvent};
use rustfiles::locale::tr;
use rustfiles::rename::RenamePlan;
use std::{collections::HashMap, path::PathBuf, process::Command as Process};

#[derive(Clone)]
pub enum Command {
    Palette,
    Run(usize),
    Bind(usize),
    Close,
    Recursive,
    Tag(u32),
    Git,
    Editor(&'static str),
    Batch,
    Apply,
}
#[derive(Default)]
pub struct State {
    pub open: bool,
    pub text: String,
    pub cursor: usize,
    pub bind: Option<usize>,
    pub batch: bool,
    pub plan: Option<RenamePlan>,
    revision: u64,
    pub git: HashMap<PathBuf, String>,
}
impl Explorer {
    pub fn catalog(&self) -> Vec<(&'static str, &'static str, Action)> {
        use Command::*;
        vec![
            ("Desfazer", "ctrl-z", Action::Jobs(Job::Undo)),
            ("Refazer", "ctrl-y", Action::Jobs(Job::Redo)),
            (
                "Buscar em subpastas",
                "ctrl-shift-f",
                Action::Product(Recursive),
            ),
            ("Renomear em lote", "ctrl-shift-r", Action::Product(Batch)),
            (
                "Histórico de operações",
                "ctrl-j",
                Action::Jobs(Job::History),
            ),
            ("Lixeira", "", Action::Jobs(Job::Trash)),
            ("Dois painéis", "", Action::Split),
            ("Reabrir aba", "", Action::Reopen),
            ("Destacar aba", "", Action::Detach(self.active)),
            (
                "Git · atualizar status desta pasta",
                "ctrl-g",
                Action::Product(Git),
            ),
            ("Abrir no VS Code", "", Action::Product(Editor("code"))),
            ("Abrir no Zed", "", Action::Product(Editor("zed"))),
            (
                "Abrir no editor configurado",
                "",
                Action::Product(Editor("")),
            ),
            ("Etiqueta · Trabalho", "", Action::Product(Tag(0xff9548))),
            ("Etiqueta · Revisar", "", Action::Product(Tag(0x719eff))),
            ("Etiqueta · Concluído", "", Action::Product(Tag(0x47ce99))),
            ("Remover etiqueta", "", Action::Product(Tag(0))),
            ("Nova pasta", "", Action::Create),
            ("Novo arquivo", "", Action::NewFile),
            ("Mostrar ocultos", "", Action::Hidden),
            ("Abrir terminal", "", Action::Terminal),
            ("Configurações", "", Action::Settings),
        ]
    }
    pub fn matches(&self) -> Vec<usize> {
        let query = self.product.text.to_lowercase();
        self.catalog()
            .iter()
            .enumerate()
            .filter_map(|(i, c)| tr(c.0).to_lowercase().contains(&query).then_some(i))
            .collect()
    }
    pub fn batch_preview(&mut self, text: String, cx: &mut Context<Self>) {
        let sources = self.selected_paths();
        self.product.open = true;
        self.product.batch = true;
        self.product.bind = None;
        self.product.text = text.clone();
        self.product.plan = None;
        self.product.revision += 1;
        let revision = self.product.revision;
        let task = cx
            .background_executor()
            .spawn(async move { RenamePlan::new(&sources, &text, "", "") });
        cx.spawn(async move |view, cx| {
            let plan = task.await;
            let _ = view.update(cx, |a, cx| {
                if a.product.revision == revision {
                    a.product.plan = Some(plan);
                    cx.notify();
                }
            });
        })
        .detach();
    }
    pub fn product_command(&mut self, cmd: Command, cx: &mut Context<Self>) {
        use Command::*;
        self.editing = None;
        self.product.open = false;
        match cmd {
            Palette => {
                self.product.open = true;
                self.product.batch = false;
                self.product.cursor = 0;
                self.product.text.clear();
                self.product.bind = None;
            }
            Close => {}
            Run(i) => {
                self.dispatch(self.catalog()[i].2.clone(), cx);
            }
            Bind(i) => {
                self.product.open = true;
                self.product.bind = Some(i);
            }
            Recursive => {
                let p = &mut self.pages[self.active];
                p.recursive = !p.recursive;
                p.reload();
                self.editing = Some(Field::Filter);
                self.filter_rows();
                self.watch_loading(cx);
            }
            Batch => self.batch_preview("{nome}-{n:03}{ext}".into(), cx),
            Apply => {
                if let Some(plan) = self.product.plan.take() {
                    if let Err(e) = plan
                        .operations()
                        .and_then(|ops| self.start_batch(ops, false, cx))
                    {
                        self.message = e;
                    }
                }
            }
            Tag(color) => {
                for path in self.selected_paths() {
                    if path.to_str().is_some() {
                        if color == 0 {
                            self.prefs.tags.remove(&path);
                        } else {
                            self.prefs.tags.insert(path, color);
                        }
                    }
                }
                let _ = self.save.send(self.prefs.clone());
            }
            Editor(program) => {
                let folder = self.pages[self.active].tab.path.clone();
                self.launch(
                    move || {
                        let args = if program.is_empty() {
                            let value = std::env::var("VISUAL")
                                .or_else(|_| std::env::var("EDITOR"))
                                .map_err(|_| tr("Configure VISUAL ou EDITOR."))?;
                            shlex::split(&value).ok_or(tr("Editor inválido."))?
                        } else {
                            vec![program.to_owned()]
                        };
                        let status = Process::new(args.first().ok_or(tr("Editor ausente."))?)
                            .args(&args[1..])
                            .arg(folder)
                            .status()
                            .map_err(|e| e.to_string())?;
                        if status.success() {
                            Ok(())
                        } else {
                            Err(status.to_string())
                        }
                    },
                    cx,
                );
            }
            Git => {
                let path = self.pages[self.active].tab.path.clone();
                let task = cx
                    .background_executor()
                    .spawn(async move { git_status(path) });
                cx.spawn(async move |view, cx| {
                    let result = task.await;
                    let _ = view.update(cx, |a, cx| {
                        a.product.git.clear();
                        match result {
                            Ok(map) => {
                                a.message = rustfiles::localized!(
                                    "Git · {} itens",
                                    "Git · {} items",
                                    map.len()
                                );
                                a.product.git = map;
                            }
                            Err(e) => a.message = e,
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
        }
        cx.notify();
    }
    pub fn product_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let k = &event.keystroke;
        let m = k.modifiers;
        let key = k.key.as_str();
        let chord = format!(
            "{}{}{}{}",
            if m.control { "ctrl-" } else { "" },
            if m.alt { "alt-" } else { "" },
            if m.shift { "shift-" } else { "" },
            key
        );
        if self.product.open {
            if key == "escape" {
                self.product.open = false;
            } else if let Some(i) = self.product.bind {
                let list = self.catalog();
                if key == "backspace" {
                    self.prefs.bindings.remove(list[i].0);
                    self.product.bind = None;
                    let _ = self.save.send(self.prefs.clone());
                    cx.notify();
                    return true;
                }
                if m.control
                    && m.alt
                    && !k.is_modifier_key()
                    && !list.iter().any(|(name, default, _)| {
                        self.prefs
                            .bindings
                            .get(*name)
                            .map_or(*default, String::as_str)
                            == chord
                    })
                {
                    self.prefs.bindings.insert(list[i].0.into(), chord);
                    self.product.bind = None;
                    let _ = self.save.send(self.prefs.clone());
                }
            } else if key == "enter" {
                if self.product.batch {
                    if self.product.plan.is_some() {
                        self.product_command(Command::Apply, cx);
                    }
                } else if let Some(&i) = self.matches().get(self.product.cursor) {
                    self.product_command(Command::Run(i), cx);
                }
            } else if key == "down" || key == "up" {
                self.product.cursor = if key == "up" {
                    self.product.cursor.saturating_sub(1)
                } else {
                    (self.product.cursor + 1).min(self.matches().len().saturating_sub(1))
                };
            } else {
                let text = &mut self.product.text;
                match key {
                    "u" if m.control => text.clear(),
                    "backspace" => {
                        text.pop();
                    }
                    "space" => text.push(' '),
                    _ if !m.control && !m.alt => {
                        if let Some(s) = &k.key_char {
                            text.push_str(s)
                        }
                    }
                    _ => {}
                }
                self.product.cursor = 0;
                if self.product.batch {
                    self.batch_preview(self.product.text.clone(), cx);
                }
            }
            cx.notify();
            return true;
        }
        if self.editing == Some(Field::Filter) && chord == "ctrl-shift-f" {
            self.product_command(Command::Recursive, cx);
            return true;
        }
        if self.editing.is_some() {
            return false;
        }
        if chord == "ctrl-shift-p" {
            self.product_command(Command::Palette, cx);
            return true;
        }
        if m.control {
            for (name, default, action) in self.catalog() {
                if self
                    .prefs
                    .bindings
                    .get(name)
                    .map_or(default, String::as_str)
                    == chord
                {
                    self.dispatch(action, cx);
                    return true;
                }
            }
        } else if !m.alt
            && !m.platform
            && key != "space"
            && k.key_char
                .as_ref()
                .is_some_and(|s| s.chars().any(|c| !c.is_control()))
        {
            self.editing = Some(Field::Filter);
        }
        false
    }
}
fn git_status(path: PathBuf) -> Result<HashMap<PathBuf, String>, String> {
    #[cfg(unix)]
    use std::os::unix::ffi::OsStrExt;
    let out = Process::new("git")
        .current_dir(&path)
        .args([
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--ignored=matching",
            "--no-renames",
            "--ignore-submodules=all",
            "--",
            ".",
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(tr("Git indisponível ou pasta fora de um repositório.").into());
    }
    let mut root = path.as_path();
    while !root.join(".git").exists() {
        root = root.parent().ok_or(tr("Repositório não encontrado."))?;
    }
    let mut map = HashMap::new();
    for entry in out.stdout.split(|&b| b == 0).filter(|s| s.len() > 3) {
        #[cfg(windows)]
        let item = root.join(std::str::from_utf8(&entry[3..]).map_err(|e| e.to_string())?);
        #[cfg(unix)]
        let item = root.join(std::ffi::OsStr::from_bytes(&entry[3..]));
        let status = String::from_utf8_lossy(&entry[..2]).trim().to_string();
        for parent in item.ancestors().take_while(|p| *p != path) {
            map.entry(parent.to_owned())
                .or_insert_with(|| status.clone());
        }
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::git_status;
    use std::{fs, process::Command};

    #[test]
    fn git_status_distinguishes_untracked_and_ignored_inside_a_subfolder() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let Ok(status) = Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
        else {
            return;
        };
        assert!(status.success());
        let folder = root.join("parte 1");
        fs::create_dir(&folder).unwrap();
        fs::write(root.join(".gitignore"), "*.tmp\n").unwrap();
        let file = folder.join("a.txt");
        fs::write(&file, "exemplo").unwrap();
        fs::write(folder.join("teste.tmp"), "descartável").unwrap();
        let entries = git_status(folder.clone()).unwrap();
        assert_eq!(entries.get(&file).map(String::as_str), Some("??"));
        assert_eq!(
            entries.get(&folder.join("teste.tmp")).map(String::as_str),
            Some("!!")
        );
    }
}
