use std::path::PathBuf;

pub fn app_root_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let appdata = std::env::var_os("APPDATA").ok_or("APPDATA is not available")?;
    Ok(PathBuf::from(appdata).join("AutoStart"))
}

pub fn config_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(app_root_dir()?.join("config"))
}

pub fn backup_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(app_root_dir()?.join("backups"))
}

pub fn log_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(app_root_dir()?.join("logs"))
}
