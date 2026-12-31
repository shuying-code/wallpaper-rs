//! Windows DWM 系统材质（Mica / Acrylic）的可选增强。
//!
//! 设计原则：永远是加分项。任何 API 失败、系统版本不支持、窗口句柄不可用，
//! 都只返回 `false`，由调用方继续使用程序化玻璃，绝不影响启动与交互。

/// 尝试给当前窗口启用 Windows 11 Mica 背景。返回是否成功。
#[cfg(windows)] // 条件编译属性
pub fn apply(cc: &eframe::CreationContext<'_>, dark: bool) -> bool { // 定义公开函数 apply
    use raw_window_handle::{HasWindowHandle, RawWindowHandle}; // 引入模块 raw_window_handle::
    use windows_sys::Win32::Graphics::Dwm::{ // 引入模块 windows_sys::Win32::Graphics::Dwm::
        DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE, // 构造或分支 DwmExtendFrameIntoClientArea
        DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, // 构造或分支 DWMWA_USE_IMMERSIVE_DARK_MODE
    }; // 结束代码块
    use windows_sys::Win32::UI::Controls::MARGINS; // 引入模块 windows_sys::Win32::UI::Controls::MAR...

    let Ok(handle) = cc.window_handle() else { // 绑定变量 Ok
        return false; // 返回结果
    }; // 结束代码块
    let raw = handle.as_raw(); // 绑定变量 raw
    let RawWindowHandle::Win32(win32) = raw else { // 绑定变量 RawWindowHandle
        return false; // 返回结果
    }; // 结束代码块
    let hwnd = win32.hwnd.get() as *mut core::ffi::c_void; // 绑定变量 hwnd

    unsafe { // 不安全代码块
        // 标题栏与圆角先设置：即使 Mica 不可用，窗口边框也保持现代外观。
        let dark_flag: i32 = if dark { 1 } else { 0 }; // 绑定变量 dark_flag
        let _ = DwmSetWindowAttribute( // 绑定变量 _
            hwnd, // 传入或列举 hwnd
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32, // 执行语句
            &dark_flag as *const _ as *const core::ffi::c_void, // 执行语句
            std::mem::size_of::<i32>() as u32, // 字段/参数 std
        ); // 执行语句
        // DWMWCP_ROUND = 2，让系统窗口圆角与悬浮玻璃一致。
        let corner: u32 = 2; // 绑定变量 corner
        let _ = DwmSetWindowAttribute( // 绑定变量 _
            hwnd, // 传入或列举 hwnd
            DWMWA_WINDOW_CORNER_PREFERENCE as u32, // 执行语句
            &corner as *const _ as *const core::ffi::c_void, // 执行语句
            std::mem::size_of::<u32>() as u32, // 字段/参数 std
        ); // 执行语句
        // 让 DWM 背景延伸到客户区，egui 的清屏色才能把 Mica 透出来。
        let margins = MARGINS { // 绑定变量 margins
            cxLeftWidth: -1, // 执行语句
            cxRightWidth: -1, // 执行语句
            cyTopHeight: -1, // 执行语句
            cyBottomHeight: -1, // 执行语句
        }; // 结束代码块
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins); // 绑定变量 _
        // DWMSBT_MAINWINDOW = 2 (Mica)。Win10 会返回失败，自动回退。
        let backdrop: u32 = 2; // 绑定变量 backdrop
        let hr = DwmSetWindowAttribute( // 绑定变量 hr
            hwnd, // 传入或列举 hwnd
            DWMWA_SYSTEMBACKDROP_TYPE as u32, // 执行语句
            &backdrop as *const _ as *const core::ffi::c_void, // 执行语句
            std::mem::size_of::<u32>() as u32, // 字段/参数 std
        ); // 执行语句
        hr >= 0 // 执行语句
    } // 结束代码块
} // 结束代码块

/// 非 Windows 平台：没有系统材质，直接回退到程序化玻璃。
#[cfg(not(windows))] // 条件编译属性
pub fn apply(_cc: &eframe::CreationContext<'_>, _dark: bool) -> bool { // 定义公开函数 apply
    false // 布尔常量值
} // 结束代码块
