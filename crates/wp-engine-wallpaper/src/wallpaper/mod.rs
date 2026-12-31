//! 壁纸业务域：静态/动态壁纸设置、相册分组、全盘扫描与缩略图队列。

pub use wp_domain::domain::wallpaper::albums; // 引入模块 wp_domain::domain::wallpaper::albums
pub mod diskscan; // 声明子模块 diskscan
pub mod engine; // 声明子模块 engine
pub mod livewall; // 声明子模块 livewall
#[cfg(windows)] // 条件编译属性
pub(crate) mod mf_live; // 声明子模块 mf_live
pub mod thumbs; // 声明子模块 thumbs

#[cfg(windows)] // 条件编译属性
pub use engine::for_each_running_process; // 引入模块 engine::for_each_running_process
pub use engine::*; // 引入模块 engine::*
