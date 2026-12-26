//! Windows registry read helpers for Devolutions Password Hub Business.

pub const APP_KEY: &str = "Software\\Devolutions\\Devolutions Password Hub Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Devolutions Password Hub Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Devolutions Password Hub Business") },
        RegValue { name: "Version",     value: String::from("v4.6.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Devolutions Password Hub Business") },
        RegValue { name: "Publisher",       value: String::from("Devolutions") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Devolutions Password Hub Business\\uninstall.exe\"") },
    ]
}
