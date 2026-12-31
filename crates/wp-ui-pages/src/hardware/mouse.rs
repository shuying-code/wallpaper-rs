//! 达尔优 EM915 鼠标页：设备中心 / DPI / 灯效 / 性能 / 按键 / 配置。
//!
//! 页面只读后台采样快照、只改本地配置并发出「下发」动作；所有 HID IO 都在
//! `wp_domain::contracts::hardware::mouse` 的后台线程里执行。未连接时仍可查看与保存本地配置，
//! 但所有下发按钮禁用，并显示真实失败原因。

use super::HwCtx; // 引入模块 super::HwCtx
use wp_domain::contracts::hardware::mouse::{ // 引入模块 wp_domain::contracts::hardware::mouse::
    binding_label, lighting_packet, lighting_slider_text, lighting_ui_state, report_rate_label, // 执行语句
    snap_dpi, MouseSnapshot, MOUSE_ACTION_GROUPS, SINGLE_KEYS, // 执行语句
}; // 结束代码块
use wp_domain::config::{MouseCfg, MouseProfileCfg}; // 引入模块 wp_domain::config::
use crate::PageAction; // 引入模块 crate::PageAction
use wp_ui_kit::{kit as ui_kit, theme}; // 引入模块 wp_ui_kit::
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Color32, Layout, RichText, Rounding, Sense, Stroke, Vec2}; // 引入模块 egui::

#[derive(Clone, Copy, PartialEq, Eq)] // 派生常用特征实现
enum MousePage { // 定义枚举 MousePage
    Dpi, // 构造或分支 Dpi
    Lighting, // 构造或分支 Lighting
    Performance, // 构造或分支 Performance
    Keys, // 构造或分支 Keys
    Profile, // 构造或分支 Profile
} // 结束代码块

impl MousePage { // 实现方法或特征
    const ALL: [MousePage; 5] = [ // 定义常量 ALL
        MousePage::Dpi, // 执行语句
        MousePage::Lighting, // 执行语句
        MousePage::Performance, // 执行语句
        MousePage::Keys, // 执行语句
        MousePage::Profile, // 执行语句
    ]; // 执行语句

    fn id(self) -> &'static str { // 定义函数 id
        match self { // 模式匹配分支
            MousePage::Dpi => "dpi", // 匹配分支处理
            MousePage::Lighting => "lighting", // 匹配分支处理
            MousePage::Performance => "performance", // 匹配分支处理
            MousePage::Keys => "keys", // 匹配分支处理
            MousePage::Profile => "profile", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    fn label(self) -> &'static str { // 定义函数 label
        match self { // 模式匹配分支
            MousePage::Dpi => "DPI", // 匹配分支处理
            MousePage::Lighting => "灯效", // 匹配分支处理
            MousePage::Performance => "性能", // 匹配分支处理
            MousePage::Keys => "按键", // 匹配分支处理
            MousePage::Profile => "配置", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    fn from_cfg(s: &str) -> Self { // 定义函数 from_cfg
        Self::ALL // 执行语句
            .iter() // 调用方法 iter
            .copied() // 调用方法 copied
            .find(|p| p.id() == s) // 调用方法 find
            .unwrap_or(MousePage::Dpi) // 调用方法 unwrap_or
    } // 结束代码块
} // 结束代码块

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    ensure_mouse_vectors(ctx.cfg); // 调用 ensure_mouse_vectors
    let snap = ctx.view.mouse.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    ui.add_space(2.0); // 执行语句
    ui_kit::page_title( // 字段/参数 ui_kit
        ui, // 传入或列举 ui
        "鼠标", // 执行语句
        &format!( // 执行语句
            "达尔优 EM915 · HID 私有协议 · {}", // 执行语句
            if ready { // 条件判断
                format!("HID {}", snap.hid_version) // 格式化字符串
            } else { // 否则分支
                "未连接".to_string() // 执行语句
            } // 结束代码块
        ), // 结束代码块
    ); // 执行语句
    ui.add_space(12.0); // 执行语句

    device_center(ctx, ui); // 调用 device_center
    ui.add_space(12.0); // 执行语句

    if !ready { // 条件判断
        let note = ctx // 绑定变量 note
            .view // 调用方法 view
            .mouse_note() // 调用方法 mouse_note
            .unwrap_or_else(|| "尚未读到 EM915 鼠标。".to_string()); // 调用方法 unwrap_or_else
        if ui_kit::notice_card(ui, theme::amber(), "鼠标不可用", &note, Some("重新检测")) { // 条件判断
            ctx.actions.push(PageAction::RefreshHardware); // 执行语句
        } // 结束代码块
        ui.add_space(12.0); // 执行语句
    } // 结束代码块

    let mut page = MousePage::from_cfg(&ctx.cfg.mouse.page); // 声明可变变量 page
    ui.horizontal_wrapped(|ui| { // 执行语句
        ui.spacing_mut().item_spacing.x = 6.0; // 赋值 ui.spacing_mut().item...
        for p in MousePage::ALL { // 遍历循环
            let selected = p == page; // 绑定变量 selected
            let text = RichText::new(p.label()) // 绑定变量 text
                .size(11.5) // 调用方法 size
                .strong() // 调用方法 strong
                .color(if selected { // 调用方法 color
                    theme::accent() // 字段/参数 theme
                } else { // 否则分支
                    theme::subtext() // 字段/参数 theme
                }); // 结束代码块
            let btn = egui::Button::new(text) // 绑定变量 btn
                .fill(if selected { // 调用方法 fill
                    theme::accent_soft() // 字段/参数 theme
                } else { // 否则分支
                    theme::extreme() // 字段/参数 theme
                }) // 结束代码块
                .stroke(Stroke::new( // 调用方法 stroke
                    1.0_f32, // 执行语句
                    if selected { // 条件判断
                        theme::accent() // 字段/参数 theme
                    } else { // 否则分支
                        theme::border() // 字段/参数 theme
                    }, // 结束代码块
                )) // 执行语句
                .rounding(Rounding::same(8.0)) // 调用方法 rounding
                .min_size(Vec2::new(0.0, 28.0)); // 调用方法 min_size
            if ui.add(btn).clicked() && !selected { // 条件判断
                page = p; // 赋值 page
                ctx.cfg.mouse.page = p.id().to_string(); // 赋值 ctx.cfg.mouse.page
            } // 结束代码块
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(12.0); // 执行语句

    match page { // 模式匹配分支
        MousePage::Dpi => dpi_tab(ctx, ui), // 匹配分支处理
        MousePage::Lighting => lighting_tab(ctx, ui), // 匹配分支处理
        MousePage::Performance => performance_tab(ctx, ui), // 匹配分支处理
        MousePage::Keys => keys_tab(ctx, ui), // 匹配分支处理
        MousePage::Profile => profile_tab(ctx, ui), // 匹配分支处理
    } // 结束代码块

    ui.add_space(10.0); // 执行语句
    ui.label( // 执行语句
        RichText::new( // 执行语句
            "鼠标控制使用 EM915 私有 HID 协议（UsagePage FF00）；只实现本机实测确认的命令。\
             宏 / 压枪管理 / 刷机尚未接入；恢复出厂设置在「配置 → 设备信息与维护」中提供。", // 执行语句
        ) // 结束代码块
        .size(9.5) // 调用方法 size
        .color(theme::faint()), // 调用方法 color
    ); // 执行语句
} // 结束代码块

fn ensure_mouse_vectors(cfg: &mut wp_domain::config::ArmouryCfg) { // 定义函数 ensure_mouse_vectors
    let defaults = MouseCfg::default(); // 绑定变量 defaults
    if cfg.mouse.dpi.len() < 8 { // 条件判断
        for value in defaults.dpi.iter().skip(cfg.mouse.dpi.len()) { // 遍历循环
            cfg.mouse.dpi.push(*value); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if cfg.mouse.dpi_enabled.len() < 8 { // 条件判断
        for value in defaults // 遍历循环
            .dpi_enabled // 调用方法 dpi_enabled
            .iter() // 调用方法 iter
            .skip(cfg.mouse.dpi_enabled.len()) // 调用方法 skip
        { // 开始代码块
            cfg.mouse.dpi_enabled.push(*value); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if cfg.mouse.colors.len() < 6 { // 条件判断
        for value in defaults.colors.iter().skip(cfg.mouse.colors.len()) { // 遍历循环
            cfg.mouse.colors.push(value.clone()); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if cfg.mouse.matrix.len() < 16 { // 条件判断
        for value in defaults.matrix.iter().skip(cfg.mouse.matrix.len()) { // 遍历循环
            cfg.mouse.matrix.push(*value); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

// ---- device center ---------------------------------------------------------（中文说明）

fn device_center(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 device_center
    let snap = ctx.view.mouse.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "设备中心"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if ui_kit::small_button(ui, "刷新").clicked() { // 条件判断
                    ctx.actions.push(PageAction::RefreshHardware); // 执行语句
                } // 结束代码块
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    if ready { "已连接" } else { "离线" }, // 条件判断
                    if ready { // 条件判断
                        theme::mint_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::amber_soft() // 字段/参数 theme
                    }, // 结束代码块
                    if ready { theme::mint() } else { theme::amber() }, // 条件判断
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        if ctx.compact { // 条件判断
            mouse_preview(ui, &snap, &ctx.cfg.mouse, 170.0); // 调用 mouse_preview
            ui.add_space(8.0); // 执行语句
            device_info(ui, &snap); // 调用 device_info
        } else { // 否则分支
            let total = ui.available_width(); // 绑定变量 total
            let gap = 18.0; // 绑定变量 gap
            let lw = ((total - gap) * 0.46).max(260.0); // 绑定变量 lw
            let rw = (total - gap - lw).max(280.0); // 绑定变量 rw
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
                ui.allocate_ui_with_layout( // 执行语句
                    Vec2::new(lw, 0.0), // 执行语句
                    Layout::top_down(Align::Min), // 执行语句
                    |ui| { // 执行语句
                        ui.set_width(lw); // 执行语句
                        mouse_preview(ui, &snap, &ctx.cfg.mouse, 220.0); // 调用 mouse_preview
                    }, // 结束代码块
                ); // 执行语句
                ui.add_space(gap); // 执行语句
                ui.allocate_ui_with_layout( // 执行语句
                    Vec2::new(rw, 0.0), // 执行语句
                    Layout::top_down(Align::Min), // 执行语句
                    |ui| { // 执行语句
                        ui.set_width(rw); // 执行语句
                        device_info(ui, &snap); // 调用 device_info
                    }, // 结束代码块
                ); // 执行语句
            }); // 结束代码块
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn mouse_preview(ui: &mut egui::Ui, snap: &MouseSnapshot, cfg: &MouseCfg, height: f32) { // 定义函数 mouse_preview
    let width = ui.available_width().min(320.0).max(210.0); // 绑定变量 width
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover()); // 解构绑定变量
    let painter = ui.painter(); // 绑定变量 painter
    let body_h = height * 0.82; // 绑定变量 body_h
    let body_w = (body_h * 0.46).min(width * 0.52); // 绑定变量 body_w
    let body = egui::Rect::from_center_size( // 绑定变量 body
        rect.center() + Vec2::new(0.0, -height * 0.01), // 执行语句
        Vec2::new(body_w, body_h), // 执行语句
    ); // 执行语句
    let radius = body_w * 0.45; // 绑定变量 radius
    painter.rect_filled(body, Rounding::same(radius), theme::surface()); // 执行语句
    painter.rect_stroke( // 执行语句
        body, // 传入或列举 body
        Rounding::same(radius), // 执行语句
        Stroke::new(1.4_f32, theme::border2()), // 执行语句
    ); // 执行语句
    // 左右键分缝与滚轮。
    let split_top = body.top() + body_h * 0.04; // 绑定变量 split_top
    let split_bottom = body.top() + body_h * 0.36; // 绑定变量 split_bottom
    painter.line_segment( // 执行语句
        [ // 开始代码块
            egui::pos2(body.center().x, split_top), // 字段/参数 egui
            egui::pos2(body.center().x, split_bottom), // 字段/参数 egui
        ], // 结束代码块
        Stroke::new(1.0_f32, theme::border2()), // 执行语句
    ); // 执行语句
    let wheel = egui::Rect::from_center_size( // 绑定变量 wheel
        egui::pos2(body.center().x, body.top() + body_h * 0.24), // 字段/参数 egui
        Vec2::new(body_w * 0.12, body_h * 0.13), // 执行语句
    ); // 执行语句
    painter.rect_filled(wheel, Rounding::same(3.0), theme::extreme()); // 执行语句
    painter.rect_stroke( // 执行语句
        wheel, // 传入或列举 wheel
        Rounding::same(3.0), // 执行语句
        Stroke::new(1.0_f32, theme::border2()), // 执行语句
    ); // 执行语句
    // 侧键。
    for i in 0..2 { // 遍历循环
        let y = body.top() + body_h * (0.32 + i as f32 * 0.07); // 绑定变量 y
        painter.rect_filled( // 执行语句
            egui::Rect::from_center_size( // 字段/参数 egui
                egui::pos2(body.left() + 2.0, y), // 字段/参数 egui
                Vec2::new(4.0, body_h * 0.05), // 执行语句
            ), // 结束代码块
            Rounding::same(2.0), // 执行语句
            theme::border2(), // 字段/参数 theme
        ); // 执行语句
    } // 结束代码块
    // 灯带：用当前灯效颜色画一条发光条；常亮 0% 即关灯，预览保持熄灭。
    let off = cfg.lighting_mode == 1 && cfg.lighting_slider.min(4) == 0; // 绑定变量 off
    let glow = if cfg.colors.is_empty() { // 绑定变量 glow
        theme::accent() // 字段/参数 theme
    } else { // 否则分支
        let rgb = cfg.color_rgb(0); // 绑定变量 rgb
        Color32::from_rgb(rgb[0], rgb[1], rgb[2]) // 执行语句
    }; // 结束代码块
    let strip_top = body.top() + body_h * 0.44; // 绑定变量 strip_top
    let strip_bottom = body.top() + body_h * 0.78; // 绑定变量 strip_bottom
    if !off { // 条件判断
        painter.line_segment( // 执行语句
            [ // 开始代码块
                egui::pos2(body.center().x, strip_top), // 字段/参数 egui
                egui::pos2(body.center().x, strip_bottom), // 字段/参数 egui
            ], // 结束代码块
            Stroke::new(10.0_f32, ui_kit::with_alpha(glow, 22)), // 执行语句
        ); // 执行语句
        painter.line_segment( // 执行语句
            [ // 开始代码块
                egui::pos2(body.center().x, strip_top), // 字段/参数 egui
                egui::pos2(body.center().x, strip_bottom), // 字段/参数 egui
            ], // 结束代码块
            Stroke::new(3.5_f32, glow), // 执行语句
        ); // 执行语句
    } // 结束代码块
    // 官方 7 个可编程位置的编号。
    let labels = if snap.matrix.is_empty() { // 绑定变量 labels
        cfg.matrix16().into_iter().take(7).collect::<Vec<_>>() // 执行语句
    } else { // 否则分支
        snap.keys7() // 执行语句
    }; // 结束代码块
    let points = [ // 绑定变量 points
        egui::pos2(body.left() + body_w * 0.28, body.top() + body_h * 0.18), // 字段/参数 egui
        egui::pos2(body.right() - body_w * 0.28, body.top() + body_h * 0.18), // 字段/参数 egui
        egui::pos2(body.right() + body_w * 0.28, body.top() + body_h * 0.42), // 字段/参数 egui
        egui::pos2(body.left() - body_w * 0.28, body.top() + body_h * 0.44), // 字段/参数 egui
        egui::pos2(body.left() - body_w * 0.28, body.top() + body_h * 0.70), // 字段/参数 egui
        egui::pos2(body.right() + body_w * 0.28, body.top() + body_h * 0.64), // 字段/参数 egui
        egui::pos2(body.right() + body_w * 0.28, body.top() + body_h * 0.82), // 字段/参数 egui
    ]; // 执行语句
    for (i, p) in points.iter().enumerate() { // 遍历循环
        painter.circle_filled(*p, 9.0, theme::card()); // 执行语句
        painter.circle_stroke(*p, 9.0, Stroke::new(1.2_f32, theme::accent())); // 执行语句
        painter.text( // 执行语句
            *p, // 执行语句
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            format!("{}", i + 1), // 格式化字符串
            egui::FontId::proportional(9.5), // 字段/参数 egui
            theme::accent(), // 字段/参数 theme
        ); // 执行语句
        let label = labels // 绑定变量 label
            .get(i) // 调用方法 get
            .map(binding_label) // 映射转换值
            .unwrap_or_else(|| "—".to_string()); // 调用方法 unwrap_or_else
        let x = if p.x < body.center().x { // 绑定变量 x
            p.x - 10.0 // 执行语句
        } else { // 否则分支
            p.x + 10.0 // 执行语句
        }; // 结束代码块
        painter.text( // 执行语句
            egui::pos2(x, p.y + 12.0), // 字段/参数 egui
            if p.x < body.center().x { // 条件判断
                egui::Align2::RIGHT_TOP // 字段/参数 egui
            } else { // 否则分支
                egui::Align2::LEFT_TOP // 字段/参数 egui
            }, // 结束代码块
            label, // 传入或列举 label
            egui::FontId::proportional(8.0), // 字段/参数 egui
            theme::faint(), // 字段/参数 theme
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

fn device_info(ui: &mut egui::Ui, snap: &MouseSnapshot) { // 定义函数 device_info
    let ready = snap.health_ok(); // 绑定变量 ready
    ui.horizontal(|ui| { // 执行语句
        ui_kit::status_pill( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            if ready { "在线" } else { "未连接" }, // 条件判断
            if ready { theme::mint() } else { theme::amber() }, // 条件判断
        ); // 执行语句
        ui_kit::badge(ui, "USB 有线", theme::extreme(), theme::subtext()); // 字段/参数 ui_kit
        if ready { // 条件判断
            ui_kit::badge(ui, "6 档 DPI", theme::accent_soft(), theme::accent()); // 字段/参数 ui_kit
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(6.0); // 执行语句
    ui.label( // 执行语句
        RichText::new(if snap.name.is_empty() { // 执行语句
            "USB Gaming Mouse" // 执行语句
        } else { // 否则分支
            &snap.name // 执行语句
        }) // 结束代码块
        .size(17.0) // 调用方法 size
        .strong() // 调用方法 strong
        .color(theme::text()), // 调用方法 color
    ); // 执行语句
    ui.label( // 执行语句
        RichText::new("达尔优 EM915 · 可编程 7 键 · RGB 灯效") // 执行语句
            .size(10.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
    ); // 执行语句
    ui.add_space(8.0); // 执行语句
    ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
        let vid_pid = if ready && snap.vid != 0 && snap.pid != 0 { // 绑定变量 vid_pid
            format!("{:04X} / {:04X}", snap.vid, snap.pid) // 格式化字符串
        } else { // 否则分支
            "n/a".to_string() // 执行语句
        }; // 结束代码块
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "HID 版本", // 执行语句
            if ready && !snap.hid_version.is_empty() { // 条件判断
                &snap.hid_version // 执行语句
            } else { // 否则分支
                "n/a" // 执行语句
            }, // 结束代码块
            theme::subtext(), // 字段/参数 theme
        ); // 执行语句
        ui_kit::kv_row(ui, "VID / PID", &vid_pid, theme::subtext()); // 字段/参数 ui_kit
        let profile_text = if ready { // 绑定变量 profile_text
            format!("配置 {}", snap.profile.max(1)) // 格式化字符串
        } else { // 否则分支
            "n/a".to_string() // 执行语句
        }; // 结束代码块
        ui_kit::kv_row(ui, "设备配置", &profile_text, theme::subtext()); // 字段/参数 ui_kit
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "回报率", // 执行语句
            if ready { // 条件判断
                report_rate_label(snap.report_rate) // 调用 report_rate_label
            } else { // 否则分支
                "n/a" // 执行语句
            }, // 结束代码块
            theme::subtext(), // 字段/参数 theme
        ); // 执行语句
        let dpi_stage_text = if ready { // 绑定变量 dpi_stage_text
            format!("{}", snap.current_dpi_stage.max(1)) // 格式化字符串
        } else { // 否则分支
            "n/a".to_string() // 执行语句
        }; // 结束代码块
        ui_kit::kv_row(ui, "当前 DPI 档位", &dpi_stage_text, theme::subtext()); // 字段/参数 ui_kit
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "采样", // 执行语句
            &match snap.sampled { // 执行语句
                Some(t) => format!("{:.1} 秒前", t.elapsed().as_secs_f32()), // 构造有值选项
                None => "尚未采样".to_string(), // 匹配分支处理
            }, // 结束代码块
            theme::faint(), // 字段/参数 theme
        ); // 执行语句
    }); // 结束代码块
    if let Some(err) = snap.error.as_ref() { // 模式匹配条件分支
        ui.add_space(6.0); // 执行语句
        ui.label(RichText::new(err).size(9.0).color(theme::danger())); // 执行语句
    } // 结束代码块
} // 结束代码块

// ---- DPI -------------------------------------------------------------------（中文说明）

fn dpi_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 dpi_tab
    let snap = ctx.view.mouse.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    let mut apply = false; // 声明可变变量 apply
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "DPI 设置"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if dpi_dirty(&snap, &ctx.cfg.mouse) { // 条件判断
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else if ready { // 否则若满足条件
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "6 个档位与官方 DPI 滑杆一致；DPI+ / DPI- 按键在设备上循环已启用的档位。\
                 每档颜色用于指示当前档位。", // 执行语句
            ) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(10.0); // 执行语句
        egui::Grid::new("mouse_dpi_grid") // 字段/参数 egui
            .num_columns(4) // 调用方法 num_columns
            .spacing([14.0, 9.0]) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                ui.label(RichText::new("档位").size(10.0).color(theme::faint())); // 执行语句
                ui.label(RichText::new("DPI").size(10.0).color(theme::faint())); // 执行语句
                ui.label(RichText::new("启用").size(10.0).color(theme::faint())); // 执行语句
                ui.label(RichText::new("颜色").size(10.0).color(theme::faint())); // 执行语句
                ui.end_row(); // 执行语句
                for i in 0..6 { // 遍历循环
                    ui.label( // 执行语句
                        RichText::new(format!("DPI {}", i + 1)) // 执行语句
                            .size(11.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    let mut value = ctx.cfg.mouse.dpi[i] as f32; // 声明可变变量 value
                    let resp = ui.add_sized( // 绑定变量 resp
                        [210.0, 18.0], // 执行语句
                        egui::Slider::new(&mut value, 100.0..=9800.0) // 字段/参数 egui
                            .step_by(100.0) // 调用方法 step_by
                            .suffix(" DPI") // 调用方法 suffix
                            .show_value(true), // 调用方法 show_value
                    ); // 执行语句
                    if resp.changed() { // 条件判断
                        ctx.cfg.mouse.dpi[i] = snap_dpi(value.round() as u16); // 赋值 ctx.cfg.mouse.dpi[i]
                    } // 结束代码块
                    let mut enabled = ctx.cfg.mouse.dpi_enabled[i]; // 声明可变变量 enabled
                    if ui_kit::switch(ui, &mut enabled).changed() { // 条件判断
                        ctx.cfg.mouse.dpi_enabled[i] = enabled; // 赋值 ctx.cfg.mouse.dpi_ena...
                    } // 结束代码块
                    let mut rgb = ctx.cfg.mouse.color_rgb(i); // 声明可变变量 rgb
                    if ui.color_edit_button_srgb(&mut rgb).changed() { // 条件判断
                        ctx.cfg.mouse.colors[i] = // 赋值 ctx.cfg.mouse.colors[i]
                            ui_kit::to_hex(Color32::from_rgb(rgb[0], rgb[1], rgb[2])); // 字段/参数 ui_kit
                    } // 结束代码块
                    ui.end_row(); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        ui.add_space(10.0); // 执行语句
        if let Some(d) = snap.dpi.iter().take(6).next() { // 模式匹配条件分支
            let device = (0..6) // 绑定变量 device
                .map(|i| { // 映射转换值
                    if snap.dpi_enabled[i] { // 条件判断
                        format!("{}", snap.dpi[i]) // 格式化字符串
                    } else { // 否则分支
                        "关".to_string() // 执行语句
                    } // 结束代码块
                }) // 结束代码块
                .collect::<Vec<_>>() // 收集为集合
                .join(" / "); // 调用方法 join
            let _ = d; // 绑定变量 _
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "设备读数：{device} · 当前档位 {}", // 执行语句
                    snap.current_dpi_stage.max(1) // 执行语句
                )) // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        ui.add_space(10.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !ctx.mouse_applying; // 绑定变量 can
            if ui // 条件判断
                .add_enabled_ui(can, |ui| { // 调用方法 add_enabled_ui
                    ui_kit::primary_button(ui, "应用 DPI 与颜色", false) // 字段/参数 ui_kit
                }) // 结束代码块
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                apply = true; // 赋值 apply
            } // 结束代码块
            if ctx.mouse_applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber())); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        if let Some((ok, msg)) = ctx.mouse_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(10.0).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    if apply { // 条件判断
        ctx.actions.push(PageAction::ApplyMouseDpi); // 执行语句
    } // 结束代码块
} // 结束代码块

fn dpi_dirty(snap: &MouseSnapshot, cfg: &MouseCfg) -> bool { // 定义函数 dpi_dirty
    if !snap.health_ok() { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    let dpi = cfg.dpi8(); // 绑定变量 dpi
    let enabled = cfg.dpi_enabled8(); // 绑定变量 enabled
    for i in 0..8 { // 遍历循环
        if enabled[i] != snap.dpi_enabled[i] { // 条件判断
            return true; // 返回结果
        } // 结束代码块
        if enabled[i] && snap.dpi[i] != dpi[i] { // 条件判断
            return true; // 返回结果
        } // 结束代码块
    } // 结束代码块
    for i in 0..6 { // 遍历循环
        if snap.colors[i] != cfg.color_rgb(i) { // 条件判断
            return true; // 返回结果
        } // 结束代码块
    } // 结束代码块
    false // 布尔常量值
} // 结束代码块

// ---- lighting --------------------------------------------------------------（中文说明）

fn lighting_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 lighting_tab
    let snap = ctx.view.mouse.clone(); // 绑定变量 snap
    let mut apply = false; // 声明可变变量 apply

    if ctx.compact { // 条件判断
        apply = lighting_controls( // 赋值 apply
            ui, // 传入或列举 ui
            &snap, // 执行语句
            &mut ctx.cfg.mouse, // 执行语句
            ctx.mouse_applying, // 执行语句
            ctx.mouse_apply_msg.clone(), // 执行语句
        ); // 执行语句
    } else { // 否则分支
        let total = ui.available_width(); // 绑定变量 total
        let gap = 16.0; // 绑定变量 gap
        let lw = ((total - gap) * 0.44).max(260.0); // 绑定变量 lw
        let rw = (total - gap - lw).max(300.0); // 绑定变量 rw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(lw); // 执行语句
                ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
                    ui.set_min_width(ui.available_width()); // 执行语句
                    ui_kit::card_title(ui, "灯效预览"); // 字段/参数 ui_kit
                    ui.add_space(4.0); // 执行语句
                    mouse_preview(ui, &snap, &ctx.cfg.mouse, 230.0); // 调用 mouse_preview
                }); // 结束代码块
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(rw); // 执行语句
                apply = lighting_controls( // 赋值 apply
                    ui, // 传入或列举 ui
                    &snap, // 执行语句
                    &mut ctx.cfg.mouse, // 执行语句
                    ctx.mouse_applying, // 执行语句
                    ctx.mouse_apply_msg.clone(), // 执行语句
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块
    if apply { // 条件判断
        ctx.actions.push(PageAction::ApplyMouseLighting); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 灯效编辑卡；返回是否点击了「应用灯效」。
fn lighting_controls( // 定义函数 lighting_controls
    ui: &mut egui::Ui, // 字段/参数 ui
    snap: &MouseSnapshot, // 字段/参数 snap
    cfg: &mut MouseCfg, // 字段/参数 cfg
    applying: bool, // 字段/参数 applying
    apply_msg: Option<(bool, String)>, // 字段/参数 apply_msg
) -> bool { // 执行语句
    let ready = snap.health_ok(); // 绑定变量 ready
    let mut apply = false; // 声明可变变量 apply
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "灯效"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if lighting_dirty(snap, cfg) { // 条件判断
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else if ready { // 否则若满足条件
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        let current = cfg.lighting_mode.saturating_sub(1) as usize; // 绑定变量 current
        if let Some(idx) = ui_kit::segmented(ui, &["常亮", "呼吸", "霓虹", "指动"], current.min(3)) // 模式匹配条件分支
        { // 开始代码块
            cfg.lighting_mode = idx as u8 + 1; // 赋值 cfg.lighting_mode
        } // 结束代码块
        ui.add_space(12.0); // 执行语句
        let labels: [&str; 5] = match cfg.lighting_mode { // 绑定变量 labels
            2 => ["4S", "5S", "6S", "7S", "8S"], // 匹配分支处理
            3 | 4 => ["3S", "6S", "9S", "12S", "15S"], // 匹配分支处理
            _ => ["0%", "25%", "50%", "75%", "100%"], // 匹配分支处理
        }; // 结束代码块
        let mut slider = cfg.lighting_slider.min(4) as f32; // 声明可变变量 slider
        let value_text = lighting_slider_text(cfg.lighting_mode, cfg.lighting_slider); // 绑定变量 value_text
        ui.horizontal(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new(match cfg.lighting_mode { // 执行语句
                    1 => "亮度", // 匹配分支处理
                    2 => "呼吸周期", // 匹配分支处理
                    3 => "霓虹速度", // 匹配分支处理
                    4 => "指动速度", // 匹配分支处理
                    _ => "亮度", // 匹配分支处理
                }) // 结束代码块
                .size(10.5) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::mono(ui, &value_text, 10.5, theme::accent()); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(2.0); // 执行语句
        if ui_kit::level_slider(ui, &mut slider, &labels, theme::accent()) { // 条件判断
            cfg.lighting_slider = slider.round().clamp(0.0, 4.0) as u8; // 赋值 cfg.lighting_slider
        } // 结束代码块
        if cfg.lighting_mode == 1 { // 条件判断
            ui.add_space(4.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(if cfg.lighting_slider == 0 { // 执行语句
                    "亮度 0% = 关闭灯光" // 赋值 "亮度 0%
                } else { // 否则分支
                    "亮度拉到 0% 即关闭灯光（与官方驱动一致）" // 执行语句
                }) // 结束代码块
                .size(9.5) // 调用方法 size
                .color(if cfg.lighting_slider == 0 { // 调用方法 color
                    theme::amber() // 字段/参数 theme
                } else { // 否则分支
                    theme::faint() // 字段/参数 theme
                }), // 执行语句
            ); // 执行语句
        } // 结束代码块
        ui.add_space(10.0); // 执行语句
        let (device_mode, device_slider) = // 解构绑定变量
            lighting_ui_state(snap.lighting.effect, snap.lighting.option1); // 调用 lighting_ui_state
        ui.label( // 执行语句
            RichText::new(format!( // 执行语句
                "设备读数：{} · 对应{} · option1={} · option2={}", // 执行语句
                snap.lighting.label(), // 执行语句
                match device_mode { // 模式匹配分支
                    1 => format!("常亮 {}", device_slider * 25) + "%", // 匹配分支处理
                    2 => format!("呼吸 {} 秒", 4 + device_slider), // 匹配分支处理
                    _ => format!("霓虹/指动 {} 秒", 3 + 3 * device_slider), // 匹配分支处理
                }, // 结束代码块
                snap.lighting.option1, // 执行语句
                snap.lighting.option2 // 执行语句
            )) // 执行语句
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(10.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !applying; // 绑定变量 can
            if ui // 条件判断
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用灯效", false)) // 调用方法 add_enabled_ui
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                apply = true; // 赋值 apply
            } // 结束代码块
            if applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber())); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        if let Some((ok, msg)) = apply_msg { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(10.0).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    apply // 执行语句
} // 结束代码块

fn lighting_dirty(snap: &MouseSnapshot, cfg: &MouseCfg) -> bool { // 定义函数 lighting_dirty
    if !snap.health_ok() { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    let (effect, option1, option2) = lighting_packet(cfg.lighting_mode, cfg.lighting_slider); // 解构绑定变量
    snap.lighting.effect != effect // 执行语句
        || snap.lighting.option1 != option1 // 执行语句
        || snap.lighting.option2 != option2 // 执行语句
} // 结束代码块

// ---- performance -----------------------------------------------------------（中文说明）

fn performance_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 performance_tab
    let snap = ctx.view.mouse.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    let mut apply_perf = false; // 声明可变变量 apply_perf
    let mut apply_os = false; // 声明可变变量 apply_os

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "USB 输出报告率"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if performance_dirty(&snap, &ctx.cfg.mouse) { // 条件判断
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else if ready { // 否则若满足条件
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        let options = [8u8, 4, 2, 1]; // 绑定变量 options
        let selected = options // 绑定变量 selected
            .iter() // 调用方法 iter
            .position(|r| *r == ctx.cfg.mouse.report_rate) // 调用方法 position
            .unwrap_or(2); // 调用方法 unwrap_or
        if let Some(idx) = ui_kit::segmented( // 模式匹配条件分支
            ui, // 传入或列举 ui
            &["125Hz / 8ms", "250Hz / 4ms", "500Hz / 2ms", "1000Hz / 1ms"], // 执行语句
            selected, // 传入或列举 selected
        ) { // 执行语句
            ctx.cfg.mouse.report_rate = options[idx]; // 赋值 ctx.cfg.mouse.report_...
        } // 结束代码块
        ui.label( // 执行语句
            RichText::new(format!("设备读数：{}", report_rate_label(snap.report_rate))) // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(12.0); // 执行语句
        ui.separator(); // 执行语句
        ui.add_space(12.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("X / Y 轴设置") // 执行语句
                .size(12.5) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::text()), // 调用方法 color
        ); // 执行语句
        ui.label( // 执行语句
            RichText::new("官方 UI 的 1–10 档；写入时换算为设备原生的 20–200。") // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        for (label, idx) in [("X 轴", 0usize), ("Y 轴", 1usize)] { // 遍历循环
            ui.horizontal(|ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(label) // 执行语句
                        .size(11.0) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                let mut ui_value = (ctx.cfg.mouse.xy[idx] as f32 / 20.0 - 1.0).clamp(0.0, 9.0); // 声明可变变量 ui_value
                if ui // 条件判断
                    .add_sized( // 调用方法 add_sized
                        [220.0, 18.0], // 执行语句
                        egui::Slider::new(&mut ui_value, 0.0..=9.0) // 字段/参数 egui
                            .step_by(1.0) // 调用方法 step_by
                            .show_value(false), // 调用方法 show_value
                    ) // 结束代码块
                    .changed() // 调用方法 changed
                { // 开始代码块
                    ctx.cfg.mouse.xy[idx] = ((ui_value.round() as u16 + 1) * 20) as u8; // 赋值 ctx.cfg.mouse.xy[idx]
                } // 结束代码块
                ui.label( // 执行语句
                    RichText::new(format!("{:.0} / {}", ui_value + 1.0, ctx.cfg.mouse.xy[idx])) // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::subtext()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        } // 结束代码块
        ui.label( // 执行语句
            RichText::new(format!("设备读数：X {} · Y {}", snap.xy.0, snap.xy.1)) // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(10.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !ctx.mouse_applying; // 绑定变量 can
            if ui // 条件判断
                .add_enabled_ui(can, |ui| { // 调用方法 add_enabled_ui
                    ui_kit::primary_button(ui, "应用回报率与 X/Y", false) // 字段/参数 ui_kit
                }) // 结束代码块
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                apply_perf = true; // 赋值 apply_perf
            } // 结束代码块
            if ctx.mouse_applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber())); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        if let Some((ok, msg)) = ctx.mouse_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(10.0).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
    }); // 结束代码块

    ui.add_space(12.0); // 执行语句
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "Windows 鼠标设置"); // 字段/参数 ui_kit
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "与官方驱动的「鼠标速度 / 双击速度 / 滚动速度」对应，写入系统设置而不是鼠标固件。", // 执行语句
            ) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("指针速度").size(11.0).color(theme::text())); // 执行语句
            let mut speed = ctx.cfg.mouse.cursor_speed.clamp(1, 20) as f32; // 声明可变变量 speed
            if ui // 条件判断
                .add_sized( // 调用方法 add_sized
                    [220.0, 18.0], // 执行语句
                    egui::Slider::new(&mut speed, 1.0..=20.0) // 字段/参数 egui
                        .step_by(1.0) // 调用方法 step_by
                        .show_value(false), // 调用方法 show_value
                ) // 结束代码块
                .changed() // 调用方法 changed
            { // 开始代码块
                ctx.cfg.mouse.cursor_speed = speed.round().clamp(1.0, 20.0) as u8; // 赋值 ctx.cfg.mouse.cursor_...
            } // 结束代码块
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "{} / 20（系统 {}）", // 执行语句
                    ctx.cfg.mouse.cursor_speed, snap.os.speed // 执行语句
                )) // 执行语句
                .size(10.0) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("双击速度").size(11.0).color(theme::text())); // 执行语句
            let mut ms = ctx.cfg.mouse.double_click_ms.clamp(200, 900) as f32; // 声明可变变量 ms
            if ui // 条件判断
                .add_sized( // 调用方法 add_sized
                    [220.0, 18.0], // 执行语句
                    egui::Slider::new(&mut ms, 200.0..=900.0) // 字段/参数 egui
                        .step_by(10.0) // 调用方法 step_by
                        .suffix(" ms"), // 调用方法 suffix
                ) // 结束代码块
                .changed() // 调用方法 changed
            { // 开始代码块
                ctx.cfg.mouse.double_click_ms = ms.round() as u16; // 赋值 ctx.cfg.mouse.double_...
            } // 结束代码块
            ui.label( // 执行语句
                RichText::new(format!("系统 {} ms", snap.os.double_click_ms)) // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("滚轮行数").size(11.0).color(theme::text())); // 执行语句
            let mut lines = ctx.cfg.mouse.scroll_lines; // 声明可变变量 lines
            egui::ComboBox::from_id_salt("mouse_scroll_lines") // 字段/参数 egui
                .selected_text(if lines == 0 { // 调用方法 selected_text
                    "一次滚动一屏".to_string() // 执行语句
                } else { // 否则分支
                    format!("{lines} 行") // 格式化字符串
                }) // 结束代码块
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    for n in 1..=20u16 { // 遍历循环
                        ui.selectable_value(&mut lines, n, format!("{n} 行")); // 执行语句
                    } // 结束代码块
                    ui.selectable_value(&mut lines, 0, "一次滚动一屏"); // 执行语句
                }); // 结束代码块
            ctx.cfg.mouse.scroll_lines = lines; // 赋值 ctx.cfg.mouse.scroll_...
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "系统 {}", // 执行语句
                    if snap.os.scroll_lines == 0 { // 条件判断
                        "一屏".to_string() // 执行语句
                    } else { // 否则分支
                        format!("{} 行", snap.os.scroll_lines) // 格式化字符串
                    } // 结束代码块
                )) // 执行语句
                .size(10.0) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(10.0); // 执行语句
        if ui_kit::primary_button(ui, "应用 Windows 鼠标设置", false).clicked() { // 条件判断
            apply_os = true; // 赋值 apply_os
        } // 结束代码块
    }); // 结束代码块

    if apply_perf { // 条件判断
        ctx.actions.push(PageAction::ApplyMousePerformance); // 执行语句
    } // 结束代码块
    if apply_os { // 条件判断
        ctx.actions.push(PageAction::ApplyMouseOs); // 执行语句
    } // 结束代码块
} // 结束代码块

fn performance_dirty(snap: &MouseSnapshot, cfg: &MouseCfg) -> bool { // 定义函数 performance_dirty
    if !snap.health_ok() { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    snap.report_rate != cfg.report_rate || snap.xy.0 != cfg.xy[0] || snap.xy.1 != cfg.xy[1] // 执行语句
} // 结束代码块

// ---- keys ------------------------------------------------------------------（中文说明）

fn keys_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 keys_tab
    let snap = ctx.view.mouse.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    // 首次进入按键页时，如果本地仍是默认矩阵，就先继承设备当前矩阵，
    // 这样已有宏绑定不会被误显示成「按键关闭」，原样应用也不会覆盖。
    if ready && ctx.cfg.mouse.matrix == MouseCfg::default().matrix { // 条件判断
        ctx.cfg.mouse.matrix = snap.matrix.clone(); // 赋值 ctx.cfg.mouse.matrix
    } // 结束代码块
    let mut apply = false; // 声明可变变量 apply
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "按键分配"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if matrix_dirty(&snap, &ctx.cfg.mouse) { // 条件判断
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else if ready { // 否则若满足条件
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "前 7 个按键与官方「按键分配」一致：支持鼠标动作、DPI、多媒体、\
                 快捷键、Windows 与火力键，也可绑定键盘单键；写入时会完整回写 \
                 16 项矩阵，滚轮上 / 下等固定项保持不变。", // 执行语句
            ) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        let macro_keys: Vec<String> = (0..7) // 绑定变量 macro_keys
            .filter(|i| { // 按条件过滤
                snap.matrix // 执行语句
                    .get(*i) // 调用方法 get
                    .map(|item| item[0] == 0x09) // 映射转换值
                    .unwrap_or(false) // 调用方法 unwrap_or
            }) // 结束代码块
            .map(|i| (i + 1).to_string()) // 映射转换值
            .collect(); // 收集为集合
        if ready && !macro_keys.is_empty() { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "注意：按键 {} 当前为宏绑定。本页不支持编辑宏，应用按键分配会覆盖这些宏；\
                     需要保留或修改宏请使用官方驱动。", // 执行语句
                    macro_keys.join(" / ") // 执行语句
                )) // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::amber()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        ui.add_space(10.0); // 执行语句
        for i in 0..7 { // 遍历循环
            ui.horizontal(|ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(format!("按键 {}", i + 1)) // 执行语句
                        .size(11.5) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                ui.add_space(4.0); // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &binding_label(&ctx.cfg.mouse.matrix[i]), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    let mut current = ctx.cfg.mouse.matrix[i]; // 声明可变变量 current
                    if binding_combo(ui, i, &mut current) { // 条件判断
                        ctx.cfg.mouse.matrix[i] = current; // 赋值 ctx.cfg.mouse.matrix[i]
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
            ui.add_space(6.0); // 执行语句
        } // 结束代码块
        ui.add_space(4.0); // 执行语句
        ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
            ui.label( // 执行语句
                RichText::new("固定项（只读）") // 执行语句
                    .size(9.5) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            let matrix = ctx.cfg.mouse.matrix16(); // 绑定变量 matrix
            for (idx, name) in [(14usize, "滚轮上"), (15usize, "滚轮下")] { // 遍历循环
                ui_kit::kv_row(ui, name, &binding_label(&matrix[idx]), theme::faint()); // 字段/参数 ui_kit
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(10.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !ctx.mouse_applying; // 绑定变量 can
            if ui // 条件判断
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用按键分配", false)) // 调用方法 add_enabled_ui
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                apply = true; // 赋值 apply
            } // 结束代码块
            if ctx.mouse_applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber())); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        if let Some((ok, msg)) = ctx.mouse_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(10.0).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(12.0); // 执行语句
    ui_kit::notice_card( // 字段/参数 ui_kit
        ui, // 传入或列举 ui
        theme::amber(), // 字段/参数 theme
        "宏 / 压枪管理暂未接入", // 执行语句
        "官方驱动还有「宏」与「压枪管理」菜单：宏写入使用的 0x13 协议与 128 字节数据格式\
         尚未验证，压枪管理依赖游戏配置数据，本版本不提供空壳按钮。快捷键、多媒体、\
         Windows 与火力键已在「按键」页支持；需要宏 / 压枪请使用官方驱动。", // 执行语句
        None, // 空选项值
    ); // 执行语句
    if apply { // 条件判断
        ctx.actions.push(PageAction::ApplyMouseMatrix); // 执行语句
    } // 结束代码块
} // 结束代码块

fn binding_combo(ui: &mut egui::Ui, index: usize, current: &mut [u8; 4]) -> bool { // 定义函数 binding_combo
    let mut changed = false; // 声明可变变量 changed
    egui::ComboBox::from_id_salt(("mouse_binding", index)) // 字段/参数 egui
        .selected_text(RichText::new(binding_label(current)).size(10.0)) // 调用方法 selected_text
        .width(150.0) // 调用方法 width
        .show_ui(ui, |ui| { // 调用方法 show_ui
            for (group, actions) in MOUSE_ACTION_GROUPS { // 遍历循环
                ui.label(RichText::new(*group).size(9.0).color(theme::faint())); // 执行语句
                for (label, bytes) in *actions { // 遍历循环
                    if ui.selectable_label(*current == *bytes, *label).clicked() { // 条件判断
                        *current = *bytes; // 赋值 *current
                        changed = true; // 赋值 changed
                    } // 结束代码块
                } // 结束代码块
                ui.separator(); // 执行语句
            } // 结束代码块
            ui.label(RichText::new("键盘单键").size(9.0).color(theme::faint())); // 执行语句
            for (label, usage) in SINGLE_KEYS { // 遍历循环
                let bytes = [0x00, 0x00, *usage, 0x00]; // 绑定变量 bytes
                if ui // 条件判断
                    .selectable_label(*current == bytes, format!("键盘 {label}")) // 调用方法 selectable_label
                    .clicked() // 调用方法 clicked
                { // 开始代码块
                    *current = bytes; // 赋值 *current
                    changed = true; // 赋值 changed
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块
    changed // 执行语句
} // 结束代码块

fn matrix_dirty(snap: &MouseSnapshot, cfg: &MouseCfg) -> bool { // 定义函数 matrix_dirty
    if !snap.health_ok() { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    let matrix = cfg.matrix16(); // 绑定变量 matrix
    (0..7).any(|i| matrix[i] != snap.matrix.get(i).copied().unwrap_or_default()) // 执行语句
} // 结束代码块

// ---- profile ---------------------------------------------------------------（中文说明：文件）

fn profile_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 profile_tab
    let snap = ctx.view.mouse.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    let mut switch: Option<u8> = None; // 声明可变变量 switch
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "设备配置"); // 字段/参数 ui_kit
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "EM915 内置 6 个配置；切换后由鼠标固件加载对应 DPI / 灯效 / 按键设置。\
                 页面数据会在下一次采样时刷新。", // 执行语句
            ) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        let current = snap.profile.max(1).min(6) as usize - 1; // 绑定变量 current
        if let Some(idx) = ui_kit::segmented(ui, &["1", "2", "3", "4", "5", "6"], current) { // 模式匹配条件分支
            switch = Some(idx as u8 + 1); // 赋值 switch
        } // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new(format!("设备当前配置：{}", snap.profile.max(1))) // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        if let Some((ok, msg)) = ctx.mouse_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(10.0).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(12.0); // 执行语句

    let mut save_profile = false; // 声明可变变量 save_profile
    let mut apply_name: Option<String> = None; // 声明可变变量 apply_name
    let mut delete_name: Option<String> = None; // 声明可变变量 delete_name
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "本机配置"); // 字段/参数 ui_kit
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "本机配置保存 DPI / 灯效 / 回报率 / X-Y / 按键与 Windows 鼠标设置；\
                 切换只更新本地，仍需到各页手动下发。", // 执行语句
            ) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.add( // 执行语句
                egui::TextEdit::singleline(&mut ctx.cfg.mouse.active_profile) // 字段/参数 egui
                    .hint_text("配置名称") // 调用方法 hint_text
                    .desired_width(180.0), // 调用方法 desired_width
            ); // 执行语句
            if ui_kit::primary_button(ui, "保存当前配置", false).clicked() { // 条件判断
                save_profile = true; // 赋值 save_profile
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        if ctx.cfg.mouse.profiles.is_empty() { // 条件判断
            ui.label( // 执行语句
                RichText::new("暂无本机配置。") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        for profile in ctx.cfg.mouse.profiles.clone() { // 遍历循环
            profile_row(ui, &profile, &mut apply_name, &mut delete_name); // 调用 profile_row
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(12.0); // 执行语句

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "设备信息与维护"); // 字段/参数 ui_kit
        ui.add_space(6.0); // 执行语句
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "型号", // 执行语句
            if snap.name.is_empty() { // 条件判断
                "USB Gaming Mouse" // 执行语句
            } else { // 否则分支
                &snap.name // 执行语句
            }, // 结束代码块
            theme::text(), // 字段/参数 theme
        ); // 执行语句
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "HID 版本", // 执行语句
            if snap.hid_version.is_empty() { // 条件判断
                "n/a" // 执行语句
            } else { // 否则分支
                &snap.hid_version // 执行语句
            }, // 结束代码块
            theme::subtext(), // 字段/参数 theme
        ); // 执行语句
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "VID / PID", // 执行语句
            &format!("{:04X} / {:04X}", snap.vid, snap.pid), // 执行语句
            theme::subtext(), // 字段/参数 theme
        ); // 执行语句
        ui_kit::kv_row(ui, "接口", "UsagePage FF00 / MI_02", theme::subtext()); // 字段/参数 ui_kit
        ui.add_space(8.0); // 执行语句
        ui_kit::card_title(ui, "恢复出厂设置"); // 字段/参数 ui_kit
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "与官方驱动同款：写入出厂默认回报率 / X-Y / DPI / 颜色 / 灯效 / 按键矩阵，\
                 并把 Windows 指针、双击与滚轮恢复默认值。", // 执行语句
            ) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        let confirm_id = egui::Id::new("hardware.mouse.factory_reset_confirm"); // 绑定变量 confirm_id
        let confirmed = ui.data(|d| d.get_temp::<bool>(confirm_id)).unwrap_or(false); // 绑定变量 confirmed
        let mut next_confirmed = confirmed; // 声明可变变量 next_confirmed
        let mut do_reset = false; // 声明可变变量 do_reset
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !ctx.mouse_applying; // 绑定变量 can
            if confirmed { // 条件判断
                if ui // 条件判断
                    .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "确认恢复出厂", true)) // 调用方法 add_enabled_ui
                    .inner // 调用方法 inner
                    .clicked() // 调用方法 clicked
                { // 开始代码块
                    do_reset = true; // 赋值 do_reset
                    next_confirmed = false; // 赋值 next_confirmed
                } // 结束代码块
                if ui_kit::ghost_button(ui, "取消").clicked() { // 条件判断
                    next_confirmed = false; // 赋值 next_confirmed
                } // 结束代码块
                ui.label( // 执行语句
                    RichText::new("鼠标当前配置会被出厂默认值覆盖，再次点击确认。") // 执行语句
                        .size(9.5) // 调用方法 size
                        .color(theme::amber()), // 调用方法 color
                ); // 执行语句
            } else if ui // 否则若满足条件
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "恢复出厂设置", true)) // 调用方法 add_enabled_ui
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                next_confirmed = true; // 赋值 next_confirmed
            } // 结束代码块
            if ctx.mouse_applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber())); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        if do_reset { // 条件判断
            ctx.actions.push(PageAction::ResetMouseFactory); // 执行语句
        } // 结束代码块
        ui.data_mut(|d| d.insert_temp(confirm_id, next_confirmed)); // 执行语句
        ui.add_space(6.0); // 执行语句
        ui_kit::notice_card( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            theme::amber(), // 字段/参数 theme
            "固件升级请在官方驱动中操作", // 执行语句
            "本程序不调用刷机与固件复位命令，避免把鼠标置于无法恢复的状态。", // 执行语句
            None, // 空选项值
        ); // 执行语句
    }); // 结束代码块

    if let Some(profile) = switch { // 模式匹配条件分支
        if ready && !ctx.mouse_applying { // 条件判断
            ctx.actions.push(PageAction::ApplyMouseProfile(profile)); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if save_profile { // 条件判断
        let name = ctx.cfg.mouse.active_profile.trim().to_string(); // 绑定变量 name
        if !name.is_empty() { // 条件判断
            ctx.cfg.mouse.save_profile(&name); // 执行语句
            ctx.actions.push(PageAction::Save); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if let Some(name) = apply_name { // 模式匹配条件分支
        if ctx.cfg.mouse.load_profile(&name) { // 条件判断
            ctx.actions.push(PageAction::Save); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if let Some(name) = delete_name { // 模式匹配条件分支
        ctx.cfg.mouse.profiles.retain(|p| p.name != name); // 执行语句
        if ctx.cfg.mouse.active_profile == name { // 条件判断
            ctx.cfg.mouse.active_profile.clear(); // 执行语句
        } // 结束代码块
        ctx.actions.push(PageAction::Save); // 执行语句
    } // 结束代码块
} // 结束代码块

fn profile_row( // 定义函数 profile_row
    ui: &mut egui::Ui, // 字段/参数 ui
    profile: &MouseProfileCfg, // 字段/参数 profile
    apply_name: &mut Option<String>, // 字段/参数 apply_name
    delete_name: &mut Option<String>, // 字段/参数 delete_name
) { // 执行语句
    ui.horizontal(|ui| { // 执行语句
        ui.label( // 执行语句
            RichText::new(&profile.name) // 执行语句
                .size(11.5) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::text()), // 调用方法 color
        ); // 执行语句
        ui_kit::badge( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            &format!("DPI {} 档", profile.dpi.len().min(6)), // 执行语句
            theme::extreme(), // 字段/参数 theme
            theme::subtext(), // 字段/参数 theme
        ); // 执行语句
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
            if ui_kit::ghost_button(ui, "删除").clicked() { // 条件判断
                *delete_name = Some(profile.name.clone()); // 赋值 *delete_name
            } // 结束代码块
            if ui_kit::small_button(ui, "应用").clicked() { // 条件判断
                *apply_name = Some(profile.name.clone()); // 赋值 *apply_name
            } // 结束代码块
        }); // 结束代码块
    }); // 结束代码块
    ui.add_space(4.0); // 执行语句
} // 结束代码块
