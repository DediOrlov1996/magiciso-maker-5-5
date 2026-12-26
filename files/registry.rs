//! Windows registry read helpers for Magiciso Maker 5 5.

pub const APP_KEY: &str = "Software\\Magiciso\\Magiciso Maker 5 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Magiciso Maker 5 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Magiciso Maker 5 5") },
        RegValue { name: "Version",     value: String::from("v1.6.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Magiciso Maker 5 5") },
        RegValue { name: "Publisher",       value: String::from("Magiciso") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Magiciso Maker 5 5\\uninstall.exe\"") },
    ]
}
