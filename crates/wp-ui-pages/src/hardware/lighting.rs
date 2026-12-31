//! 灯效 & Aura Sync：效果模式、颜色、亮度 / 速度、异步下发。
//!
//! 预览条是自绘键盘剪影示意，不代表真实灯珠排布；
//! 下发失败只显示服务返回的原因，不做乐观假设。

use super::HwCtx; // 引入模块 super::HwCtx
use crate::PageAction; // 引入模块 crate::PageAction
use wp_ui_kit::{kit as ui_kit, theme}; // 引入模块 wp_ui_kit::
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Color32, Layout, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2}; // 引入模块 egui::

const PRESETS: [(&str, &str); 6] = [ // 定义常量 PRESETS
    ("#2F4BFF", "靛蓝"), // 执行语句
    ("#7A5CFF", "紫"), // 执行语句
    ("#0E9F6E", "薄荷"), // 执行语句
    ("#E5A54B", "琥珀"), // 执行语句
    ("#F2557A", "玫红"), // 执行语句
    ("#3ED9A4", "青绿"), // 执行语句
]; // 执行语句

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    let ready = ctx.view.aura_ready(); // 绑定变量 ready
    let device_n = ctx.view.devices().len(); // 绑定变量 device_n
    let leds = ctx.view.aura.led_count; // 绑定变量 leds

    ui.add_space(2.0); // 执行语句
    ui_kit::page_title( // 字段/参数 ui_kit
        ui, // 传入或列举 ui
        "灯效 & Aura Sync", // 执行语句
        &format!("官方 Aura COM · {device_n} 台设备 / {leds} 灯珠"), // 执行语句
    ); // 执行语句
    ui.add_space(12.0); // 执行语句

    let mut retry = false; // 声明可变变量 retry
    if !ready { // 条件判断
        let note = ctx // 绑定变量 note
            .view // 调用方法 view
            .aura_note() // 调用方法 aura_note
            .unwrap_or_else(|| "Aura 服务不可用：尚未探测到 AsRogAuraService。".to_string()); // 调用方法 unwrap_or_else
        if ui_kit::notice_card(ui, theme::amber(), "Aura 服务不可用", &note, Some("重试")) { // 条件判断
            retry = true; // 赋值 retry
        } // 结束代码块
        ui.add_space(12.0); // 执行语句
    } // 结束代码块

    ui.add_enabled_ui(ready, |ui| { // 执行语句
        preview_card(ctx, ui); // 调用 preview_card
        ui.add_space(12.0); // 执行语句
        devices_card(ctx, ui); // 调用 devices_card
        ui.add_space(12.0); // 执行语句

        if ctx.compact { // 条件判断
            modes_card(ctx, ui); // 调用 modes_card
            ui.add_space(12.0); // 执行语句
            params_card(ctx, ui); // 调用 params_card
        } else { // 否则分支
            let total = ui.available_width(); // 绑定变量 total
            let gap = 12.0; // 绑定变量 gap
            let lw = ((total - gap) * 0.58).max(280.0); // 绑定变量 lw
            let rw = (total - gap - lw).max(260.0); // 绑定变量 rw
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
                ui.allocate_ui_with_layout( // 执行语句
                    Vec2::new(lw, 0.0), // 执行语句
                    Layout::top_down(Align::Min), // 执行语句
                    |ui| { // 执行语句
                        ui.set_width(lw); // 执行语句
                        modes_card(ctx, ui); // 调用 modes_card
                    }, // 结束代码块
                ); // 执行语句
                ui.add_space(gap); // 执行语句
                ui.allocate_ui_with_layout( // 执行语句
                    Vec2::new(rw, 0.0), // 执行语句
                    Layout::top_down(Align::Min), // 执行语句
                    |ui| { // 执行语句
                        ui.set_width(rw); // 执行语句
                        params_card(ctx, ui); // 调用 params_card
                    }, // 结束代码块
                ); // 执行语句
            }); // 结束代码块
        } // 结束代码块

        ui.add_space(12.0); // 执行语句
        apply_row(ctx, ui); // 调用 apply_row
    }); // 结束代码块

    if retry { // 条件判断
        ctx.actions.push(PageAction::RefreshHardware); // 执行语句
    } // 结束代码块

    ui.add_space(10.0); // 执行语句
    ui.label( // 执行语句
        RichText::new( // 执行语句
            "回写 XML 的 funcid 必须为 1；写前解除独占、写完还 1，否则 Armoury Crate 自己的灯效页会失联。首次下发前已自动备份状态。", // 执行语句
        ) // 结束代码块
        .size(9.5) // 调用方法 size
        .color(theme::faint()), // 调用方法 color
    ); // 执行语句
} // 结束代码块

// ---- per-device switches ----------------------------------------------------（中文说明）

fn devices_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 devices_card
    let devices = ctx.view.devices().to_vec(); // 绑定变量 devices
    let mut toggle: Option<(String, bool)> = None; // 声明可变变量 toggle
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "逐设备灯光"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                let off = devices // 绑定变量 off
                    .iter() // 调用方法 iter
                    .filter(|d| { // 按条件过滤
                        ctx.view.aura.switchable_devices.contains(&d.key()) // 执行语句
                            && !ctx.cfg.lighting.device_enabled(&d.key()) // 执行语句
                    }) // 结束代码块
                    .count(); // 调用方法 count
                let badge_text = if off == 0 { // 绑定变量 badge_text
                    "全部开启".to_string() // 执行语句
                } else { // 否则分支
                    format!("{off} 台熄灭") // 格式化字符串
                }; // 结束代码块
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &badge_text, // 执行语句
                    if off == 0 { // 条件判断
                        theme::mint_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::amber_soft() // 字段/参数 theme
                    }, // 结束代码块
                    if off == 0 { // 条件判断
                        theme::mint() // 字段/参数 theme
                    } else { // 否则分支
                        theme::amber() // 字段/参数 theme
                    }, // 结束代码块
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        if devices.is_empty() { // 条件判断
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::subtext(), // 字段/参数 theme
                "没有可控制的设备", // 执行语句
                "Aura 服务尚未返回设备清单。", // 执行语句
                None, // 空选项值
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块
        for d in devices.iter() { // 遍历循环
            let key = d.key(); // 绑定变量 key
            let switchable = ctx.view.aura.switchable_devices.contains(&key); // 绑定变量 switchable
            let mut on = ctx.cfg.lighting.device_enabled(&key); // 声明可变变量 on
            ui.horizontal(|ui| { // 执行语句
                ui.label(RichText::new(d.display_name()).size(11.0).color(if on { // 执行语句
                    theme::text() // 字段/参数 theme
                } else { // 否则分支
                    theme::faint() // 字段/参数 theme
                })); // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("{} 灯珠", d.leds), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
                if !switchable { // 条件判断
                    ui_kit::badge(ui, "不可独立控制", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } // 结束代码块
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    if ui // 条件判断
                        .add_enabled_ui(switchable, |ui| ui_kit::switch(ui, &mut on)) // 调用方法 add_enabled_ui
                        .inner // 调用方法 inner
                        .changed() // 调用方法 changed
                    { // 开始代码块
                        toggle = Some((key.clone(), on)); // 赋值 toggle
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
            ui.add_space(4.0); // 执行语句
        } // 结束代码块
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "开关按设备映射到 Aura Group S0 的 LED 节点；关闭即软件熄灭该设备，其他设备保持当前效果。\
                 没有 LED 节点的设备会标为「不可独立控制」，不会假装已断电。", // 执行语句
            ) // 结束代码块
            .size(9.3) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
    if let Some((key, on)) = toggle { // 模式匹配条件分支
        ctx.cfg.lighting.set_device_enabled(&key, on); // 执行语句
        ctx.actions.push(PageAction::Save); // 执行语句
        ctx.actions.push(PageAction::ApplyAura); // 执行语句
    } // 结束代码块
} // 结束代码块

// ---- preview ----------------------------------------------------------------（中文说明）

fn preview_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 preview_card
    let mode = ctx // 绑定变量 mode
        .view // 调用方法 view
        .aura // 调用方法 aura
        .active_mode // 调用方法 active_mode
        .clone() // 克隆数据
        .unwrap_or_else(|| "未知模式".to_string()); // 调用方法 unwrap_or_else
    let read_hex = ctx.view.aura.active_color.clone(); // 绑定变量 read_hex
    let read_color = read_hex.as_deref().map(ui_kit::parse_hex); // 绑定变量 read_color
    // 灯效关闭时服务返回的 HSL 全 0（实测本机 `isenabled=0`），不能把这当成
    // 「当前是纯黑」——否则预览条整块发黑，看起来像渲染坏了。
    let dark_read = read_color // 绑定变量 dark_read
        .map(|c| c.r() < 6 && c.g() < 6 && c.b() < 6) // 映射转换值
        .unwrap_or(true); // 调用方法 unwrap_or
    let hex = if dark_read { // 绑定变量 hex
        ctx.cfg.lighting.color.clone() // 执行语句
    } else { // 否则分支
        read_hex.clone().unwrap_or_default() // 执行语句
    }; // 结束代码块
    let color = ui_kit::parse_hex(&hex); // 绑定变量 color
    let bright = ctx.view.aura.brightness.max(1); // 绑定变量 bright
    let leds = ctx.view.aura.led_count; // 绑定变量 leds

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "灯效预览"); // 字段/参数 ui_kit
            ui.label( // 执行语句
                RichText::new(format!("{mode} · {bright}% 亮度")) // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::mono(ui, &ui_kit::to_hex(color), 10.0, theme::subtext()); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        if dark_read { // 条件判断
            ui.add_space(4.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("灯效当前为关闭态（服务报 HSL 全 0）· 预览显示的是待下发配置") // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::amber()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        ui.add_space(8.0); // 执行语句
        preview_band(ui, ctx, color); // 调用 preview_band
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new(format!("预览为示意，真实灯珠数 {leds}")) // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    if ctx.view.aura.exclusive { // 条件判断
                        "当前独占" // 执行语句
                    } else { // 否则分支
                        "未独占" // 执行语句
                    }, // 结束代码块
                    if ctx.view.aura.exclusive { // 条件判断
                        theme::amber_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::extreme() // 字段/参数 theme
                    }, // 结束代码块
                    if ctx.view.aura.exclusive { // 条件判断
                        theme::amber() // 字段/参数 theme
                    } else { // 否则分支
                        theme::subtext() // 字段/参数 theme
                    }, // 结束代码块
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn preview_band(ui: &mut egui::Ui, ctx: &HwCtx, color: Color32) { // 定义函数 preview_band
    let w = ui.available_width(); // 绑定变量 w
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 108.0), Sense::hover()); // 解构绑定变量
    let p = ui.painter(); // 绑定变量 p

    let mut mesh = egui::Mesh::default(); // 声明可变变量 mesh
    mesh.colored_vertex(rect.left_top(), Color32::from_rgb(0x0B, 0x13, 0x22)); // 执行语句
    mesh.colored_vertex(rect.right_top(), Color32::from_rgb(0x08, 0x0F, 0x1B)); // 执行语句
    mesh.colored_vertex(rect.left_bottom(), Color32::from_rgb(0x03, 0x06, 0x0C)); // 执行语句
    mesh.colored_vertex(rect.right_bottom(), Color32::from_rgb(0x04, 0x08, 0x10)); // 执行语句
    mesh.add_triangle(0, 1, 2); // 执行语句
    mesh.add_triangle(1, 3, 2); // 执行语句
    p.add(egui::Shape::mesh(mesh)); // 执行语句
    p.rect_stroke( // 执行语句
        rect, // 传入或列举 rect
        Rounding::same(12.0), // 执行语句
        Stroke::new(1.0_f32, ui_kit::with_alpha(color, 55)), // 执行语句
    ); // 执行语句
    // 四角 HUD 短刻线。
    for (corner, dx, dy) in [ // 遍历循环
        (rect.left_top(), 1.0, 1.0), // 执行语句
        (rect.right_top(), -1.0, 1.0), // 执行语句
        (rect.left_bottom(), 1.0, -1.0), // 执行语句
        (rect.right_bottom(), -1.0, -1.0), // 执行语句
    ] { // 执行语句
        let c = ui_kit::with_alpha(color, 70); // 绑定变量 c
        p.line_segment( // 执行语句
            [corner, egui::pos2(corner.x + 12.0 * dx, corner.y)], // 执行语句
            Stroke::new(1.0_f32, c), // 执行语句
        ); // 执行语句
        p.line_segment( // 执行语句
            [corner, egui::pos2(corner.x, corner.y + 12.0 * dy)], // 执行语句
            Stroke::new(1.0_f32, c), // 执行语句
        ); // 执行语句
    } // 结束代码块

    // 键盘剪影：5 排键帽 + 底边灯带。不是精确按键映射，只传达「整机灯效」。
    let kb_w = (rect.width() * 0.82) // 绑定变量 kb_w
        .clamp(280.0, 860.0) // 调用方法 clamp
        .min(rect.width() - 40.0); // 调用方法 min
    let kb_h = 62.0; // 绑定变量 kb_h
    let kb = Rect::from_center_size( // 绑定变量 kb
        Pos2::new(rect.center().x, rect.center().y + 2.0), // 执行语句
        Vec2::new(kb_w, kb_h), // 执行语句
    ); // 执行语句
    p.rect_filled( // 执行语句
        kb.expand(7.0), // 执行语句
        Rounding::same(12.0), // 执行语句
        ui_kit::with_alpha(color, 10), // 字段/参数 ui_kit
    ); // 执行语句
    p.rect_filled(kb, Rounding::same(9.0), Color32::from_rgb(0x08, 0x0D, 0x17)); // 执行语句
    p.rect_stroke( // 执行语句
        kb, // 传入或列举 kb
        Rounding::same(9.0), // 执行语句
        Stroke::new(1.0_f32, ui_kit::with_alpha(color, 78)), // 执行语句
    ); // 执行语句
    let rows: [usize; 5] = [21, 21, 19, 18, 11]; // 绑定变量 rows
    let pad = 7.0; // 绑定变量 pad
    let gap = 1.6; // 绑定变量 gap
    let row_gap = 1.6; // 绑定变量 row_gap
    let key_h = (kb.height() - pad * 2.0 - row_gap * 4.0) / 5.0; // 绑定变量 key_h
    for (ri, n) in rows.iter().enumerate() { // 遍历循环
        let key_w = (kb.width() - pad * 2.0 - gap * (*n as f32 - 1.0)) / *n as f32; // 绑定变量 key_w
        let y = kb.top() + pad + ri as f32 * (key_h + row_gap); // 绑定变量 y
        for i in 0..*n { // 遍历循环
            let x = kb.left() + pad + i as f32 * (key_w + gap); // 绑定变量 x
            let kr = Rect::from_min_size(Pos2::new(x, y), Vec2::new(key_w, key_h)); // 绑定变量 kr
            let wave = ((i as f32 * 0.73 + ri as f32 * 1.91).sin() * 0.5 + 0.5).powf(2.2); // 绑定变量 wave
            let glow_mix = 0.12 + wave * 0.78; // 绑定变量 glow_mix
            let base = Color32::from_rgb(0x18, 0x20, 0x2E); // 绑定变量 base
            let key_color = ui_kit::lerp_color(base, color, glow_mix); // 绑定变量 key_color
            if wave > 0.55 { // 条件判断
                p.rect_filled( // 执行语句
                    kr.expand(1.5), // 执行语句
                    Rounding::same(2.4), // 执行语句
                    ui_kit::with_alpha(color, 18), // 字段/参数 ui_kit
                ); // 执行语句
            } // 结束代码块
            p.rect_filled(kr, Rounding::same(2.0), key_color); // 执行语句
            p.line_segment( // 执行语句
                [kr.left_top(), kr.right_top()], // 执行语句
                Stroke::new(0.8_f32, ui_kit::with_alpha(Color32::WHITE, 20)), // 执行语句
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块
    // 底部灯带：三层柔光模拟 Aura 漫反射。
    for (offset, alpha) in [(0.0, 90), (2.0, 46), (4.5, 20)] { // 遍历循环
        p.line_segment( // 执行语句
            [ // 开始代码块
                egui::pos2(kb.left() + 10.0, kb.bottom() + offset), // 字段/参数 egui
                egui::pos2(kb.right() - 10.0, kb.bottom() + offset), // 字段/参数 egui
            ], // 结束代码块
            Stroke::new(1.6_f32, ui_kit::with_alpha(color, alpha)), // 执行语句
        ); // 执行语句
    } // 结束代码块

    let devices = ctx.view.devices().len(); // 绑定变量 devices
    p.text( // 执行语句
        Pos2::new(rect.left() + 12.0, rect.bottom() - 9.0), // 执行语句
        egui::Align2::LEFT_BOTTOM, // 字段/参数 egui
        "HUD · AURA COM PREVIEW", // 执行语句
        egui::FontId::monospace(8.5), // 字段/参数 egui
        ui_kit::with_alpha(Color32::WHITE, 110), // 字段/参数 ui_kit
    ); // 执行语句
    p.text( // 执行语句
        Pos2::new(rect.right() - 12.0, rect.bottom() - 9.0), // 执行语句
        egui::Align2::RIGHT_BOTTOM, // 字段/参数 egui
        format!("{} LEDS / {} DEVICES", ctx.view.aura.led_count, devices), // 格式化字符串
        egui::FontId::monospace(8.5), // 字段/参数 egui
        ui_kit::with_alpha(Color32::WHITE, 110), // 字段/参数 ui_kit
    ); // 执行语句
} // 结束代码块

// ---- modes ------------------------------------------------------------------（中文说明）

fn modes_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 modes_card
    let modes = ctx.view.modes(); // 绑定变量 modes
    let current = ctx.cfg.lighting.mode; // 绑定变量 current
    let mut pick: Option<u32> = None; // 声明可变变量 pick

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "效果模式"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(format!("{} 种", modes.len())) // 执行语句
                        .size(9.5) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        if modes.is_empty() { // 条件判断
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::subtext(), // 字段/参数 theme
                "没有可用模式", // 执行语句
                "Aura 服务没有返回 get_QueryAllDeviceCap 的模式表。", // 执行语句
                None, // 空选项值
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块
        let gap = 8.0; // 绑定变量 gap
        let cols = 2usize; // 绑定变量 cols
        let w = ((ui.available_width() - gap) / cols as f32).max(110.0); // 绑定变量 w
        let rows = (modes.len() + cols - 1) / cols; // 绑定变量 rows
        for r in 0..rows { // 遍历循环
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
                for j in 0..cols { // 遍历循环
                    let idx = r * cols + j; // 绑定变量 idx
                    let Some(m) = modes.get(idx) else { break }; // 绑定变量 Some
                    if j > 0 { // 条件判断
                        ui.add_space(gap); // 执行语句
                    } // 结束代码块
                    let sel = m.key == current; // 绑定变量 sel
                    ui.allocate_ui_with_layout( // 执行语句
                        Vec2::new(w, 0.0), // 执行语句
                        Layout::top_down(Align::Min), // 执行语句
                        |ui| { // 执行语句
                            ui.set_width(w); // 执行语句
                            let text = RichText::new(&m.name).size(11.5).color(if sel { // 绑定变量 text
                                Color32::WHITE // 执行语句
                            } else { // 否则分支
                                theme::text() // 字段/参数 theme
                            }); // 结束代码块
                            let fill = if sel { // 绑定变量 fill
                                theme::accent() // 字段/参数 theme
                            } else { // 否则分支
                                theme::extreme() // 字段/参数 theme
                            }; // 结束代码块
                            let resp = ui.add( // 绑定变量 resp
                                egui::Button::new(text) // 字段/参数 egui
                                    .fill(fill) // 调用方法 fill
                                    .stroke(Stroke::new( // 调用方法 stroke
                                        1.0_f32, // 执行语句
                                        if sel { // 条件判断
                                            theme::accent() // 字段/参数 theme
                                        } else { // 否则分支
                                            theme::border() // 字段/参数 theme
                                        }, // 结束代码块
                                    )) // 执行语句
                                    .rounding(Rounding::same(8.0)) // 调用方法 rounding
                                    .min_size(Vec2::new(w, 32.0)), // 调用方法 min_size
                            ); // 执行语句
                            if resp.clicked() { // 条件判断
                                pick = Some(m.key); // 赋值 pick
                            } // 结束代码块
                            if !m.can_color { // 条件判断
                                ui.add_space(2.0); // 执行语句
                                ui.label( // 执行语句
                                    RichText::new("不支持调色").size(9.0).color(theme::faint()), // 执行语句
                                ); // 执行语句
                            } // 结束代码块
                            ui.add_space(2.0); // 执行语句
                        }, // 结束代码块
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(8.0); // 执行语句
        } // 结束代码块
    }); // 结束代码块

    if let Some(key) = pick { // 模式匹配条件分支
        if ctx.cfg.lighting.mode != key { // 条件判断
            ctx.cfg.lighting.mode = key; // 赋值 ctx.cfg.lighting.mode
            save_edit(ui, ctx); // 调用 save_edit
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

// ---- color / brightness / speed ---------------------------------------------（中文说明）

fn params_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 params_card
    let current = ctx.cfg.lighting.mode; // 绑定变量 current
    let can_speed = ctx // 绑定变量 can_speed
        .view // 调用方法 view
        .modes() // 调用方法 modes
        .iter() // 调用方法 iter
        .find(|m| m.key == current) // 调用方法 find
        .map(|m| m.can_speed) // 映射转换值
        .unwrap_or(true); // 调用方法 unwrap_or
    let can_color = ctx // 绑定变量 can_color
        .view // 调用方法 view
        .modes() // 调用方法 modes
        .iter() // 调用方法 iter
        .find(|m| m.key == current) // 调用方法 find
        .map(|m| m.can_color) // 映射转换值
        .unwrap_or(true); // 调用方法 unwrap_or
    let mut switched = false; // 声明可变变量 switched

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "效果参数"); // 字段/参数 ui_kit
        ui.add_space(7.0); // 执行语句

        ui.label(RichText::new("颜色").size(9.8).color(theme::faint())); // 执行语句
        ui.add_space(3.0); // 执行语句
        let mut chosen: Option<Color32> = None; // 声明可变变量 chosen
        let selected = ui_kit::parse_hex(&ctx.cfg.lighting.color); // 绑定变量 selected
        ui.horizontal(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 7.0; // 赋值 ui.spacing_mut().item...
            for (hex, _) in PRESETS.iter() { // 遍历循环
                let c = ui_kit::parse_hex(hex); // 绑定变量 c
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click()); // 解构绑定变量
                ui.painter().rect_filled(rect, Rounding::same(7.0), c); // 执行语句
                if ui_kit::to_hex(selected) == *hex { // 条件判断
                    ui.painter().rect_stroke( // 执行语句
                        rect.expand(1.5), // 执行语句
                        Rounding::same(8.5), // 执行语句
                        Stroke::new(1.6_f32, theme::accent()), // 执行语句
                    ); // 执行语句
                } // 结束代码块
                if resp.hovered() { // 条件判断
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
                } // 结束代码块
                if resp.clicked() { // 条件判断
                    chosen = Some(c); // 赋值 chosen
                } // 结束代码块
            } // 结束代码块
            ui.add_space(4.0); // 执行语句
            ui.vertical(|ui| { // 执行语句
                ui_kit::mono(ui, &ui_kit::to_hex(selected), 12.0, theme::text()); // 字段/参数 ui_kit
                ui.label(RichText::new("当前主色").size(8.5).color(theme::faint())); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        if let Some(c) = chosen { // 模式匹配条件分支
            ctx.cfg.lighting.color = ui_kit::to_hex(c); // 赋值 ctx.cfg.lighting.color
            save_edit(ui, ctx); // 调用 save_edit
        } // 结束代码块
        if !can_color { // 条件判断
            ui.add_space(3.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("当前模式不支持调色，写入会被 Aura 忽略。") // 执行语句
                    .size(9.0) // 调用方法 size
                    .color(theme::amber()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块

        ui.add_space(10.0); // 执行语句
        let mut brightness = ctx.cfg.lighting.brightness as f32; // 声明可变变量 brightness
        if slider_row(ui, "亮度", &mut brightness, theme::accent()) { // 条件判断
            ctx.cfg.lighting.brightness = brightness.round().clamp(0.0, 100.0) as u8; // 赋值 ctx.cfg.lighting.brig...
            save_edit(ui, ctx); // 调用 save_edit
        } // 结束代码块

        ui.add_space(8.0); // 执行语句
        if can_speed { // 条件判断
            let mut speed = ctx.cfg.lighting.speed as f32; // 声明可变变量 speed
            if slider_row(ui, "速度", &mut speed, theme::mint()) { // 条件判断
                ctx.cfg.lighting.speed = speed.round().clamp(0.0, 100.0) as u8; // 赋值 ctx.cfg.lighting.speed
                save_edit(ui, ctx); // 调用 save_edit
            } // 结束代码块
        } else { // 否则分支
            ui.label(RichText::new("速度").size(9.8).color(theme::faint())); // 执行语句
            ui.label( // 执行语句
                RichText::new("当前模式不支持调速") // 执行语句
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块

        ui.add_space(10.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.vertical(|ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new("写入前解除独占") // 执行语句
                        .size(10.5) // 调用方法 size
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                ui.label( // 执行语句
                    RichText::new("关闭时直接覆盖，可能让 Armoury Crate 失联") // 执行语句
                        .size(8.5) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                let before = ctx.cfg.lighting.exclusive_on_write; // 绑定变量 before
                if ui_kit::switch(ui, &mut ctx.cfg.lighting.exclusive_on_write).clicked() { // 条件判断
                    switched = switched || before != ctx.cfg.lighting.exclusive_on_write; // 赋值 switched
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    }); // 结束代码块

    if switched { // 条件判断
        ctx.actions.push(PageAction::Save); // 执行语句
    } // 结束代码块
} // 结束代码块

fn slider_row(ui: &mut egui::Ui, label: &str, value: &mut f32, color: Color32) -> bool { // 定义函数 slider_row
    ui.horizontal(|ui| { // 执行语句
        ui.label(RichText::new(label).size(9.8).color(theme::faint())); // 执行语句
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
            ui_kit::mono(ui, &format!("{:.0}%", *value), 10.5, theme::subtext()); // 字段/参数 ui_kit
        }); // 结束代码块
    }); // 结束代码块
    ui_kit::coarse_slider(ui, value, 0.0, 100.0, color) // 字段/参数 ui_kit
} // 结束代码块

/// 拖动滑杆时节流保存：最多每 0.4s 落盘一次。
fn save_edit(ui: &egui::Ui, ctx: &mut HwCtx) { // 定义函数 save_edit
    let now = ui.input(|i| i.time); // 绑定变量 now
    let due = ui.data_mut(|d| { // 绑定变量 due
        let last = d.get_temp_mut_or_insert_with(egui::Id::new("hw_light_save_at"), || 0.0_f64); // 绑定变量 last
        if now - *last > 0.4 { // 条件判断
            *last = now; // 赋值 *last
            true // 布尔常量值
        } else { // 否则分支
            false // 布尔常量值
        } // 结束代码块
    }); // 结束代码块
    if due { // 条件判断
        ctx.actions.push(PageAction::Save); // 执行语句
    } // 结束代码块
} // 结束代码块

// ---- apply / refresh --------------------------------------------------------（中文说明：应用、刷新）

fn apply_row(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 apply_row
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.add_enabled_ui(!ctx.applying, |ui| { // 执行语句
                let label = if ctx.applying { // 绑定变量 label
                    "下发中…" // 执行语句
                } else { // 否则分支
                    "应用到全部设备" // 执行语句
                }; // 结束代码块
                if ui_kit::primary_button(ui, label, false).clicked() && !ctx.applying { // 条件判断
                    ctx.actions.push(PageAction::ApplyAura); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            if ui_kit::ghost_button(ui, "刷新读数").clicked() { // 条件判断
                ctx.actions.push(PageAction::RefreshHardware); // 执行语句
            } // 结束代码块
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if ctx.applying { // 条件判断
                    ui_kit::status_pill(ui, "正在写入…", theme::amber()); // 字段/参数 ui_kit
                } else { // 否则分支
                    ui_kit::status_pill(ui, "就绪", theme::mint()); // 字段/参数 ui_kit
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        if let Some((ok, msg)) = &ctx.apply_msg { // 模式匹配条件分支
            ui.add_space(8.0); // 执行语句
            let (tone, title) = if *ok { // 解构绑定变量
                (theme::mint(), "下发成功") // 执行语句
            } else { // 否则分支
                (theme::danger(), "下发失败") // 执行语句
            }; // 结束代码块
            ui_kit::notice_card(ui, tone, title, msg, None); // 字段/参数 ui_kit
        } // 结束代码块
        if ctx.view.aura.exclusive { // 条件判断
            ui.add_space(8.0); // 执行语句
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::amber(), // 字段/参数 theme
                "当前处于独占态", // 执行语句
                "Aura 被独占时 Armoury Crate 自己的灯效页会失联；下发会自动先解除、写完再还 1。", // 执行语句
                None, // 空选项值
            ); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块
