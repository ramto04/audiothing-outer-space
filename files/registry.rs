//! Windows registry read helpers for Audiothing Outer Space.

pub const APP_KEY: &str = "Software\\Audiothing\\Audiothing Outer Space";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audiothing Outer Space";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audiothing Outer Space") },
        RegValue { name: "Version",     value: String::from("v4.6.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audiothing Outer Space") },
        RegValue { name: "Publisher",       value: String::from("Audiothing") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audiothing Outer Space\\uninstall.exe\"") },
    ]
}
