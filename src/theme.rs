//! 全局视觉令牌：调色板、egui 样式、极光背景与系统中文字体加载。
//!
//! v3 视觉语言「Aurora Glass · 星雾玻璃」：
//! - 深色主题是「深空驾驶舱」：近黑蓝底 + 青蓝 / 紫罗兰环境光 + 半透明玻璃。
//! - 浅色主题是「月雾玻璃」：冷白底 + 淡青环境光 + 白色磨砂面板。
//! - 发光只服务状态、焦点与交互边缘；正文对比度优先于装饰。
//! - 所有既有取色函数保持签名与语义不变，页面代码无需改动即可继承新皮肤。

use eframe::egui;
use egui::{Color32, Pos2, Rect, Rounding, Stroke};
use std::sync::atomic::AtomicU8;
use std::sync::atomic::{AtomicBool, Ordering};

static DARK: AtomicBool = AtomicBool::new(false);
/// 0 = aurora（星雾玻璃）, 1 = classic（旧版平面皮肤）。
static UI_STYLE: AtomicU8 = AtomicU8::new(0);
/// 0 = high, 1 = standard, 2 = off。
static GLASS_QUALITY: AtomicU8 = AtomicU8::new(0);
static REDUCE_MOTION: AtomicBool = AtomicBool::new(false);

pub fn is_dark() -> bool {
    DARK.load(Ordering::Relaxed)
}

pub fn set_ui_style(style: &str) {
    let classic = matches!(
        style.trim().to_ascii_lowercase().as_str(),
        "classic" | "old" | "legacy"
    );
    UI_STYLE.store(if classic { 1 } else { 0 }, Ordering::Relaxed);
}

pub fn ui_style() -> &'static str {
    if is_classic() {
        "classic"
    } else {
        "aurora"
    }
}

pub fn is_classic() -> bool {
    // 环境变量优先级最高，便于不进入 UI 直接回退。
    if std::env::var("WALLPAPER_UI_STYLE")
        .map(|v| v.trim().eq_ignore_ascii_case("classic"))
        .unwrap_or(false)
    {
        return true;
    }
    UI_STYLE.load(Ordering::Relaxed) == 1
}

pub fn set_glass_quality(quality: &str) {
    let q = match quality.trim().to_ascii_lowercase().as_str() {
        "off" | "none" | "0" => 2,
        "standard" | "medium" | "1" => 1,
        _ => 0,
    };
    GLASS_QUALITY.store(q, Ordering::Relaxed);
}

pub fn glass_quality() -> u8 {
    GLASS_QUALITY.load(Ordering::Relaxed)
}

pub fn set_reduce_motion(value: bool) {
    REDUCE_MOTION.store(value, Ordering::Relaxed);
}

pub fn reduce_motion() -> bool {
    REDUCE_MOTION.load(Ordering::Relaxed)
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

// ---- Palette ---------------------------------------------------------------

/// 窗口最底层：「深空」近黑蓝 / 「月雾」冷灰白。
pub fn bg() -> Color32 {
    if is_classic() {
        return if is_dark() {
            Color32::from_rgb(0x0B, 0x0D, 0x11)
        } else {
            Color32::from_rgb(0xF2, 0xF3, 0xF6)
        };
    }
    if is_dark() {
        Color32::from_rgb(0x05, 0x07, 0x0D)
    } else {
        Color32::from_rgb(0xE9, 0xED, 0xF4)
    }
}

/// 内容区顶部渐变的浅端。
pub fn bg_top() -> Color32 {
    if is_classic() {
        return if is_dark() {
            Color32::from_rgb(0x10, 0x13, 0x19)
        } else {
            Color32::from_rgb(0xF8, 0xF9, 0xFB)
        };
    }
    if is_dark() {
        Color32::from_rgb(0x0A, 0x0F, 0x1A)
    } else {
        Color32::from_rgb(0xF4, 0xF7, 0xFB)
    }
}

/// 标准卡片面（Glass 2）：半透明，让背后的环境光透出来。
pub fn card() -> Color32 {
    if is_classic() || glass_quality() >= 2 {
        return if is_dark() {
            Color32::from_rgb(0x12, 0x16, 0x1C)
        } else {
            Color32::from_rgb(0xFF, 0xFF, 0xFF)
        };
    }
    if is_dark() {
        rgba(20, 32, 52, 226)
    } else {
        rgba(255, 255, 255, 204)
    }
}

/// 顶栏 / 图标栏 / 底部导航面。
pub fn surface() -> Color32 {
    if is_classic() || glass_quality() >= 2 {
        return if is_dark() {
            Color32::from_rgb(0x0E, 0x11, 0x16)
        } else {
            Color32::from_rgb(0xFF, 0xFF, 0xFF)
        };
    }
    if is_dark() {
        // 真正的悬浮玻璃：背景极光仍能透出约 20%。
        rgba(8, 13, 23, 206)
    } else {
        rgba(250, 252, 255, 214)
    }
}

/// 1px 描边 / 分隔线。
pub fn border() -> Color32 {
    if is_classic() {
        return if is_dark() {
            Color32::from_rgb(0x23, 0x2A, 0x33)
        } else {
            Color32::from_rgb(0xE3, 0xE6, 0xEC)
        };
    }
    if is_dark() {
        rgba(255, 255, 255, 20)
    } else {
        rgba(17, 34, 64, 20)
    }
}

/// 控件描边 / 关闭态开关描边（比 `border()` 深一档）。
pub fn border2() -> Color32 {
    if is_classic() {
        return if is_dark() {
            Color32::from_rgb(0x2E, 0x37, 0x43)
        } else {
            Color32::from_rgb(0xD3, 0xD8, 0xE1)
        };
    }
    if is_dark() {
        rgba(126, 176, 255, 48)
    } else {
        rgba(17, 34, 64, 38)
    }
}

/// 开关关闭态轨道：使用不透明低饱和冷灰，避免半透明描边色被插值后发黑。
pub fn switch_off() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x2B, 0x36, 0x48)
    } else {
        Color32::from_rgb(0xD5, 0xDC, 0xE6)
    }
}

pub fn text() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0xF2, 0xF7, 0xFF)
    } else {
        Color32::from_rgb(0x10, 0x18, 0x27)
    }
}

/// 次文字 / 侧栏图标。
pub fn subtext() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x9F, 0xB0, 0xC7)
    } else {
        Color32::from_rgb(0x50, 0x60, 0x78)
    }
}

/// 说明文字 / 坐标轴标签。
pub fn faint() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x7A, 0x89, 0x9F)
    } else {
        Color32::from_rgb(0x5F, 0x6D, 0x80)
    }
}

/// 输入框底 / 分段控件底 / 悬停底（Glass 1）。
pub fn extreme() -> Color32 {
    if is_classic() || glass_quality() >= 2 {
        return if is_dark() {
            Color32::from_rgb(0x1A, 0x20, 0x28)
        } else {
            Color32::from_rgb(0xED, 0xEF, 0xF3)
        };
    }
    if is_dark() {
        rgba(22, 31, 46, 190)
    } else {
        rgba(235, 241, 250, 200)
    }
}

/// 滑杆凹槽：比卡片底深一档，保证浅色 / 深色主题下都能看清轨道。
pub fn slider_track() -> Color32 {
    if is_classic() || glass_quality() >= 2 {
        return if is_dark() {
            Color32::from_rgb(0x32, 0x3B, 0x47)
        } else {
            Color32::from_rgb(0xDD, 0xE2, 0xEA)
        };
    }
    if is_dark() {
        Color32::from_rgb(0x2E, 0x3C, 0x52)
    } else {
        Color32::from_rgb(0xD8, 0xE3, 0xEF)
    }
}

/// 主强调色（电子蓝）。用于可点击文字、选中态与主按钮。
pub fn accent() -> Color32 {
    if is_classic() {
        return if is_dark() {
            Color32::from_rgb(0x6E, 0x8C, 0xFF)
        } else {
            Color32::from_rgb(0x2F, 0x4B, 0xFF)
        };
    }
    if is_dark() {
        Color32::from_rgb(0x4A, 0x6B, 0xFF)
    } else {
        Color32::from_rgb(0x00, 0x7F, 0x9E)
    }
}

/// 主强调色的浅底（选中态 / 轻色区块）。
pub fn accent_soft() -> Color32 {
    if is_classic() {
        return if is_dark() {
            Color32::from_rgb(0x1A, 0x23, 0x40)
        } else {
            Color32::from_rgb(0xE8, 0xED, 0xFF)
        };
    }
    if is_dark() {
        rgba(84, 150, 255, 36)
    } else {
        rgba(0, 127, 158, 26)
    }
}

/// 主强调色的深端（渐变末端 / 暗色高亮文字）。
pub fn accent_deep() -> Color32 {
    if is_classic() {
        return if is_dark() {
            Color32::from_rgb(0xA9, 0xBC, 0xFF)
        } else {
            Color32::from_rgb(0x1E, 0x33, 0xC4)
        };
    }
    if is_dark() {
        Color32::from_rgb(0x8B, 0x7C, 0xFF)
    } else {
        Color32::from_rgb(0x5B, 0x4C, 0xD6)
    }
}

/// 次要强调色：薄荷绿，与 `ok()` 同源。
pub fn accent2() -> Color32 {
    mint()
}

/// 科幻光晕主色（仅用于饰边、光斑、HUD 细线，不做正文颜色）。
pub fn glow() -> Color32 {
    if is_classic() {
        return if is_dark() {
            Color32::from_rgb(0x6E, 0x8C, 0xFF)
        } else {
            Color32::from_rgb(0x2F, 0x4B, 0xFF)
        };
    }
    if is_dark() {
        Color32::from_rgb(0x54, 0xE5, 0xFF)
    } else {
        Color32::from_rgb(0x0E, 0xA5, 0xE9)
    }
}

/// 紫罗兰环境光。
pub fn iris() -> Color32 {
    if is_classic() {
        return if is_dark() {
            Color32::from_rgb(0x8F, 0x7C, 0xFF)
        } else {
            Color32::from_rgb(0x5B, 0x4C, 0xD6)
        };
    }
    if is_dark() {
        Color32::from_rgb(0x8B, 0x7C, 0xFF)
    } else {
        Color32::from_rgb(0x7C, 0x6C, 0xE8)
    }
}

/// 玻璃顶部高光。
pub fn glass_highlight() -> Color32 {
    if is_classic() {
        return if is_dark() {
            rgba(255, 255, 255, 14)
        } else {
            rgba(255, 255, 255, 210)
        };
    }
    if is_dark() {
        rgba(255, 255, 255, 34)
    } else {
        rgba(255, 255, 255, 235)
    }
}

/// 玻璃描边（比通用 border 多一点冷色）。
pub fn glass_border() -> Color32 {
    if is_classic() {
        return border();
    }
    if is_dark() {
        rgba(140, 196, 255, 40)
    } else {
        rgba(17, 34, 64, 24)
    }
}

/// 极轻的 HUD 网格线。
pub fn grid_line() -> Color32 {
    if is_classic() {
        return Color32::TRANSPARENT;
    }
    if is_dark() {
        rgba(120, 200, 255, 2)
    } else {
        rgba(10, 90, 150, 2)
    }
}

/// 语义色 · 在场 / 成功 / 自动解锁。
pub fn mint() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x3E, 0xE3, 0xA6)
    } else {
        Color32::from_rgb(0x0E, 0x9F, 0x6E)
    }
}

pub fn mint_soft() -> Color32 {
    if is_dark() {
        rgba(62, 227, 166, 32)
    } else {
        Color32::from_rgb(0xE6, 0xF6, 0xF0)
    }
}

pub fn ok() -> Color32 {
    mint()
}

/// 语义色 · 陌生人 / 警告 / 仅提醒。
pub fn amber() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0xF2, 0xB4, 0x5C)
    } else {
        Color32::from_rgb(0xB8, 0x72, 0x0B)
    }
}

pub fn amber_soft() -> Color32 {
    if is_dark() {
        rgba(242, 180, 92, 32)
    } else {
        Color32::from_rgb(0xFB, 0xF0, 0xDC)
    }
}

/// 语义色 · 失败 / 立即锁定 / 危险操作。
pub fn danger() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0xFF, 0x6B, 0x6B)
    } else {
        Color32::from_rgb(0xD3, 0x38, 0x2F)
    }
}

pub fn danger_soft() -> Color32 {
    if is_dark() {
        rgba(255, 107, 107, 32)
    } else {
        Color32::from_rgb(0xFB, 0xEA, 0xE8)
    }
}

/// 摄像头画面 / 灯效预览用的暗场底（渐变两端）。
pub fn video1() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x10, 0x1A, 0x2E)
    } else {
        Color32::from_rgb(0x1D, 0x25, 0x34)
    }
}

pub fn video2() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x03, 0x06, 0x0C)
    } else {
        Color32::from_rgb(0x0A, 0x0D, 0x13)
    }
}

/// 画面下缘压暗用的半透明遮罩。
pub fn scrim() -> Color32 {
    if is_dark() {
        rgba(3, 6, 12, 210)
    } else {
        rgba(8, 10, 14, 184)
    }
}

pub fn shadow() -> Color32 {
    if is_dark() {
        rgba(0, 0, 0, 180)
    } else {
        rgba(17, 34, 64, 26)
    }
}

// ---- Material system --------------------------------------------------------

/// 三级玻璃：内嵌分组 / 标准卡片 / 弹窗与抽屉。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassLevel {
    Soft,
    Card,
    Modal,
}

/// 一档玻璃材质的完整参数。填充使用上下渐变，避免「一块死白/死黑」。
#[derive(Clone, Copy, Debug)]
pub struct GlassMaterial {
    pub fill_top: Color32,
    pub fill_bottom: Color32,
    pub stroke: Color32,
    pub highlight: Color32,
    pub shadow: Color32,
    pub noise_alpha: u8,
    pub rounding: f32,
}

/// 取当前主题 / 质感等级下的一档玻璃材质。
pub fn material(level: GlassLevel) -> GlassMaterial {
    let quality = glass_quality();
    if is_classic() || quality >= 2 {
        let fill = if is_dark() {
            Color32::from_rgb(0x12, 0x16, 0x1C)
        } else {
            Color32::from_rgb(0xFF, 0xFF, 0xFF)
        };
        return GlassMaterial {
            fill_top: fill,
            fill_bottom: fill,
            stroke: border(),
            highlight: Color32::TRANSPARENT,
            shadow: if is_dark() {
                rgba(0, 0, 0, 120)
            } else {
                rgba(17, 34, 64, 20)
            },
            noise_alpha: 0,
            rounding: match level {
                GlassLevel::Soft => 10.0,
                GlassLevel::Card => 14.0,
                GlassLevel::Modal => 18.0,
            },
        };
    }

    let soft = level == GlassLevel::Soft;
    let modal = level == GlassLevel::Modal;
    if is_dark() {
        let (top, bottom, stroke, highlight, noise) = if soft {
            (
                rgba(255, 255, 255, 11),
                rgba(255, 255, 255, 5),
                rgba(255, 255, 255, 15),
                rgba(255, 255, 255, 12),
                0,
            )
        } else if modal {
            (
                rgba(30, 44, 70, 244),
                rgba(13, 21, 36, 248),
                rgba(150, 205, 255, 58),
                rgba(255, 255, 255, 38),
                6,
            )
        } else {
            (
                rgba(34, 50, 78, 224),
                rgba(16, 26, 44, 232),
                rgba(150, 205, 255, 42),
                rgba(255, 255, 255, 30),
                5,
            )
        };
        GlassMaterial {
            fill_top: top,
            fill_bottom: bottom,
            stroke,
            highlight,
            shadow: if soft {
                Color32::TRANSPARENT
            } else {
                rgba(0, 0, 0, 150)
            },
            noise_alpha: if quality == 1 { 0 } else { noise },
            rounding: match level {
                GlassLevel::Soft => 11.0,
                GlassLevel::Card => 16.0,
                GlassLevel::Modal => 20.0,
            },
        }
    } else {
        let (top, bottom, stroke, highlight, noise) = if soft {
            (
                rgba(255, 255, 255, 120),
                rgba(240, 246, 255, 96),
                rgba(17, 34, 64, 18),
                rgba(255, 255, 255, 180),
                0,
            )
        } else if modal {
            (
                rgba(255, 255, 255, 250),
                rgba(244, 248, 255, 246),
                rgba(17, 34, 64, 30),
                rgba(255, 255, 255, 255),
                4,
            )
        } else {
            (
                rgba(255, 255, 255, 238),
                rgba(241, 247, 255, 222),
                rgba(17, 34, 64, 26),
                rgba(255, 255, 255, 245),
                5,
            )
        };
        GlassMaterial {
            fill_top: top,
            fill_bottom: bottom,
            stroke,
            highlight,
            shadow: if soft {
                Color32::TRANSPARENT
            } else {
                rgba(17, 34, 64, 24)
            },
            noise_alpha: if quality == 1 { 0 } else { noise },
            rounding: match level {
                GlassLevel::Soft => 11.0,
                GlassLevel::Card => 16.0,
                GlassLevel::Modal => 20.0,
            },
        }
    }
}

// ---- Style -----------------------------------------------------------------

pub fn apply(ctx: &egui::Context, dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
    install_fonts(ctx);
    // egui 0.29 会为深色 / 浅色各保存一套 Style：只调用 set_style 会改到
    // 当前系统主题对应的那一套，而 DARK 令牌已经切换，导致“深色底 + 浅色控件”
    // 的混搭。先固定 Theme，再把同一份样式写入当前主题。
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });

    let mut style = (*ctx.style()).clone();
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = bg();
    v.window_fill = card();
    v.extreme_bg_color = extreme();
    v.faint_bg_color = extreme();
    v.override_text_color = Some(text());
    v.hyperlink_color = accent();
    v.striped = false;

    v.widgets.noninteractive.bg_fill = card();
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border());
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, text());
    v.widgets.noninteractive.rounding = Rounding::same(10.0);

    v.widgets.inactive.bg_fill = extreme();
    v.widgets.inactive.weak_bg_fill = extreme();
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border());
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, text());
    v.widgets.inactive.rounding = Rounding::same(10.0);

    v.widgets.hovered.bg_fill = accent_soft();
    v.widgets.hovered.weak_bg_fill = accent_soft();
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, border2());
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, text());
    v.widgets.hovered.rounding = Rounding::same(10.0);
    v.widgets.hovered.expansion = 1.0;

    v.widgets.active.bg_fill = accent_soft();
    v.widgets.active.weak_bg_fill = accent_soft();
    v.widgets.active.bg_stroke = Stroke::new(1.2_f32, accent());
    v.widgets.active.fg_stroke = Stroke::new(1.2_f32, text());
    v.widgets.active.rounding = Rounding::same(10.0);

    v.selection.bg_fill = accent_soft();
    v.selection.stroke = Stroke::new(1.0_f32, accent());

    v.window_rounding = Rounding::same(18.0);
    v.menu_rounding = Rounding::same(14.0);
    v.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 12.0),
        blur: 40.0,
        spread: 0.0,
        color: shadow(),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 8.0),
        blur: 26.0,
        spread: 0.0,
        color: shadow(),
    };

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(15.0, 7.0);
    style.spacing.interact_size.y = 32.0;
    style.spacing.window_margin = egui::Margin::same(14.0);
    ctx.set_style(style);
}

// ---- Ambient background ----------------------------------------------------

/// 整窗环境背景：在后台层先铺一张缓存的极光纹理，所有悬浮面板都从它上面透出。
pub fn paint_window_bg(ctx: &egui::Context) {
    paint_window_bg_alpha(ctx, 255);
}

/// 整窗极光背景（可指定不透明度）。Windows Mica 生效时调用方用约 50% 不透明度，
/// 让系统材质从环境层中透出；普通模式仍为完全不透明。
pub fn paint_window_bg_alpha(ctx: &egui::Context, alpha: u8) {
    let rect = ctx.screen_rect();
    if rect.width() < 2.0 || rect.height() < 2.0 {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::background());
    paint_bg_texture(ctx, &painter, rect, alpha);
}

/// 内容区背后的极光环境背景（保留给单面板渲染路径）。
pub fn paint_bg_gradient(ui: &egui::Ui, rect: Rect) {
    paint_bg_texture(ui.ctx(), ui.painter(), rect, 255);
}

fn paint_bg_texture(ctx: &egui::Context, painter: &egui::Painter, rect: Rect, alpha: u8) {
    if rect.width() < 2.0 || rect.height() < 2.0 {
        return;
    }
    if is_classic() || glass_quality() >= 2 {
        paint_vertical_gradient(
            painter,
            rect,
            with_alpha(bg_top(), alpha),
            with_alpha(bg(), alpha),
        );
        return;
    }

    let dark = is_dark();
    let key = egui::Id::new(("aurora_bg_tex_v3", dark, ui_style(), glass_quality()));
    let cached = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key));
    let texture = match cached {
        Some(t) => t,
        None => {
            let t = build_aurora_texture(ctx, dark);
            ctx.data_mut(|d| d.insert_temp(key, t.clone()));
            t
        }
    };
    painter.image(
        texture.id(),
        rect,
        Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
        Color32::from_white_alpha(alpha),
    );

    paint_grid(painter, rect);
    if dark {
        paint_stars(painter, rect);
    }
}

/// 生成一张 640×360 的极光底图：垂直渐变 + 三个低频光斑 + 暗角 + 细噪点。
/// 只在首帧 / 主题切换时执行一次，之后每帧只是一次纹理采样。
fn build_aurora_texture(ctx: &egui::Context, dark: bool) -> egui::TextureHandle {
    let w = 960usize;
    let h = 540usize;
    let top = bg_top();
    let bottom = bg();
    let (cyan, iris_c, mint_c, vignette, noise) = if dark {
        (
            (0.10, 0.02, 0.72, glow(), 16u8),
            (0.96, 0.10, 0.66, iris(), 14u8),
            (0.68, 1.04, 0.60, mint(), 6u8),
            0.30,
            4.2,
        )
    } else {
        (
            (0.08, 0.00, 0.74, glow(), 10u8),
            (0.98, 0.12, 0.62, iris(), 8u8),
            (0.66, 1.05, 0.56, mint(), 3u8),
            0.02,
            7.0,
        )
    };

    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        let fy = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let fx = x as f32 / (w - 1) as f32;
            let mut c = mix(top, bottom, fy.powf(0.92));
            for (cx, cy, radius, tint, alpha) in [cyan, iris_c, mint_c] {
                let dx = (fx - cx) * 1.0;
                let dy = (fy - cy) * 0.72;
                let d = (dx * dx + dy * dy).sqrt() / radius;
                if d < 1.0 {
                    let strength = (1.0 - d).powf(2.4) * (alpha as f32 / 255.0);
                    c = mix(c, Color32::from_rgb(tint.r(), tint.g(), tint.b()), strength);
                }
            }
            let dx = fx - 0.5;
            let dy = fy - 0.5;
            let v = (dx * dx + dy * dy).sqrt().min(0.72) / 0.72;
            let dim = 1.0 - vignette * v * v;
            let n = ((x * 37 + y * 61 + x * y * 7) % 11) as f32 / 10.0 - 0.5;
            let bump = n * noise;
            let to_u8 = |value: f32| (value * dim + bump).clamp(0.0, 255.0) as u8;
            pixels.push(Color32::from_rgb(
                to_u8(c.r() as f32),
                to_u8(c.g() as f32),
                to_u8(c.b() as f32),
            ));
        }
    }
    let image = egui::ColorImage {
        size: [w, h],
        pixels,
    };
    ctx.load_texture("aurora-ambient", image, egui::TextureOptions::LINEAR)
}

fn paint_vertical_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(mesh));
}

/// 径向光斑：中心为彩色，向外渐隐到同色透明。
pub fn paint_radial_glow(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    if radius <= 0.0 || color.a() == 0 {
        return;
    }
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    let segments = 56u32;
    let transparent = with_alpha(color, 0);
    for i in 0..=segments {
        let a = i as f32 / segments as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(
            Pos2::new(center.x + a.cos() * radius, center.y + a.sin() * radius),
            transparent,
        );
    }
    for i in 0..segments {
        mesh.add_triangle(0, 1 + i, 2 + i);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_grid(painter: &egui::Painter, rect: Rect) {
    let step = 88.0;
    let stroke = Stroke::new(1.0_f32, grid_line());
    let mut x = rect.left() + (rect.width() % step) * 0.5;
    while x < rect.right() {
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            stroke,
        );
        x += step;
    }
    let mut y = rect.top() + 22.0;
    while y < rect.bottom() {
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            stroke,
        );
        y += step;
    }
}

fn paint_stars(painter: &egui::Painter, rect: Rect) {
    if rect.width() < 220.0 || rect.height() < 160.0 {
        return;
    }
    let count = ((rect.width() * rect.height()) / 28000.0).clamp(24.0, 90.0) as u32;
    for i in 0..count {
        let fx = ((i * 173 + 37) % 1000) as f32 / 1000.0;
        let fy = ((i * 317 + 91) % 1000) as f32 / 1000.0;
        let x = rect.left() + fx * rect.width();
        let y = rect.top() + fy * rect.height();
        let r = 0.55 + (i % 3) as f32 * 0.35;
        let alpha = 9 + (i % 5) as u8 * 4;
        painter.circle_filled(Pos2::new(x, y), r, rgba(200, 235, 255, alpha));
    }
}

// ---- Glass helpers ---------------------------------------------------------

/// 细颗粒噪点：一张 128×128 的重复纹理，给玻璃表面增加 2–3% 的磨砂颗粒。
pub fn paint_noise(ui: &egui::Ui, rect: Rect, alpha: u8) {
    if alpha == 0 || rect.width() < 4.0 || rect.height() < 4.0 {
        return;
    }
    let ctx = ui.ctx();
    let key = egui::Id::new("glass_noise_tex_v3");
    let texture = ctx
        .data(|d| d.get_temp::<egui::TextureHandle>(key))
        .unwrap_or_else(|| {
            let size = 128usize;
            let mut pixels = Vec::with_capacity(size * size);
            for y in 0..size {
                for x in 0..size {
                    let n = ((x * 73 + y * 151 + x * y * 3) % 17) as u8;
                    pixels.push(Color32::from_white_alpha(2 + n % 13));
                }
            }
            let image = egui::ColorImage {
                size: [size, size],
                pixels,
            };
            let t = ctx.load_texture(
                "glass-noise",
                image,
                egui::TextureOptions {
                    magnification: egui::TextureFilter::Linear,
                    minification: egui::TextureFilter::Linear,
                    wrap_mode: egui::TextureWrapMode::Repeat,
                    mipmap_mode: None,
                },
            );
            ctx.data_mut(|d| d.insert_temp(key, t.clone()));
            t
        });
    let uv = Rect::from_min_max(
        Pos2::new(0.0, 0.0),
        Pos2::new(rect.width() / 128.0, rect.height() / 128.0),
    );
    ui.painter().image(
        texture.id(),
        rect,
        uv,
        Color32::from_white_alpha(alpha.min(40)),
    );
}

/// 通用玻璃矩形：阴影 → 渐变填充 → 描边 → 顶部高光。
/// 供需要自绘面板的地方使用；普通卡片走 `ui_kit::card`。
pub fn paint_glass_rect(
    painter: &egui::Painter,
    rect: Rect,
    rounding: Rounding,
    level: GlassLevel,
) {
    let m = material(level);
    if m.shadow.a() > 0 {
        let shadow = egui::epaint::Shadow {
            offset: egui::vec2(0.0, 10.0),
            blur: 34.0,
            spread: 0.0,
            color: m.shadow,
        };
        painter.add(shadow.as_shape(rect, rounding));
    }
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), m.fill_top);
    mesh.colored_vertex(rect.right_top(), m.fill_top);
    mesh.colored_vertex(rect.left_bottom(), m.fill_bottom);
    mesh.colored_vertex(rect.right_bottom(), m.fill_bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(mesh));
    painter.rect_stroke(rect, rounding, Stroke::new(1.0_f32, m.stroke));
    painter.line_segment(
        [
            Pos2::new(rect.left() + rounding.nw.max(2.0), rect.top() + 1.0),
            Pos2::new(rect.right() - rounding.ne.max(2.0), rect.top() + 1.0),
        ],
        Stroke::new(1.0_f32, m.highlight),
    );
}

/// 给矩形画一圈柔和的边缘光（多层低透明描边，费用低）。
pub fn paint_rect_glow(
    painter: &egui::Painter,
    rect: Rect,
    rounding: Rounding,
    color: Color32,
    strength: u8,
) {
    for (i, alpha) in [
        (4.0, strength / 4),
        (3.0, strength / 3),
        (2.0, strength / 2),
        (1.0, strength),
    ] {
        painter.rect_stroke(
            rect.expand(i),
            rounding,
            Stroke::new(1.0_f32, with_alpha(color, alpha)),
        );
    }
}

/// 顶部内高光：玻璃边缘的一条细亮线。
pub fn paint_top_highlight(painter: &egui::Painter, rect: Rect, radius: f32) {
    let inset = radius.min(rect.width() * 0.5).max(2.0);
    if rect.width() > inset * 2.0 {
        painter.line_segment(
            [
                Pos2::new(rect.left() + inset, rect.top() + 1.0),
                Pos2::new(rect.right() - inset, rect.top() + 1.0),
            ],
            Stroke::new(1.0_f32, glass_highlight()),
        );
    }
}

/// 渐变分隔线：中间亮、两端隐入背景，用于顶栏 / 状态栏边缘。
pub fn paint_hud_divider(painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) {
    let segments = 18u32;
    for i in 0..segments {
        let t0 = i as f32 / segments as f32;
        let t1 = (i + 1) as f32 / segments as f32;
        let mid = (t0 + t1) * 0.5;
        let fade = (mid * std::f32::consts::PI).sin().powf(0.8);
        let alpha = (46.0 * fade) as u8;
        painter.line_segment(
            [
                egui::pos2(a.x + (b.x - a.x) * t0, a.y + (b.y - a.y) * t0),
                egui::pos2(a.x + (b.x - a.x) * t1, a.y + (b.y - a.y) * t1),
            ],
            Stroke::new(1.0_f32, with_alpha(color, alpha)),
        );
    }
}

/// 主品牌方块：强调色底 + 白色线条 + 外发光。
///
/// 与侧栏品牌标保持一致；浅色主题下不再使用突兀的近黑底块。
pub fn paint_brand_plate(painter: &egui::Painter, rect: Rect, radius: f32) {
    paint_rect_glow(painter, rect, Rounding::same(radius), glow(), 46);
    painter.rect_filled(rect, Rounding::same(radius), accent());
    painter.rect_stroke(
        rect,
        Rounding::same(radius),
        Stroke::new(1.0_f32, with_alpha(Color32::WHITE, 64)),
    );
    paint_top_highlight(painter, rect, radius);
}

/// 中央内容区的 HUD 角标，给出“驾驶舱画布”的边界感。
pub fn paint_hud_corners(painter: &egui::Painter, rect: Rect, color: Color32, len: f32) {
    let s = Stroke::new(1.0_f32, with_alpha(color, 44));
    for (corner, dx, dy) in [
        (rect.left_top(), 1.0, 1.0),
        (rect.right_top(), -1.0, 1.0),
        (rect.left_bottom(), 1.0, -1.0),
        (rect.right_bottom(), -1.0, -1.0),
    ] {
        painter.line_segment([corner, egui::pos2(corner.x + len * dx, corner.y)], s);
        painter.line_segment([corner, egui::pos2(corner.x, corner.y + len * dy)], s);
    }
}

pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Some((name, bytes)) = load_system_cjk() {
        fonts
            .font_data
            .insert(name.clone(), egui::FontData::from_owned(bytes));
        if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            f.insert(0, name.clone());
        }
        if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            f.push(name);
        }
    }
    // emoji 字体保留在末尾，图标（◱ ⚙ ✳ 等）即使缺字形也有兜底。
    ctx.set_fonts(fonts);
}

/// 找一个可用的系统中文字体，避免中文渲染成方框。
fn load_system_cjk() -> Option<(String, Vec<u8>)> {
    #[cfg(windows)]
    let candidates = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\Deng.ttf",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "C:\\Windows\\Fonts\\simsun.ttc",
    ];
    #[cfg(target_os = "macos")]
    let candidates = [
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Medium.ttc",
        "/Library/Fonts/Arial Unicode.ttf",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
    ];
    #[cfg(target_os = "android")]
    let candidates = [
        "/system/fonts/NotoSansCJK-Regular.ttc",
        "/system/fonts/NotoSansCJKsc-Regular.otf",
        "/system/fonts/NotoSansSC-Regular.otf",
        "/system/fonts/NotoSansSC-VF.ttf",
        "/system/fonts/NotoSansHans-Regular.otf",
        "/system/fonts/DroidSansFallback.ttf",
        "/system/fonts/DroidSansChinese.ttf",
        "/system/fonts/DroidSansFallbackFull.ttf",
    ];
    #[cfg(target_os = "ios")]
    let candidates = [
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Medium.ttc",
    ];
    #[cfg(all(
        unix,
        not(target_os = "macos"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    let candidates = [
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/arphic/uming.ttc",
    ];

    for (i, p) in candidates.iter().enumerate() {
        if let Ok(bytes) = std::fs::read(p) {
            return Some((format!("cjk-{i}"), bytes));
        }
    }
    None
}
