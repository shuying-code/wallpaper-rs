//! 直播领域模型：频道目录、PID 校验、清晰度选项与错误类型。

pub mod error;
pub mod model;

pub use error::CoreError;
pub use model::{validate_pid, Channel, ChannelCatalog, ChannelKind, OverlayState, QualityOption};
