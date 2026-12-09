//! Windows registry read helpers for St Link Utility.

pub const APP_KEY: &str = "Software\\St\\St Link Utility";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\St Link Utility";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\St Link Utility") },
        RegValue { name: "Version",     value: String::from("v2.6.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("St Link Utility") },
        RegValue { name: "Publisher",       value: String::from("St") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\St Link Utility\\uninstall.exe\"") },
    ]
}
