//! 硬件域：控制面板 / 设备 / 灯效 & Aura Sync / Fan Xpert / 键盘 / 鼠标。

pub mod adu_guard;
pub mod dashboard;
pub mod devices;
pub mod fan;
pub mod keyboard;
pub mod lighting;
pub mod mouse;

use crate::infrastructure::config::ArmouryCfg;
use crate::interfaces::ui::pages::{HardwareView, PageAction};
use crate::interfaces::ui::theme;
use eframe::egui;

/// 四页共用的上下文（借用，便于同时传配置与动作队列）。
pub struct HwCtx<'a> {
    pub view: &'a HardwareView,
    pub cfg: &'a mut ArmouryCfg,
    pub actions: &'a mut Vec<PageAction>,
    pub compact: bool,
    /// 灯效下发中（约 10 秒）。
    pub applying: bool,
    /// 最近一次下发结果。
    pub apply_msg: Option<(bool, String)>,
    /// 键盘下发中。
    pub keyboard_applying: bool,
    /// 最近一次键盘下发结果。
    pub keyboard_apply_msg: Option<(bool, String)>,
    /// 鼠标下发中。
    pub mouse_applying: bool,
    /// 最近一次鼠标下发结果。
    pub mouse_apply_msg: Option<(bool, String)>,
}

/// 移动端 / 窄窗的硬件页说明卡。
///
/// 用户明确要求手机端不做硬件四页。这里如实说明原因（通道不可达），
/// 而不是灰掉假装存在。
pub fn mobile_notice(ui: &mut egui::Ui, tab: crate::application::Tab) {
    let (title, body) = match tab {
        crate::application::Tab::Lighting => (
            "灯效 & Aura Sync 仅在桌面端提供",
            "Aura 是 Windows LocalServer32 COM（LightingService.exe），手机进程内没有这条通道；\
             远程遥控机箱灯需要另建配对与鉴权，属于另一个产品。",
        ),
        crate::application::Tab::Fan => (
            "Fan Xpert 仅在桌面端提供",
            "风扇通道是 \\\\.\\Asusgio3 内核设备，SDDL 只允许 SYSTEM / Administrators；\
             手机端既无驱动也无提权入口。",
        ),
        crate::application::Tab::Keyboard => (
            "键盘控制仅在桌面端提供",
            "ATK 键盘走 USB HID 私有协议（Evision V2），手机端没有可访问的 HID 控制接口。",
        ),
        crate::application::Tab::Mouse => (
            "鼠标控制仅在桌面端提供",
            "EM915 鼠标走 USB HID 厂商协议（UsagePage FF00），手机端没有可访问的 HID 控制接口。",
        ),
        crate::application::Tab::Dashboard => (
            "控制面板仅在桌面端提供",
            "温度 / 转速来自主板驱动与 ASUS 服务，手机端读不到这些传感器。",
        ),
        crate::application::Tab::AduGuard => (
            "ADU 句柄守护仅在桌面端提供",
            "ADU.exe 是 Windows 华硕驱动中心进程，手机端不存在该进程。",
        ),
        _ => (
            "设备清单仅在桌面端提供",
            "Aura 设备枚举依赖本机 COM 服务；手机端没有可枚举的灯效设备。",
        ),
    };
    ui.label(
        egui::RichText::new(title)
            .size(15.0)
            .strong()
            .color(theme::text()),
    );
    ui.add_space(6.0);
    ui.label(egui::RichText::new(body).size(11.5).color(theme::subtext()));
    ui.add_space(10.0);
    ui.label(
        egui::RichText::new(
            "移动端只保留壁纸 / 识别 / 策略 / 通用设置等基础页，硬件控制请在桌面端操作。",
        )
        .size(10.5)
        .color(theme::faint()),
    );
}
