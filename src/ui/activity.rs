use super::*;
use crate::transfers::{Command as Cmd, Panel};
use rustfiles::locale::tr;
use rustfiles::transfer::Choice;
impl Explorer {
    pub(super) fn floating(&self, id: &'static str) -> Stateful<Div> {
        let c = self.style;
        div()
            .id(id)
            .absolute()
            .bottom_3()
            .right_3()
            .w(px(406.))
            .max_w(relative(0.94))
            .max_h(relative(0.78))
            .overflow_y_scroll()
            .occlude()
            .rounded_xl()
            .bg(if self.prefs.flat() {
                rgb(c.surface).into()
            } else {
                linear_gradient(
                    150.,
                    linear_color_stop(rgb(c.selected).alpha(0.97), 0.),
                    linear_color_stop(rgb(c.surface).alpha(0.96), 0.7),
                )
            })
            .shadow_lg()
            .border_1()
            .border_color(rgb(c.border))
            .p_3()
    }
    pub(super) fn activity(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let c = self.style;
        let mut body = self.floating("activity");
        let btn = |id: usize, label: &str, cmd: Cmd, cx: &mut Context<Self>| {
            self.button(
                ("job-action", id),
                label.into(),
                Action::Jobs(cmd),
                false,
                cx,
            )
        };
        let title = match &self.jobs.panel {
            Panel::Closed => {
                if self.jobs.jobs.is_empty() {
                    return (!self.jobs.notice.is_empty())
                        .then(|| body.child(self.jobs.notice.clone()));
                }
                tr("Transferências")
            }
            Panel::Trash(_) => tr("Lixeira"),
            Panel::History(_) => tr("Histórico de operações"),
            Panel::Recovery(_) => tr("Operações interrompidas"),
        };
        let closed = matches!(self.jobs.panel, Panel::Closed);
        body = body.child(
            bar(32.)
                .child(glyph(icon!("activity"), 17.).text_color(rgb(c.accent)))
                .child(title)
                .child(div().flex_1())
                .child(btn(
                    0,
                    if closed {
                        if self.jobs.collapsed {
                            "+"
                        } else {
                            "−"
                        }
                    } else {
                        "×"
                    },
                    if closed { Cmd::Toggle } else { Cmd::Close },
                    cx,
                )),
        );
        match &self.jobs.panel {
            Panel::Closed if !self.jobs.collapsed => {
                for job in &self.jobs.jobs {
                    let s = job.control.status();
                    let id = job.id;
                    let n = id * 10;
                    let mut row = div()
                        .py_2()
                        .border_t_1()
                        .border_color(rgb(c.border))
                        .child(
                            bar(26.)
                                .child(glyph(icon!("folder"), 16.).text_color(rgb(c.accent)))
                                .child(
                                    div()
                                        .flex_1()
                                        .truncate()
                                        .child(format!("{} → {}", s.name, s.destination)),
                                )
                                .child(format!("{:.0}%", s.fraction() * 100.)),
                        )
                        .child(
                            div().rounded_full().h(px(5.)).bg(rgb(c.border)).child(
                                div()
                                    .rounded_full()
                                    .h_full()
                                    .w(relative(s.fraction()))
                                    .bg(rgb(c.accent)),
                            ),
                        );
                    if let Some(conflict) = s.conflict {
                        row = row
                            .child(rustfiles::localized!(
                                "Já existe {}",
                                "Already exists: {}",
                                conflict.target.display()
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .child(btn(n, tr("Ignorar"), Cmd::Answer(id, Choice::Skip), cx))
                                    .child(btn(
                                        n + 1,
                                        tr("Manter ambos"),
                                        Cmd::Answer(id, Choice::KeepBoth),
                                        cx,
                                    ))
                                    .when(conflict.can_replace, |b| {
                                        b.child(btn(
                                            n + 2,
                                            tr("Substituir"),
                                            Cmd::Answer(id, Choice::Replace),
                                            cx,
                                        ))
                                    })
                                    .child(btn(
                                        n + 3,
                                        if job.all {
                                            tr("✓ Aplicar a todos")
                                        } else {
                                            tr("Aplicar a todos")
                                        },
                                        Cmd::All(id),
                                        cx,
                                    ))
                                    .child(btn(n + 4, tr("Cancelar"), Cmd::Cancel(id), cx)),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .child(tr("Substituir envia a versão anterior à lixeira.")),
                            );
                    } else {
                        let speed = s
                            .seconds_left()
                            .map(|secs| {
                                rustfiles::localized!(
                                    "{} /s · {}s restantes",
                                    "{} /s · {}s left",
                                    file_size(s.bytes_per_second as u64),
                                    secs
                                )
                            })
                            .unwrap_or_else(|| s.phase.into());
                        row = row
                            .child(
                                bar(26.)
                                    .text_size(px(META))
                                    .text_color(rgb(c.secondary))
                                    .child(rustfiles::localized!(
                                        "{} / {}   ·   {} de {}",
                                        "{} / {}   ·   {} of {}",
                                        file_size(s.bytes),
                                        file_size(s.total),
                                        s.item,
                                        s.count
                                    )),
                            )
                            .child(
                                bar(32.)
                                    .child(div().flex_1().truncate().child(if s.paused {
                                        tr("Pausada").into()
                                    } else {
                                        speed
                                    }))
                                    .child(btn(
                                        n,
                                        if s.paused {
                                            tr("Continuar")
                                        } else {
                                            tr("Pausar")
                                        },
                                        Cmd::Pause(id),
                                        cx,
                                    ))
                                    .child(btn(n + 1, tr("Cancelar"), Cmd::Cancel(id), cx)),
                            );
                    }
                    body = body.child(row);
                }
            }
            Panel::Trash(items) => {
                if items.is_empty() {
                    body = body.child(tr("A lixeira está vazia."));
                }
                for (i, item) in items.iter().enumerate() {
                    body = body.child(
                        div()
                            .pt_2()
                            .child(item.original.display().to_string())
                            .child(
                                bar(34.)
                                    .child(item.deleted.replace('T', " "))
                                    .child(div().flex_1())
                                    .child(btn(i + 1, tr("Restaurar"), Cmd::Restore(i), cx)),
                            ),
                    );
                }
            }
            Panel::History(items) => {
                if items.is_empty() {
                    body = body.child(tr("Nenhuma operação registrada."));
                }
                for item in items {
                    body = body.child(div().pt_3().child(item.summary())).child(
                        div()
                            .text_size(px(META))
                            .text_color(rgb(c.secondary))
                            .child(
                                item.details
                                    .iter()
                                    .chain(&item.errors)
                                    .take(20)
                                    .cloned()
                                    .collect::<Vec<_>>()
                                    .join("\n"),
                            ),
                    );
                }
            }
            Panel::Recovery(items) => {
                for (i, item) in items.iter().enumerate() {
                    body = body.child(format!(
                        "{} · {}",
                        item.operation.label(),
                        item.operation.source().display()
                    ));
                    for path in item
                        .original
                        .iter()
                        .chain(item.partial.iter())
                        .chain(item.operation.target().map(PathBuf::from).iter())
                    {
                        body = body.child(path.display().to_string());
                    }
                    body = body.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .when(item.original.is_some(), |b| {
                                b.child(btn(i * 3 + 1, tr("Restaurar origem"), Cmd::Recover(i), cx))
                            })
                            .when(item.retry.is_some(), |b| {
                                b.child(btn(i * 3 + 2, tr("Recopiar"), Cmd::Retry(i), cx))
                            })
                            .child(btn(i * 3 + 3, tr("Dispensar aviso"), Cmd::Dismiss(i), cx)),
                    );
                }
            }
            _ => {}
        }
        Some(body)
    }
}
