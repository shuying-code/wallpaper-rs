//! `wp-domain`: 纯领域模型、配置 Schema、跨层快照/动作契约与轻量钩子。
//!
//! 零 UI / OS / 推理 / WebView 依赖，作为整个 Workspace Layer 0 的共享底座。

pub mod android_bridge; // 声明子模块 android_bridge
pub mod config; // 声明子模块 config
pub mod contracts; // 声明子模块 contracts
pub mod diag; // 声明子模块 diag
pub mod domain; // 声明子模块 domain
pub mod paths; // 声明子模块 paths
pub mod tab; // 声明子模块 tab
pub mod util; // 声明子模块 util
