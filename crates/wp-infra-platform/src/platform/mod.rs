//! 平台基础设施层（Platform）：跨平台能力探测、托盘、快捷键、提权与电源集成。

pub mod autostart; // 声明子模块 autostart
pub mod capability; // 声明子模块 capability
pub mod elevate; // 声明子模块 elevate
pub mod hotkey; // 声明子模块 hotkey
pub mod permissions; // 声明子模块 permissions
pub mod power; // 声明子模块 power
pub mod tray; // 声明子模块 tray
pub mod window_material; // 声明子模块 window_material
#[cfg(windows)] // 条件编译属性
pub mod winhide; // 声明子模块 winhide

pub use capability::*; // 引入模块 capability::*
