use std::env;
use std::path::PathBuf;

pub fn user_startup_folder() -> Option<PathBuf> {
    env::var_os("APPDATA").map(|appdata| {
        PathBuf::from(appdata).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup")
    })
}

pub fn machine_startup_folder() -> Option<PathBuf> {
    env::var_os("ProgramData").map(|program_data| {
        PathBuf::from(program_data).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup")
    })
}
