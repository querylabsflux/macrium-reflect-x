//! Windows registry read helpers for Macrium Reflect X.

pub const APP_KEY: &str = "Software\\Macrium\\Macrium Reflect X";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Macrium Reflect X";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Macrium Reflect X") },
        RegValue { name: "Version",     value: String::from("v2.5.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Macrium Reflect X") },
        RegValue { name: "Publisher",       value: String::from("Macrium") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Macrium Reflect X\\uninstall.exe\"") },
    ]
}
