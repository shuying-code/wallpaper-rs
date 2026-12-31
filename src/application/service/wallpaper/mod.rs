//! 壁纸业务域：静态/动态壁纸设置、相册分组、全盘扫描与缩略图队列。

pub use crate::domain::wallpaper::albums;
pub mod diskscan;
pub mod engine;
pub mod livewall;
#[cfg(windows)]
pub(crate) mod mf_live;
pub mod thumbs;

#[cfg(windows)]
pub(crate) use engine::for_each_running_process;
pub use engine::*;
