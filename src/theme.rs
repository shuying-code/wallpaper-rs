//! 全局视觉令牌：调色板、egui 样式、极光背景与系统中文字体加载。
//!
//! v3 视觉语言「Aurora Glass · 星雾玻璃」：
//! - 深色主题是「深空驾驶舱」：近黑蓝底 + 青蓝 / 紫罗兰环境光 + 半透明玻璃。
//! - 浅色主题是「月雾玻璃」：冷白底 + 淡青环境光 + 白色磨砂面板。
//! - 发光只服务状态、焦点与交互边缘；正文对比度优先于装饰。
//! - 所有既有取色函数保持签名与语义不变，页面代码无需改动即可继承新皮肤。

use eframe::egui;
use egui::{Color32, Pos2, Rect, Rounding, Stroke};
use std::sync::atomic::{AtomicBool, Ordering};

static DARK: AtomicBool = AtomicBool::new(false);

pub fn is_dark() -> bool {
    DARK.load(Ordering::Relaxed)
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

// ---- Palette ---------------------------------------------------------------

/// 窗口最底层：「深空」近黑蓝 / 「月雾」冷灰白。
pub fn bg() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x05, 0x07, 0x0D)
    } else {
        Color32::from_rgb(0xE9, 0xED, 0xF4)
    }
}

/// 内容区顶部渐变的浅端。
pub fn bg_top() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x0A, 0x0F, 0x1A)
    } else {
        Color32::from_rgb(0xF4, 0xF7, 0xFB)
    }
}

/// 标准卡片面（Glass 2）：半透明，让背后的环境光透出来。
pub fn card() -> Color32 {
    if is_dark() {
        rgba(20, 31, 50, 188)
    } else {
        rgba(255, 255, 255, 190)
    }
}

/// 顶栏 / 图标栏 / 底部导航面。
pub fn surface() -> Color32 {
    if is_dark() {
        rgba(7, 11, 19, 246)
    } else {
        rgba(248, 251, 255, 240)
    }
}

/// 1px 描边 / 分隔线。
pub fn border() -> Color32 {
    if is_dark() {
        rgba(255, 255, 255, 23)
    } else {
        rgba(17, 34, 64, 23)
    }
}

/// 控件描边 / 关闭态开关描边（比 `border()` 深一档）。
pub fn border2() -> Color32 {
    if is_dark() {
        rgba(126, 176, 255, 54)
    } else {
        rgba(17, 34, 64, 41)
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
        Color32::from_rgb(0x66, 0x75, 0x8A)
    } else {
        Color32::from_rgb(0x87, 0x95, 0xA8)
    }
}

/// 输入框底 / 分段控件底 / 悬停底（Glass 1）。
pub fn extreme() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x16, 0x1E, 0x2C)
    } else {
        Color32::from_rgb(0xE9, 0xEE, 0xF6)
    }
}

/// 主强调色（电子蓝）。用于可点击文字、选中态与主按钮。
pub fn accent() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x3D, 0x63, 0xF0)
    } else {
        Color32::from_rgb(0x00, 0x7F, 0x9E)
    }
}

/// 主强调色的浅底（选中态 / 轻色区块）。
pub fn accent_soft() -> Color32 {
    if is_dark() {
        rgba(84, 229, 255, 30)
    } else {
        rgba(0, 127, 158, 26)
    }
}

/// 主强调色的深端（渐变末端 / 暗色高亮文字）。
pub fn accent_deep() -> Color32 {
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
    if is_dark() {
        Color32::from_rgb(0x54, 0xE5, 0xFF)
    } else {
        Color32::from_rgb(0x0E, 0xA5, 0xE9)
    }
}

/// 紫罗兰环境光。
pub fn iris() -> Color32 {
    if is_dark() {
        Color32::from_rgb(0x8B, 0x7C, 0xFF)
    } else {
        Color32::from_rgb(0x7C, 0x6C, 0xE8)
    }
}

/// 玻璃顶部高光。
pub fn glass_highlight() -> Color32 {
    if is_dark() {
        rgba(255, 255, 255, 40)
    } else {
        rgba(255, 255, 255, 235)
    }
}

/// 玻璃描边（比通用 border 多一点冷色）。
pub fn glass_border() -> Color32 {
    if is_dark() {
        rgba(140, 196, 255, 46)
    } else {
        rgba(17, 34, 64, 26)
    }
}

/// 极轻的 HUD 网格线。
pub fn grid_line() -> Color32 {
    if is_dark() {
        rgba(120, 200, 255, 8)
    } else {
        rgba(10, 90, 150, 6)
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

/// 内容区背后的极光环境背景。
pub fn paint_bg_gradient(ui: &egui::Ui, rect: Rect) {
    let painter = ui.painter();
    paint_vertical_gradient(painter, rect, bg_top(), bg());

    if rect.width() < 2.0 || rect.height() < 2.0 {
        return;
    }

    // 三个大尺寸、低频的极光光斑：青蓝 / 紫罗兰 / 薄荷。
    let w = rect.width();
    let h = rect.height();
    let cyan_alpha = if is_dark() { 42 } else { 26 };
    let iris_alpha = if is_dark() { 38 } else { 22 };
    let teal_alpha = if is_dark() { 24 } else { 14 };

    paint_radial_glow(
        painter,
        Pos2::new(rect.left() + w * 0.16, rect.top() + h * 0.05),
        w.max(h) * 0.62,
        with_alpha(glow(), cyan_alpha),
    );
    paint_radial_glow(
        painter,
        Pos2::new(rect.left() + w * 0.94, rect.top() + h * 0.18),
        w.max(h) * 0.58,
        with_alpha(iris(), iris_alpha),
    );
    paint_radial_glow(
        painter,
        Pos2::new(rect.left() + w * 0.62, rect.bottom() + h * 0.10),
        w.max(h) * 0.62,
        with_alpha(mint(), teal_alpha),
    );

    paint_grid(painter, rect);
    if is_dark() {
        paint_stars(painter, rect);
    }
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
    let step = 64.0;
    let stroke = Stroke::new(1.0_f32, grid_line());
    let mut x = rect.left() + (rect.width() % step) * 0.5;
    while x < rect.right() {
        painter.line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], stroke);
        x += step;
    }
    let mut y = rect.top() + 22.0;
    while y < rect.bottom() {
        painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], stroke);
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
        let alpha = 14 + (i % 5) as u8 * 6;
        painter.circle_filled(Pos2::new(x, y), r, rgba(200, 235, 255, alpha));
    }
}

// ---- Glass helpers ---------------------------------------------------------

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

/// 主品牌方块：深色底 + 青蓝描边 + 外发光。
pub fn paint_brand_plate(painter: &egui::Painter, rect: Rect, radius: f32) {
    paint_rect_glow(painter, rect, Rounding::same(radius), glow(), 64);
    painter.rect_filled(
        rect,
        Rounding::same(radius),
        Color32::from_rgb(0x0E, 0x18, 0x2C),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(radius),
        Stroke::new(1.0_f32, with_alpha(glow(), 170)),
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
