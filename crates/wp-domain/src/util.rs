//! 纯无依赖基础工具函数。

/// 将 `#RRGGBB` 或 `RRGGBB` 解析为 `[r, g, b]`；非法字符串回退到主题默认色 `#2F4BFF`。
pub fn parse_hex_rgb(s: &str) -> [u8; 3] { // 定义公开函数 parse_hex_rgb
    let s = s.trim().trim_start_matches('#'); // 绑定变量 s
    if s.len() < 6 { // 条件判断
        return [0x2F, 0x4B, 0xFF]; // 返回结果
    } // 结束代码块
    let v = u32::from_str_radix(&s[..6], 16).unwrap_or(0x2F4BFF); // 绑定变量 v
    [((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8] // 执行语句
} // 结束代码块
