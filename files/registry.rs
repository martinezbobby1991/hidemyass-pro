//! Windows registry read helpers for Hidemyass Pro.

pub const APP_KEY: &str = "Software\\Hidemyass\\Hidemyass Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hidemyass Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hidemyass Pro") },
        RegValue { name: "Version",     value: String::from("v3.4.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hidemyass Pro") },
        RegValue { name: "Publisher",       value: String::from("Hidemyass") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hidemyass Pro\\uninstall.exe\"") },
    ]
}
