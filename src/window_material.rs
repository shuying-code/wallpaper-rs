//! Windows DWM 系统材质（Mica / Acrylic）的可选增强。
//!
//! 设计原则：永远是加分项。任何 API 失败、系统版本不支持、窗口句柄不可用，
//! 都只返回 `false`，由调用方继续使用程序化玻璃，绝不影响启动与交互。

/// 尝试给当前窗口启用 Windows 11 Mica 背景。返回是否成功。
#[cfg(windows)]
pub fn apply(cc: &eframe::CreationContext<'_>, dark: bool) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Graphics::Dwm::{
        DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE,
        DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    };
    use windows_sys::Win32::UI::Controls::MARGINS;

    let Ok(handle) = cc.window_handle() else {
        return false;
    };
    let raw = handle.as_raw();
    let RawWindowHandle::Win32(win32) = raw else {
        return false;
    };
    let hwnd = win32.hwnd.get() as *mut core::ffi::c_void;

    unsafe {
        // 标题栏与圆角先设置：即使 Mica 不可用，窗口边框也保持现代外观。
        let dark_flag: i32 = if dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark_flag as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
        // DWMWCP_ROUND = 2，让系统窗口圆角与悬浮玻璃一致。
        let corner: u32 = 2;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );
        // 让 DWM 背景延伸到客户区，egui 的清屏色才能把 Mica 透出来。
        let margins = MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
        // DWMSBT_MAINWINDOW = 2 (Mica)。Win10 会返回失败，自动回退。
        let backdrop: u32 = 2;
        let hr = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            &backdrop as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );
        hr >= 0
    }
}

/// 非 Windows 平台：没有系统材质，直接回退到程序化玻璃。
#[cfg(not(windows))]
pub fn apply(_cc: &eframe::CreationContext<'_>, _dark: bool) -> bool {
    false
}
