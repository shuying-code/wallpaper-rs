//! 音视频媒体业务域：本地媒体库扫描、mpv 播放控制与在线音乐库聚合。

pub mod musiclib; // 声明子模块 musiclib
pub mod player; // 声明子模块 player

pub use player::*; // 引入模块 player::*
