use once_cell::sync::Lazy;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::{
    core::w,
    Win32::Foundation::*,
    Win32::Graphics::Gdi::*,
    Win32::Graphics::GdiPlus::*,
    Win32::UI::WindowsAndMessaging::*,
    Win32::UI::Shell::*,
};

use std::result::Result::{self, Ok};
use std::error::Error;
use std::sync::{Arc, RwLock};
use std::{thread, usize};

use crate::components::hook::*;
use crate::components::set_size::*;
use crate::components::generic::*;

// 1. 定义全局变量存储图像和GDI+令牌
static mut G_IMAGE: *mut GpImage = std::ptr::null_mut();

// 定义托盘图标ID和消息ID
const TRAY_ICON_ID: u32 = 1;
const WM_TRAYICON: u32 = WM_APP + 1;

// 菜单项ID
const IDM_SELECT_IMAGE: u32 = 1001;
const IDM_RESTORE_WHITE_POINT: u32 = 1002;
const IDM_SETTINGS: u32 = 1003;
const IDM_EXIT: u32 = 1004;

// 全局变量存储托盘图标状态
static mut TRAY_ICON_ADDED: bool = false;

static G_USER_CFG: Lazy<Arc<RwLock<UserCfg>>> =  Lazy::new(|| {
    Arc::new(RwLock::new(UserCfg::load_data()))
});

// 准心状态
static mut G_CROSSHAIR_STATUS: Lazy<CrosshairStatus> = Lazy::new(|| {
    CrosshairStatus::default()
});

// 鼠标右键是否按下
static mut MOUSE_RBUTTON_DOWN: bool = false;

// 设置界面
static mut G_SETTING: *mut Setting = std::ptr::null_mut();

// 是否自定义图片
static mut IS_CUSTOMIZE_IMAGE: bool = false;

pub fn create_window() -> Result<(), Box<dyn Error>> {
    unsafe {
        let cfg = G_USER_CFG.read().unwrap();
        let hinstance = GetModuleHandleW(None)?.into();
        // 3. 初始化 GDI+ (用于加载和绘制图像)        
        let mut gdiplus_token =  0;
        let mut startup_input = GdiplusStartupInput::default();
        startup_input.GdiplusVersion = 1;
        GdiplusStartup(&mut gdiplus_token, &startup_input, std::ptr::null_mut());

        // TODO: 加载用户提供的图像到全局变量 IMAGE
        // 例如: IMAGE = Some(Image::FromFile(w!("path/to/image.png"))?);

        // 4. 注册窗口类
        let class_name = w!("TransparentTopmostWindow");
        let wnd_class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: hinstance,
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&wnd_class);

        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let screen_weight = GetSystemMetrics(SM_CYSCREEN);

        // 计算窗口位置 - 屏幕正中间
        let pos_x = (screen_width - cfg.dot_size) / 2;
        let pos_y = (screen_weight - cfg.dot_size) / 2;

        // 5. 创建窗口 (关键：设置扩展样式)
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST, // 无边框、透明、不可激活
            class_name,
            w!("Image Window"),
            WS_POPUP, // 弹出式窗口，无边框
            pos_x,
            pos_y,
            cfg.dot_size, // 窗口宽度
            cfg.dot_size, // 窗口高度
            None, // 无父窗口
            None, // 无菜单
            Some(hinstance),
            None,
        )?;

        // 6. 设置窗口透明度 (例如 80% 不透明)
        SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA)?;

        // 7. 设置窗口始终置顶
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST), // 置顶标志
            0, 0, 0, 0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )?;

        // 8. 显示窗口并进入消息循环
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);

        // 添加托盘图标
        add_tray_icon(hwnd)?;

        // 创建钩子
        let _hooks = GlobalHooks::new(hwnd, &cfg, &mut *G_CROSSHAIR_STATUS)?;

        // 初始化设置界面
        let mut setting = Setting::new();
        G_SETTING = &mut setting;

        drop(cfg);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // 9. 清理资源
        let _ = remove_tray_icon(hwnd);
        GdiplusShutdown(gdiplus_token);
        G_USER_CFG.read().unwrap().save_data()?;
    }
    Ok(())
}

extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT { unsafe {
    match msg {
        WM_PAINT => {
            // TODO: 在此处使用 GDI+ 绘制图像
            // 1. 获取设备上下文 (BeginPaint)
            // 2. 创建 Graphics 对象 (Graphics::FromHDC)
            // 3. 使用 Graphics::DrawImage 绘制全局变量 IMAGE
            // 4. 释放资源 (EndPaint)
            if G_IMAGE.is_null()  {                
                let cfg = G_USER_CFG.read().unwrap();
                G_IMAGE = create_white_image(cfg.dot_size).unwrap() as *mut _;
            }
            {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);     
                
                // 创建Graphics对象
                let mut graphics = std::ptr::null_mut();
                let create_status = GdipCreateFromHDC(hdc, &mut graphics);
                
                if create_status != Status(0i32) || graphics.is_null() {
                    let _ = EndPaint(hwnd, &ps);
                    return LRESULT(0);
                }
                
                // 获取图像尺寸
                let mut image_width: u32 = 0;
                let mut image_height: u32 = 0;
                let _ = GdipGetImageWidth(G_IMAGE, &mut image_width);
                let _ = GdipGetImageHeight(G_IMAGE, &mut image_height);

                // 绘制图像
                let _ = GdipDrawImageRect(graphics, G_IMAGE, 0.0,0.0, image_width as f32, image_height as f32);
                
                // 清理资源
                let _ = GdipDeleteGraphics(graphics);
                let _ = EndPaint(hwnd, &ps);
            }
            LRESULT(0)
        }
        WM_TRAYICON => {
            match lparam.0 as u32 {
                WM_RBUTTONUP => {
                    if let Err(e) = show_tray_menu(hwnd) {
                        println!("{:?}", e);
                    }
                }
                WM_LBUTTONDBLCLK => {
                    setting(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_COPYDATA => {
            // 处理WM_COPYDATA消息
            let copy_data_ptr = lparam.0 as *const COPYDATASTRUCT;
            if !copy_data_ptr.is_null() {
                let copy_data = *copy_data_ptr;
                let user_cfg = G_USER_CFG.read().unwrap();
                match copy_data.dwData {                    
                    0 => {  // 设置功能确认，修改窗口                        
                        // 获取当前窗口位置
                        let (width, height) = if IS_CUSTOMIZE_IMAGE {
                            // 获取图像尺寸
                            let mut image_width: u32 = 0;
                            let mut image_height: u32 = 0;
                            let _ = GdipGetImageWidth(G_IMAGE, &mut image_width);
                            let _ = GdipGetImageHeight(G_IMAGE, &mut image_height);
                            (image_width as i32, image_height as i32)

                        } else {
                            (user_cfg.dot_size, user_cfg.dot_size)
                        };
                        println!("copydata: width: {}, height: {}", width, height);
                        let screen_width = GetSystemMetrics(SM_CXSCREEN);
                        let screen_weight = GetSystemMetrics(SM_CYSCREEN);

                        // 计算窗口位置 - 屏幕正中间
                        let pos_x = (screen_width - width) / 2;
                        let pos_y = (screen_weight - height) / 2;
                        // 设置新的窗口大小
                        // 注意：对于无边框窗口，我们使用SetWindowPos来调整大小
                        let result = SetWindowPos(
                            hwnd,
                            Some(HWND_TOP),
                            pos_x,
                            pos_y,
                            width,
                            height,
                            SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                        
                        if result.is_ok() {                            
                            // 强制重绘窗口以显示新尺寸
                            let _ = InvalidateRect(Some(hwnd), None, true);
                            let _ = UpdateWindow(hwnd);
                        }                    
                    }
                    1 => {  // 右键按下
                        MOUSE_RBUTTON_DOWN = true;
                    }
                    2 => {  // 右键抬起
                        MOUSE_RBUTTON_DOWN = false;
                    }
                    3 | 4 =>{   // 切换 | 修改
                        match G_CROSSHAIR_STATUS.dir {
                            DirCrosshair::Num1 => if user_cfg.num1 > 0 {
                                G_CROSSHAIR_STATUS.num1 += 1;
                                G_CROSSHAIR_STATUS.num1 %= user_cfg.num1;
                            }
                            DirCrosshair::Num2 => if user_cfg.num2 > 0{
                                G_CROSSHAIR_STATUS.num2 += 1;
                                G_CROSSHAIR_STATUS.num2 %= user_cfg.num2;
                            }
                            DirCrosshair::Num4 => if user_cfg.num4 > 0{
                                G_CROSSHAIR_STATUS.num4 += 1;
                                G_CROSSHAIR_STATUS.num4 %= user_cfg.num4;
                            }
                            _ => ()
                        }
                    }
                    5 =>{   // 恢复
                        *G_CROSSHAIR_STATUS = CrosshairStatus::default();
                    }
                    _ => {} // 仅刷新窗口
                }

                let (num, size) = match G_CROSSHAIR_STATUS.dir {
                    DirCrosshair::Num1 => {
                        (G_CROSSHAIR_STATUS.num1 , user_cfg.num1)
                    }
                    DirCrosshair::Num2 => {
                        (G_CROSSHAIR_STATUS.num2 , user_cfg.num2)
                    }
                    DirCrosshair::Num4 => {
                        (G_CROSSHAIR_STATUS.num4 , user_cfg.num4)
                    }
                    _ => (0, 1)
                };
                let show_window_cmd = match size {
                    0 => SW_HIDE,
                    1 => SW_SHOW,
                    _ => if MOUSE_RBUTTON_DOWN {
                        if num < size - 1 {
                            SW_HIDE
                        } else {
                            SW_SHOW
                        }
                    } else {
                        if size > 0 {
                            SW_SHOW
                        } else {
                            SW_HIDE
                        }
                    }
                };
                let _ = ShowWindow(hwnd, show_window_cmd);
            }
            LRESULT(0) // 表示处理失败或数据无效
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}}

unsafe fn add_tray_icon(hwnd: HWND) -> Result<(), Box<dyn Error>> { unsafe {
    // 创建托盘图标数据结构
    let mut tray_icon_data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAYICON,
        hIcon: {
            // 加载图标
            let handle = LoadImageW(
                None,           // 实例句柄，从文件加载时传 NULL
                w!("assets\\icon.ico"),             // 文件路径
                IMAGE_ICON,                     // 加载图标
                0, 0,                           // 使用实际尺寸（系统自动取可用尺寸）
                LR_LOADFROMFILE | LR_DEFAULTSIZE, // 从文件加载，并自动选择尺寸
            );
            // 如果加载失败，可以回退到默认图标
            match handle {
                Ok(h) => HICON(h.0),
                Err(_) => LoadIconW(None, IDI_APPLICATION)?,
            }
        },
        ..Default::default()
    };
    
    // 设置提示文本
    let tip = w!("图像窗口");
    tray_icon_data.szTip = std::mem::zeroed();
    std::ptr::copy_nonoverlapping(
        tip.as_ptr(),
        tray_icon_data.szTip.as_mut_ptr(),
        tip.len().min(tray_icon_data.szTip.len() - 1),
    );

    
    // 添加托盘图标
    let _ = Shell_NotifyIconW(NIM_ADD, &tray_icon_data);
    
    TRAY_ICON_ADDED = true;
    
    Ok(())
}}

unsafe fn remove_tray_icon(hwnd: HWND) -> Result<(), Box<dyn Error>> { unsafe {
    if TRAY_ICON_ADDED {
        let tray_icon_data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_ICON_ID,
            ..Default::default()
        };
        
        let _ = Shell_NotifyIconW(NIM_DELETE, &tray_icon_data);
        TRAY_ICON_ADDED = false;
    }
    
    Ok(())
}}

unsafe fn show_tray_menu(hwnd: HWND) -> Result<(), Box<dyn Error>> { unsafe {
    // 创建弹出菜单
    let hmenu = CreatePopupMenu()?;
    
    // 添加"选择图片"菜单项
    AppendMenuW(
        hmenu,
        MF_STRING,
        IDM_SELECT_IMAGE as usize,
        w!("选择图片"),
    )?;
    
    // 添加"还原白点"菜单项
    AppendMenuW(
        hmenu,
        MF_STRING,
        IDM_RESTORE_WHITE_POINT as usize,
        w!("还原白点"),
    )?;
    
    // 添加"设置"菜单项
    AppendMenuW(
        hmenu,
        MF_STRING,
        IDM_SETTINGS as usize,
        w!("设置"),
    )?;
    
    
    // 添加"退出"菜单项
    AppendMenuW(
        hmenu,
        MF_STRING,
        IDM_EXIT as usize,
        w!("退出"),
    )?;
    
    // 获取当前鼠标位置
    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt)?;
    
    // 设置窗口为前台窗口
    let _ = SetForegroundWindow(hwnd);
    
    // 显示弹出菜单并获取选中的命令
    let cmd = TrackPopupMenu(
        hmenu,
        TPM_RETURNCMD | TPM_NONOTIFY,
        pt.x,
        pt.y,
        Some(0),
        hwnd,
        None,
    );
    
    // 销毁菜单
    DestroyMenu(hmenu)?;
    
    // 处理菜单命令
    match cmd.0 as u32 {
        IDM_SELECT_IMAGE => {   
            // TODO: 实现选择图片功能
            let new_image = select_png_image()?;
            if !G_IMAGE.is_null() {
                GdipDisposeImage(G_IMAGE);
                G_IMAGE = std::ptr::null_mut();
            }
            G_IMAGE = new_image;
            IS_CUSTOMIZE_IMAGE = true;
            
            send_copydata(hwnd, 0);
        }
        IDM_RESTORE_WHITE_POINT => {
            // TODO: 实现还原白点功能
            if IS_CUSTOMIZE_IMAGE {
                GdipDisposeImage(G_IMAGE);
                G_IMAGE = std::ptr::null_mut();
            }
            IS_CUSTOMIZE_IMAGE = false;

            send_copydata(hwnd, 0);
        }
        IDM_SETTINGS => {
            // TODO: 实现设置功能
            println!("设置菜单被点击");
            setting(hwnd);
        } 
        IDM_EXIT => {
            // 发送退出消息
            PostMessageW(Some(hwnd), WM_QUIT, WPARAM(0), LPARAM(0))?;
        }
        _ => {}
    }
    
    Ok(())}
}

fn setting(hwnd: HWND) {
    let user_cfg = G_USER_CFG.clone();
    let safe_hwnd: SafeHWND = hwnd.into();
    thread::spawn(move || {
        let old_cfg = UserCfg {
            ..*user_cfg.read().unwrap()
        };
        let cfg_str = serde_ini::to_string(&old_cfg).unwrap();
        let Ok(out_set) = (unsafe { (*G_SETTING).do_model(&cfg_str) })
        else {
            return;
        };
        let new_cfg: UserCfg = serde_ini::from_str(&out_set).unwrap();
        
        if old_cfg != new_cfg { unsafe {
            // 重置状态
            let dot_size = new_cfg.dot_size ;
            *user_cfg.write().unwrap() = new_cfg;
            let _ = user_cfg.read().unwrap().save_data();

            *G_CROSSHAIR_STATUS = CrosshairStatus::default();
            send_copydata(
                safe_hwnd.into(),
                if old_cfg.dot_size == dot_size {
                    usize::MAX
                } else {
                    0
                }
            );
        }}
    });

}

