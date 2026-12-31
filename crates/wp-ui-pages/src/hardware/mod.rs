//! 硬件域：控制面板 / 设备 / 灯效 & Aura Sync / Fan Xpert / 键盘 / 鼠标。

pub mod adu_guard; // 声明子模块 adu_guard
pub mod dashboard; // 声明子模块 dashboard
pub mod devices; // 声明子模块 devices
pub mod fan; // 声明子模块 fan
pub mod keyboard; // 声明子模块 keyboard
pub mod lighting; // 声明子模块 lighting
pub mod mouse; // 声明子模块 mouse

use wp_domain::config::ArmouryCfg; // 引入模块 wp_domain::config::ArmouryCfg
use crate::{HardwareView, PageAction}; // 引入模块 crate::
use wp_ui_kit::theme; // 引入模块 wp_ui_kit::theme
use eframe::egui; // 引入模块 eframe::egui

/// 四页共用的上下文（借用，便于同时传配置与动作队列）。
pub struct HwCtx<'a> { // 定义结构体 HwCtx
    pub view: &'a HardwareView, // 字段/参数 view
    pub cfg: &'a mut ArmouryCfg, // 字段/参数 cfg
    pub actions: &'a mut Vec<PageAction>, // 字段/参数 actions
    pub compact: bool, // 字段/参数 compact
    /// 灯效下发中（约 10 秒）。
    pub applying: bool, // 字段/参数 applying
    /// 最近一次下发结果。
    pub apply_msg: Option<(bool, String)>, // 字段/参数 apply_msg
    /// 键盘下发中。
    pub keyboard_applying: bool, // 字段/参数 keyboard_applying
    /// 最近一次键盘下发结果。
    pub keyboard_apply_msg: Option<(bool, String)>, // 字段/参数 keyboard_apply_msg
    /// 鼠标下发中。
    pub mouse_applying: bool, // 字段/参数 mouse_applying
    /// 最近一次鼠标下发结果。
    pub mouse_apply_msg: Option<(bool, String)>, // 字段/参数 mouse_apply_msg
} // 结束代码块

/// 移动端 / 窄窗的硬件页说明卡。
///
/// 用户明确要求手机端不做硬件四页。这里如实说明原因（通道不可达），
/// 而不是灰掉假装存在。
pub fn mobile_notice(ui: &mut egui::Ui, tab: wp_domain::tab::Tab) { // 定义公开函数 mobile_notice
    let (title, body) = match tab { // 解构绑定变量
        wp_domain::tab::Tab::Lighting => ( // 匹配分支处理
            "灯效 & Aura Sync 仅在桌面端提供", // 执行语句
            "Aura 是 Windows LocalServer32 COM（LightingService.exe），手机进程内没有这条通道；\
             远程遥控机箱灯需要另建配对与鉴权，属于另一个产品。", // 执行语句
        ), // 结束代码块
        wp_domain::tab::Tab::Fan => ( // 匹配分支处理
            "Fan Xpert 仅在桌面端提供", // 执行语句
            "风扇通道是 \\\\.\\Asusgio3 内核设备，SDDL 只允许 SYSTEM / Administrators；\
             手机端既无驱动也无提权入口。", // 执行语句
        ), // 结束代码块
        wp_domain::tab::Tab::Keyboard => ( // 匹配分支处理
            "键盘控制仅在桌面端提供", // 执行语句
            "ATK 键盘走 USB HID 私有协议（Evision V2），手机端没有可访问的 HID 控制接口。", // 执行语句
        ), // 结束代码块
        wp_domain::tab::Tab::Mouse => ( // 匹配分支处理
            "鼠标控制仅在桌面端提供", // 执行语句
            "EM915 鼠标走 USB HID 厂商协议（UsagePage FF00），手机端没有可访问的 HID 控制接口。", // 执行语句
        ), // 结束代码块
        wp_domain::tab::Tab::Dashboard => ( // 匹配分支处理
            "控制面板仅在桌面端提供", // 执行语句
            "温度 / 转速来自主板驱动与 ASUS 服务，手机端读不到这些传感器。", // 执行语句
        ), // 结束代码块
        wp_domain::tab::Tab::AduGuard => ( // 匹配分支处理
            "ADU 句柄守护仅在桌面端提供", // 执行语句
            "ADU.exe 是 Windows 华硕驱动中心进程，手机端不存在该进程。", // 执行语句
        ), // 结束代码块
        _ => ( // 匹配分支处理
            "设备清单仅在桌面端提供", // 执行语句
            "Aura 设备枚举依赖本机 COM 服务；手机端没有可枚举的灯效设备。", // 执行语句
        ), // 结束代码块
    }; // 结束代码块
    ui.label( // 执行语句
        egui::RichText::new(title) // 字段/参数 egui
            .size(15.0) // 调用方法 size
            .strong() // 调用方法 strong
            .color(theme::text()), // 调用方法 color
    ); // 执行语句
    ui.add_space(6.0); // 执行语句
    ui.label(egui::RichText::new(body).size(11.5).color(theme::subtext())); // 执行语句
    ui.add_space(10.0); // 执行语句
    ui.label( // 执行语句
        egui::RichText::new( // 字段/参数 egui
            "移动端只保留壁纸 / 识别 / 策略 / 通用设置等基础页，硬件控制请在桌面端操作。", // 执行语句
        ) // 结束代码块
        .size(10.5) // 调用方法 size
        .color(theme::faint()), // 调用方法 color
    ); // 执行语句
} // 结束代码块
