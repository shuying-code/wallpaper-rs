//! 纯无依赖基础工具函数。

/// 将 `#RRGGBB` 或 `RRGGBB` 解析为 `[r, g, b]`；非法字符串回退到主题默认色 `#2F4BFF`。
pub fn parse_hex_rgb(s: &str) -> [u8; 3] {
    let s = s.trim().trim_start_matches('#');
    if s.len() < 6 {
        return [0x2F, 0x4B, 0xFF];
    }
    let v = u32::from_str_radix(&s[..6], 16).unwrap_or(0x2F4BFF);
    [((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8]
}
