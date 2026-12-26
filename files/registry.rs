//! Windows registry read helpers for Goodsync Enterprise 12.

pub const APP_KEY: &str = "Software\\Goodsync\\Goodsync Enterprise 12";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Goodsync Enterprise 12";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Goodsync Enterprise 12") },
        RegValue { name: "Version",     value: String::from("v1.3.18") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Goodsync Enterprise 12") },
        RegValue { name: "Publisher",       value: String::from("Goodsync") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Goodsync Enterprise 12\\uninstall.exe\"") },
    ]
}
