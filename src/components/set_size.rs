
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const SETTING_EXE: &[u8] = include_bytes!("..\\..\\setting\\src-tauri\\target\\release\\setting.exe");

pub struct Setting {
    exe_path: PathBuf,
    is_run: bool,
}

impl Setting {
    pub fn new() -> Self {           
        // 使用标准库的 `env::temp_dir()` 获取系统临时目录
        let mut temp_dir = std::env::temp_dir();
        temp_dir.push("setting_exe"); // 创建一个子目录避免冲突
        std::fs::create_dir_all(&temp_dir).unwrap(); // 确保目录存在
        let exe_path = temp_dir.join("setting.exe");
        std::fs::write(&exe_path, SETTING_EXE).unwrap();
        // 这里替换为您要启动的EXE路径
        Setting {
            exe_path,
            is_run: false,
        }
    }

    pub fn do_model(&mut self, cfg_set: &str) -> Result<String, Box<dyn std::error::Error>> { 
        if self.is_run {
            return Err("正在进行设置...".into())
        }
        self.is_run = true;
        // 启动外部程序
        let mut child  = Command::new(self.exe_path.clone())
            .arg(&cfg_set)
            .stdout(Stdio::piped()) 
            .spawn()?;

        let stdout = child.stdout
        .take()
        .ok_or("Failed to get stdout")?;
        
        let reader = BufReader::new(stdout);
        let mut last_line = String::new();
        for line in reader.lines() {
            if !last_line.is_empty() {
                last_line.push('\n');
            }
            match line {
                Ok(x) => last_line.push_str(&x),
                Err(_e) => continue,
            }
        }
        self.is_run = false;
        Ok(last_line)
    }
    
}

impl Drop for Setting {
    fn drop(&mut self) {
        self.exe_path.pop();
        let _ = std::fs::remove_dir_all(&self.exe_path);
    }
}

