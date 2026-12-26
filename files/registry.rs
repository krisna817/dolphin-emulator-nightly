//! Windows registry read helpers for Dolphin Emulator Nightly.

pub const APP_KEY: &str = "Software\\Dolphin\\Dolphin Emulator Nightly";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dolphin Emulator Nightly";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dolphin Emulator Nightly") },
        RegValue { name: "Version",     value: String::from("v3.3.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dolphin Emulator Nightly") },
        RegValue { name: "Publisher",       value: String::from("Dolphin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dolphin Emulator Nightly\\uninstall.exe\"") },
    ]
}
