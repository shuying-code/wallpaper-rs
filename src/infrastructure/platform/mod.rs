//! 平台基础设施层（Platform）：跨平台能力探测、托盘、快捷键、提权与电源集成。

pub mod autostart;
pub mod capability;
pub mod elevate;
pub mod hotkey;
pub mod permissions;
pub mod power;
pub mod tray;
pub mod window_material;
#[cfg(windows)]
pub mod winhide;

pub use capability::*;
