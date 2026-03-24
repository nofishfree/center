use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_1, VK_2, VK_3, VK_4};
use windows::{
    Win32::Foundation::*,
    Win32::UI::WindowsAndMessaging::*,
};

use std::result::Result::{self, Ok};
use std::error::Error;

use crate::components::generic::UserCfg;

#[derive(Clone, Copy)]
pub enum DirCrosshair {
    Num1,
    Num2,
    Num3,
    Num4,
}

impl Default for DirCrosshair {
    fn default() -> Self {
        DirCrosshair::Num1
    }
}

#[derive(Default, Clone, Copy)]
pub struct CrosshairStatus {
    pub dir: DirCrosshair,
    pub num1: u32,
    pub num2: u32,
    pub num4: u32,
}

static mut G_HWND: HWND = HWND(std::ptr::null_mut());
static mut MOUSE_HOOK: HHOOK = HHOOK(std::ptr::null_mut());
static mut KEYBOARD_HOOK: HHOOK = HHOOK(std::ptr::null_mut());

static mut KEY_SWITCH: *const u32 = std::ptr::null_mut();
static mut KEY_MODIFY: *const u32 = std::ptr::null_mut();
static mut KEY_RECOVER: *const u32 = std::ptr::null_mut();

static mut G_CROSSHAIR_STATUS: *mut CrosshairStatus =  std::ptr::null_mut();

pub struct GlobalHooks;
impl GlobalHooks  {
    pub fn new(hwnd: HWND, user_cfg: &UserCfg, status_ptr: *mut CrosshairStatus) -> Result<GlobalHooks, Box<dyn Error>> {
        unsafe {
            G_HWND = hwnd;
            KEY_SWITCH = &user_cfg.key_switch;
            KEY_MODIFY = &user_cfg.key_modify;
            KEY_RECOVER = &user_cfg.key_recover;

            G_CROSSHAIR_STATUS = status_ptr;

            // 设置低级鼠标钩子
            let mouse_hook = SetWindowsHookExW(
                WH_MOUSE_LL,
                Some(mouse_hook_proc),
                None,
                0,
            )?;
            MOUSE_HOOK = mouse_hook;

            let keyboard_hook = SetWindowsHookExW(
                WH_KEYBOARD_LL,
                Some(keyboard_hook_proc),
                None,
                0,
            )?;
            KEYBOARD_HOOK = keyboard_hook;
        }
        Ok(GlobalHooks)        
    }
}

impl Drop for GlobalHooks  {
    fn drop(&mut self) {
        unsafe {
            // 卸载鼠标钩子
            let _ = UnhookWindowsHookEx(MOUSE_HOOK);

            // 卸载键盘钩子
            let _ = UnhookWindowsHookEx(KEYBOARD_HOOK);
        }
    }
}


// 鼠标钩子回调函数
extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        if code >= 0 {
            println!("{}", wparam.0);
            let mut dw_data = usize::MAX;
            if match wparam.0 as u32 {
                WM_RBUTTONDOWN => {
                    dw_data = 1;
                    true
                }            
                WM_RBUTTONUP => {
                    dw_data = 2;
                    true
                }
                _ => false
            } {
                send_copydata(G_HWND, dw_data);
            }
        }

        CallNextHookEx(Some(MOUSE_HOOK), code, wparam, lparam)
    }
}

// 键盘钩子回调函数
extern "system" fn keyboard_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        if code >= 0 && wparam.0 as u32 == WM_KEYDOWN
        {
            let key_info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
            let mut dw_data = usize::MAX;
            if match key_info.vkCode {
                x if x == *KEY_SWITCH => {
                    dw_data = 3;
                    true
                }                
                x if x == *KEY_MODIFY => {
                    dw_data = 4;
                    true
                }
                x if x == *KEY_RECOVER => {
                    dw_data = 5;
                    true                    
                }
                x if x == VK_1.0 as u32 => {
                    (*G_CROSSHAIR_STATUS).dir = DirCrosshair::Num1;
                    true
                }
                x if x == VK_2.0 as u32 => {
                    (*G_CROSSHAIR_STATUS).dir = DirCrosshair::Num2;
                    true
                }
                x if x == VK_3.0 as u32 => {
                    (*G_CROSSHAIR_STATUS).dir = DirCrosshair::Num3;
                    true
                }
                x if x == VK_4.0 as u32 => {
                    (*G_CROSSHAIR_STATUS).dir = DirCrosshair::Num4;
                    true
                }
                _ => false
            } {
                send_copydata(G_HWND, dw_data);
            }            
        }

        CallNextHookEx(Some(KEYBOARD_HOOK), code, wparam, lparam)
    }
}

pub fn send_copydata(hwnd: HWND, dw_data: usize) {
    let copy_data = COPYDATASTRUCT {
        dwData: dw_data,
        ..COPYDATASTRUCT::default()
    };
    unsafe {
        let _ = SendMessageW(
            hwnd, 
            WM_COPYDATA, 
            Some(WPARAM(0)),
            Some(LPARAM(&copy_data as *const _ as isize))
        );
    }
}