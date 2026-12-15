//! Windows registry read helpers for Toon Boom Storyboard Pro 24.

pub const APP_KEY: &str = "Software\\Toon\\Toon Boom Storyboard Pro 24";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Toon Boom Storyboard Pro 24";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Toon Boom Storyboard Pro 24") },
        RegValue { name: "Version",     value: String::from("v2.8.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Toon Boom Storyboard Pro 24") },
        RegValue { name: "Publisher",       value: String::from("Toon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Toon Boom Storyboard Pro 24\\uninstall.exe\"") },
    ]
}
