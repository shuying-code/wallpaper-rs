//! `wp-domain`: 纯领域模型、配置 Schema、跨层快照/动作契约与轻量钩子。
//!
//! 零 UI / OS / 推理 / WebView 依赖，作为整个 Workspace Layer 0 的共享底座。

pub mod android_bridge;
pub mod config;
pub mod contracts;
pub mod diag;
pub mod domain;
pub mod paths;
pub mod tab;
pub mod util;
