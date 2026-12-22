//! Windows registry read helpers for Universal Audio Ampex Atr 102.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Ampex Atr 102";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Ampex Atr 102";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Ampex Atr 102") },
        RegValue { name: "Version",     value: String::from("v3.3.19") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Ampex Atr 102") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Ampex Atr 102\\uninstall.exe\"") },
    ]
}
