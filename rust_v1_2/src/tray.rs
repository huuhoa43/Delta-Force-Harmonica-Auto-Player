use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Arc;
use std::thread;

#[cfg(windows)]
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
#[cfg(windows)]
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
#[cfg(windows)]
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, LoadIconW, PostQuitMessage,
    RegisterClassW, SetForegroundWindow, ShowWindow, TranslateMessage, IDI_APPLICATION, MSG,
    SW_RESTORE, SW_SHOW, WM_APP, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW,
};

const WM_TRAY_ICON: u32 = WM_APP + 1;

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);

/// Quản lý icon trên khay hệ thống Windows (System Tray) thuần Win32.
/// Khôi phục trực tiếp cửa sổ chính trong tray_wnd_proc nên không bao giờ bị kẹt khi eframe ngủ.
pub struct SystemTray {
    active: Arc<AtomicBool>,
}

impl SystemTray {
    pub fn new() -> Self {
        Self {
            active: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn show_tray_icon(&self, main_hwnd: isize) {
        MAIN_HWND.store(main_hwnd, Ordering::SeqCst);
        if self.active.swap(true, Ordering::SeqCst) {
            return;
        }
        let active = Arc::clone(&self.active);
        thread::spawn(move || {
            #[cfg(windows)]
            unsafe {
                let hinstance = GetModuleHandleW(std::ptr::null());
                let class_name: Vec<u16> = "DFHTrayClass\0".encode_utf16().collect();
                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(tray_wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinstance,
                    hIcon: std::ptr::null_mut(),
                    hCursor: std::ptr::null_mut(),
                    hbrBackground: std::ptr::null_mut(),
                    lpszMenuName: std::ptr::null(),
                    lpszClassName: class_name.as_ptr(),
                };
                RegisterClassW(&wc);

                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    hinstance,
                    std::ptr::null(),
                );

                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = 1;
                nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                nid.uCallbackMessage = WM_TRAY_ICON;
                // Nạp chính icon kèn Harmonica (resource ID #1) gắn trong .exe
                let app_icon = LoadIconW(hinstance, 1 as *const u16);
                nid.hIcon = if app_icon.is_null() {
                    LoadIconW(std::ptr::null_mut(), IDI_APPLICATION)
                } else {
                    app_icon
                };
                let tip: Vec<u16> = "Delta Force Harmonica v2.1 (Click để mở lại)\0"
                    .encode_utf16()
                    .collect();
                for (i, &c) in tip.iter().take(127).enumerate() {
                    nid.szTip[i] = c;
                }
                Shell_NotifyIconW(NIM_ADD, &nid);

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                Shell_NotifyIconW(NIM_DELETE, &nid);
            }
            active.store(false, Ordering::SeqCst);
        });
    }
}

#[cfg(windows)]
unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_TRAY_ICON {
        let ev = (lparam as u32) & 0xFFFF;
        if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK || ev == WM_RBUTTONUP {
            let target = MAIN_HWND.load(Ordering::SeqCst) as HWND;
            if !target.is_null() {
                ShowWindow(target, SW_SHOW);
                ShowWindow(target, SW_RESTORE);
                SetForegroundWindow(target);
            }
            PostQuitMessage(0);
            return 0;
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}
