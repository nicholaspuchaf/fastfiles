//! Caminhos do Linux podem conter bytes que não formam UTF-8. Não grave no
//! diário a versão de exibição, que perderia a identidade do arquivo.
use serde::{Deserialize, Deserializer, Serializer};
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

pub fn serialize<S: Serializer>(path: &Path, writer: S) -> Result<S::Ok, S::Error> {
    writer.serialize_bytes(path.as_os_str().as_bytes())
}

pub fn deserialize<'de, D: Deserializer<'de>>(reader: D) -> Result<PathBuf, D::Error> {
    Vec::<u8>::deserialize(reader).map(|bytes| OsString::from_vec(bytes).into())
}
