//! 全局视觉令牌：调色板、egui 样式、极光背景与系统中文字体加载。
//!
//! v3 视觉语言「Aurora Glass · 星雾玻璃」：
//! - 深色主题是「深空驾驶舱」：近黑蓝底 + 青蓝 / 紫罗兰环境光 + 半透明玻璃。
//! - 浅色主题是「月雾玻璃」：冷白底 + 淡青环境光 + 白色磨砂面板。
//! - 发光只服务状态、焦点与交互边缘；正文对比度优先于装饰。
//! - 所有既有取色函数保持签名与语义不变，页面代码无需改动即可继承新皮肤。

use eframe::egui; // 引入模块 eframe::egui
use egui::{Color32, Pos2, Rect, Rounding, Stroke}; // 引入模块 egui::
use std::sync::atomic::AtomicU8; // 引入模块 std::sync::atomic::AtomicU8
use std::sync::atomic::{AtomicBool, Ordering}; // 引入模块 std::sync::atomic::

static DARK: AtomicBool = AtomicBool::new(false); // 定义静态变量 DARK
/// 0 = aurora（星雾玻璃）, 1 = classic（旧版平面皮肤）。
static UI_STYLE: AtomicU8 = AtomicU8::new(0); // 定义静态变量 UI_STYLE
/// 0 = high, 1 = standard, 2 = off。（中文说明）
static GLASS_QUALITY: AtomicU8 = AtomicU8::new(0); // 定义静态变量 GLASS_QUALITY
static REDUCE_MOTION: AtomicBool = AtomicBool::new(false); // 定义静态变量 REDUCE_MOTION

pub fn is_dark() -> bool { // 定义公开函数 is_dark
    DARK.load(Ordering::Relaxed) // 执行语句
} // 结束代码块

pub fn set_ui_style(style: &str) { // 定义公开函数 set_ui_style
    let classic = matches!( // 绑定变量 classic
        style.trim().to_ascii_lowercase().as_str(), // 执行语句
        "classic" | "old" | "legacy" // 执行语句
    ); // 执行语句
    UI_STYLE.store(if classic { 1 } else { 0 }, Ordering::Relaxed); // 执行语句
} // 结束代码块

pub fn ui_style() -> &'static str { // 定义公开函数 ui_style
    if is_classic() { // 条件判断
        "classic" // 执行语句
    } else { // 否则分支
        "aurora" // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn is_classic() -> bool { // 定义公开函数 is_classic
    // 环境变量优先级最高，便于不进入 UI 直接回退。
    if std::env::var("WALLPAPER_UI_STYLE") // 条件判断
        .map(|v| v.trim().eq_ignore_ascii_case("classic")) // 映射转换值
        .unwrap_or(false) // 调用方法 unwrap_or
    { // 开始代码块
        return true; // 返回结果
    } // 结束代码块
    UI_STYLE.load(Ordering::Relaxed) == 1 // 执行语句
} // 结束代码块

pub fn set_glass_quality(quality: &str) { // 定义公开函数 set_glass_quality
    let q = match quality.trim().to_ascii_lowercase().as_str() { // 绑定变量 q
        "off" | "none" | "0" => 2, // 匹配分支处理
        "standard" | "medium" | "1" => 1, // 匹配分支处理
        _ => 0, // 匹配分支处理
    }; // 结束代码块
    GLASS_QUALITY.store(q, Ordering::Relaxed); // 执行语句
} // 结束代码块

pub fn glass_quality() -> u8 { // 定义公开函数 glass_quality
    GLASS_QUALITY.load(Ordering::Relaxed) // 执行语句
} // 结束代码块

pub fn set_reduce_motion(value: bool) { // 定义公开函数 set_reduce_motion
    REDUCE_MOTION.store(value, Ordering::Relaxed); // 执行语句
} // 结束代码块

pub fn reduce_motion() -> bool { // 定义公开函数 reduce_motion
    REDUCE_MOTION.load(Ordering::Relaxed) // 执行语句
} // 结束代码块

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 { // 定义函数 rgba
    Color32::from_rgba_unmultiplied(r, g, b, a) // 执行语句
} // 结束代码块

fn mix(a: Color32, b: Color32, t: f32) -> Color32 { // 定义函数 mix
    let t = t.clamp(0.0, 1.0); // 绑定变量 t
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8; // 绑定变量 lerp
    Color32::from_rgba_unmultiplied( // 执行语句
        lerp(a.r(), b.r()), // 调用 lerp
        lerp(a.g(), b.g()), // 调用 lerp
        lerp(a.b(), b.b()), // 调用 lerp
        lerp(a.a(), b.a()), // 调用 lerp
    ) // 结束代码块
} // 结束代码块

// ---- Palette ---------------------------------------------------------------（中文说明）

/// 窗口最底层：「深空」近黑蓝 / 「月雾」冷灰白。
pub fn bg() -> Color32 { // 定义公开函数 bg
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x0B, 0x0D, 0x11) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xF2, 0xF3, 0xF6) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        Color32::from_rgb(0x05, 0x07, 0x0D) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0xE9, 0xED, 0xF4) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 内容区顶部渐变的浅端。
pub fn bg_top() -> Color32 { // 定义公开函数 bg_top
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x10, 0x13, 0x19) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xF8, 0xF9, 0xFB) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        Color32::from_rgb(0x0A, 0x0F, 0x1A) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0xF4, 0xF7, 0xFB) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 标准卡片面（Glass 2）：半透明，让背后的环境光透出来。
pub fn card() -> Color32 { // 定义公开函数 card
    if is_classic() || glass_quality() >= 2 { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x12, 0x16, 0x1C) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xFF, 0xFF, 0xFF) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        rgba(20, 32, 52, 226) // 调用 rgba
    } else { // 否则分支
        rgba(255, 255, 255, 204) // 调用 rgba
    } // 结束代码块
} // 结束代码块

/// 顶栏 / 图标栏 / 底部导航面。
pub fn surface() -> Color32 { // 定义公开函数 surface
    if is_classic() || glass_quality() >= 2 { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x0E, 0x11, 0x16) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xFF, 0xFF, 0xFF) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        // 真正的悬浮玻璃：背景极光仍能透出约 20%。
        rgba(8, 13, 23, 206) // 调用 rgba
    } else { // 否则分支
        rgba(250, 252, 255, 214) // 调用 rgba
    } // 结束代码块
} // 结束代码块

/// 1px 描边 / 分隔线。
pub fn border() -> Color32 { // 定义公开函数 border
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x23, 0x2A, 0x33) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xE3, 0xE6, 0xEC) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        rgba(255, 255, 255, 20) // 调用 rgba
    } else { // 否则分支
        rgba(17, 34, 64, 20) // 调用 rgba
    } // 结束代码块
} // 结束代码块

/// 控件描边 / 关闭态开关描边（比 `border()` 深一档）。
pub fn border2() -> Color32 { // 定义公开函数 border2
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x2E, 0x37, 0x43) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xD3, 0xD8, 0xE1) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        rgba(126, 176, 255, 48) // 调用 rgba
    } else { // 否则分支
        rgba(17, 34, 64, 38) // 调用 rgba
    } // 结束代码块
} // 结束代码块

/// 开关关闭态轨道：使用不透明低饱和冷灰，避免半透明描边色被插值后发黑。
pub fn switch_off() -> Color32 { // 定义公开函数 switch_off
    if is_dark() { // 条件判断
        Color32::from_rgb(0x2B, 0x36, 0x48) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0xD5, 0xDC, 0xE6) // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn text() -> Color32 { // 定义公开函数 text
    if is_dark() { // 条件判断
        Color32::from_rgb(0xF2, 0xF7, 0xFF) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x10, 0x18, 0x27) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 次文字 / 侧栏图标。
pub fn subtext() -> Color32 { // 定义公开函数 subtext
    if is_dark() { // 条件判断
        Color32::from_rgb(0x9F, 0xB0, 0xC7) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x50, 0x60, 0x78) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 说明文字 / 坐标轴标签。
pub fn faint() -> Color32 { // 定义公开函数 faint
    if is_dark() { // 条件判断
        Color32::from_rgb(0x7A, 0x89, 0x9F) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x5F, 0x6D, 0x80) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 输入框底 / 分段控件底 / 悬停底（Glass 1）。
pub fn extreme() -> Color32 { // 定义公开函数 extreme
    if is_classic() || glass_quality() >= 2 { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x1A, 0x20, 0x28) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xED, 0xEF, 0xF3) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        rgba(22, 31, 46, 190) // 调用 rgba
    } else { // 否则分支
        rgba(235, 241, 250, 200) // 调用 rgba
    } // 结束代码块
} // 结束代码块

/// 滑杆凹槽：比卡片底深一档，保证浅色 / 深色主题下都能看清轨道。
pub fn slider_track() -> Color32 { // 定义公开函数 slider_track
    if is_classic() || glass_quality() >= 2 { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x32, 0x3B, 0x47) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xDD, 0xE2, 0xEA) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        Color32::from_rgb(0x2E, 0x3C, 0x52) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0xD8, 0xE3, 0xEF) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 主强调色（电子蓝）。用于可点击文字、选中态与主按钮。
pub fn accent() -> Color32 { // 定义公开函数 accent
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x6E, 0x8C, 0xFF) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0x2F, 0x4B, 0xFF) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        Color32::from_rgb(0x4A, 0x6B, 0xFF) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x00, 0x7F, 0x9E) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 主强调色的浅底（选中态 / 轻色区块）。
pub fn accent_soft() -> Color32 { // 定义公开函数 accent_soft
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x1A, 0x23, 0x40) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xE8, 0xED, 0xFF) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        rgba(84, 150, 255, 36) // 调用 rgba
    } else { // 否则分支
        rgba(0, 127, 158, 26) // 调用 rgba
    } // 结束代码块
} // 结束代码块

/// 主强调色的深端（渐变末端 / 暗色高亮文字）。
pub fn accent_deep() -> Color32 { // 定义公开函数 accent_deep
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0xA9, 0xBC, 0xFF) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0x1E, 0x33, 0xC4) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        Color32::from_rgb(0x8B, 0x7C, 0xFF) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x5B, 0x4C, 0xD6) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 次要强调色：薄荷绿，与 `ok()` 同源。
pub fn accent2() -> Color32 { // 定义公开函数 accent2
    mint() // 调用 mint
} // 结束代码块

/// 科幻光晕主色（仅用于饰边、光斑、HUD 细线，不做正文颜色）。
pub fn glow() -> Color32 { // 定义公开函数 glow
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x6E, 0x8C, 0xFF) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0x2F, 0x4B, 0xFF) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        Color32::from_rgb(0x54, 0xE5, 0xFF) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x0E, 0xA5, 0xE9) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 紫罗兰环境光。
pub fn iris() -> Color32 { // 定义公开函数 iris
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            Color32::from_rgb(0x8F, 0x7C, 0xFF) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0x5B, 0x4C, 0xD6) // 执行语句
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        Color32::from_rgb(0x8B, 0x7C, 0xFF) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x7C, 0x6C, 0xE8) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 玻璃顶部高光。
pub fn glass_highlight() -> Color32 { // 定义公开函数 glass_highlight
    if is_classic() { // 条件判断
        return if is_dark() { // 返回结果
            rgba(255, 255, 255, 14) // 调用 rgba
        } else { // 否则分支
            rgba(255, 255, 255, 210) // 调用 rgba
        }; // 结束代码块
    } // 结束代码块
    if is_dark() { // 条件判断
        rgba(255, 255, 255, 34) // 调用 rgba
    } else { // 否则分支
        rgba(255, 255, 255, 235) // 调用 rgba
    } // 结束代码块
} // 结束代码块

/// 玻璃描边（比通用 border 多一点冷色）。
pub fn glass_border() -> Color32 { // 定义公开函数 glass_border
    if is_classic() { // 条件判断
        return border(); // 返回结果
    } // 结束代码块
    if is_dark() { // 条件判断
        rgba(140, 196, 255, 40) // 调用 rgba
    } else { // 否则分支
        rgba(17, 34, 64, 24) // 调用 rgba
    } // 结束代码块
} // 结束代码块

/// 极轻的 HUD 网格线。
pub fn grid_line() -> Color32 { // 定义公开函数 grid_line
    if is_classic() { // 条件判断
        return Color32::TRANSPARENT; // 返回结果
    } // 结束代码块
    if is_dark() { // 条件判断
        rgba(120, 200, 255, 2) // 调用 rgba
    } else { // 否则分支
        rgba(10, 90, 150, 2) // 调用 rgba
    } // 结束代码块
} // 结束代码块

/// 语义色 · 在场 / 成功 / 自动解锁。
pub fn mint() -> Color32 { // 定义公开函数 mint
    if is_dark() { // 条件判断
        Color32::from_rgb(0x3E, 0xE3, 0xA6) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x0E, 0x9F, 0x6E) // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn mint_soft() -> Color32 { // 定义公开函数 mint_soft
    if is_dark() { // 条件判断
        rgba(62, 227, 166, 32) // 调用 rgba
    } else { // 否则分支
        Color32::from_rgb(0xE6, 0xF6, 0xF0) // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn ok() -> Color32 { // 定义公开函数 ok
    mint() // 调用 mint
} // 结束代码块

/// 语义色 · 陌生人 / 警告 / 仅提醒。
pub fn amber() -> Color32 { // 定义公开函数 amber
    if is_dark() { // 条件判断
        Color32::from_rgb(0xF2, 0xB4, 0x5C) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0xB8, 0x72, 0x0B) // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn amber_soft() -> Color32 { // 定义公开函数 amber_soft
    if is_dark() { // 条件判断
        rgba(242, 180, 92, 32) // 调用 rgba
    } else { // 否则分支
        Color32::from_rgb(0xFB, 0xF0, 0xDC) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 语义色 · 失败 / 立即锁定 / 危险操作。
pub fn danger() -> Color32 { // 定义公开函数 danger
    if is_dark() { // 条件判断
        Color32::from_rgb(0xFF, 0x6B, 0x6B) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0xD3, 0x38, 0x2F) // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn danger_soft() -> Color32 { // 定义公开函数 danger_soft
    if is_dark() { // 条件判断
        rgba(255, 107, 107, 32) // 调用 rgba
    } else { // 否则分支
        Color32::from_rgb(0xFB, 0xEA, 0xE8) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 摄像头画面 / 灯效预览用的暗场底（渐变两端）。
pub fn video1() -> Color32 { // 定义公开函数 video1
    if is_dark() { // 条件判断
        Color32::from_rgb(0x10, 0x1A, 0x2E) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x1D, 0x25, 0x34) // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn video2() -> Color32 { // 定义公开函数 video2
    if is_dark() { // 条件判断
        Color32::from_rgb(0x03, 0x06, 0x0C) // 执行语句
    } else { // 否则分支
        Color32::from_rgb(0x0A, 0x0D, 0x13) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 画面下缘压暗用的半透明遮罩。
pub fn scrim() -> Color32 { // 定义公开函数 scrim
    if is_dark() { // 条件判断
        rgba(3, 6, 12, 210) // 调用 rgba
    } else { // 否则分支
        rgba(8, 10, 14, 184) // 调用 rgba
    } // 结束代码块
} // 结束代码块

pub fn shadow() -> Color32 { // 定义公开函数 shadow
    if is_dark() { // 条件判断
        rgba(0, 0, 0, 180) // 调用 rgba
    } else { // 否则分支
        rgba(17, 34, 64, 26) // 调用 rgba
    } // 结束代码块
} // 结束代码块

// ---- Material system --------------------------------------------------------（中文说明）

/// 三级玻璃：内嵌分组 / 标准卡片 / 弹窗与抽屉。
#[derive(Clone, Copy, Debug, PartialEq, Eq)] // 派生常用特征实现
pub enum GlassLevel { // 定义枚举 GlassLevel
    Soft, // 构造或分支 Soft
    Card, // 构造或分支 Card
    Modal, // 构造或分支 Modal
} // 结束代码块

/// 一档玻璃材质的完整参数。填充使用上下渐变，避免「一块死白/死黑」。
#[derive(Clone, Copy, Debug)] // 派生常用特征实现
pub struct GlassMaterial { // 定义结构体 GlassMaterial
    pub fill_top: Color32, // 字段/参数 fill_top
    pub fill_bottom: Color32, // 字段/参数 fill_bottom
    pub stroke: Color32, // 字段/参数 stroke
    pub highlight: Color32, // 字段/参数 highlight
    pub shadow: Color32, // 字段/参数 shadow
    pub noise_alpha: u8, // 字段/参数 noise_alpha
    pub rounding: f32, // 字段/参数 rounding
} // 结束代码块

/// 取当前主题 / 质感等级下的一档玻璃材质。
pub fn material(level: GlassLevel) -> GlassMaterial { // 定义公开函数 material
    let quality = glass_quality(); // 绑定变量 quality
    if is_classic() || quality >= 2 { // 条件判断
        let fill = if is_dark() { // 绑定变量 fill
            Color32::from_rgb(0x12, 0x16, 0x1C) // 执行语句
        } else { // 否则分支
            Color32::from_rgb(0xFF, 0xFF, 0xFF) // 执行语句
        }; // 结束代码块
        return GlassMaterial { // 返回结果
            fill_top: fill, // 字段/参数 fill_top
            fill_bottom: fill, // 字段/参数 fill_bottom
            stroke: border(), // 字段/参数 stroke
            highlight: Color32::TRANSPARENT, // 字段/参数 highlight
            shadow: if is_dark() { // 字段/参数 shadow
                rgba(0, 0, 0, 120) // 调用 rgba
            } else { // 否则分支
                rgba(17, 34, 64, 20) // 调用 rgba
            }, // 结束代码块
            noise_alpha: 0, // 字段/参数 noise_alpha
            rounding: match level { // 字段/参数 rounding
                GlassLevel::Soft => 10.0, // 匹配分支处理
                GlassLevel::Card => 14.0, // 匹配分支处理
                GlassLevel::Modal => 18.0, // 匹配分支处理
            }, // 结束代码块
        }; // 结束代码块
    } // 结束代码块

    let soft = level == GlassLevel::Soft; // 绑定变量 soft
    let modal = level == GlassLevel::Modal; // 绑定变量 modal
    if is_dark() { // 条件判断
        let (top, bottom, stroke, highlight, noise) = if soft { // 解构绑定变量
            ( // 开始代码块
                rgba(255, 255, 255, 11), // 调用 rgba
                rgba(255, 255, 255, 5), // 调用 rgba
                rgba(255, 255, 255, 15), // 调用 rgba
                rgba(255, 255, 255, 12), // 调用 rgba
                0, // 执行语句
            ) // 结束代码块
        } else if modal { // 否则若满足条件
            ( // 开始代码块
                rgba(30, 44, 70, 244), // 调用 rgba
                rgba(13, 21, 36, 248), // 调用 rgba
                rgba(150, 205, 255, 58), // 调用 rgba
                rgba(255, 255, 255, 38), // 调用 rgba
                6, // 执行语句
            ) // 结束代码块
        } else { // 否则分支
            ( // 开始代码块
                rgba(34, 50, 78, 224), // 调用 rgba
                rgba(16, 26, 44, 232), // 调用 rgba
                rgba(150, 205, 255, 42), // 调用 rgba
                rgba(255, 255, 255, 30), // 调用 rgba
                5, // 执行语句
            ) // 结束代码块
        }; // 结束代码块
        GlassMaterial { // 构造或分支 GlassMaterial
            fill_top: top, // 字段/参数 fill_top
            fill_bottom: bottom, // 字段/参数 fill_bottom
            stroke, // 传入或列举 stroke
            highlight, // 传入或列举 highlight
            shadow: if soft { // 字段/参数 shadow
                Color32::TRANSPARENT // 执行语句
            } else { // 否则分支
                rgba(0, 0, 0, 150) // 调用 rgba
            }, // 结束代码块
            noise_alpha: if quality == 1 { 0 } else { noise }, // 字段/参数 noise_alpha
            rounding: match level { // 字段/参数 rounding
                GlassLevel::Soft => 11.0, // 匹配分支处理
                GlassLevel::Card => 16.0, // 匹配分支处理
                GlassLevel::Modal => 20.0, // 匹配分支处理
            }, // 结束代码块
        } // 结束代码块
    } else { // 否则分支
        let (top, bottom, stroke, highlight, noise) = if soft { // 解构绑定变量
            ( // 开始代码块
                rgba(255, 255, 255, 120), // 调用 rgba
                rgba(240, 246, 255, 96), // 调用 rgba
                rgba(17, 34, 64, 18), // 调用 rgba
                rgba(255, 255, 255, 180), // 调用 rgba
                0, // 执行语句
            ) // 结束代码块
        } else if modal { // 否则若满足条件
            ( // 开始代码块
                rgba(255, 255, 255, 250), // 调用 rgba
                rgba(244, 248, 255, 246), // 调用 rgba
                rgba(17, 34, 64, 30), // 调用 rgba
                rgba(255, 255, 255, 255), // 调用 rgba
                4, // 执行语句
            ) // 结束代码块
        } else { // 否则分支
            ( // 开始代码块
                rgba(255, 255, 255, 238), // 调用 rgba
                rgba(241, 247, 255, 222), // 调用 rgba
                rgba(17, 34, 64, 26), // 调用 rgba
                rgba(255, 255, 255, 245), // 调用 rgba
                5, // 执行语句
            ) // 结束代码块
        }; // 结束代码块
        GlassMaterial { // 构造或分支 GlassMaterial
            fill_top: top, // 字段/参数 fill_top
            fill_bottom: bottom, // 字段/参数 fill_bottom
            stroke, // 传入或列举 stroke
            highlight, // 传入或列举 highlight
            shadow: if soft { // 字段/参数 shadow
                Color32::TRANSPARENT // 执行语句
            } else { // 否则分支
                rgba(17, 34, 64, 24) // 调用 rgba
            }, // 结束代码块
            noise_alpha: if quality == 1 { 0 } else { noise }, // 字段/参数 noise_alpha
            rounding: match level { // 字段/参数 rounding
                GlassLevel::Soft => 11.0, // 匹配分支处理
                GlassLevel::Card => 16.0, // 匹配分支处理
                GlassLevel::Modal => 20.0, // 匹配分支处理
            }, // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

// ---- Style -----------------------------------------------------------------（中文说明）

pub fn apply(ctx: &egui::Context, dark: bool) { // 定义公开函数 apply
    DARK.store(dark, Ordering::Relaxed); // 执行语句
    install_fonts(ctx); // 调用 install_fonts
    // egui 0.29 会为深色 / 浅色各保存一套 Style：只调用 set_style 会改到
    // 当前系统主题对应的那一套，而 DARK 令牌已经切换，导致“深色底 + 浅色控件”
    // 的混搭。先固定 Theme，再把同一份样式写入当前主题。
    ctx.set_theme(if dark { // 执行语句
        egui::Theme::Dark // 字段/参数 egui
    } else { // 否则分支
        egui::Theme::Light // 字段/参数 egui
    }); // 结束代码块

    let mut style = (*ctx.style()).clone(); // 声明可变变量 style
    let mut v = if dark { // 声明可变变量 v
        egui::Visuals::dark() // 字段/参数 egui
    } else { // 否则分支
        egui::Visuals::light() // 字段/参数 egui
    }; // 结束代码块
    v.panel_fill = bg(); // 赋值 v.panel_fill
    v.window_fill = card(); // 赋值 v.window_fill
    v.extreme_bg_color = extreme(); // 赋值 v.extreme_bg_color
    v.faint_bg_color = extreme(); // 赋值 v.faint_bg_color
    v.override_text_color = Some(text()); // 赋值 v.override_text_color
    v.hyperlink_color = accent(); // 赋值 v.hyperlink_color
    v.striped = false; // 赋值 v.striped

    v.widgets.noninteractive.bg_fill = card(); // 赋值 v.widgets.noninteract...
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border()); // 赋值 v.widgets.noninteract...
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, text()); // 赋值 v.widgets.noninteract...
    v.widgets.noninteractive.rounding = Rounding::same(10.0); // 赋值 v.widgets.noninteract...

    v.widgets.inactive.bg_fill = extreme(); // 赋值 v.widgets.inactive.bg...
    v.widgets.inactive.weak_bg_fill = extreme(); // 赋值 v.widgets.inactive.we...
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border()); // 赋值 v.widgets.inactive.bg...
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, text()); // 赋值 v.widgets.inactive.fg...
    v.widgets.inactive.rounding = Rounding::same(10.0); // 赋值 v.widgets.inactive.ro...

    v.widgets.hovered.bg_fill = accent_soft(); // 赋值 v.widgets.hovered.bg_...
    v.widgets.hovered.weak_bg_fill = accent_soft(); // 赋值 v.widgets.hovered.wea...
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, border2()); // 赋值 v.widgets.hovered.bg_...
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, text()); // 赋值 v.widgets.hovered.fg_...
    v.widgets.hovered.rounding = Rounding::same(10.0); // 赋值 v.widgets.hovered.rou...
    v.widgets.hovered.expansion = 1.0; // 赋值 v.widgets.hovered.exp...

    v.widgets.active.bg_fill = accent_soft(); // 赋值 v.widgets.active.bg_fill
    v.widgets.active.weak_bg_fill = accent_soft(); // 赋值 v.widgets.active.weak...
    v.widgets.active.bg_stroke = Stroke::new(1.2_f32, accent()); // 赋值 v.widgets.active.bg_s...
    v.widgets.active.fg_stroke = Stroke::new(1.2_f32, text()); // 赋值 v.widgets.active.fg_s...
    v.widgets.active.rounding = Rounding::same(10.0); // 赋值 v.widgets.active.roun...

    v.selection.bg_fill = accent_soft(); // 赋值 v.selection.bg_fill
    v.selection.stroke = Stroke::new(1.0_f32, accent()); // 赋值 v.selection.stroke

    v.window_rounding = Rounding::same(18.0); // 赋值 v.window_rounding
    v.menu_rounding = Rounding::same(14.0); // 赋值 v.menu_rounding
    v.window_shadow = egui::epaint::Shadow { // 赋值 v.window_shadow
        offset: egui::vec2(0.0, 12.0), // 字段/参数 offset
        blur: 40.0, // 字段/参数 blur
        spread: 0.0, // 字段/参数 spread
        color: shadow(), // 字段/参数 color
    }; // 结束代码块
    v.popup_shadow = egui::epaint::Shadow { // 赋值 v.popup_shadow
        offset: egui::vec2(0.0, 8.0), // 字段/参数 offset
        blur: 26.0, // 字段/参数 blur
        spread: 0.0, // 字段/参数 spread
        color: shadow(), // 字段/参数 color
    }; // 结束代码块

    style.visuals = v; // 赋值 style.visuals
    style.spacing.item_spacing = egui::vec2(10.0, 10.0); // 赋值 style.spacing.item_sp...
    style.spacing.button_padding = egui::vec2(15.0, 7.0); // 赋值 style.spacing.button_...
    style.spacing.interact_size.y = 32.0; // 赋值 style.spacing.interac...
    style.spacing.window_margin = egui::Margin::same(14.0); // 赋值 style.spacing.window_...
    ctx.set_style(style); // 执行语句
} // 结束代码块

// ---- Ambient background ----------------------------------------------------（中文说明）

/// 整窗环境背景：在后台层先铺一张缓存的极光纹理，所有悬浮面板都从它上面透出。
pub fn paint_window_bg(ctx: &egui::Context) { // 定义公开函数 paint_window_bg
    paint_window_bg_alpha(ctx, 255); // 调用 paint_window_bg_alpha
} // 结束代码块

/// 整窗极光背景（可指定不透明度）。Windows Mica 生效时调用方用约 50% 不透明度，
/// 让系统材质从环境层中透出；普通模式仍为完全不透明。
pub fn paint_window_bg_alpha(ctx: &egui::Context, alpha: u8) { // 定义公开函数 paint_window_bg_alpha
    let rect = ctx.screen_rect(); // 绑定变量 rect
    if rect.width() < 2.0 || rect.height() < 2.0 { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let painter = ctx.layer_painter(egui::LayerId::background()); // 绑定变量 painter
    paint_bg_texture(ctx, &painter, rect, alpha); // 调用 paint_bg_texture
} // 结束代码块

/// 内容区背后的极光环境背景（保留给单面板渲染路径）。
pub fn paint_bg_gradient(ui: &egui::Ui, rect: Rect) { // 定义公开函数 paint_bg_gradient
    paint_bg_texture(ui.ctx(), ui.painter(), rect, 255); // 调用 paint_bg_texture
} // 结束代码块

fn paint_bg_texture(ctx: &egui::Context, painter: &egui::Painter, rect: Rect, alpha: u8) { // 定义函数 paint_bg_texture
    if rect.width() < 2.0 || rect.height() < 2.0 { // 条件判断
        return; // 返回结果
    } // 结束代码块
    if is_classic() || glass_quality() >= 2 { // 条件判断
        paint_vertical_gradient( // 调用 paint_vertical_gradient
            painter, // 传入或列举 painter
            rect, // 传入或列举 rect
            with_alpha(bg_top(), alpha), // 调用 with_alpha
            with_alpha(bg(), alpha), // 调用 with_alpha
        ); // 执行语句
        return; // 返回结果
    } // 结束代码块

    let dark = is_dark(); // 绑定变量 dark
    let key = egui::Id::new(("aurora_bg_tex_v3", dark, ui_style(), glass_quality())); // 绑定变量 key
    let cached = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key)); // 绑定变量 cached
    let texture = match cached { // 绑定变量 texture
        Some(t) => t, // 构造有值选项
        None => { // 匹配分支处理
            let t = build_aurora_texture(ctx, dark); // 绑定变量 t
            ctx.data_mut(|d| d.insert_temp(key, t.clone())); // 执行语句
            t // 执行语句
        } // 结束代码块
    }; // 结束代码块
    painter.image( // 执行语句
        texture.id(), // 执行语句
        rect, // 传入或列举 rect
        Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)), // 执行语句
        Color32::from_white_alpha(alpha), // 执行语句
    ); // 执行语句

    paint_grid(painter, rect); // 调用 paint_grid
    if dark { // 条件判断
        paint_stars(painter, rect); // 调用 paint_stars
    } // 结束代码块
} // 结束代码块

/// 生成一张 640×360 的极光底图：垂直渐变 + 三个低频光斑 + 暗角 + 细噪点。
/// 只在首帧 / 主题切换时执行一次，之后每帧只是一次纹理采样。
fn build_aurora_texture(ctx: &egui::Context, dark: bool) -> egui::TextureHandle { // 定义函数 build_aurora_texture
    let w = 960usize; // 绑定变量 w
    let h = 540usize; // 绑定变量 h
    let top = bg_top(); // 绑定变量 top
    let bottom = bg(); // 绑定变量 bottom
    let (cyan, iris_c, mint_c, vignette, noise) = if dark { // 解构绑定变量
        ( // 开始代码块
            (0.10, 0.02, 0.72, glow(), 16u8), // 执行语句
            (0.96, 0.10, 0.66, iris(), 14u8), // 执行语句
            (0.68, 1.04, 0.60, mint(), 6u8), // 执行语句
            0.30, // 执行语句
            4.2, // 执行语句
        ) // 结束代码块
    } else { // 否则分支
        ( // 开始代码块
            (0.08, 0.00, 0.74, glow(), 10u8), // 执行语句
            (0.98, 0.12, 0.62, iris(), 8u8), // 执行语句
            (0.66, 1.05, 0.56, mint(), 3u8), // 执行语句
            0.02, // 执行语句
            7.0, // 执行语句
        ) // 结束代码块
    }; // 结束代码块

    let mut pixels = Vec::with_capacity(w * h); // 声明可变变量 pixels
    for y in 0..h { // 遍历循环
        let fy = y as f32 / (h - 1) as f32; // 绑定变量 fy
        for x in 0..w { // 遍历循环
            let fx = x as f32 / (w - 1) as f32; // 绑定变量 fx
            let mut c = mix(top, bottom, fy.powf(0.92)); // 声明可变变量 c
            for (cx, cy, radius, tint, alpha) in [cyan, iris_c, mint_c] { // 遍历循环
                let dx = (fx - cx) * 1.0; // 绑定变量 dx
                let dy = (fy - cy) * 0.72; // 绑定变量 dy
                let d = (dx * dx + dy * dy).sqrt() / radius; // 绑定变量 d
                if d < 1.0 { // 条件判断
                    let strength = (1.0 - d).powf(2.4) * (alpha as f32 / 255.0); // 绑定变量 strength
                    c = mix(c, Color32::from_rgb(tint.r(), tint.g(), tint.b()), strength); // 赋值 c
                } // 结束代码块
            } // 结束代码块
            let dx = fx - 0.5; // 绑定变量 dx
            let dy = fy - 0.5; // 绑定变量 dy
            let v = (dx * dx + dy * dy).sqrt().min(0.72) / 0.72; // 绑定变量 v
            let dim = 1.0 - vignette * v * v; // 绑定变量 dim
            let n = ((x * 37 + y * 61 + x * y * 7) % 11) as f32 / 10.0 - 0.5; // 绑定变量 n
            let bump = n * noise; // 绑定变量 bump
            let to_u8 = |value: f32| (value * dim + bump).clamp(0.0, 255.0) as u8; // 绑定变量 to_u8
            pixels.push(Color32::from_rgb( // 执行语句
                to_u8(c.r() as f32), // 调用 to_u8
                to_u8(c.g() as f32), // 调用 to_u8
                to_u8(c.b() as f32), // 调用 to_u8
            )); // 执行语句
        } // 结束代码块
    } // 结束代码块
    let image = egui::ColorImage { // 绑定变量 image
        size: [w, h], // 字段/参数 size
        pixels, // 传入或列举 pixels
    }; // 结束代码块
    ctx.load_texture("aurora-ambient", image, egui::TextureOptions::LINEAR) // 执行语句
} // 结束代码块

fn paint_vertical_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) { // 定义函数 paint_vertical_gradient
    let mut mesh = egui::Mesh::default(); // 声明可变变量 mesh
    mesh.colored_vertex(rect.left_top(), top); // 执行语句
    mesh.colored_vertex(rect.right_top(), top); // 执行语句
    mesh.colored_vertex(rect.left_bottom(), bottom); // 执行语句
    mesh.colored_vertex(rect.right_bottom(), bottom); // 执行语句
    mesh.add_triangle(0, 1, 2); // 执行语句
    mesh.add_triangle(1, 3, 2); // 执行语句
    painter.add(egui::Shape::mesh(mesh)); // 执行语句
} // 结束代码块

/// 径向光斑：中心为彩色，向外渐隐到同色透明。
pub fn paint_radial_glow(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) { // 定义公开函数 paint_radial_glow
    if radius <= 0.0 || color.a() == 0 { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let mut mesh = egui::Mesh::default(); // 声明可变变量 mesh
    mesh.colored_vertex(center, color); // 执行语句
    let segments = 56u32; // 绑定变量 segments
    let transparent = with_alpha(color, 0); // 绑定变量 transparent
    for i in 0..=segments { // 遍历循环
        let a = i as f32 / segments as f32 * std::f32::consts::TAU; // 绑定变量 a
        mesh.colored_vertex( // 执行语句
            Pos2::new(center.x + a.cos() * radius, center.y + a.sin() * radius), // 执行语句
            transparent, // 传入或列举 transparent
        ); // 执行语句
    } // 结束代码块
    for i in 0..segments { // 遍历循环
        mesh.add_triangle(0, 1 + i, 2 + i); // 执行语句
    } // 结束代码块
    painter.add(egui::Shape::mesh(mesh)); // 执行语句
} // 结束代码块

fn paint_grid(painter: &egui::Painter, rect: Rect) { // 定义函数 paint_grid
    let step = 88.0; // 绑定变量 step
    let stroke = Stroke::new(1.0_f32, grid_line()); // 绑定变量 stroke
    let mut x = rect.left() + (rect.width() % step) * 0.5; // 声明可变变量 x
    while x < rect.right() { // 条件循环
        painter.line_segment( // 执行语句
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], // 执行语句
            stroke, // 传入或列举 stroke
        ); // 执行语句
        x += step; // 执行语句
    } // 结束代码块
    let mut y = rect.top() + 22.0; // 声明可变变量 y
    while y < rect.bottom() { // 条件循环
        painter.line_segment( // 执行语句
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], // 执行语句
            stroke, // 传入或列举 stroke
        ); // 执行语句
        y += step; // 执行语句
    } // 结束代码块
} // 结束代码块

fn paint_stars(painter: &egui::Painter, rect: Rect) { // 定义函数 paint_stars
    if rect.width() < 220.0 || rect.height() < 160.0 { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let count = ((rect.width() * rect.height()) / 28000.0).clamp(24.0, 90.0) as u32; // 绑定变量 count
    for i in 0..count { // 遍历循环
        let fx = ((i * 173 + 37) % 1000) as f32 / 1000.0; // 绑定变量 fx
        let fy = ((i * 317 + 91) % 1000) as f32 / 1000.0; // 绑定变量 fy
        let x = rect.left() + fx * rect.width(); // 绑定变量 x
        let y = rect.top() + fy * rect.height(); // 绑定变量 y
        let r = 0.55 + (i % 3) as f32 * 0.35; // 绑定变量 r
        let alpha = 9 + (i % 5) as u8 * 4; // 绑定变量 alpha
        painter.circle_filled(Pos2::new(x, y), r, rgba(200, 235, 255, alpha)); // 执行语句
    } // 结束代码块
} // 结束代码块

// ---- Glass helpers ---------------------------------------------------------（中文说明）

/// 细颗粒噪点：一张 128×128 的重复纹理，给玻璃表面增加 2–3% 的磨砂颗粒。
pub fn paint_noise(ui: &egui::Ui, rect: Rect, alpha: u8) { // 定义公开函数 paint_noise
    if alpha == 0 || rect.width() < 4.0 || rect.height() < 4.0 { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let ctx = ui.ctx(); // 绑定变量 ctx
    let key = egui::Id::new("glass_noise_tex_v3"); // 绑定变量 key
    let texture = ctx // 绑定变量 texture
        .data(|d| d.get_temp::<egui::TextureHandle>(key)) // 调用方法 data
        .unwrap_or_else(|| { // 调用方法 unwrap_or_else
            let size = 128usize; // 绑定变量 size
            let mut pixels = Vec::with_capacity(size * size); // 声明可变变量 pixels
            for y in 0..size { // 遍历循环
                for x in 0..size { // 遍历循环
                    let n = ((x * 73 + y * 151 + x * y * 3) % 17) as u8; // 绑定变量 n
                    pixels.push(Color32::from_white_alpha(2 + n % 13)); // 执行语句
                } // 结束代码块
            } // 结束代码块
            let image = egui::ColorImage { // 绑定变量 image
                size: [size, size], // 字段/参数 size
                pixels, // 传入或列举 pixels
            }; // 结束代码块
            let t = ctx.load_texture( // 绑定变量 t
                "glass-noise", // 执行语句
                image, // 传入或列举 image
                egui::TextureOptions { // 字段/参数 egui
                    magnification: egui::TextureFilter::Linear, // 字段/参数 magnification
                    minification: egui::TextureFilter::Linear, // 字段/参数 minification
                    wrap_mode: egui::TextureWrapMode::Repeat, // 字段/参数 wrap_mode
                    mipmap_mode: None, // 字段/参数 mipmap_mode
                }, // 结束代码块
            ); // 执行语句
            ctx.data_mut(|d| d.insert_temp(key, t.clone())); // 执行语句
            t // 执行语句
        }); // 结束代码块
    let uv = Rect::from_min_max( // 绑定变量 uv
        Pos2::new(0.0, 0.0), // 执行语句
        Pos2::new(rect.width() / 128.0, rect.height() / 128.0), // 执行语句
    ); // 执行语句
    ui.painter().image( // 执行语句
        texture.id(), // 执行语句
        rect, // 传入或列举 rect
        uv, // 传入或列举 uv
        Color32::from_white_alpha(alpha.min(40)), // 执行语句
    ); // 执行语句
} // 结束代码块

/// 通用玻璃矩形：阴影 → 渐变填充 → 描边 → 顶部高光。
/// 供需要自绘面板的地方使用；普通卡片走 `ui_kit::card`。
pub fn paint_glass_rect( // 定义公开函数 paint_glass_rect
    painter: &egui::Painter, // 字段/参数 painter
    rect: Rect, // 字段/参数 rect
    rounding: Rounding, // 字段/参数 rounding
    level: GlassLevel, // 字段/参数 level
) { // 执行语句
    let m = material(level); // 绑定变量 m
    if m.shadow.a() > 0 { // 条件判断
        let shadow = egui::epaint::Shadow { // 绑定变量 shadow
            offset: egui::vec2(0.0, 10.0), // 字段/参数 offset
            blur: 34.0, // 字段/参数 blur
            spread: 0.0, // 字段/参数 spread
            color: m.shadow, // 字段/参数 color
        }; // 结束代码块
        painter.add(shadow.as_shape(rect, rounding)); // 执行语句
    } // 结束代码块
    let mut mesh = egui::Mesh::default(); // 声明可变变量 mesh
    mesh.colored_vertex(rect.left_top(), m.fill_top); // 执行语句
    mesh.colored_vertex(rect.right_top(), m.fill_top); // 执行语句
    mesh.colored_vertex(rect.left_bottom(), m.fill_bottom); // 执行语句
    mesh.colored_vertex(rect.right_bottom(), m.fill_bottom); // 执行语句
    mesh.add_triangle(0, 1, 2); // 执行语句
    mesh.add_triangle(1, 3, 2); // 执行语句
    painter.add(egui::Shape::mesh(mesh)); // 执行语句
    painter.rect_stroke(rect, rounding, Stroke::new(1.0_f32, m.stroke)); // 执行语句
    painter.line_segment( // 执行语句
        [ // 开始代码块
            Pos2::new(rect.left() + rounding.nw.max(2.0), rect.top() + 1.0), // 执行语句
            Pos2::new(rect.right() - rounding.ne.max(2.0), rect.top() + 1.0), // 执行语句
        ], // 结束代码块
        Stroke::new(1.0_f32, m.highlight), // 执行语句
    ); // 执行语句
} // 结束代码块

/// 给矩形画一圈柔和的边缘光（多层低透明描边，费用低）。
pub fn paint_rect_glow( // 定义公开函数 paint_rect_glow
    painter: &egui::Painter, // 字段/参数 painter
    rect: Rect, // 字段/参数 rect
    rounding: Rounding, // 字段/参数 rounding
    color: Color32, // 字段/参数 color
    strength: u8, // 字段/参数 strength
) { // 执行语句
    for (i, alpha) in [ // 遍历循环
        (4.0, strength / 4), // 执行语句
        (3.0, strength / 3), // 执行语句
        (2.0, strength / 2), // 执行语句
        (1.0, strength), // 执行语句
    ] { // 执行语句
        painter.rect_stroke( // 执行语句
            rect.expand(i), // 执行语句
            rounding, // 传入或列举 rounding
            Stroke::new(1.0_f32, with_alpha(color, alpha)), // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 顶部内高光：玻璃边缘的一条细亮线。
pub fn paint_top_highlight(painter: &egui::Painter, rect: Rect, radius: f32) { // 定义公开函数 paint_top_highlight
    let inset = radius.min(rect.width() * 0.5).max(2.0); // 绑定变量 inset
    if rect.width() > inset * 2.0 { // 条件判断
        painter.line_segment( // 执行语句
            [ // 开始代码块
                Pos2::new(rect.left() + inset, rect.top() + 1.0), // 执行语句
                Pos2::new(rect.right() - inset, rect.top() + 1.0), // 执行语句
            ], // 结束代码块
            Stroke::new(1.0_f32, glass_highlight()), // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 渐变分隔线：中间亮、两端隐入背景，用于顶栏 / 状态栏边缘。
pub fn paint_hud_divider(painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) { // 定义公开函数 paint_hud_divider
    let segments = 18u32; // 绑定变量 segments
    for i in 0..segments { // 遍历循环
        let t0 = i as f32 / segments as f32; // 绑定变量 t0
        let t1 = (i + 1) as f32 / segments as f32; // 绑定变量 t1
        let mid = (t0 + t1) * 0.5; // 绑定变量 mid
        let fade = (mid * std::f32::consts::PI).sin().powf(0.8); // 绑定变量 fade
        let alpha = (46.0 * fade) as u8; // 绑定变量 alpha
        painter.line_segment( // 执行语句
            [ // 开始代码块
                egui::pos2(a.x + (b.x - a.x) * t0, a.y + (b.y - a.y) * t0), // 字段/参数 egui
                egui::pos2(a.x + (b.x - a.x) * t1, a.y + (b.y - a.y) * t1), // 字段/参数 egui
            ], // 结束代码块
            Stroke::new(1.0_f32, with_alpha(color, alpha)), // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 主品牌方块：强调色底 + 白色线条 + 外发光。
///
/// 与侧栏品牌标保持一致；浅色主题下不再使用突兀的近黑底块。
pub fn paint_brand_plate(painter: &egui::Painter, rect: Rect, radius: f32) { // 定义公开函数 paint_brand_plate
    paint_rect_glow(painter, rect, Rounding::same(radius), glow(), 46); // 调用 paint_rect_glow
    painter.rect_filled(rect, Rounding::same(radius), accent()); // 执行语句
    painter.rect_stroke( // 执行语句
        rect, // 传入或列举 rect
        Rounding::same(radius), // 执行语句
        Stroke::new(1.0_f32, with_alpha(Color32::WHITE, 64)), // 执行语句
    ); // 执行语句
    paint_top_highlight(painter, rect, radius); // 调用 paint_top_highlight
} // 结束代码块

/// 中央内容区的 HUD 角标，给出“驾驶舱画布”的边界感。
pub fn paint_hud_corners(painter: &egui::Painter, rect: Rect, color: Color32, len: f32) { // 定义公开函数 paint_hud_corners
    let s = Stroke::new(1.0_f32, with_alpha(color, 44)); // 绑定变量 s
    for (corner, dx, dy) in [ // 遍历循环
        (rect.left_top(), 1.0, 1.0), // 执行语句
        (rect.right_top(), -1.0, 1.0), // 执行语句
        (rect.left_bottom(), 1.0, -1.0), // 执行语句
        (rect.right_bottom(), -1.0, -1.0), // 执行语句
    ] { // 执行语句
        painter.line_segment([corner, egui::pos2(corner.x + len * dx, corner.y)], s); // 执行语句
        painter.line_segment([corner, egui::pos2(corner.x, corner.y + len * dy)], s); // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn with_alpha(color: Color32, alpha: u8) -> Color32 { // 定义公开函数 with_alpha
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha) // 执行语句
} // 结束代码块

fn install_fonts(ctx: &egui::Context) { // 定义函数 install_fonts
    let mut fonts = egui::FontDefinitions::default(); // 声明可变变量 fonts
    if let Some((name, bytes)) = load_system_cjk() { // 模式匹配条件分支
        fonts // 执行语句
            .font_data // 调用方法 font_data
            .insert(name.clone(), egui::FontData::from_owned(bytes)); // 插入键值元素
        if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Proportional) { // 模式匹配条件分支
            f.insert(0, name.clone()); // 执行语句
        } // 结束代码块
        if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Monospace) { // 模式匹配条件分支
            f.push(name); // 执行语句
        } // 结束代码块
    } // 结束代码块
    // emoji 字体保留在末尾，图标（◱ ⚙ ✳ 等）即使缺字形也有兜底。
    ctx.set_fonts(fonts); // 执行语句
} // 结束代码块

/// 找一个可用的系统中文字体，避免中文渲染成方框。
fn load_system_cjk() -> Option<(String, Vec<u8>)> { // 定义函数 load_system_cjk
    #[cfg(windows)] // 条件编译属性
    let candidates = [ // 绑定变量 candidates
        "C:\\Windows\\Fonts\\msyh.ttc", // 执行语句
        "C:\\Windows\\Fonts\\Deng.ttf", // 执行语句
        "C:\\Windows\\Fonts\\simhei.ttf", // 执行语句
        "C:\\Windows\\Fonts\\simsun.ttc", // 执行语句
    ]; // 执行语句
    #[cfg(target_os = "macos")] // 条件编译属性
    let candidates = [ // 绑定变量 candidates
        "/System/Library/Fonts/PingFang.ttc", // 执行语句
        "/System/Library/Fonts/STHeiti Medium.ttc", // 执行语句
        "/Library/Fonts/Arial Unicode.ttf", // 执行语句
        "/System/Library/Fonts/Hiragino Sans GB.ttc", // 执行语句
    ]; // 执行语句
    #[cfg(target_os = "android")] // 条件编译属性
    let candidates = [ // 绑定变量 candidates
        "/system/fonts/NotoSansCJK-Regular.ttc", // 执行语句
        "/system/fonts/NotoSansCJKsc-Regular.otf", // 执行语句
        "/system/fonts/NotoSansSC-Regular.otf", // 执行语句
        "/system/fonts/NotoSansSC-VF.ttf", // 执行语句
        "/system/fonts/NotoSansHans-Regular.otf", // 执行语句
        "/system/fonts/DroidSansFallback.ttf", // 执行语句
        "/system/fonts/DroidSansChinese.ttf", // 执行语句
        "/system/fonts/DroidSansFallbackFull.ttf", // 执行语句
    ]; // 执行语句
    #[cfg(target_os = "ios")] // 条件编译属性
    let candidates = [ // 绑定变量 candidates
        "/System/Library/Fonts/PingFang.ttc", // 执行语句
        "/System/Library/Fonts/STHeiti Medium.ttc", // 执行语句
    ]; // 执行语句
    #[cfg(all( // 条件编译属性
        unix, // 传入或列举 unix
        not(target_os = "macos"), // 赋值 not(target_os
        not(target_os = "android"), // 赋值 not(target_os
        not(target_os = "ios") // 赋值 not(target_os
    ))] // 执行语句
    let candidates = [ // 绑定变量 candidates
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", // 执行语句
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc", // 执行语句
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", // 执行语句
        "/usr/share/fonts/truetype/arphic/uming.ttc", // 执行语句
    ]; // 执行语句

    for (i, p) in candidates.iter().enumerate() { // 遍历循环
        if let Ok(bytes) = std::fs::read(p) { // 模式匹配条件分支
            return Some((format!("cjk-{i}"), bytes)); // 返回结果
        } // 结束代码块
    } // 结束代码块
    None // 空选项值
} // 结束代码块
