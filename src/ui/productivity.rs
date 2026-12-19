use super::*;
use crate::productivity::Command as Cmd;
use rustfiles::locale::tr;
impl Explorer {
    pub(super) fn product_panel(&self, cx: &mut Context<Self>) -> Option<Div> {
        let p = &self.product;
        if !p.open {
            return None;
        }
        let c = self.style;
        let mut panel = div()
            .id("commands")
            .w(px(500.))
            .max_w(relative(0.94))
            .max_h(relative(0.8))
            .overflow_y_scroll()
            .occlude()
            .bg(rgb(c.surface))
            .border_1()
            .border_color(rgb(c.border))
            .p_3()
            .rounded_xl()
            .shadow_lg()
            .child(
                bar(36.)
                    .child(if p.batch {
                        tr("Renomear em lote")
                    } else {
                        tr("Comandos")
                    })
                    .child(div().flex_1())
                    .child(self.button(
                        "exit",
                        "Esc".into(),
                        Action::Product(Cmd::Close),
                        false,
                        cx,
                    )),
            )
            .child(
                bar(36.)
                    .rounded_md()
                    .bg(rgb(c.selected))
                    .child(format!("{}▏", p.text)),
            );
        if p.batch {
            panel = panel.child(tr("Padrão com {nome}, {n:03} e {ext} · Ctrl+U limpa"));
            if let Some(plan) = &p.plan {
                for (from, to) in plan.changes.iter().take(100) {
                    panel = panel.child(div().py_1().child(format!(
                        "{} → {}",
                        from.file_name().unwrap_or_default().to_string_lossy(),
                        to.file_name().unwrap_or_default().to_string_lossy()
                    )));
                }
                if let Some(error) = plan.errors.first() {
                    panel = panel.child(error.clone());
                } else {
                    panel = panel.child(self.button(
                        "rename-apply",
                        rustfiles::localized!(
                            "Aplicar a {} itens",
                            "Apply to {} items",
                            plan.changes.len()
                        ),
                        Action::Product(Cmd::Apply),
                        true,
                        cx,
                    ));
                }
            }
        } else {
            let catalog = self.catalog();
            if p.bind.is_some() {
                panel = panel.child(tr(
                    "Ctrl+Alt e uma tecla livre · Backspace restaura o padrão",
                ));
            }
            for (row, i) in self.matches().into_iter().enumerate() {
                let (label, key, _) = &catalog[i];
                let shortcut = self.prefs.bindings.get(*label).map_or(*key, String::as_str);
                panel = panel.child(
                    bar(34.)
                        .child(
                            self.button(
                                ("run", i),
                                tr(label).to_string(),
                                Action::Product(Cmd::Run(i)),
                                p.cursor == row,
                                cx,
                            )
                            .flex_1()
                            .justify_start(),
                        )
                        .child(self.button(
                            ("bind", i),
                            if shortcut.is_empty() {
                                tr("Atalho").into()
                            } else {
                                shortcut.into()
                            },
                            Action::Product(Cmd::Bind(i)),
                            p.bind == Some(i),
                            cx,
                        )),
                );
            }
        }
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .justify_center()
                .items_center()
                .bg(rgba(0x00000066))
                .child(panel),
        )
    }
}
