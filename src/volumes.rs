#[cfg(unix)]
use std::ffi::OsString;
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::os::unix::ffi::OsStringExt;
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub struct Volume {
    pub name: String,
    pub path: PathBuf,
    pub removable: bool,
}

#[cfg(unix)]
pub fn mounted() -> std::io::Result<Vec<Volume>> {
    let mounts = fs::read("/proc/self/mountinfo")?;
    Ok(parse_mounts(&mounts))
}

// O kernel representa espaços e outros caracteres como sequências octais.
#[cfg(unix)]
pub(crate) fn mount_path(bytes: &[u8]) -> PathBuf {
    let mut path = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some((&byte, tail)) = rest.split_first() {
        if let [b'\\', a @ b'0'..=b'3', b @ b'0'..=b'7', c @ b'0'..=b'7', next @ ..] = rest {
            path.push((a - b'0') * 64 + (b - b'0') * 8 + (c - b'0'));
            rest = next;
        } else {
            path.push(byte);
            rest = tail;
        }
    }
    OsString::from_vec(path).into()
}

#[cfg(unix)]
fn parse_mounts(bytes: &[u8]) -> Vec<Volume> {
    let mut volumes: Vec<_> = bytes
        .split(|&b| b == b'\n')
        .filter_map(parse_volume)
        .collect();
    volumes.sort_by(|a, b| a.path.cmp(&b.path));
    volumes.dedup_by(|a, b| a.path == b.path);
    volumes
}

#[cfg(unix)]
fn parse_volume(line: &[u8]) -> Option<Volume> {
    let mut fields = line.split(|&byte| byte == b' ');
    let device_number = std::str::from_utf8(fields.nth(2)?).ok()?;
    let path = mount_path(fields.nth(1)?);
    fields.find(|field| *field == b"-")?;
    let source = mount_path(fields.nth(1)?);
    let media = ["/media", "/run/media", "/mnt"]
        .iter()
        .any(|root| path.starts_with(root));
    if !media
        && (!source.starts_with("/dev")
            || matches!(
                path.to_str(),
                Some(
                    "/" | "/home"
                        | "/root"
                        | "/srv"
                        | "/boot"
                        | "/boot/efi"
                        | "/efi"
                        | "/var"
                        | "/tmp"
                )
            )
            || path.starts_with("/var")
            || path.starts_with("/.snapshots"))
    {
        return None;
    }
    let device = source.file_name()?.to_string_lossy();
    let name = path.file_name()?.to_string_lossy();
    Some(Volume {
        name: format!("{name} ({device})"),
        removable: is_removable(device_number),
        path,
    })
}

#[cfg(unix)]
fn is_removable(device_number: &str) -> bool {
    let Ok(node) = fs::canonicalize(Path::new("/sys/dev/block").join(device_number)) else {
        return false;
    };
    // Alguns SSDs USB reportam removable=0. O caminho físico identifica o barramento.
    if node
        .components()
        .any(|part| part.as_os_str().as_encoded_bytes().starts_with(b"usb"))
    {
        return true;
    }
    node.ancestors()
        .take(2)
        .any(|dir| fs::read_to_string(dir.join("removable")).is_ok_and(|flag| flag.trim() == "1"))
}

#[cfg(unix)]
#[cfg(test)]
mod tests {
    use super::{mount_path, parse_mounts};
    use std::path::Path;

    #[test]
    fn mounted_drives_exclude_system_and_decode_names() {
        let mounts = br"1 0 8:1 / / rw - ext4 /dev/sda1 rw
2 1 8:2 / /run/media/me/USB\040Drive rw shared:1 - ext4 /dev/sdb1 rw
3 1 0:5 / /proc rw - proc proc rw
4 1 8:3 / /data rw - ext4 /dev/sda3 rw";
        let volumes = parse_mounts(mounts);
        assert_eq!(volumes.len(), 2);
        assert_eq!(volumes[0].path, Path::new("/data"));
        assert_eq!(volumes[1].name, "USB Drive (sdb1)");
        assert_eq!(mount_path(br"/a\134b"), Path::new("/a\\b"));
    }
}

#[cfg(windows)]
pub fn mounted() -> std::io::Result<Vec<Volume>> {
    use windows_sys::Win32::Storage::FileSystem::GetLogicalDrives;
    // SAFETY: GetLogicalDrives não recebe ponteiros.
    let mask = unsafe { GetLogicalDrives() };
    if mask == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok((0..26)
        .filter(|n| mask & (1 << n) != 0)
        .map(|n| {
            let name = format!("{}:", char::from(b'A' + n));
            Volume {
                path: PathBuf::from(format!("{name}\\")),
                name,
                removable: false,
            }
        })
        .collect())
}
