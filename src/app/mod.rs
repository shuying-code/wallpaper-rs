//! 应用层（Application）：主窗口外壳、单实例协调与移动端入口。

#[cfg(target_os = "android")]
mod android;
pub mod application;
pub mod instances;

pub use application::*;
