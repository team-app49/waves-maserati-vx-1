//! Windows registry read helpers for Waves Maserati Vx 1.

pub const APP_KEY: &str = "Software\\Waves\\Waves Maserati Vx 1";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Maserati Vx 1";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Maserati Vx 1") },
        RegValue { name: "Version",     value: String::from("v2.9.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Maserati Vx 1") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Maserati Vx 1\\uninstall.exe\"") },
    ]
}
