//! Caminhos do Linux podem conter bytes que não formam UTF-8. Não grave no
//! diário a versão de exibição, que perderia a identidade do arquivo.
use serde::{Deserialize, Deserializer, Serializer};
use std::ffi::OsString;
#[cfg(unix)]
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

#[cfg(unix)]
pub fn serialize<S: Serializer>(path: &Path, writer: S) -> Result<S::Ok, S::Error> {
    writer.serialize_bytes(path.as_os_str().as_bytes())
}

#[cfg(unix)]
pub fn deserialize<'de, D: Deserializer<'de>>(reader: D) -> Result<PathBuf, D::Error> {
    Vec::<u8>::deserialize(reader).map(|bytes| OsString::from_vec(bytes).into())
}

// O diário no Windows conserva inclusive nomes UTF-16 com substitutos isolados.
#[cfg(windows)]
pub fn serialize<S: Serializer>(path: &Path, writer: S) -> Result<S::Ok, S::Error> {
    use std::os::windows::ffi::OsStrExt;
    writer.collect_seq(path.as_os_str().encode_wide())
}
#[cfg(windows)]
pub fn deserialize<'de, D: Deserializer<'de>>(reader: D) -> Result<PathBuf, D::Error> {
    use std::os::windows::ffi::OsStringExt;
    Vec::<u16>::deserialize(reader).map(|units| OsString::from_wide(&units).into())
}
