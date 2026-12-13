#[cfg(windows)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE,
    KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEINPUT, VK_F1, VK_F10, VK_F11, VK_F12, VK_F2, VK_F3, VK_F4, VK_F5,
    VK_F6, VK_F7, VK_F8, VK_F9, VK_OEM_COMMA, VK_OEM_PERIOD,
};
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetForegroundWindow, GetWindowLongW, GetWindowTextW, SetLayeredWindowAttributes,
    SetWindowLongW, ShowWindow, GWL_EXSTYLE, LWA_ALPHA, SW_HIDE, WS_EX_LAYERED,
};

pub fn parse_vk(key: &str) -> Option<u16> {
    let k = key.trim().to_uppercase();
    #[cfg(windows)]
    {
        match k.as_str() {
            "F1" => Some(VK_F1),
            "F2" => Some(VK_F2),
            "F3" => Some(VK_F3),
            "F4" => Some(VK_F4),
            "F5" => Some(VK_F5),
            "F6" => Some(VK_F6),
            "F7" => Some(VK_F7),
            "F8" => Some(VK_F8),
            "F9" => Some(VK_F9),
            "F10" => Some(VK_F10),
            "F11" => Some(VK_F11),
            "F12" => Some(VK_F12),
            "," => Some(VK_OEM_COMMA),
            "." => Some(VK_OEM_PERIOD),
            s if s.len() == 1 => {
                let ch = s.as_bytes()[0];
                if ch.is_ascii_alphanumeric() {
                    Some(ch as u16)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
    #[cfg(not(windows))]
    {
        let _ = k;
        None
    }
}

pub fn is_key_down(vk: u16) -> bool {
    #[cfg(windows)]
    unsafe {
        (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0
    }
    #[cfg(not(windows))]
    {
        let _ = vk;
        false
    }
}

pub fn foreground_hwnd() -> isize {
    #[cfg(windows)]
    unsafe {
        GetForegroundWindow() as isize
    }
    #[cfg(not(windows))]
    0
}

pub fn foreground_window_title() -> String {
    #[cfg(windows)]
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if len > 0 {
            return String::from_utf16_lossy(&buf[..len as usize]);
        }
        String::new()
    }
    #[cfg(not(windows))]
    String::new()
}

pub fn is_delta_force_focused() -> bool {
    let t = foreground_window_title().to_lowercase();
    t.contains("delta force") || t.contains("deltaforce")
}

/// Kiểm tra nhanh phím đổi vũ khí 1, 2, 3 (Combat Panic Stop)
pub fn is_combat_panic_key_down() -> bool {
    is_key_down(0x31) || is_key_down(0x32) || is_key_down(0x33)
}

/// Tìm HWND cửa sổ chính theo tiêu đề và ẩn xuống khay hệ thống
pub fn hide_window_by_title(title: &str) -> isize {
    #[cfg(windows)]
    unsafe {
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        let hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_HIDE);
            return hwnd as isize;
        }
        0
    }
    #[cfg(not(windows))]
    {
        let _ = title;
        0
    }
}

/// Áp dụng độ mờ (Opacity) thật bằng SetLayeredWindowAttributes (không dùng SetWindowRgn để tránh treo OpenGL/DWM)
pub fn apply_hud_opacity(opacity: f32) -> bool {
    #[cfg(windows)]
    unsafe {
        let wide: Vec<u16> = "Harmonica HUD\0".encode_utf16().collect();
        let hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
        if hwnd.is_null() {
            return false;
        }
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE);
        if (ex & WS_EX_LAYERED as i32) == 0 {
            SetWindowLongW(hwnd, GWL_EXSTYLE, ex | WS_EX_LAYERED as i32);
        }
        let alpha = (opacity.clamp(0.25, 1.0) * 255.0) as u8;
        SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
        true
    }
    #[cfg(not(windows))]
    {
        let _ = opacity;
        true
    }
}

pub fn send_key(key: &str, down: bool) {
    #[cfg(windows)]
    if let Some(vk) = parse_vk(key) {
        unsafe {
            let scan = MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) as u16;
            let flags = if down {
                KEYEVENTF_SCANCODE
            } else {
                KEYEVENTF_SCANCODE | KEYEVENTF_KEYUP
            };
            let input = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: scan,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            SendInput(1, &input, std::mem::size_of::<INPUT>() as i32);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (key, down);
    }
}

pub fn send_mouse(button: &str, down: bool) {
    #[cfg(windows)]
    {
        let flag = match (button.to_uppercase().as_str(), down) {
            ("LEFT", true) => MOUSEEVENTF_LEFTDOWN,
            ("LEFT", false) => MOUSEEVENTF_LEFTUP,
            ("MIDDLE", true) => MOUSEEVENTF_MIDDLEDOWN,
            ("MIDDLE", false) => MOUSEEVENTF_MIDDLEUP,
            ("RIGHT", true) => MOUSEEVENTF_RIGHTDOWN,
            ("RIGHT", false) => MOUSEEVENTF_RIGHTUP,
            _ => return,
        };
        unsafe {
            let input = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: 0,
                        dwFlags: flag,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            SendInput(1, &input, std::mem::size_of::<INPUT>() as i32);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (button, down);
    }
}
