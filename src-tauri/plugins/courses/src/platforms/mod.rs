pub use libreget_core::platforms::traits;

pub mod hotmart;
pub mod kiwify;
pub mod skool;
pub mod udemy;

pub fn session_file(filename: &str) -> anyhow::Result<std::path::PathBuf> {
    let data_dir =
        dirs::data_dir().ok_or_else(|| anyhow::anyhow!("Could not find app data directory"))?;
    let target = data_dir.join("libreget").join(filename);
    if let Some(parent) = target.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    Ok(target)
}
