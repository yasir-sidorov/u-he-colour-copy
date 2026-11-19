//! Windows registry read helpers for U He Colour Copy.

pub const APP_KEY: &str = "Software\\U\\U He Colour Copy";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\U He Colour Copy";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\U He Colour Copy") },
        RegValue { name: "Version",     value: String::from("v1.9.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("U He Colour Copy") },
        RegValue { name: "Publisher",       value: String::from("U") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\U He Colour Copy\\uninstall.exe\"") },
    ]
}
