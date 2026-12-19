pub mod archives;
pub mod encoded_path;
pub mod listing;
pub mod locale;
pub mod navigation;
pub mod operations;
pub mod order;
pub mod rename;
pub mod transfer;

/// O perfil portátil não muda as variáveis XDG herdadas por outros programas.
pub fn profile_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "linux")]
    if let Some(path) = std::env::var_os("RUSTFILES_PROFILE")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        return Some(path);
    }
    None
}
