//! Windows registry read helpers for Miktex.

pub const APP_KEY: &str = "Software\\Miktex\\Miktex";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Miktex";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Miktex") },
        RegValue { name: "Version",     value: String::from("v2.4.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Miktex") },
        RegValue { name: "Publisher",       value: String::from("Miktex") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Miktex\\uninstall.exe\"") },
    ]
}
