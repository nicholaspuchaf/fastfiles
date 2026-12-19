// O GPUI 0.3 oferece texto no Wayland. Para arquivos usamos o tipo MIME
// próprio, sem interpretar texto comum da área de transferência como caminho.
use super::*;
use crate::commands::Transfer;
use rustfiles::locale::tr;
use std::{io::Write, process::Stdio};
use url::Url;

const URIS: &str = "text/uri-list";
const GNOME: &str = "x-special/gnome-copied-files";

fn encode(paths: &[PathBuf], cut: bool) -> Result<String, String> {
    let mut data = if cut {
        String::from("cut\n")
    } else {
        String::new()
    };
    for path in paths {
        let uri = Url::from_file_path(path).map_err(|_| tr("Caminho inválido."))?;
        data.push_str(uri.as_str());
        data.push_str(if cut { "\n" } else { "\r\n" });
    }
    Ok(data)
}

fn decode(data: &str, gnome: bool) -> Result<(Vec<PathBuf>, bool), String> {
    let mut lines = data.lines();
    let cut = if gnome {
        match lines.next() {
            Some("cut") => true,
            Some("copy") => false,
            _ => return Err(tr("Operação da área de transferência inválida.").into()),
        }
    } else {
        false
    };
    let mut paths = vec![];
    for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let uri = Url::parse(line).map_err(|_| tr("URI inválida."))?;
        if uri.scheme() != "file"
            || uri.host().is_some()
            || uri.fragment().is_some()
            || uri.query().is_some()
        {
            return Err(tr("Somente arquivos locais são aceitos.").into());
        }
        let path = uri.to_file_path().map_err(|_| tr("Caminho inválido."))?;
        if path.file_name().is_none() || path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(tr("Caminho inválido.").into());
        }
        paths.push(path);
    }
    if paths.is_empty() {
        return Err(tr("Copie arquivos antes de colar.").into());
    }
    Ok((paths, cut))
}

fn publish(paths: &[PathBuf], cut: bool) -> Result<(), String> {
    let data = encode(paths, cut)?;
    let mut child = Command::new("wl-copy")
        .args(["--type", if cut { GNOME } else { URIS }])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let write = child.stdin.take().unwrap().write_all(data.as_bytes());
    let status = child.wait().map_err(|e| e.to_string())?;
    write.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(status.to_string());
    }
    Ok(())
}

fn read() -> Result<(Vec<PathBuf>, bool), String> {
    for mime in [GNOME, URIS] {
        let output = Command::new("wl-paste")
            .args(["--no-newline", "--type", mime])
            .output()
            .map_err(|e| format!("wl-paste: {e}"))?;
        if output.status.success() {
            let data = std::str::from_utf8(&output.stdout)
                .map_err(|_| tr("Lista de arquivos inválida."))?;
            return decode(data, mime == GNOME);
        }
    }
    Err(tr("A área de transferência não contém arquivos locais.").into())
}

impl Explorer {
    pub(super) fn copy_files(&mut self, paths: Vec<PathBuf>, cut: bool, cx: &mut Context<Self>) {
        self.busy = true;
        self.editing = None;
        let task = cx.background_executor().spawn(async move {
            let system =
                std::env::var_os("WAYLAND_DISPLAY").is_some() && publish(&paths, cut).is_ok();
            (paths, system)
        });
        cx.spawn(async move |view, cx| {
            let (paths, system) = task.await;
            let _ = view.update(cx, |app, cx| {
                app.busy = false;
                app.local_clipboard = !system;
                let scope = if system { "" } else { tr(" só no Rustfiles") };
                app.message = rustfiles::localized!(
                    "{} para {}{scope} · Ctrl+V",
                    "{} to {}{scope} · Ctrl+V",
                    crate::commands::item_count(paths.len()),
                    if cut { tr("mover") } else { tr("copiar") }
                );
                app.clipboard = Some((paths, cut));
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn paste_files(
        &mut self,
        folder: PathBuf,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        if self.local_clipboard {
            let (paths, cut) = self
                .clipboard
                .clone()
                .ok_or(tr("Copie arquivos antes de colar."))?;
            return self.transfer(
                &paths,
                &folder,
                if cut {
                    Transfer::PasteCut
                } else {
                    Transfer::Copy
                },
                cx,
            );
        }
        self.busy = true;
        let task = cx.background_executor().spawn(async { read() });
        cx.spawn(async move |view, cx| {
            let result = task.await;
            let _ = view.update(cx, |app, cx| {
                app.busy = false;
                let result = result.and_then(|(paths, cut)| {
                    // Só mover quando o recorte partiu desta instância do Rustfiles.
                    let own_cut = cut
                        && app
                            .clipboard
                            .as_ref()
                            .is_some_and(|(original, was_cut)| *was_cut && *original == paths);
                    if cut && !own_cut {
                        return Err(tr(
                            "Recorte externo não confirmado. Use Copiar no aplicativo de origem.",
                        )
                        .into());
                    }
                    app.transfer(
                        &paths,
                        &folder,
                        if own_cut {
                            Transfer::PasteCut
                        } else {
                            Transfer::Copy
                        },
                        cx,
                    )
                });
                if let Err(error) = result {
                    app.message = error;
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::{decode, encode};
    use std::{os::unix::ffi::OsStringExt, path::PathBuf};
    #[test]
    fn file_uris_round_trip() {
        let paths = vec![
            PathBuf::from("/tmp/a b%#\nç"),
            PathBuf::from(std::ffi::OsString::from_vec(b"/tmp/\xff".to_vec())),
        ];
        for cut in [false, true] {
            assert_eq!(
                decode(&encode(&paths, cut).unwrap(), cut).unwrap(),
                (paths.clone(), cut)
            );
        }
        for invalid in [
            "file://host/path",
            "https://example.org",
            "file:///",
            "/tmp/file",
            "file:///tmp/%00",
        ] {
            assert!(decode(invalid, false).is_err());
        }
    }
}
