//! Integrações opcionais da sessão Linux. Chamadas a processos e consultas
//! de dispositivos rodam fora da thread da janela.
pub mod defaults;
pub mod devices;
pub mod picker;
use super::*;
use devices::Device;
use std::path::Path;
use url::Url;

#[derive(Default)]
pub struct State {
    pub panel: bool,
    pub pending: bool,
    pub inventory: Inventory,
    pub message: String,
    pub picker: Option<picker::Picker>,
}
#[derive(Default)]
pub struct Inventory {
    pub usb: Vec<Device>,
    pub android: Vec<(String, String)>,
    pub mounts: Vec<Mount>,
    pub errors: Vec<String>,
}
pub struct Mount {
    pub path: PathBuf,
    pub remote: bool,
    pub capacity: Option<(u64, u64)>,
}

#[derive(serde::Deserialize)]
struct GioInventory {
    android: Vec<(String, String)>,
    schemes: Vec<String>,
}
#[derive(Clone)]
pub enum Cmd {
    Devices,
    Close,
    Address(&'static str),
    Connect(String),
    Unmount(PathBuf),
    Usb(Device),
    Default(bool),
    OpenWith(PathBuf),
    Notifications,
    Accept,
    Cancel,
    Name,
}

fn run(cmd: &mut Command) -> Result<String, String> {
    let output = cmd
        .output()
        .map_err(|e| format!("{} · {e}", cmd.get_program().to_string_lossy()))?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "{} · {}",
            cmd.get_program().to_string_lossy(),
            reason.trim().lines().last().unwrap_or("Erro")
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end_matches('\n')
        .to_owned())
}

fn gio(action: &str) -> Command {
    let mut command = Command::new("python3");
    command.args(["-I", "-c", include_str!("linux/gio.py"), action]);
    command
}

pub fn inspect(folder: PathBuf) -> Inventory {
    let mut data = Inventory::default();
    let mut paths = vec![PathBuf::from("/"), PathBuf::from("/home"), folder];
    if let Ok(volumes) = volumes::mounted() {
        paths.extend(volumes.into_iter().map(|v| v.path))
    }
    let gvfs = directories::BaseDirs::new().and_then(|d| d.runtime_dir().map(|p| p.join("gvfs")));
    if let Some(runtime) = &gvfs {
        if let Ok(entries) = runtime.read_dir() {
            paths.extend(entries.flatten().map(|e| e.path()));
        }
    }
    paths.sort();
    paths.dedup();
    let mounts = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let mut seen = HashSet::new();
    for path in paths {
        let remote = gvfs.as_deref().is_some_and(|g| path.parent() == Some(g));
        if !remote && gvfs.as_deref().is_some_and(|g| path.starts_with(g)) {
            continue;
        }
        if !remote && devices::device_id(&mounts, &path).is_some_and(|id| !seen.insert(id)) {
            continue;
        }
        let stats = rustix::fs::statvfs(&path).ok();
        if !remote && stats.is_none() {
            continue;
        }
        data.mounts.push(Mount {
            path,
            remote,
            capacity: stats.map(devices::capacity),
        });
    }
    match devices::usb() {
        Ok(list) => data.usb = list,
        Err(e) => data.errors.push(e),
    }
    match run(&mut gio("list"))
        .and_then(|s| serde_json::from_str::<GioInventory>(&s).map_err(|e| e.to_string()))
    {
        Ok(list) => {
            data.android = list.android;
            let missing: Vec<_> = [("sftp", "gvfs"), ("smb", "gvfs-smb"), ("mtp", "gvfs-mtp")]
                .iter()
                .filter(|(scheme, _)| !list.schemes.iter().any(|s| s == scheme))
                .map(|(_, pkg)| *pkg)
                .collect();
            if !missing.is_empty() {
                data.errors.push(format!(
                    "{} · {}",
                    tr("Opcionais ausentes"),
                    missing.join(", ")
                ))
            }
        }
        Err(e) => data.errors.push(e),
    }
    data
}

pub fn remote(text: &str) -> Result<String, String> {
    // GVfs também identifica Android pelo endereço USB entre colchetes.
    if text
        .strip_prefix("mtp://[usb:")
        .and_then(|s| s.trim_end_matches('/').strip_suffix(']'))
        .is_some_and(|p| {
            p.split_once(',')
                .is_some_and(|(bus, dev)| bus.parse::<u16>().is_ok() && dev.parse::<u16>().is_ok())
        })
    {
        return Ok(text.to_owned());
    }
    let uri = Url::parse(text).map_err(|_| tr("URI inválida."))?;
    if !matches!(uri.scheme(), "sftp" | "smb" | "mtp")
        || !uri.has_host()
        || uri.password().is_some()
        || uri.fragment().is_some()
        || uri.query().is_some()
        || text.chars().any(char::is_control)
    {
        return Err(tr("Use SMB, SFTP ou MTP sem senha no endereço.").into());
    }
    Ok(uri.to_string())
}

enum ResultView {
    Inventory(Inventory),
    Opened(PathBuf),
    Notice(String),
    Refresh,
}

fn perform(command: Cmd, folder: PathBuf) -> Result<ResultView, String> {
    match command {
        Cmd::Devices => Ok(ResultView::Inventory(inspect(folder))),
        Cmd::Default(restore) => defaults::change(restore).map(ResultView::Notice),
        Cmd::Usb(device) => {
            Ok(devices::toggle(device)?.map_or(ResultView::Refresh, ResultView::Opened))
        }
        Cmd::Unmount(path) => {
            run(Command::new("gio").args(["mount", "-u"]).arg(path))?;
            Ok(ResultView::Refresh)
        }
        Cmd::Connect(uri) => {
            let path = PathBuf::from(run(gio("connect").arg(remote(&uri)?))?);
            if !path.is_absolute() || !path.is_dir() {
                return Err(tr("Pasta inexistente.").into());
            }
            Ok(ResultView::Opened(path))
        }
        _ => unreachable!(),
    }
}

impl Explorer {
    pub fn linux_command(&mut self, command: Cmd, cx: &mut Context<Self>) {
        match command {
            Cmd::Accept | Cmd::Cancel | Cmd::Name => return self.picker_command(command, cx),
            Cmd::Close => self.linux.panel = false,
            Cmd::Address(scheme) => {
                self.linux.panel = false;
                self.dispatch(Action::Edit(Field::Address), cx);
                self.address = scheme.into();
            }
            Cmd::Notifications => {
                self.prefs.silent = !self.prefs.silent;
                let _ = self.save.send(self.prefs.clone());
            }
            Cmd::OpenWith(path) => self.launch(move || run(gio("open").arg(path)).map(|_| ()), cx),
            _ if self.linux.pending => self.message = tr("Aguarde a operação atual.").into(),
            _ => {
                if matches!(command, Cmd::Usb(_) | Cmd::Unmount(_))
                    && (!self.jobs.jobs.is_empty() || self.archive_job.running.is_some())
                {
                    self.linux.message = tr("Aguarde a operação atual.").into();
                    cx.notify();
                    return;
                }
                self.editing = None;
                self.linux.panel = matches!(command, Cmd::Devices | Cmd::Usb(_) | Cmd::Unmount(_));
                self.linux.pending = true;
                self.linux.message.clear();
                self.message = tr("Aguarde…").into();
                let folder = self.pages[self.active].tab.path.clone();
                let task = cx
                    .background_executor()
                    .spawn(async move { perform(command, folder) });
                cx.spawn(async move |view, cx| {
                    let result = task.await;
                    let _ = view.update(cx, |app, cx| {
                        app.linux.pending = false;
                        app.message.clear();
                        match result {
                            Ok(ResultView::Inventory(data)) => app.linux.inventory = data,
                            Ok(ResultView::Notice(text)) => app.message = text,
                            Ok(ResultView::Refresh) => app.linux_command(Cmd::Devices, cx),
                            Ok(ResultView::Opened(path)) => {
                                app.linux.panel = false;
                                app.dispatch(Action::Open(path), cx);
                            }
                            Err(error) => {
                                app.message = error.clone();
                                app.linux.message = error;
                            }
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
        }
        cx.notify();
    }

    pub fn notify_desktop(&self, cx: &mut Context<Self>) {
        if cfg!(test) || self.prefs.silent || self.linux.picker.is_some() {
            return;
        }
        let text = self
            .message
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        cx.show_system_notification(SystemNotification {
            tag: "rustfiles-operations".into(),
            title: "Rustfiles".into(),
            body: text.into(),
            actions: vec![],
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn remote_address_has_no_password() {
        for uri in [
            "smb://host/share",
            "sftp://me@host:2222/home/me",
            "mtp://phone/",
        ] {
            assert!(super::remote(uri).is_ok())
        }
        for uri in [
            "sftp://me:secret@host",
            "file:///etc",
            "http://host",
            "smb://",
        ] {
            assert!(super::remote(uri).is_err())
        }
    }
}
