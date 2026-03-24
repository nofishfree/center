use once_cell::sync::Lazy;
use platform_dirs::AppDirs;
use serde::{Serialize, Deserialize};

use windows::{
    core::{PCWSTR, w, GUID},
    Win32::{Foundation::HWND, Graphics::GdiPlus::{
        self, *
    }, System::Com::*, UI::Shell::{Common::*, *}}, 
};

use std::result::Result::{self, Ok};

static FILE_PATH: Lazy<String> = Lazy::new(|| {
    // 获取用户数据
    let app_dirs = AppDirs::new(Some("center"), false);
    match &app_dirs {
        Some(x) => x.data_dir.to_str().unwrap_or_default(),
        None => ""
    }
    .to_string()
});

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct UserCfg {
    pub num1: u32,
    pub num2: u32,
    pub dot_size: i32,
    pub num4: u32,

    pub key_switch: u32,
    pub key_modify: u32,
    pub key_recover: u32,
}

impl UserCfg {
    pub fn load_data() -> Self {
        || -> Result<Self, Box<dyn std::error::Error>> {
            let ini_content = std::fs::read_to_string(&*FILE_PATH)?;
            let data: UserCfg = serde_ini::from_str(&ini_content)?;
            Ok(data)
        }()
        .unwrap_or_default()
    }
    
    pub fn save_data(&self) -> Result<(), Box<dyn std::error::Error>> {
        let ini_string = serde_ini::to_string(self)?;
        // 将字符串写入文件
        std::fs::write(&*FILE_PATH, ini_string)?;
        Ok(())
    }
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

#[derive(Clone, Copy)]
pub struct SafeHWND(HWND);
impl From::<HWND> for SafeHWND {
    fn from(value: HWND) -> Self {
        SafeHWND(value)
    }
}

impl From<SafeHWND> for HWND {
    fn from(value: SafeHWND) -> Self {
        value.0
    }    
}

unsafe impl Send for SafeHWND {}

// 绘制白点
#[allow(non_upper_case_globals)]
const PixelFormat32bppARGB: u32 = 10 | (32 << 8) | PixelFormatAlpha | PixelFormatGDI | PixelFormatCanonical;

pub unsafe fn create_white_image(dot_size: i32) -> Result<*mut GpBitmap, Box<dyn std::error::Error>>{ unsafe {
    let mut bitmap = std::ptr::null_mut();
    let status = GdipCreateBitmapFromScan0(
        dot_size, 
        dot_size, 
        0,  // stride，0表示自动计算
        PixelFormat32bppARGB as i32, 
        None,
        &mut bitmap
    );
    if status != GdiPlus::Ok {
            return Err("Failed to create bitmap".into());
    }
    let mut bmp_data = BitmapData::default();
    let rect = Rect {
        X: 0,
        Y: 0,
        Width: dot_size,
        Height: dot_size,
    };
    if GdiPlus::Ok == GdipBitmapLockBits(
        bitmap, 
        &rect, 
        ImageLockModeWrite.0 as u32, 
        PixelFormat32bppARGB as i32, 
        &mut bmp_data
    ) {
        draw_white_dot_on_argb(bmp_data.Scan0, dot_size);
        GdipBitmapUnlockBits(bitmap, &mut bmp_data);
    }
    
    Ok(bitmap)
}}

// 绘制白色圆点到ARGB位图
unsafe fn draw_white_dot_on_argb(data: *mut std::ffi::c_void, dot_size: i32) {
    // 清除为全透明
    let data_size = (dot_size * dot_size * 4) as usize;
    unsafe {std::ptr::write_bytes(data as *mut u8, 0, data_size) };

    // 计算圆点位置
    let center_x = dot_size / 2;
    let center_y = dot_size / 2;
    let radius = dot_size / 2;

    // 绘制白色圆点
    for y in (center_y - radius)..(center_y + radius) {
        if y < 0 || y >= dot_size {
            continue;
        }

        for x in (center_x - radius)..(center_x + radius) {
            if x < 0 || x >= dot_size {
                continue;
            }

            let dx = x - center_x;
            let dy = y - center_y;
            if dx * dx + dy * dy <= radius * radius {
                // 计算像素位置
                let pixel_offset = ((y * dot_size + x) * 4) as isize;
                let pixel = unsafe { (data as *mut u8).offset(pixel_offset) };

                // 设置像素为不透明白色 (BGRA格式)
                unsafe {
                    pixel.write(255);     // Blue
                    pixel.offset(1).write(255);  // Green
                    pixel.offset(2).write(255);  // Red
                    pixel.offset(3).write(255);  // Alpha (不透明)
                }
            }
        }
    }
}

/// 选择 PNG 图片并加载为 GpImage
pub unsafe fn select_png_image() -> Result<*mut GpImage, Box<dyn std::error::Error>> { unsafe {
    // 初始化 COM
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    
    // 创建文件对话框
    let file_dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)?;
    
    // 设置 PNG 过滤器
    let filter = COMDLG_FILTERSPEC {
        pszName: w!("PNG 图片 (*.png)"),
        pszSpec: w!("*.png"),
    };
    
    file_dialog.SetFileTypes(&[filter])?;
    file_dialog.SetFileTypeIndex(1)?;
    
    // 显示对话框
    if let Err(e) = file_dialog.Show(None) {
        CoUninitialize();
        return Err(e.into());
    }
    
    // 获取文件路径
    let shell_item: IShellItem = file_dialog.GetResult()?;
    let file_path_ptr = shell_item.GetDisplayName(SIGDN_FILESYSPATH)?;
    
    let file_path = PCWSTR::from_raw(file_path_ptr.0).to_string()?;
    
    // 加载 PNG 图片
    let file_path_wide: Vec<u16> = file_path.encode_utf16().chain(Some(0)).collect();
    let mut image: *mut GpImage = std::ptr::null_mut();
    let status = GdipLoadImageFromFile(PCWSTR(file_path_wide.as_ptr()), &mut image);
    
    // 清理
    CoTaskMemFree(Some(file_path_ptr.0 as *const _));
    CoUninitialize();
    
    if status == Status(0) && !image.is_null() {
        Ok(image)
    } else {
        Err("加载PNG图片失败".into())
    }
}}


/// ```
/// let image: Gpimage;
/// GdipSaveImageToFile(
///     image,
///     w!("select.png"),
///     &_ENCODER_PNG,
///     std::ptr::null_mut()
/// );
/// assert_eq!(sum, 5);
/// ```
// 定义图像编码器 CLSID（GUID）
const _ENCODER_PNG: GUID = GUID::from_u128(0x557CF406_1A04_11D3_9A73_0000F81EF32E);
const _ENCODER_JPEG: GUID = GUID::from_u128(0x557CF401_1A04_11D3_9A73_0000F81EF32E);
const _ENCODER_BMP: GUID = GUID::from_u128(0x557CF400_1A04_11D3_9A73_0000F81EF32E);
const _ENCODER_GIF: GUID = GUID::from_u128(0x557CF402_1A04_11D3_9A73_0000F81EF32E);
const _ENCODER_TIFF: GUID = GUID::from_u128(0x557CF405_1A04_11D3_9A73_0000F81EF32E);