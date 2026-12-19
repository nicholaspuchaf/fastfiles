//! Inventário consultado sob demanda. UDisks decide se a sessão tem permissão.
use super::*;
use serde::Deserialize;

#[derive(Default, Deserialize)]
struct Devices {
    blockdevices: Vec<Block>,
}
#[derive(Deserialize)]
struct Block {
    name: PathBuf,
    #[serde(rename = "type")]
    kind: String,
    tran: Option<String>,
    fstype: Option<String>,
    label: Option<String>,
    mountpoint: Option<PathBuf>,
    #[serde(default)]
    children: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub name: String,
    pub source: PathBuf,
    pub mounted: Option<PathBuf>,
}

fn collect(block: Block, usb: bool, out: &mut Vec<Device>) {
    let usb = usb || block.tran.as_deref() == Some("usb");
    if usb
        && matches!(block.kind.as_str(), "disk" | "part")
        && block.name.parent() == Some(Path::new("/dev"))
        && block
            .fstype
            .as_deref()
            .is_some_and(|s| !matches!(s, "" | "swap" | "crypto_LUKS" | "LVM2_member"))
        && block.mountpoint.as_ref().is_none_or(|p| {
            ["/media", "/run/media", "/mnt"]
                .iter()
                .any(|d| p.starts_with(d))
        })
    {
        out.push(Device {
            name: block
                .label
                .filter(|l| !l.is_empty())
                .unwrap_or_else(|| block.name.display().to_string()),
            source: block.name,
            mounted: block.mountpoint,
        });
    }
    for child in block.children {
        collect(child, usb, out)
    }
}

pub fn usb() -> Result<Vec<Device>, String> {
    let data =
        run(Command::new("lsblk").args(["-Jp", "-o", "NAME,TYPE,TRAN,FSTYPE,LABEL,MOUNTPOINT"]))?;
    let devices: Devices = serde_json::from_str(&data).map_err(|e| e.to_string())?;
    let mut out = vec![];
    for block in devices.blockdevices {
        collect(block, false, &mut out)
    }
    Ok(out)
}

pub fn toggle(device: Device) -> Result<Option<PathBuf>, String> {
    if !usb()?.contains(&device) {
        return Err(tr("Atualize a lista de dispositivos.").into());
    }
    let unmount = device.mounted.is_some();
    run(Command::new("udisksctl")
        .arg(if unmount { "unmount" } else { "mount" })
        .arg("-b")
        .arg(&device.source))?;
    if unmount {
        return Ok(None);
    }
    Ok(usb()?
        .into_iter()
        .find(|d| d.source == device.source)
        .and_then(|d| d.mounted))
}

// Btrfs atribui fsid diferente a cada subvolume. Agrupar por dispositivo
// de montagem evita repetir o espaço livre de um único disco.
pub fn device_id<'a>(mounts: &'a str, path: &Path) -> Option<&'a str> {
    mounts
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_ascii_whitespace();
            let id = fields.nth(2)?;
            let mount = volumes::mount_path(fields.nth(1)?.as_bytes());
            path.starts_with(&mount)
                .then_some((mount.as_os_str().len(), id))
        })
        .max_by_key(|(length, _)| *length)
        .map(|(_, id)| id)
}

pub fn capacity(stats: rustix::fs::StatVfs) -> (u64, u64) {
    let unit = stats.f_frsize;
    (
        stats.f_bavail.saturating_mul(unit),
        stats.f_blocks.saturating_mul(unit),
    )
}

#[cfg(test)]
mod tests {
    use super::{capacity, collect, Path};
    #[test]
    fn subvolumes_share_space_and_nested_devices_take_precedence() {
        let mounts = "1 0 0:36 /@ / rw
2 1 0:36 /@home /home rw
3 2 8:1 / /home/data rw";
        assert_eq!(
            super::device_id(mounts, Path::new("/home/tmp")),
            Some("0:36")
        );
        assert_eq!(
            super::device_id(mounts, Path::new("/home/data/a")),
            Some("8:1")
        );
    }
    #[test]
    fn only_usb_filesystems_outside_system_mounts() {
        let mut devices = vec![];
        for tran in ["usb", "sata"] {
            let input = serde_json::json!({"name":"/dev/test","type":"disk","tran":tran,"children":[
                {"name":"/dev/test1","type":"part","fstype":"vfat","label":"Backup"},
                {"name":"/dev/test2","type":"part","fstype":"ext4","mountpoint":"/"},
                {"name":"/dev/test3","type":"part","fstype":"swap"}]});
            collect(serde_json::from_value(input).unwrap(), false, &mut devices);
        }
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].name, "Backup");
        let (free, total) = capacity(rustix::fs::statvfs(Path::new("/")).unwrap());
        assert!(free <= total);
    }
}
