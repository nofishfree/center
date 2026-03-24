#[cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use center::components::{window::create_window, app_mutex::create_windows_mutex};


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 创建互斥锁
    create_windows_mutex()?;

    // 创建白点
    create_window()?;

    Ok(())
}