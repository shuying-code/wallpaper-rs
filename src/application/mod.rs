//! 应用层：主应用状态、单实例协调与各业务域服务编排。

pub mod application;
pub mod instances;
pub mod service;

pub use application::*;
