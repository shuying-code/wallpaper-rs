//! 直播领域模型：频道目录、PID 校验、清晰度选项与错误类型。

pub mod error; // 声明子模块 error
pub mod model; // 声明子模块 model

pub use error::CoreError; // 引入模块 error::CoreError
pub use model::{
    is_allowed_official_host, is_yangshipin_pid, validate_pid, Channel, ChannelCatalog,
    ChannelKind, ChannelSource, OverlayState, QualityOption,
}; // 引入模块 model::
