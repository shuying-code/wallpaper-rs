//! 配置层（Config）：持久化应用配置与运行时镜像源配置。

pub mod mirrors; // 声明子模块 mirrors
pub mod settings; // 声明子模块 settings

pub use settings::*; // 引入模块 settings::*
