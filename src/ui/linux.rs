use super::*;
use crate::linux::Cmd;

impl Explorer {
    pub(super) fn linux_settings(&self, cx: &mut Context<Self>) -> Div {
        let mut row = bar(38.);
        for (id, label, cmd, active) in [
            ("default", tr("Tornar padrão"), Cmd::Default(false), false),
            (
                "restore-default",
                tr("Restaurar anterior"),
                Cmd::Default(true),
                false,
            ),
            (
                "notifications",
                tr("Notificações"),
                Cmd::Notifications,
                !self.prefs.silent,
            ),
        ] {
            row = row.child(self.button(id, label.into(), Action::Linux(cmd), active, cx))
        }
        row
    }

    pub(super) fn devices_panel(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let data = &self.linux.inventory;
        let c = self.style;
        let button = |id: &'static str, text: &str, cmd: Cmd, cx: &mut Context<Self>| {
            self.button(id, text.into(), Action::Linux(cmd), false, cx)
        };
        let mut body = self
            .floating("linux-devices")
            .child(
                bar(36.)
                    .child(glyph(icon!("hard-drive"), 18.).text_color(rgb(c.accent)))
                    .child(tr("Dispositivos e rede"))
                    .child(div().flex_1())
                    .child(button("rescan", tr("Atualizar"), Cmd::Devices, cx))
                    .child(button("close-devices", "×", Cmd::Close, cx)),
            )
            .child(
                bar(36.)
                    .child(tr("Conectar"))
                    .child(button("smb", "SMB", Cmd::Address("smb://"), cx))
                    .child(button("sftp", "SFTP", Cmd::Address("sftp://"), cx)),
            );
        if self.linux.pending {
            return body.child(tr("Aguarde…"));
        }
        if !self.linux.message.is_empty() {
            body = body.child(self.linux.message.clone())
        }
        for (i, device) in data.usb.iter().enumerate() {
            body = body.child(
                bar(34.)
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .child(format!("USB · {}", device.name)),
                    )
                    .child(
                        self.button(
                            ("usb", i),
                            tr(if device.mounted.is_some() {
                                "Desmontar"
                            } else {
                                "Montar"
                            })
                            .into(),
                            Action::Linux(Cmd::Usb(device.clone())),
                            false,
                            cx,
                        ),
                    ),
            );
        }
        for (i, (name, uri)) in data.android.iter().enumerate() {
            body = body.child(self.button(
                ("mtp", i),
                format!("Android · {name}"),
                Action::Linux(Cmd::Connect(uri.clone())),
                false,
                cx,
            ));
        }
        for (i, mount) in data.mounts.iter().enumerate() {
            let path = &mount.path;
            let name = if path == std::path::Path::new("/") {
                format!("{}  ·  /", tr("Sistema"))
            } else {
                path.display().to_string()
            };
            let row = bar(32.)
                .child(
                    self.button(("mount", i), name, Action::Open(path.clone()), false, cx)
                        .min_w_0()
                        .flex_1()
                        .justify_start(),
                )
                .when(mount.remote, |row| {
                    row.child(self.button(
                        ("disconnect", i),
                        tr("Desmontar").into(),
                        Action::Linux(Cmd::Unmount(path.clone())),
                        false,
                        cx,
                    ))
                });
            let mut drive = div()
                .p_2()
                .border_t_1()
                .border_color(rgb(c.border))
                .child(row);
            if let Some((free, total)) = mount.capacity {
                let used = total.saturating_sub(free) as f32 / total.max(1) as f32;
                drive = drive
                    .child(
                        div().bg(rgb(c.border)).h(px(5.)).rounded_full().child(
                            div()
                                .h_full()
                                .rounded_full()
                                .w(relative(used))
                                .bg(rgb(c.accent)),
                        ),
                    )
                    .child(
                        div()
                            .mt_1()
                            .text_size(px(META))
                            .text_color(rgb(c.secondary))
                            .child(rustfiles::localized!(
                                "{} livres de {}",
                                "{} free of {}",
                                file_size(free),
                                file_size(total)
                            )),
                    );
            }
            body = body.child(drive);
        }
        body.children(data.errors.iter().map(|error| {
            div()
                .mt_2()
                .text_size(px(META))
                .text_color(rgb(c.secondary))
                .child(error.clone())
        }))
    }
}

impl Explorer {
    pub(super) fn picker_bar(
        &self,
        picker: &crate::linux::picker::Picker,
        cx: &mut Context<Self>,
    ) -> Div {
        use crate::linux::picker::Mode;
        let save = picker.mode == Mode::Save;
        let title = match picker.mode {
            Mode::File => tr("Escolher arquivo"),
            Mode::Files => tr("Escolher arquivos"),
            Mode::Folder | Mode::Folders => tr("Escolher pasta"),
            Mode::Save => tr("Salvar como"),
        };
        bar(44.)
            .child(title)
            .when(save, |r| {
                r.child(
                    self.button(
                        "name",
                        format!("{}▏", picker.name),
                        Action::Linux(Cmd::Name),
                        picker.typing,
                        cx,
                    )
                    .flex_1()
                    .min_w_0()
                    .justify_start(),
                )
            })
            .when(!save, |r| r.child(div().flex_1()))
            .child(self.button(
                "accept",
                tr(if save { "Salvar" } else { "Selecionar" }).into(),
                Action::Linux(Cmd::Accept),
                true,
                cx,
            ))
            .child(self.button(
                "dismiss",
                tr("Cancelar").into(),
                Action::Linux(Cmd::Cancel),
                false,
                cx,
            ))
    }
}
