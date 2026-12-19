use super::*;
use rustfiles::locale::tr;

impl Explorer {
    // O lançador pode esperar o aplicativo externo terminar. Não bloquear a janela.
    pub(crate) fn launch(
        &self,
        job: impl FnOnce() -> Result<(), String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let result = cx.background_executor().spawn(async move { job() });
        cx.spawn(async move |view, cx| {
            if let Err(error) = result.await {
                let _ = view.update(cx, |app, cx| {
                    app.message = error;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn open_external(&self, path: PathBuf, cx: &mut Context<Self>) {
        self.launch(
            move || {
                let launcher = if cfg!(windows) {
                    "explorer.exe"
                } else if cfg!(target_os = "macos") {
                    "open"
                } else {
                    "xdg-open"
                };
                let status = Command::new(launcher).arg(path).status().map_err(|err| {
                    rustfiles::localized!(
                        "Falha ao iniciar {launcher}: {err}",
                        "Could not launch {launcher}: {err}"
                    )
                })?;
                if status.success() || cfg!(windows) {
                    Ok(())
                } else {
                    Err(rustfiles::localized!(
                        "Não foi possível abrir o arquivo ({status}).",
                        "Could not open file ({status})."
                    ))
                }
            },
            cx,
        );
    }

    pub(super) fn launch_terminal(&self, folder: PathBuf, cx: &mut Context<Self>) {
        self.launch(
            move || {
                // TERMINAL é um executável, sem interpolar o caminho em uma linha de shell.
                let programs = std::env::var_os("TERMINAL").into_iter().chain(
                    [
                        #[cfg(windows)]
                        "wt.exe",
                        "xdg-terminal-exec",
                        "foot",
                        "kitty",
                        "alacritty",
                        "wezterm",
                        "konsole",
                        "gnome-terminal",
                        "xterm",
                    ]
                    .map(Into::into),
                );
                for program in programs {
                    match Command::new(&program).current_dir(&folder).spawn() {
                        Ok(mut child) => {
                            std::thread::spawn(move || {
                                let _ = child.wait();
                            });
                            return Ok(());
                        }
                        Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                        Err(err) => {
                            return Err(rustfiles::localized!(
                                "Falha ao abrir terminal: {err}",
                                "Could not open terminal: {err}"
                            ))
                        }
                    }
                }
                Err(tr("Terminal não encontrado. Configure a variável TERMINAL.").into())
            },
            cx,
        );
    }
}
