//! v2 设计语言的共享控件库。
//!
//! egui 0.29 原生没有 switch / 分段组 / 环形指标 / 折线图（`Modal` 要到 0.31），
//! 这里用 `Painter` 自绘。所有控件只做「画 + 命中测试」，状态由调用方持有，
//! 因此可以在壁纸页、感知页、硬件页之间复用。

use crate::theme; // 引入模块 crate::theme
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align2, Color32, FontId, Id, Pos2, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2}; // 引入模块 egui::

/// 卡片圆角（v3 星雾玻璃 16px）。
pub const CARD_R: f32 = 16.0; // 定义常量 CARD_R
/// 卡片内 padding。
pub const CARD_PAD: Vec2 = Vec2::new(15.0, 14.0); // 定义常量 CARD_PAD
/// 控件圆角。
pub const CTL_R: f32 = 9.0; // 定义常量 CTL_R

/// 标准卡片：半透明玻璃 + 冷色描边 + 顶部高光 + 柔和投影。
pub fn card(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) { // 定义公开函数 card
    let m = theme::material(theme::GlassLevel::Card); // 绑定变量 m
    let inner = egui::Frame::none() // 绑定变量 inner
        .fill(m.fill_bottom) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, m.stroke)) // 调用方法 stroke
        .rounding(Rounding::same(m.rounding)) // 调用方法 rounding
        .shadow(egui::epaint::Shadow { // 调用方法 shadow
            offset: egui::vec2(0.0, 8.0), // 字段/参数 offset
            blur: 28.0, // 字段/参数 blur
            spread: 0.0, // 字段/参数 spread
            color: m.shadow, // 字段/参数 color
        }) // 结束代码块
        .inner_margin(egui::Margin::symmetric(CARD_PAD.x, CARD_PAD.y)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            let r = ui.max_rect(); // 绑定变量 r
            let mut mesh = egui::Mesh::default(); // 声明可变变量 mesh
            // 大面积叠色使用低亮度深色而不是高亮 glow：egui 的 sRGB 混合下，
            // 高亮色即使 alpha 很低也会被放大，整张卡会泛青（实测）。
            let (top_left, top_right) = if theme::is_dark() { // 解构绑定变量
                ( // 开始代码块
                    Color32::from_rgba_unmultiplied(18, 52, 76, 28), // 执行语句
                    Color32::from_rgba_unmultiplied(44, 36, 86, 24), // 执行语句
                ) // 结束代码块
            } else { // 否则分支
                ( // 开始代码块
                    Color32::from_rgba_unmultiplied(196, 224, 246, 20), // 执行语句
                    Color32::from_rgba_unmultiplied(218, 210, 245, 16), // 执行语句
                ) // 结束代码块
            }; // 结束代码块
            let transparent = Color32::from_rgba_unmultiplied(18, 52, 76, 0); // 绑定变量 transparent
            mesh.colored_vertex(r.left_top(), top_left); // 执行语句
            mesh.colored_vertex(r.right_top(), top_right); // 执行语句
            mesh.colored_vertex(r.left_bottom(), transparent); // 执行语句
            mesh.colored_vertex(r.right_bottom(), transparent); // 执行语句
            mesh.add_triangle(0, 1, 2); // 执行语句
            mesh.add_triangle(1, 3, 2); // 执行语句
            ui.painter().add(egui::Shape::mesh(mesh)); // 执行语句
            theme::paint_noise(ui, r, m.noise_alpha); // 字段/参数 theme
            add_contents(ui); // 调用 add_contents
        }); // 结束代码块
    let rect = inner.response.rect; // 绑定变量 rect
    let painter = ui.painter(); // 绑定变量 painter
    painter.line_segment( // 执行语句
        [ // 开始代码块
            egui::pos2(rect.left() + CARD_R + 2.0, rect.top() + 1.0), // 字段/参数 egui
            egui::pos2(rect.right() - CARD_R - 2.0, rect.top() + 1.0), // 字段/参数 egui
        ], // 结束代码块
        Stroke::new(1.0_f32, m.highlight), // 执行语句
    ); // 执行语句
    if theme::is_dark() && !theme::is_classic() { // 条件判断
        painter.rect_stroke( // 执行语句
            rect.shrink(0.5), // 执行语句
            Rounding::same(m.rounding), // 执行语句
            Stroke::new(1.0_f32, with_alpha(theme::glow(), 16)), // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 无阴影的浅色区块（用于卡片内部的分组）。
pub fn soft_block(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) { // 定义公开函数 soft_block
    let m = theme::material(theme::GlassLevel::Soft); // 绑定变量 m
    egui::Frame::none() // 字段/参数 egui
        .fill(m.fill_bottom) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, m.stroke)) // 调用方法 stroke
        .rounding(Rounding::same(m.rounding)) // 调用方法 rounding
        .shadow(egui::epaint::Shadow { // 调用方法 shadow
            offset: egui::vec2(0.0, 2.0), // 字段/参数 offset
            blur: 10.0, // 字段/参数 blur
            spread: 0.0, // 字段/参数 spread
            color: m.shadow, // 字段/参数 color
        }) // 结束代码块
        .inner_margin(egui::Margin::symmetric(12.0, 10.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            theme::paint_noise(ui, ui.max_rect(), m.noise_alpha); // 字段/参数 theme
            add_contents(ui); // 调用 add_contents
        }); // 结束代码块
} // 结束代码块

/// 卡片标题：3px 强调色竖条 + 12px 加粗。
pub fn card_title(ui: &mut Ui, text: &str) { // 定义公开函数 card_title
    ui.horizontal(|ui| { // 执行语句
        let (bar, _) = ui.allocate_exact_size(Vec2::new(3.0, 14.0), Sense::hover()); // 解构绑定变量
        ui.painter().rect_filled( // 执行语句
            bar.expand2(Vec2::new(2.0, 0.0)), // 执行语句
            Rounding::same(2.5), // 执行语句
            with_alpha(theme::glow(), 40), // 调用 with_alpha
        ); // 执行语句
        ui.painter() // 执行语句
            .rect_filled(bar, Rounding::same(1.5), theme::accent()); // 调用方法 rect_filled
        ui.add_space(5.0); // 执行语句
        ui.label( // 执行语句
            egui::RichText::new(text) // 字段/参数 egui
                .size(13.0) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::text()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

/// 页面标题（顶栏用）：18px 标题 + 说明。
pub fn page_title(ui: &mut Ui, title: &str, subtitle: &str) { // 定义公开函数 page_title
    ui.vertical(|ui| { // 执行语句
        let (bar, _) = ui.allocate_exact_size(Vec2::new(22.0, 2.0), Sense::hover()); // 解构绑定变量
        ui.painter() // 执行语句
            .rect_filled(bar, Rounding::same(1.0), theme::glow()); // 调用方法 rect_filled
        ui.painter().rect_filled( // 执行语句
            bar.expand2(Vec2::new(1.0, 1.0)), // 执行语句
            Rounding::same(1.5), // 执行语句
            with_alpha(theme::glow(), 26), // 调用 with_alpha
        ); // 执行语句
        ui.add_space(5.0); // 执行语句
        ui.label( // 执行语句
            egui::RichText::new(title) // 字段/参数 egui
                .size(20.0) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::text()), // 调用方法 color
        ); // 执行语句
        if !subtitle.is_empty() { // 条件判断
            ui.add_space(1.0); // 执行语句
            ui.label( // 执行语句
                egui::RichText::new(subtitle) // 字段/参数 egui
                    .size(11.5) // 调用方法 size
                    .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

/// 等宽数字（倒计时 / 置信度 / 温度），避免每帧刷新抖动。
pub fn mono(ui: &mut Ui, text: &str, size: f32, color: Color32) -> Response { // 定义公开函数 mono
    ui.label( // 执行语句
        egui::RichText::new(text) // 字段/参数 egui
            .font(FontId::monospace(size)) // 调用方法 font
            .color(color), // 调用方法 color
    ) // 结束代码块
} // 结束代码块

/// 小圆角标签。
pub fn badge(ui: &mut Ui, text: &str, fill: Color32, color: Color32) -> Response { // 定义公开函数 badge
    egui::Frame::none() // 字段/参数 egui
        .fill(fill) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, with_alpha(color, 56))) // 调用方法 stroke
        .rounding(Rounding::same(6.0)) // 调用方法 rounding
        .inner_margin(egui::Margin::symmetric(7.0, 2.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.label(egui::RichText::new(text).size(10.5).strong().color(color)); // 执行语句
        }) // 结束代码块
        .response // 调用方法 response
} // 结束代码块

/// 状态胶囊（带一个实心圆点，用于「保护中 / 已锁定」）。
pub fn status_pill(ui: &mut Ui, text: &str, color: Color32) -> Response { // 定义公开函数 status_pill
    let fill = with_alpha(color, 26); // 绑定变量 fill
    egui::Frame::none() // 字段/参数 egui
        .fill(fill) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, with_alpha(color, 70))) // 调用方法 stroke
        .rounding(Rounding::same(20.0)) // 调用方法 rounding
        .inner_margin(egui::Margin::symmetric(10.0, 4.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 5.0; // 赋值 ui.spacing_mut().item...
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover()); // 解构绑定变量
                ui.painter() // 执行语句
                    .circle_filled(dot.center(), 6.5, with_alpha(color, 34)); // 调用方法 circle_filled
                ui.painter().circle_filled(dot.center(), 3.0, color); // 执行语句
                ui.label(egui::RichText::new(text).size(11.0).strong().color(color)); // 执行语句
            }); // 结束代码块
        }) // 结束代码块
        .response // 调用方法 response
} // 结束代码块

/// 34×19 胶囊开关。返回是否被点击。
pub fn switch(ui: &mut Ui, on: &mut bool) -> Response { // 定义公开函数 switch
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(34.0, 19.0), Sense::click()); // 解构绑定变量
    let enabled = ui.is_enabled(); // 绑定变量 enabled
    paint_switch(ui, rect, resp.id, *on, enabled); // 调用 paint_switch
    if resp.hovered() && enabled { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    if resp.clicked() && enabled { // 条件判断
        *on = !*on; // 赋值 *on
        resp.mark_changed(); // 执行语句
    } // 结束代码块
    resp // 执行语句
} // 结束代码块

/// 在固定矩形里画开关并接管点击，不推进父 `Ui` 的布局游标。
///
/// 自绘列表行需要把开关嵌进行内；若这里再开子 `Ui`，父行的布局游标会被
/// 子控件高度覆盖，导致后续行重叠、副标题被裁掉（实测）。
pub fn switch_at(ui: &mut Ui, rect: Rect, id: Id, on: &mut bool, enabled: bool) -> Response { // 定义公开函数 switch_at
    let mut resp = ui.interact(rect, id, Sense::click()); // 声明可变变量 resp
    paint_switch(ui, rect, resp.id, *on, enabled); // 调用 paint_switch
    if resp.hovered() && enabled { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    if resp.clicked() && enabled { // 条件判断
        *on = !*on; // 赋值 *on
        resp.mark_changed(); // 执行语句
    } // 结束代码块
    resp // 执行语句
} // 结束代码块

fn paint_switch(ui: &Ui, rect: Rect, anim_id: Id, on: bool, enabled: bool) { // 定义函数 paint_switch
    let t = if theme::reduce_motion() { // 绑定变量 t
        if on { // 条件判断
            1.0 // 执行语句
        } else { // 否则分支
            0.0 // 执行语句
        } // 结束代码块
    } else { // 否则分支
        ui.ctx().animate_bool(anim_id, on) // 执行语句
    }; // 结束代码块
    let track = if enabled { // 绑定变量 track
        lerp_color(theme::switch_off(), theme::accent(), t) // 调用 lerp_color
    } else { // 否则分支
        theme::extreme() // 字段/参数 theme
    }; // 结束代码块
    ui.painter().rect_filled(rect, Rounding::same(9.5), track); // 执行语句
    let cx = rect.left() + 9.5 + (rect.width() - 19.0) * t; // 绑定变量 cx
    if enabled && t > 0.05 { // 条件判断
        ui.painter().circle_filled( // 执行语句
            Pos2::new(cx, rect.center().y), // 执行语句
            10.0, // 执行语句
            with_alpha(theme::glow(), (24.0 * t) as u8), // 调用 with_alpha
        ); // 执行语句
    } // 结束代码块
    // 浅色轨道的白色滑块需要一层极轻的阴影，否则关闭态几乎看不见。
    ui.painter().circle_filled( // 执行语句
        Pos2::new(cx, rect.center().y + 0.6), // 执行语句
        8.1, // 执行语句
        with_alpha(Color32::BLACK, if theme::is_dark() { 78 } else { 24 }), // 调用 with_alpha
    ); // 执行语句
    ui.painter().circle_filled( // 执行语句
        Pos2::new(cx, rect.center().y), // 执行语句
        7.5, // 执行语句
        if enabled { // 条件判断
            Color32::WHITE // 执行语句
        } else { // 否则分支
            theme::faint() // 字段/参数 theme
        }, // 结束代码块
    ); // 执行语句
} // 结束代码块

/// 分段组：返回被点中的下标（未点击返回 `None`）。
pub fn segmented(ui: &mut Ui, options: &[&str], selected: usize) -> Option<usize> { // 定义公开函数 segmented
    let mut clicked = None; // 声明可变变量 clicked
    egui::Frame::none() // 字段/参数 egui
        .fill(theme::extreme()) // 调用方法 fill
        .rounding(Rounding::same(8.0)) // 调用方法 rounding
        .inner_margin(egui::Margin::symmetric(2.0, 2.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 2.0; // 赋值 ui.spacing_mut().item...
                for (i, text) in options.iter().enumerate() { // 遍历循环
                    let galley = ui.painter().layout_no_wrap( // 绑定变量 galley
                        (*text).to_string(), // 执行语句
                        FontId::proportional(11.5), // 执行语句
                        theme::text(), // 字段/参数 theme
                    ); // 执行语句
                    let w = (galley.size().x + 20.0).max(38.0); // 绑定变量 w
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click()); // 解构绑定变量
                    if i == selected { // 条件判断
                        ui.painter() // 执行语句
                            .rect_filled(r, Rounding::same(7.0), theme::accent_soft()); // 调用方法 rect_filled
                        ui.painter().rect_stroke( // 执行语句
                            r, // 传入或列举 r
                            Rounding::same(7.0), // 执行语句
                            Stroke::new(1.0_f32, with_alpha(theme::accent(), 90)), // 执行语句
                        ); // 执行语句
                    } else if resp.hovered() { // 否则若满足条件
                        ui.painter().rect_filled( // 执行语句
                            r, // 传入或列举 r
                            Rounding::same(6.5), // 执行语句
                            with_alpha(theme::card(), 120), // 调用 with_alpha
                        ); // 执行语句
                    } // 结束代码块
                    let color = if i == selected { // 绑定变量 color
                        theme::accent() // 字段/参数 theme
                    } else { // 否则分支
                        theme::subtext() // 字段/参数 theme
                    }; // 结束代码块
                    ui.painter().text( // 执行语句
                        r.center(), // 执行语句
                        Align2::CENTER_CENTER, // 执行语句
                        *text, // 执行语句
                        FontId::proportional(11.5), // 执行语句
                        color, // 传入或列举 color
                    ); // 执行语句
                    if resp.clicked() { // 条件判断
                        clicked = Some(i); // 赋值 clicked
                    } // 结束代码块
                    if resp.hovered() { // 条件判断
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    clicked // 执行语句
} // 结束代码块

/// 大数字指标（23px）+ 标题（9.5px）+ 可选后缀。
pub fn metric(ui: &mut Ui, label: &str, value: &str, unit: &str, color: Color32) { // 定义公开函数 metric
    ui.vertical(|ui| { // 执行语句
        ui.label(egui::RichText::new(label).size(9.8).color(theme::faint())); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 3.0; // 赋值 ui.spacing_mut().item...
            ui.label( // 执行语句
                egui::RichText::new(value) // 字段/参数 egui
                    .font(FontId::monospace(22.0)) // 调用方法 font
                    .color(color), // 调用方法 color
            ); // 执行语句
            if !unit.is_empty() { // 条件判断
                ui.label(egui::RichText::new(unit).size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

/// 横向细进度条。
pub fn bar(ui: &mut Ui, frac: f32, color: Color32, height: f32) { // 定义公开函数 bar
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover()); // 解构绑定变量
    ui.painter() // 执行语句
        .rect_filled(rect, Rounding::same(height / 2.0), theme::extreme()); // 调用方法 rect_filled
    let w = rect.width() * frac.clamp(0.0, 1.0); // 绑定变量 w
    if w > 1.0 { // 条件判断
        ui.painter().rect_filled( // 执行语句
            Rect::from_min_size(rect.min, Vec2::new(w, height)), // 执行语句
            Rounding::same(height / 2.0), // 执行语句
            color, // 传入或列举 color
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 分段刻度条（阈值滑杆的视觉：一格 1 分，过线部分实心）。
pub fn tick_bar(ui: &mut Ui, frac: f32, color: Color32) { // 定义公开函数 tick_bar
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 10.0), Sense::hover()); // 解构绑定变量
    let n = 34usize; // 绑定变量 n
    let gap = 2.0; // 绑定变量 gap
    let cell = (rect.width() - gap * (n as f32 - 1.0)) / n as f32; // 绑定变量 cell
    let limit = (frac.clamp(0.0, 1.0) * n as f32).round() as usize; // 绑定变量 limit
    for i in 0..n { // 遍历循环
        let x = rect.left() + i as f32 * (cell + gap); // 绑定变量 x
        let r = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(cell, rect.height())); // 绑定变量 r
        let c = if i < limit { color } else { theme::border() }; // 绑定变量 c
        ui.painter().rect_filled(r, Rounding::same(1.5), c); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 环形指标。`center_text` 画在圆心。
pub fn ring(ui: &mut Ui, size: f32, frac: f32, color: Color32, center_text: &str) { // 定义公开函数 ring
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover()); // 解构绑定变量
    let center = rect.center(); // 绑定变量 center
    let radius = size * 0.42; // 绑定变量 radius
    let p = ui.painter(); // 绑定变量 p
    p.circle_stroke(center, radius, Stroke::new(9.0_f32, theme::extreme())); // 执行语句
    let steps = 128; // 绑定变量 steps
    let total = (frac.clamp(0.0, 1.0) * steps as f32) as usize; // 绑定变量 total
    for i in 0..total { // 遍历循环
        let a0 = -std::f32::consts::FRAC_PI_2 + (i as f32 / steps as f32) * std::f32::consts::TAU; // 绑定变量 a0
        let a1 = // 绑定变量 a1
            -std::f32::consts::FRAC_PI_2 + ((i + 1) as f32 / steps as f32) * std::f32::consts::TAU; // 执行语句
        p.line_segment( // 执行语句
            [ // 开始代码块
                Pos2::new(center.x + radius * a0.cos(), center.y + radius * a0.sin()), // 执行语句
                Pos2::new(center.x + radius * a1.cos(), center.y + radius * a1.sin()), // 执行语句
            ], // 结束代码块
            Stroke::new(9.0_f32, color), // 执行语句
        ); // 执行语句
    } // 结束代码块
    if !center_text.is_empty() { // 条件判断
        p.text( // 执行语句
            center, // 传入或列举 center
            Align2::CENTER_CENTER, // 执行语句
            center_text, // 传入或列举 center_text
            FontId::proportional(size * 0.22), // 执行语句
            theme::text(), // 字段/参数 theme
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 面积折线（26px 高）。`values` 为空时画一条基线。
pub fn sparkline(ui: &mut Ui, values: &[f32], color: Color32) { // 定义公开函数 sparkline
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover()); // 解构绑定变量
    let p = ui.painter(); // 绑定变量 p
    if values.len() < 2 { // 条件判断
        p.line_segment( // 执行语句
            [rect.left_center(), rect.right_center()], // 执行语句
            Stroke::new(1.0_f32, theme::border()), // 执行语句
        ); // 执行语句
        return; // 返回结果
    } // 结束代码块
    let min = values.iter().cloned().fold(f32::INFINITY, f32::min); // 绑定变量 min
    let max = values.iter().cloned().fold(f32::NEG_INFINITY, f32::max); // 绑定变量 max
    let span = (max - min).max(1e-3); // 绑定变量 span
    let pts: Vec<Pos2> = values // 绑定变量 pts
        .iter() // 调用方法 iter
        .enumerate() // 调用方法 enumerate
        .map(|(i, v)| { // 映射转换值
            Pos2::new( // 执行语句
                rect.left() + rect.width() * i as f32 / (values.len() - 1) as f32, // 执行语句
                rect.bottom() - (v - min) / span * (rect.height() - 3.0) - 1.5, // 执行语句
            ) // 结束代码块
        }) // 结束代码块
        .collect(); // 收集为集合
    let mut area = pts.clone(); // 声明可变变量 area
    area.push(Pos2::new(rect.right(), rect.bottom())); // 执行语句
    area.push(Pos2::new(rect.left(), rect.bottom())); // 执行语句
    p.add(egui::Shape::convex_polygon( // 执行语句
        area, // 传入或列举 area
        with_alpha(color, 26), // 调用 with_alpha
        Stroke::NONE, // 执行语句
    )); // 执行语句
    p.add(egui::Shape::line(pts, Stroke::new(1.6_f32, color))); // 执行语句
} // 结束代码块

/// 折线图骨架：网格 + 轴标签 + 单序列。`y_max` 为 0 时按数据自适应。
pub fn line_chart(ui: &mut Ui, height: f32, values: &[f32], y_max: f32, color: Color32) { // 定义公开函数 line_chart
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover()); // 解构绑定变量
    let p = ui.painter(); // 绑定变量 p
    for i in 0..=3 { // 遍历循环
        let y = rect.top() + rect.height() * i as f32 / 3.0; // 绑定变量 y
        p.line_segment( // 执行语句
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], // 执行语句
            Stroke::new(1.0_f32, theme::border()), // 执行语句
        ); // 执行语句
    } // 结束代码块
    if values.len() < 2 { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let max = if y_max > 0.0 { // 绑定变量 max
        y_max // 执行语句
    } else { // 否则分支
        values.iter().cloned().fold(0.0_f32, f32::max).max(1.0) // 执行语句
    }; // 结束代码块
    let pts: Vec<Pos2> = values // 绑定变量 pts
        .iter() // 调用方法 iter
        .enumerate() // 调用方法 enumerate
        .map(|(i, v)| { // 映射转换值
            Pos2::new( // 执行语句
                rect.left() + rect.width() * i as f32 / (values.len() - 1) as f32, // 执行语句
                rect.bottom() - (v / max).clamp(0.0, 1.0) * (rect.height() - 4.0) - 2.0, // 执行语句
            ) // 结束代码块
        }) // 结束代码块
        .collect(); // 收集为集合
    p.add(egui::Shape::line(pts, Stroke::new(1.7_f32, color))); // 执行语句
} // 结束代码块

/// 摄像头画面：真实帧 + 四角取景框 + 可选检测框。
pub struct CamOverlay { // 定义结构体 CamOverlay
    /// 当前动作 / 步骤标题。
    pub title: String, // 字段/参数 title
    /// 具体指导，例如「请把头转向画面左侧」。
    pub detail: String, // 字段/参数 detail
    /// 已完成 / 总步骤数。
    pub progress: Option<(usize, usize)>, // 字段/参数 progress
} // 结束代码块

pub struct CamFrame { // 定义结构体 CamFrame
    pub label: String, // 字段/参数 label
    pub present: bool, // 字段/参数 present
    /// 当前画面中确实命中本地人脸库；仅在场检测或陌生人时为 `false`。
    pub authorized: bool, // 字段/参数 authorized
    pub masked: bool, // 字段/参数 masked
    /// 采集后端是否真的在出帧。为 `false` 时不画检测框 / 不报「已识别」，
    /// 因为那会让人以为人脸识别已经在跑。
    pub live: bool, // 字段/参数 live
    pub texture: Option<egui::TextureHandle>, // 字段/参数 texture
    /// 相对画面的归一化框 `(x1, y1, x2, y2)`。
    pub bbox: Option<(f32, f32, f32, f32)>, // 字段/参数 bbox
    pub face_count: usize, // 字段/参数 face_count
    /// 录入等场景下覆盖在画面中的大号动作提示。
    pub overlay: Option<CamOverlay>, // 字段/参数 overlay
} // 结束代码块

/// 画一帧摄像头画面和叠加信息，返回实际占用的矩形。
///
/// 录入弹层需要把动作提示直接叠在画面顶部，因此调用方需要知道画面矩形，
/// 不能只拿 `()` 再靠布局游标猜位置。
pub fn camera_frame(ui: &mut Ui, height: f32, frame: &CamFrame) -> Rect { // 定义公开函数 camera_frame
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover()); // 解构绑定变量
    // 暗场渐变底
    let mut mesh = egui::Mesh::default(); // 声明可变变量 mesh
    mesh.colored_vertex(rect.left_top(), theme::video1()); // 执行语句
    mesh.colored_vertex(rect.right_top(), theme::video1()); // 执行语句
    mesh.colored_vertex(rect.left_bottom(), theme::video2()); // 执行语句
    mesh.colored_vertex(rect.right_bottom(), theme::video2()); // 执行语句
    mesh.add_triangle(0, 1, 2); // 执行语句
    mesh.add_triangle(1, 3, 2); // 执行语句
    ui.painter().add(egui::Shape::mesh(mesh)); // 执行语句

    let p = ui.painter(); // 绑定变量 p
    let image_rect = if let Some(tex) = frame.texture.as_ref() { // 绑定变量 image_rect
        let tex_size = tex.size_vec2(); // 绑定变量 tex_size
        let scale = (rect.width() / tex_size.x.max(1.0)).min(rect.height() / tex_size.y.max(1.0)); // 绑定变量 scale
        let size = tex_size * scale; // 绑定变量 size
        let image_rect = Rect::from_center_size(rect.center(), size); // 绑定变量 image_rect
        p.image( // 执行语句
            tex.id(), // 执行语句
            image_rect, // 传入或列举 image_rect
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), // 执行语句
            Color32::WHITE, // 执行语句
        ); // 执行语句
        image_rect // 执行语句
    } else { // 否则分支
        // 人形剪影：告诉用户「这里会是画面」。没有画面时调暗。
        let ghost = if frame.live { 26 } else { 12 }; // 绑定变量 ghost
        let ghost_body = if frame.live { 18 } else { 8 }; // 绑定变量 ghost_body
        let head = Pos2::new(rect.center().x, rect.center().y - height * 0.1); // 绑定变量 head
        p.circle_filled(head, height * 0.13, with_alpha(Color32::WHITE, ghost)); // 执行语句
        p.add(egui::Shape::convex_polygon( // 执行语句
            vec![ // 执行语句
                Pos2::new(head.x - height * 0.17, rect.center().y + height * 0.05), // 执行语句
                Pos2::new(head.x + height * 0.17, rect.center().y + height * 0.05), // 执行语句
                Pos2::new(head.x + height * 0.22, rect.bottom() - height * 0.1), // 执行语句
                Pos2::new(head.x - height * 0.22, rect.bottom() - height * 0.1), // 执行语句
            ], // 结束代码块
            with_alpha(Color32::WHITE, ghost_body), // 调用 with_alpha
            Stroke::NONE, // 执行语句
        )); // 执行语句
        rect // 执行语句
    }; // 结束代码块

    let accent = if !frame.live { // 绑定变量 accent
        with_alpha(Color32::WHITE, 90) // 调用 with_alpha
    } else if frame.present { // 否则若满足条件
        theme::mint() // 字段/参数 theme
    } else { // 否则分支
        theme::border2() // 字段/参数 theme
    }; // 结束代码块
    let det = if let Some((x1, y1, x2, y2)) = frame.bbox { // 绑定变量 det
        Rect::from_min_max( // 执行语句
            Pos2::new( // 执行语句
                image_rect.left() + x1.clamp(0.0, 1.0) * image_rect.width(), // 执行语句
                image_rect.top() + y1.clamp(0.0, 1.0) * image_rect.height(), // 执行语句
            ), // 结束代码块
            Pos2::new( // 执行语句
                image_rect.left() + x2.clamp(0.0, 1.0) * image_rect.width(), // 执行语句
                image_rect.top() + y2.clamp(0.0, 1.0) * image_rect.height(), // 执行语句
            ), // 结束代码块
        ) // 结束代码块
    } else { // 否则分支
        Rect::from_center_size( // 执行语句
            Pos2::new(rect.center().x, rect.center().y + height * 0.02), // 执行语句
            Vec2::new(rect.width() * 0.30, height * 0.62), // 执行语句
        ) // 结束代码块
    }; // 结束代码块
    if frame.live { // 条件判断
        p.rect_stroke(det, Rounding::same(4.0), Stroke::new(1.4_f32, accent)); // 执行语句
    } // 结束代码块
    // 四角取景框
    let corner = 12.0; // 绑定变量 corner
    for (c, dx, dy) in [ // 遍历循环
        (rect.left_top(), 1.0, 1.0), // 执行语句
        (rect.right_top(), -1.0, 1.0), // 执行语句
        (rect.left_bottom(), 1.0, -1.0), // 执行语句
        (rect.right_bottom(), -1.0, -1.0), // 执行语句
    ] { // 执行语句
        let c = c + Vec2::new(dx * 8.0, dy * 8.0); // 绑定变量 c
        p.line_segment( // 执行语句
            [c, c + Vec2::new(dx * corner, 0.0)], // 执行语句
            Stroke::new(1.6_f32, with_alpha(Color32::WHITE, 110)), // 执行语句
        ); // 执行语句
        p.line_segment( // 执行语句
            [c, c + Vec2::new(0.0, dy * corner)], // 执行语句
            Stroke::new(1.6_f32, with_alpha(Color32::WHITE, 110)), // 执行语句
        ); // 执行语句
    } // 结束代码块
    // HUD（中文说明）
    p.text( // 执行语句
        Pos2::new(rect.left() + 12.0, rect.top() + 12.0), // 执行语句
        Align2::LEFT_TOP, // 执行语句
        &frame.label, // 执行语句
        FontId::monospace(9.0), // 执行语句
        with_alpha(Color32::WHITE, 210), // 调用 with_alpha
    ); // 执行语句
    let state = if !frame.live { // 绑定变量 state
        "等待摄像头" // 执行语句
    } else if frame.authorized { // 否则若满足条件
        "已识别授权人脸" // 执行语句
    } else if frame.face_count > 0 { // 否则若满足条件
        "检测到人脸" // 执行语句
    } else { // 否则分支
        "无检测" // 执行语句
    }; // 结束代码块
    p.text( // 执行语句
        Pos2::new(rect.right() - 12.0, rect.top() + 12.0), // 执行语句
        Align2::RIGHT_TOP, // 执行语句
        format!("● {state}"), // 格式化字符串
        FontId::proportional(9.5), // 执行语句
        accent, // 传入或列举 accent
    ); // 执行语句
    if frame.masked && frame.live { // 条件判断
        let mask = if frame.bbox.is_some() { // 绑定变量 mask
            det // 执行语句
        } else { // 否则分支
            Rect::from_center_size( // 执行语句
                det.center(), // 执行语句
                Vec2::new(det.width() * 0.72, det.height() * 0.55), // 执行语句
            ) // 结束代码块
        }; // 结束代码块
        p.rect_filled(mask, Rounding::same(3.0), with_alpha(theme::video2(), 210)); // 执行语句
        p.text( // 执行语句
            mask.center(), // 执行语句
            Align2::CENTER_CENTER, // 执行语句
            "隐私打码", // 执行语句
            FontId::proportional(10.0), // 执行语句
            with_alpha(Color32::WHITE, 160), // 调用 with_alpha
        ); // 执行语句
    } // 结束代码块
    if let Some(overlay) = frame.overlay.as_ref() { // 模式匹配条件分支
        let margin = 12.0; // 绑定变量 margin
        let panel = Rect::from_min_max( // 绑定变量 panel
            Pos2::new(rect.left() + margin, rect.bottom() - 90.0), // 执行语句
            Pos2::new(rect.right() - margin, rect.bottom() - 24.0), // 执行语句
        ); // 执行语句
        p.rect_filled(panel, Rounding::same(5.0), with_alpha(theme::video1(), 224)); // 执行语句
        p.rect_stroke( // 执行语句
            panel, // 传入或列举 panel
            Rounding::same(5.0), // 执行语句
            Stroke::new(1.0_f32, with_alpha(theme::accent(), 180)), // 执行语句
        ); // 执行语句
        p.text( // 执行语句
            Pos2::new(panel.left() + 10.0, panel.top() + 8.0), // 执行语句
            Align2::LEFT_TOP, // 执行语句
            &overlay.title, // 执行语句
            FontId::proportional(14.0), // 执行语句
            theme::accent(), // 字段/参数 theme
        ); // 执行语句
        let detail = if overlay.detail.chars().count() > 30 { // 绑定变量 detail
            overlay.detail.chars().take(30).collect::<String>() + "…" // 执行语句
        } else { // 否则分支
            overlay.detail.clone() // 执行语句
        }; // 结束代码块
        p.text( // 执行语句
            Pos2::new(panel.left() + 10.0, panel.top() + 31.0), // 执行语句
            Align2::LEFT_TOP, // 执行语句
            detail, // 传入或列举 detail
            FontId::proportional(10.5), // 执行语句
            with_alpha(Color32::WHITE, 225), // 调用 with_alpha
        ); // 执行语句
        if let Some((done, total)) = overlay.progress { // 模式匹配条件分支
            let total = total.max(1); // 绑定变量 total
            let frac = (done as f32 / total as f32).clamp(0.0, 1.0); // 绑定变量 frac
            let bar = Rect::from_min_max( // 绑定变量 bar
                Pos2::new(panel.left() + 10.0, panel.bottom() - 11.0), // 执行语句
                Pos2::new(panel.right() - 10.0, panel.bottom() - 7.0), // 执行语句
            ); // 执行语句
            p.rect_filled(bar, Rounding::same(2.0), with_alpha(Color32::WHITE, 35)); // 执行语句
            p.rect_filled( // 执行语句
                Rect::from_min_size(bar.min, Vec2::new(bar.width() * frac, bar.height())), // 执行语句
                Rounding::same(2.0), // 执行语句
                theme::accent(), // 字段/参数 theme
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块
    p.text( // 执行语句
        Pos2::new(rect.left() + 12.0, rect.bottom() - 10.0), // 执行语句
        Align2::LEFT_BOTTOM, // 执行语句
        if frame.live { // 条件判断
            "本地推理 · 画面不上传" // 执行语句
        } else { // 否则分支
            "等待摄像头" // 执行语句
        }, // 结束代码块
        FontId::proportional(9.0), // 执行语句
        with_alpha(Color32::WHITE, 120), // 调用 with_alpha
    ); // 执行语句
    rect // 执行语句
} // 结束代码块

/// 说明 / 降级卡：图标 + 标题 + 正文 + 可选按钮。用于「摄像头不可用」等诚实提示。
pub fn notice_card( // 定义公开函数 notice_card
    ui: &mut Ui, // 字段/参数 ui
    tone: Color32, // 字段/参数 tone
    title: &str, // 字段/参数 title
    body: &str, // 字段/参数 body
    action: Option<&str>, // 字段/参数 action
) -> bool { // 执行语句
    let mut clicked = false; // 声明可变变量 clicked
    egui::Frame::none() // 字段/参数 egui
        .fill(with_alpha(tone, 12)) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, with_alpha(tone, 54))) // 调用方法 stroke
        .rounding(Rounding::same(CTL_R)) // 调用方法 rounding
        .inner_margin(egui::Margin::symmetric(12.0, 10.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.horizontal(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 8.0; // 赋值 ui.spacing_mut().item...
                let (sq, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover()); // 解构绑定变量
                ui.painter() // 执行语句
                    .rect_stroke(sq, Rounding::same(4.0), Stroke::new(1.4_f32, tone)); // 调用方法 rect_stroke
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(0.0), Sense::hover()); // 解构绑定变量
                ui.painter().circle_filled( // 执行语句
                    dot.center() + Vec2::new(-8.0, 8.0), // 执行语句
                    0.0, // 执行语句
                    Color32::TRANSPARENT, // 执行语句
                ); // 执行语句
                ui.vertical(|ui| { // 执行语句
                    ui.label(egui::RichText::new(title).size(11.5).strong().color(tone)); // 执行语句
                    ui.label(egui::RichText::new(body).size(10.0).color(theme::subtext())); // 执行语句
                }); // 结束代码块
                if let Some(a) = action { // 模式匹配条件分支
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                        if small_button(ui, a).clicked() { // 条件判断
                            clicked = true; // 赋值 clicked
                        } // 结束代码块
                    }); // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    clicked // 执行语句
} // 结束代码块

/// 小号次级按钮。
pub fn small_button(ui: &mut Ui, text: &str) -> Response { // 定义公开函数 small_button
    ui.add( // 执行语句
        egui::Button::new(egui::RichText::new(text).size(10.5).color(theme::text())) // 字段/参数 egui
            .fill(theme::extreme()) // 调用方法 fill
            .stroke(Stroke::new(1.0_f32, theme::border())) // 调用方法 stroke
            .rounding(Rounding::same(7.0)) // 调用方法 rounding
            .min_size(Vec2::new(0.0, 24.0)), // 调用方法 min_size
    ) // 结束代码块
} // 结束代码块

/// 深色头图上的半透明小按钮。
pub fn hero_button(ui: &mut Ui, text: &str) -> Response { // 定义公开函数 hero_button
    ui.add( // 执行语句
        egui::Button::new( // 字段/参数 egui
            egui::RichText::new(text) // 字段/参数 egui
                .size(10.5) // 调用方法 size
                .color(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 230)), // 调用方法 color
        ) // 结束代码块
        .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20)) // 调用方法 fill
        .stroke(Stroke::new( // 调用方法 stroke
            1.0_f32, // 执行语句
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 64), // 字段/参数 egui
        )) // 执行语句
        .rounding(Rounding::same(7.0)) // 调用方法 rounding
        .min_size(Vec2::new(0.0, 24.0)), // 调用方法 min_size
    ) // 结束代码块
} // 结束代码块

/// 主按钮（电子蓝 / 危险红，带边缘光）。
pub fn primary_button(ui: &mut Ui, text: &str, danger: bool) -> Response { // 定义公开函数 primary_button
    let fill = if danger { // 绑定变量 fill
        theme::danger() // 字段/参数 theme
    } else { // 否则分支
        theme::accent() // 字段/参数 theme
    }; // 结束代码块
    let resp = ui.add( // 绑定变量 resp
        egui::Button::new( // 字段/参数 egui
            egui::RichText::new(text) // 字段/参数 egui
                .size(12.0) // 调用方法 size
                .strong() // 调用方法 strong
                .color(Color32::WHITE), // 调用方法 color
        ) // 结束代码块
        .fill(fill) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, with_alpha(Color32::WHITE, 42))) // 调用方法 stroke
        .rounding(Rounding::same(CTL_R)) // 调用方法 rounding
        .min_size(Vec2::new(0.0, 30.0)), // 调用方法 min_size
    ); // 执行语句
    let rect = resp.rect; // 绑定变量 rect
    let painter = ui.painter(); // 绑定变量 painter
    theme::paint_rect_glow( // 字段/参数 theme
        painter, // 传入或列举 painter
        rect, // 传入或列举 rect
        Rounding::same(CTL_R), // 执行语句
        if danger { // 条件判断
            theme::danger() // 字段/参数 theme
        } else { // 否则分支
            theme::glow() // 字段/参数 theme
        }, // 结束代码块
        if resp.hovered() { 64 } else { 40 }, // 条件判断
    ); // 执行语句
    theme::paint_top_highlight(painter, rect, CTL_R); // 字段/参数 theme
    resp // 执行语句
} // 结束代码块

/// 无边框幽灵按钮。
pub fn ghost_button(ui: &mut Ui, text: &str) -> Response { // 定义公开函数 ghost_button
    ui.add( // 执行语句
        egui::Button::new(egui::RichText::new(text).size(11.5).color(theme::subtext())) // 字段/参数 egui
            .fill(Color32::TRANSPARENT) // 调用方法 fill
            .rounding(Rounding::same(7.0)) // 调用方法 rounding
            .min_size(Vec2::new(0.0, 24.0)), // 调用方法 min_size
    ) // 结束代码块
} // 结束代码块

/// 「标题 …… 右侧值」的一行。
pub fn kv_row(ui: &mut Ui, key: &str, value: &str, value_color: Color32) { // 定义公开函数 kv_row
    // 手动定位而不是嵌套 `right_to_left`：卡片内的可用宽度在 `horizontal`
    // 里偶尔会被压成 0，导致右侧值消失（实测于「服务与后台」卡片）。
    let h = 17.0; // 绑定变量 h
    let (mut rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover()); // 解构绑定变量
    // `available_width()` 在 Frame 子层里偶尔会算到卡片外框（而非内边距内），
    // 右对齐值会被卡片裁切。以 clip_rect 为准再收 2px，保证值永远在卡内。
    let clip = ui.clip_rect(); // 绑定变量 clip
    if rect.right() > clip.right() - 2.0 { // 条件判断
        rect.max.x = (clip.right() - 2.0).max(rect.left() + 24.0); // 赋值 rect.max.x
    } // 结束代码块
    let p = ui.painter(); // 绑定变量 p
    let key_g = p.layout_no_wrap( // 绑定变量 key_g
        key.to_string(), // 执行语句
        FontId::proportional(10.5), // 执行语句
        theme::subtext(), // 字段/参数 theme
    ); // 执行语句
    p.galley( // 执行语句
        Pos2::new(rect.left(), rect.center().y - key_g.size().y * 0.5), // 执行语句
        key_g.clone(), // 执行语句
        theme::subtext(), // 字段/参数 theme
    ); // 执行语句
    // 右侧值：超宽时截断，避免压到左键上。
    let limit = (rect.width() - key_g.size().x - 12.0).max(20.0); // 绑定变量 limit
    let mut text = value.to_string(); // 声明可变变量 text
    let g = p.layout_no_wrap(text.clone(), FontId::proportional(10.5), value_color); // 绑定变量 g
    if g.size().x > limit { // 条件判断
        while text.chars().count() > 1 { // 条件循环
            text.pop(); // 执行语句
            let t = format!("{text}…"); // 绑定变量 t
            if p.layout_no_wrap(t.clone(), FontId::proportional(10.5), value_color) // 条件判断
                .size() // 调用方法 size
                .x // 调用方法 x
                <= limit // 执行语句
            { // 开始代码块
                text = t; // 赋值 text
                break; // 跳出循环
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    let g = p.layout_no_wrap(text, FontId::proportional(10.5), value_color); // 绑定变量 g
    p.galley( // 执行语句
        Pos2::new( // 执行语句
            rect.right() - g.size().x, // 执行语句
            rect.center().y - g.size().y * 0.5, // 执行语句
        ), // 结束代码块
        g, // 传入或列举 g
        value_color, // 传入或列举 value_color
    ); // 执行语句
} // 结束代码块

/// 细进度滑杆：拖动整条即可调值。返回是否变化。
pub fn coarse_slider(ui: &mut Ui, value: &mut f32, min: f32, max: f32, color: Color32) -> bool { // 定义公开函数 coarse_slider
    let (rect, resp) = ui.allocate_exact_size( // 解构绑定变量
        Vec2::new(ui.available_width(), 18.0), // 执行语句
        Sense::click_and_drag(), // 执行语句
    ); // 执行语句
    if resp.dragged() || resp.clicked() { // 条件判断
        if let Some(pos) = resp.interact_pointer_pos() { // 模式匹配条件分支
            let f = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0); // 绑定变量 f
            *value = min + f * (max - min); // 赋值 *value
        } // 结束代码块
    } // 结束代码块
    let f = ((*value - min) / (max - min)).clamp(0.0, 1.0); // 绑定变量 f
    let cy = rect.center().y; // 绑定变量 cy
    let rail = Rect::from_min_max( // 绑定变量 rail
        Pos2::new(rect.left(), cy - 3.0), // 执行语句
        Pos2::new(rect.right(), cy + 3.0), // 执行语句
    ); // 执行语句
    ui.painter() // 执行语句
        .rect_filled(rail, Rounding::same(3.0), theme::slider_track()); // 调用方法 rect_filled
    if f > 0.0 { // 条件判断
        let fill = Rect::from_min_max( // 绑定变量 fill
            Pos2::new(rect.left(), cy - 3.0), // 执行语句
            Pos2::new(rect.left() + rect.width() * f, cy + 3.0), // 执行语句
        ); // 执行语句
        ui.painter().rect_filled(fill, Rounding::same(3.0), color); // 执行语句
    } // 结束代码块
    let cx = rect.left() + rect.width() * f; // 绑定变量 cx
    ui.painter() // 执行语句
        .circle_filled(Pos2::new(cx, cy), 10.0, with_alpha(color, 26)); // 调用方法 circle_filled
    ui.painter() // 执行语句
        .circle_filled(Pos2::new(cx, cy), 7.0, theme::card()); // 调用方法 circle_filled
    ui.painter() // 执行语句
        .circle_stroke(Pos2::new(cx, cy), 7.0, Stroke::new(2.0_f32, color)); // 调用方法 circle_stroke
    if resp.hovered() || resp.dragged() { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    resp.hovered() || resp.dragged() // 执行语句
} // 结束代码块

/// 五档滑杆：可见凹槽 + 刻度点 + 当前档位高亮标签。
///
/// `labels` 从左到右对应等距档位，`value` 使用 0..=labels.len()-1 的下标。
pub fn level_slider(ui: &mut Ui, value: &mut f32, labels: &[&str], color: Color32) -> bool { // 定义公开函数 level_slider
    let count = labels.len().max(2); // 绑定变量 count
    let (rect, resp) = ui.allocate_exact_size( // 解构绑定变量
        Vec2::new(ui.available_width(), 38.0), // 执行语句
        Sense::click_and_drag(), // 执行语句
    ); // 执行语句
    let mut changed = false; // 声明可变变量 changed
    if resp.dragged() || resp.clicked() { // 条件判断
        if let Some(pos) = resp.interact_pointer_pos() { // 模式匹配条件分支
            let left = rect.left() + 14.0; // 绑定变量 left
            let right = rect.right() - 14.0; // 绑定变量 right
            let f = ((pos.x - left) / (right - left)).clamp(0.0, 1.0); // 绑定变量 f
            let next = (f * (count - 1) as f32).round(); // 绑定变量 next
            if (*value - next).abs() > 0.01 { // 条件判断
                *value = next; // 赋值 *value
                changed = true; // 赋值 changed
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    let value_idx = value.round().clamp(0.0, (count - 1) as f32); // 绑定变量 value_idx
    let left = rect.left() + 14.0; // 绑定变量 left
    let right = rect.right() - 14.0; // 绑定变量 right
    let cy = rect.top() + 11.0; // 绑定变量 cy
    let rail = Rect::from_min_max(Pos2::new(left, cy - 3.0), Pos2::new(right, cy + 3.0)); // 绑定变量 rail
    ui.painter() // 执行语句
        .rect_filled(rail, Rounding::same(3.0), theme::slider_track()); // 调用方法 rect_filled
    let f = value_idx / (count - 1) as f32; // 绑定变量 f
    let cx = left + (right - left) * f; // 绑定变量 cx
    if f > 0.0 { // 条件判断
        let fill = Rect::from_min_max( // 绑定变量 fill
            Pos2::new(left, cy - 3.0), // 执行语句
            Pos2::new(left + (right - left) * f, cy + 3.0), // 执行语句
        ); // 执行语句
        ui.painter().rect_filled(fill, Rounding::same(3.0), color); // 执行语句
    } // 结束代码块
    // 刻度点：走过的档位用强调色，未到的用低饱和描边色。
    for i in 0..count { // 遍历循环
        let x = left + (right - left) * i as f32 / (count - 1) as f32; // 绑定变量 x
        let active = i as f32 <= value_idx + 0.01; // 绑定变量 active
        ui.painter().circle_filled( // 执行语句
            Pos2::new(x, cy), // 执行语句
            if active { 2.4 } else { 2.0 }, // 条件判断
            if active { // 条件判断
                with_alpha(color, 220) // 调用 with_alpha
            } else { // 否则分支
                theme::border2() // 字段/参数 theme
            }, // 结束代码块
        ); // 执行语句
    } // 结束代码块
    ui.painter() // 执行语句
        .circle_filled(Pos2::new(cx, cy), 10.5, with_alpha(color, 24)); // 调用方法 circle_filled
    ui.painter() // 执行语句
        .circle_filled(Pos2::new(cx, cy), 7.0, theme::card()); // 调用方法 circle_filled
    ui.painter() // 执行语句
        .circle_stroke(Pos2::new(cx, cy), 7.0, Stroke::new(2.0_f32, color)); // 调用方法 circle_stroke
    for (i, label) in labels.iter().enumerate() { // 遍历循环
        let x = left + (right - left) * i as f32 / (count - 1) as f32; // 绑定变量 x
        let selected = i as f32 == value_idx; // 绑定变量 selected
        ui.painter().text( // 执行语句
            Pos2::new(x, rect.top() + 21.0), // 执行语句
            Align2::CENTER_TOP, // 执行语句
            *label, // 执行语句
            FontId::proportional(9.0), // 执行语句
            if selected { color } else { theme::faint() }, // 条件判断
        ); // 执行语句
    } // 结束代码块
    if resp.hovered() || resp.dragged() { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    changed // 执行语句
} // 结束代码块

/// 风扇曲线编辑器：节点可拖动。`points` 为 (温度, 占空比)，返回是否被修改。
pub fn curve_editor(ui: &mut Ui, height: f32, points: &mut Vec<(u8, u8)>, color: Color32) -> bool { // 定义公开函数 curve_editor
    let (rect, resp) = ui.allocate_exact_size( // 解构绑定变量
        Vec2::new(ui.available_width(), height), // 执行语句
        Sense::click_and_drag(), // 执行语句
    ); // 执行语句
    let p = ui.painter(); // 绑定变量 p
    p.rect_filled(rect, Rounding::same(CTL_R), theme::extreme()); // 执行语句
    for i in 0..=4 { // 遍历循环
        let y = rect.top() + rect.height() * i as f32 / 4.0; // 绑定变量 y
        p.line_segment( // 执行语句
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], // 执行语句
            Stroke::new(1.0_f32, theme::border()), // 执行语句
        ); // 执行语句
    } // 结束代码块
    for i in 0..=4 { // 遍历循环
        let x = rect.left() + rect.width() * i as f32 / 4.0; // 绑定变量 x
        p.line_segment( // 执行语句
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], // 执行语句
            Stroke::new(1.0_f32, theme::border()), // 执行语句
        ); // 执行语句
    } // 结束代码块
    let to_px = |t: u8, d: u8| { // 绑定变量 to_px
        Pos2::new( // 执行语句
            rect.left() + rect.width() * (t as f32 / 100.0), // 执行语句
            rect.bottom() - rect.height() * (d as f32 / 100.0), // 执行语句
        ) // 结束代码块
    }; // 结束代码块
    let pts: Vec<Pos2> = points.iter().map(|(t, d)| to_px(*t, *d)).collect(); // 绑定变量 pts
    if pts.len() >= 2 { // 条件判断
        p.add(egui::Shape::line(pts.clone(), Stroke::new(1.9_f32, color))); // 执行语句
    } // 结束代码块
    let mut changed = false; // 声明可变变量 changed
    if resp.dragged() { // 条件判断
        if let Some(pos) = resp.interact_pointer_pos() { // 模式匹配条件分支
            // 命中最近的节点
            let mut best = None; // 声明可变变量 best
            for (i, q) in pts.iter().enumerate() { // 遍历循环
                let d = (q.x - pos.x).abs() + (q.y - pos.y).abs(); // 绑定变量 d
                if d < 26.0 && best.map(|(_, bd)| d < bd).unwrap_or(true) { // 条件判断
                    best = Some((i, d)); // 赋值 best
                } // 结束代码块
            } // 结束代码块
            if let Some((i, _)) = best { // 模式匹配条件分支
                let t = (((pos.x - rect.left()) / rect.width()) * 100.0).clamp(1.0, 100.0); // 绑定变量 t
                let d = (((rect.bottom() - pos.y) / rect.height()) * 100.0).clamp(0.0, 100.0); // 绑定变量 d
                let lo = if i == 0 { // 绑定变量 lo
                    0.0 // 执行语句
                } else { // 否则分支
                    points[i - 1].0 as f32 + 1.0 // 执行语句
                }; // 结束代码块
                let hi = if i + 1 == points.len() { // 绑定变量 hi
                    100.0 // 执行语句
                } else { // 否则分支
                    points[i + 1].0 as f32 - 1.0 // 执行语句
                }; // 结束代码块
                points[i] = (t.clamp(lo, hi).round() as u8, d.round() as u8); // 赋值 points[i]
                changed = true; // 赋值 changed
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    for (i, q) in pts.iter().enumerate() { // 遍历循环
        p.circle_filled(*q, 4.5, theme::card()); // 执行语句
        p.circle_stroke(*q, 4.5, Stroke::new(1.8_f32, color)); // 执行语句
        if resp.hovered() { // 条件判断
            p.text( // 执行语句
                *q + Vec2::new(0.0, -12.0), // 执行语句
                Align2::CENTER_BOTTOM, // 执行语句
                format!("{}%", points[i].1), // 格式化字符串
                FontId::proportional(8.4), // 执行语句
                theme::faint(), // 字段/参数 theme
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块
    changed // 执行语句
} // 结束代码块

// ---- helpers ---------------------------------------------------------------（中文说明）

pub fn with_alpha(c: Color32, a: u8) -> Color32 { // 定义公开函数 with_alpha
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a) // 执行语句
} // 结束代码块

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 { // 定义公开函数 lerp_color
    let t = t.clamp(0.0, 1.0); // 绑定变量 t
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8; // 绑定变量 f
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b())) // 执行语句
} // 结束代码块

/// `#RRGGBB` → Color32（解析失败回落到强调色）。
pub fn parse_hex(s: &str) -> Color32 { // 定义公开函数 parse_hex
    let s = s.trim().trim_start_matches('#'); // 绑定变量 s
    if s.len() < 6 { // 条件判断
        return theme::accent(); // 返回结果
    } // 结束代码块
    let v = u32::from_str_radix(&s[..6], 16).unwrap_or(0x2F4BFF); // 绑定变量 v
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8) // 执行语句
} // 结束代码块

pub fn to_hex(c: Color32) -> String { // 定义公开函数 to_hex
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b()) // 格式化字符串
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*
    use egui::{Context, Event, Modifiers, PointerButton, RawInput}; // 引入模块 egui::

    fn run_switch_frame( // 定义函数 run_switch_frame
        ctx: &Context, // 字段/参数 ctx
        on: &mut bool, // 字段/参数 on
        events: Vec<Event>, // 字段/参数 events
        time: f64, // 字段/参数 time
    ) -> (Response, Rect) { // 执行语句
        let mut response = None; // 声明可变变量 response
        let mut rect = None; // 声明可变变量 rect
        let _ = ctx.run( // 绑定变量 _
            RawInput { // 构造或分支 RawInput
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(200.0, 100.0))), // 字段/参数 screen_rect
                time: Some(time), // 字段/参数 time
                events, // 传入或列举 events
                ..Default::default() // 链式调用
            }, // 结束代码块
            |ctx| { // 执行语句
                egui::CentralPanel::default().show(ctx, |ui| { // 字段/参数 egui
                    let resp = switch(ui, on); // 绑定变量 resp
                    rect = Some(resp.rect); // 赋值 rect
                    response = Some(resp); // 赋值 response
                }); // 结束代码块
            }, // 结束代码块
        ); // 执行语句
        ( // 开始代码块
            response.expect("switch response"), // 执行语句
            rect.expect("switch rect"), // 执行语句
        ) // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn switch_click_toggles_and_marks_changed() { // 定义函数 switch_click_toggles_and_marks_changed
        let ctx = Context::default(); // 绑定变量 ctx
        let mut on = false; // 声明可变变量 on
        let (_, rect) = run_switch_frame(&ctx, &mut on, Vec::new(), 0.0); // 解构绑定变量
        let hit = rect.center(); // 绑定变量 hit
        let click = Event::PointerButton { // 绑定变量 click
            pos: hit, // 字段/参数 pos
            button: PointerButton::Primary, // 字段/参数 button
            pressed: true, // 字段/参数 pressed
            modifiers: Modifiers::default(), // 字段/参数 modifiers
        }; // 结束代码块
        run_switch_frame( // 调用 run_switch_frame
            &ctx, // 执行语句
            &mut on, // 执行语句
            vec![Event::PointerMoved(hit), click], // 执行语句
            1.0 / 60.0, // 执行语句
        ); // 执行语句

        let release = Event::PointerButton { // 绑定变量 release
            pos: hit, // 字段/参数 pos
            button: PointerButton::Primary, // 字段/参数 button
            pressed: false, // 字段/参数 pressed
            modifiers: Modifiers::default(), // 字段/参数 modifiers
        }; // 结束代码块
        let (response, _) = run_switch_frame(&ctx, &mut on, vec![release], 2.0 / 60.0); // 解构绑定变量

        assert!(on, "switch should toggle on click"); // 断言校验结果
        assert!(response.clicked(), "release frame should report a click"); // 断言校验结果
        assert!( // 断言校验结果
            response.changed(), // 执行语句
            "switch click must mark the response as changed" // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块
