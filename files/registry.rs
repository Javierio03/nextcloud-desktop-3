//! Windows registry read helpers for Nextcloud Desktop 3.

pub const APP_KEY: &str = "Software\\Nextcloud\\Nextcloud Desktop 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nextcloud Desktop 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nextcloud Desktop 3") },
        RegValue { name: "Version",     value: String::from("v1.5.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nextcloud Desktop 3") },
        RegValue { name: "Publisher",       value: String::from("Nextcloud") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nextcloud Desktop 3\\uninstall.exe\"") },
    ]
}
