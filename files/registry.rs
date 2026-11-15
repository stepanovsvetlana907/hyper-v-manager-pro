//! Windows registry read helpers for Hyper V Manager Pro.

pub const APP_KEY: &str = "Software\\Hyper\\Hyper V Manager Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hyper V Manager Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hyper V Manager Pro") },
        RegValue { name: "Version",     value: String::from("v4.3.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hyper V Manager Pro") },
        RegValue { name: "Publisher",       value: String::from("Hyper") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hyper V Manager Pro\\uninstall.exe\"") },
    ]
}
