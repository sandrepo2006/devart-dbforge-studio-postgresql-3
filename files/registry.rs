//! Windows registry read helpers for Devart Dbforge Studio Postgresql 3.

pub const APP_KEY: &str = "Software\\Devart\\Devart Dbforge Studio Postgresql 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Devart Dbforge Studio Postgresql 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Devart Dbforge Studio Postgresql 3") },
        RegValue { name: "Version",     value: String::from("v3.0.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Devart Dbforge Studio Postgresql 3") },
        RegValue { name: "Publisher",       value: String::from("Devart") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Devart Dbforge Studio Postgresql 3\\uninstall.exe\"") },
    ]
}
