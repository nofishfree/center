use windows::{
    core::{w, PCWSTR},
    Win32::Foundation::*,
    Win32::System::Threading::*,
};

const APP_MUTEX_NAME: PCWSTR = w!("center");

pub fn create_windows_mutex() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        // 尝试创建一个命名互斥体
        let _mutex = CreateMutexW(None, false, APP_MUTEX_NAME)?;

        let last_error = GetLastError();
        if last_error == ERROR_ALREADY_EXISTS {
            // 另一个实例已在运行
            println!("Another instance is already running.");
            return Err("Another instance is already running.".into());
        }

        // 当前是唯一实例，继续执行主逻辑
        println!("This is the only instance. Running...");

        Ok(())
    }
}