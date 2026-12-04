//! Asks for attention on the Windows taskbar. Other platforms are a no-op, and so are tests,
//! whose windows have no native handle.

use gpui::Window;

/// Flashes the taskbar button until the window is in front again. Does nothing while the
/// window is in front, and never takes the focus.
pub fn request(window: &Window) {
    #[cfg(all(target_os = "windows", not(test)))]
    windows::request(window);
    #[cfg(not(all(target_os = "windows", not(test))))]
    let _ = window;
}

/// Stops the flashing.
pub fn clear(window: &Window) {
    #[cfg(all(target_os = "windows", not(test)))]
    windows::clear(window);
    #[cfg(not(all(target_os = "windows", not(test))))]
    let _ = window;
}

#[cfg(all(target_os = "windows", not(test)))]
mod windows {
    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{
            FLASHW_STOP, FLASHW_TIMERNOFG, FLASHW_TRAY, FLASHWINFO, FlashWindowEx,
            GetForegroundWindow, IsIconic,
        },
    };

    pub(super) fn request(window: &Window) {
        let Some(hwnd) = hwnd(window) else { return };
        // Asked of Windows itself: a minimized window can still count as active in GPUI.
        let in_front = unsafe { GetForegroundWindow() == hwnd && IsIconic(hwnd) == 0 };
        if !in_front {
            flash(hwnd, FLASHW_TRAY | FLASHW_TIMERNOFG);
        }
    }

    pub(super) fn clear(window: &Window) {
        if let Some(hwnd) = hwnd(window) {
            flash(hwnd, FLASHW_STOP);
        }
    }

    fn flash(hwnd: HWND, flags: u32) {
        let info = FLASHWINFO {
            cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
            hwnd,
            dwFlags: flags,
            uCount: 0,
            dwTimeout: 0,
        };
        // The result is the window's previous state, not whether the call worked.
        unsafe { FlashWindowEx(&info) };
    }

    fn hwnd(window: &Window) -> Option<HWND> {
        // GPUI's own `window_handle` is a different thing.
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND),
            _ => None,
        }
    }
}
