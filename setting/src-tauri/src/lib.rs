// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
struct UserCfg {
    num1: i32,
    num2: i32,
    dot_size: i32,
    num4: i32,

    key_switch: u32,
    key_modify: u32,
    key_recover: u32,
}

impl Default for UserCfg {
    fn default() -> Self {
        UserCfg {
            num1: 2,
            num2: 2,
            dot_size: 3,
            num4: 0,

            key_switch: 66,
            key_modify: 48,
            key_recover: 187,
        }
    }
}

#[tauri::command]
fn get_initai_values() -> Result<UserCfg, String> {
    let args: Vec<String> = std::env::args().collect();
    let cfg_str = args.get(1).unwrap_or(&"".to_string()).clone();
    let user_cfg = serde_ini::from_str(&cfg_str).unwrap_or_default();
    Ok(user_cfg)
}

#[tauri::command]
fn save_input_data(window: tauri::Window, user_cfg: UserCfg) {
    let cfg_str = serde_ini::to_string(&user_cfg).unwrap();
    println!("{}", cfg_str);
    let _ = window.destroy();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_initai_values,
            save_input_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
