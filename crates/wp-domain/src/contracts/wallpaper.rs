//! 壁纸引擎与配置共享的纯枚举契约。

use serde::{Deserialize, Serialize}; // 引入模块 serde::

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)] // 语句
pub enum Fit { // 定义枚举 Fit
    // 枚举 Fit
    Fill,    // 语句
    Fit,     // 语句
    Stretch, // 语句
    Center,  // 语句
    Tile,    // 语句
} // 块结束
impl Default for Fit { // 实现方法或特征
    // 实现
    fn default() -> Self { // 定义函数 default
        // 函数 default
        Fit::Fill // 语句
    } // 块结束
} // 块结束
impl Fit { // 实现方法或特征
    // 实现
    pub fn label(&self) -> &'static str { // 定义公开函数 label
        // 函数 label
        match self { // 模式匹配分支
            // 分支匹配
            Fit::Fill => "填充 (Fill)",       // 匹配分支
            Fit::Fit => "适应 (Fit)",         // 匹配分支
            Fit::Stretch => "拉伸 (Stretch)", // 匹配分支
            Fit::Center => "居中 (Center)",   // 匹配分支
            Fit::Tile => "平铺 (Tile)",       // 匹配分支
        } // 块结束
    } // 块结束
    pub fn all() -> [Fit; 5] { // 定义公开函数 all
        // 函数 all
        [Fit::Fill, Fit::Fit, Fit::Stretch, Fit::Center, Fit::Tile] // 语句
    } // 块结束
    /// Short Chinese-only label for narrow / mobile layouts.（中文说明）
    pub fn short(&self) -> &'static str { // 定义公开函数 short
        // 函数 short
        match self { // 模式匹配分支
            // 分支匹配
            Fit::Fill => "填充",    // 匹配分支
            Fit::Fit => "适应",     // 匹配分支
            Fit::Stretch => "拉伸", // 匹配分支
            Fit::Center => "居中",  // 匹配分支
            Fit::Tile => "平铺",    // 匹配分支
        } // 块结束
    } // 块结束
} // 块结束
