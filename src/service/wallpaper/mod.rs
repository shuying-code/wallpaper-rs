//! 壁纸业务域：静态/动态壁纸设置、相册分组、全盘扫描与缩略图队列。

pub mod albums;
pub mod diskscan;
pub mod engine;
pub mod livewall;
pub mod thumbs;

pub(crate) use engine::for_each_running_process;
pub use engine::*;
