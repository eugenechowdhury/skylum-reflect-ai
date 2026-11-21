//! Windows registry read helpers for Skylum Reflect Ai.

pub const APP_KEY: &str = "Software\\Skylum\\Skylum Reflect Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Skylum Reflect Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Skylum Reflect Ai") },
        RegValue { name: "Version",     value: String::from("v1.2.13") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Skylum Reflect Ai") },
        RegValue { name: "Publisher",       value: String::from("Skylum") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Skylum Reflect Ai\\uninstall.exe\"") },
    ]
}
