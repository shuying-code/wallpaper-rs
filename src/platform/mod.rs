//! 平台基础设施层（Platform）：跨平台能力探测、托盘、快捷键、提权、电源与原生桥接。

#[cfg(target_os = "android")]
pub mod android_jni;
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
