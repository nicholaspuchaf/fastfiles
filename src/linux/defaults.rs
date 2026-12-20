//! Associação por usuário. O arquivo do pacote fica intacto.
use super::*;
use std::{fs, io::Write};

const DESKTOP: &str = "rustfiles.desktop";
const MIME: &str = "inode/directory";

fn launcher(exe: &str) -> Result<String, String> {
    if exe.chars().any(char::is_control) {
        return Err(tr("Caminho inválido.").into());
    }
    // Exec tem duas camadas de escape e expande códigos como %f.
    let mut escaped = String::new();
    for ch in exe.chars() {
        match ch {
            '\\' => escaped.push_str(r"\\\\"),
            '"' | '$' | '`' => {
                escaped.push_str(r"\\");
                escaped.push(ch)
            }
            '%' => escaped.push_str("%%"),
            _ => escaped.push(ch),
        }
    }
    Ok(
        include_str!("../../packaging/linux/rustfiles.desktop").replace(
            "Exec=rustfiles",
            &format!("Exec=/usr/bin/env \"{escaped}\""),
        ),
    )
}

fn write(path: &Path, data: &str) -> std::io::Result<()> {
    let dir = path.parent().unwrap();
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(data.as_bytes())?;
    file.persist(path)?;
    Ok(())
}

pub fn change(restore: bool) -> Result<String, String> {
    let dirs = directories::BaseDirs::new().ok_or(tr("Caminho inválido."))?;
    let backup = dirs
        .config_dir()
        .join("rustfiles/previous-directory-handler");
    let current = || run(Command::new("xdg-mime").args(["query", "default", MIME]));
    let before = current()?;
    let wanted = if restore {
        if before != DESKTOP {
            return Err(tr("Outro gerenciador já está ativo.").into());
        }
        let old =
            fs::read_to_string(&backup).map_err(|_| tr("Nenhuma associação anterior salva."))?;
        if old.contains('/') || old.starts_with('-') || !old.ends_with(".desktop") {
            return Err(tr("Caminho inválido.").into());
        }
        old
    } else {
        if before != DESKTOP {
            write(&backup, &before).map_err(|e| e.to_string())?;
        }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let apps = dirs.data_dir().join("applications");
        if exe != Path::new("/usr/bin/rustfiles") || apps.join(DESKTOP).exists() {
            write(
                &apps.join(DESKTOP),
                &launcher(exe.to_str().ok_or(tr("Caminho inválido."))?)?,
            )
            .map_err(|e| e.to_string())?;
            write(
                &dirs
                    .data_dir()
                    .join("icons/hicolor/scalable/apps/rustfiles.svg"),
                include_str!("../../packaging/linux/rustfiles.svg"),
            )
            .map_err(|e| e.to_string())?;
            let _ = Command::new("update-desktop-database").arg(apps).status();
        }
        DESKTOP.into()
    };
    run(Command::new("xdg-mime").args(["default", &wanted, MIME]))?;
    if current()? != wanted {
        return Err(tr("O desktop não confirmou a associação.").into());
    }
    Ok(format!("{MIME} → {wanted}"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn executable_is_one_argument() {
        let entry = super::launcher("/tmp/a %f/Rust Files").unwrap();
        assert!(entry.contains("Exec=/usr/bin/env \"/tmp/a %%f/Rust Files\" %f\n"));
        assert!(super::launcher("/tmp/a\nExec=bad").is_err());
    }
}
