//! Windows registry read helpers for Zoner Photo Studio X.

pub const APP_KEY: &str = "Software\\Zoner\\Zoner Photo Studio X";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zoner Photo Studio X";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Zoner Photo Studio X") },
        RegValue { name: "Version",     value: String::from("v1.4.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Zoner Photo Studio X") },
        RegValue { name: "Publisher",       value: String::from("Zoner") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Zoner Photo Studio X\\uninstall.exe\"") },
    ]
}
