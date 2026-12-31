//! 设备页：本机灯效设备清单 + 选中设备详情 + 风扇通道速览。
//!
//! 诚实降级：温度 / 转速需要 Asusgio3 驱动通道（只有 SYSTEM/Administrators
//! 能打开），本版未接入，所以详情里明说「未接入」而不是填 0。

use super::HwCtx; // 引入模块 super::HwCtx
use wp_domain::contracts::hardware::AuraDevice; // 引入模块 wp_domain::contracts::hardware::AuraD...
use crate::PageAction; // 引入模块 crate::PageAction
use wp_ui_kit::{kit as ui_kit, theme}; // 引入模块 wp_ui_kit::
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Layout, RichText, Sense, Vec2}; // 引入模块 egui::

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    ui.add_space(2.0); // 执行语句
    let devices = ctx.view.devices().to_vec(); // 绑定变量 devices
    let aura_n = devices.len(); // 绑定变量 aura_n
    let leds = ctx.view.aura.led_count; // 绑定变量 leds
    ui_kit::page_title( // 字段/参数 ui_kit
        ui, // 传入或列举 ui
        "设备", // 执行语句
        &format!("本机灯效设备 · 风扇通道 · 接口（{aura_n} 台 / {leds} 灯珠）"), // 执行语句
    ); // 执行语句
    ui.add_space(12.0); // 执行语句

    if ctx.compact { // 条件判断
        list_card(ctx, ui); // 调用 list_card
        ui.add_space(12.0); // 执行语句
        detail_card(ctx, ui); // 调用 detail_card
    } else { // 否则分支
        let total = ui.available_width(); // 绑定变量 total
        let gap = 12.0; // 绑定变量 gap
        let lw = ((total - gap) * 0.62).max(300.0); // 绑定变量 lw
        let rw = (total - gap - lw).max(260.0); // 绑定变量 rw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(lw); // 执行语句
                list_card(ctx, ui); // 调用 list_card
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(rw); // 执行语句
                detail_card(ctx, ui); // 调用 detail_card
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块

    ui.add_space(12.0); // 执行语句
    channels_card(ctx, ui); // 调用 channels_card
} // 结束代码块

// ---- selected index ---------------------------------------------------------（中文说明：索引）

fn selected(ctx: &HwCtx, ui: &egui::Ui) -> usize { // 定义函数 selected
    let n = ctx.view.devices().len(); // 绑定变量 n
    let mut sel = // 声明可变变量 sel
        ui.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::new("hw_dev_sel"), || 0usize)); // 执行语句
    if n == 0 { // 条件判断
        sel = 0; // 赋值 sel
    } else if sel >= n { // 否则若满足条件
        sel = n - 1; // 赋值 sel
    } // 结束代码块
    sel // 执行语句
} // 结束代码块

// ---- device list ------------------------------------------------------------（中文说明：列出）

fn list_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 list_card
    let devices = ctx.view.devices().to_vec(); // 绑定变量 devices
    let mut sel = selected(ctx, ui); // 声明可变变量 sel
    let mut clicked: Option<usize> = None; // 声明可变变量 clicked

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "已连接设备"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("{} 台", devices.len()), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        if devices.is_empty() { // 条件判断
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::amber(), // 字段/参数 theme
                "未发现灯效设备", // 执行语句
                ctx.view // 执行语句
                    .aura_note() // 调用方法 aura_note
                    .unwrap_or_else(|| "Aura 服务尚未返回设备清单。".to_string()) // 调用方法 unwrap_or_else
                    .as_str(), // 调用方法 as_str
                None, // 空选项值
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块
        for (i, d) in devices.iter().enumerate() { // 遍历循环
            if device_row(ctx, ui, d, i == sel) { // 条件判断
                clicked = Some(i); // 赋值 clicked
            } // 结束代码块
            ui.add_space(6.0); // 执行语句
        } // 结束代码块
    }); // 结束代码块

    if let Some(i) = clicked { // 模式匹配条件分支
        sel = i; // 赋值 sel
    } // 结束代码块
    ui.data_mut(|d| { // 执行语句
        *d.get_temp_mut_or_insert_with(egui::Id::new("hw_dev_sel"), || 0usize) = sel; // 赋值 *d.get_temp_mut_or_in...
    }); // 结束代码块
} // 结束代码块

fn device_row(ctx: &mut HwCtx, ui: &mut egui::Ui, d: &AuraDevice, is_sel: bool) -> bool { // 定义函数 device_row
    let h = 58.0; // 绑定变量 h
    let w = ui.available_width(); // 绑定变量 w
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click()); // 解构绑定变量
    let key = d.key(); // 绑定变量 key
    let switchable = ctx.view.aura.switchable_devices.contains(&key); // 绑定变量 switchable
    let mut on = ctx.cfg.lighting.device_enabled(&key); // 声明可变变量 on
    let before = on; // 绑定变量 before
    let switch_rect = egui::Rect::from_min_size( // 绑定变量 switch_rect
        egui::Pos2::new(rect.right() - 43.0, rect.top() + 10.0), // 字段/参数 egui
        Vec2::new(34.0, 19.0), // 执行语句
    ); // 执行语句
    let fill = if is_sel { // 绑定变量 fill
        theme::accent_soft() // 字段/参数 theme
    } else if resp.hovered() { // 否则若满足条件
        theme::extreme() // 字段/参数 theme
    } else { // 否则分支
        theme::card() // 字段/参数 theme
    }; // 结束代码块
    let stroke = if is_sel { // 绑定变量 stroke
        egui::Stroke::new(1.5_f32, theme::accent()) // 字段/参数 egui
    } else { // 否则分支
        egui::Stroke::new(1.0_f32, theme::border()) // 字段/参数 egui
    }; // 结束代码块
    let p = ui.painter(); // 绑定变量 p
    p.rect(rect, egui::Rounding::same(10.0), fill, stroke); // 执行语句

    let icon_rect = // 绑定变量 icon_rect
        egui::Rect::from_min_size(rect.left_top() + Vec2::new(9.0, 10.0), Vec2::splat(30.0)); // 字段/参数 egui
    p.rect_filled(icon_rect, egui::Rounding::same(8.0), theme::accent_soft()); // 执行语句
    p.text( // 执行语句
        icon_rect.center(), // 执行语句
        egui::Align2::CENTER_CENTER, // 字段/参数 egui
        d.icon(), // 执行语句
        egui::FontId::proportional(17.0), // 字段/参数 egui
        theme::accent(), // 字段/参数 theme
    ); // 执行语句

    let name = d.display_name(); // 绑定变量 name
    p.text( // 执行语句
        egui::Pos2::new(icon_rect.right() + 9.0, rect.top() + 12.0), // 字段/参数 egui
        egui::Align2::LEFT_TOP, // 字段/参数 egui
        name, // 传入或列举 name
        egui::FontId::proportional(12.5), // 字段/参数 egui
        theme::text(), // 字段/参数 theme
    ); // 执行语句
    let sub = if d.manufacture.is_empty() { // 绑定变量 sub
        format!("{} · {} 灯珠 · 序号 {}", d.kind, d.leds, d.index) // 格式化字符串
    } else { // 否则分支
        format!("{} · {} 灯珠 · {}", d.kind, d.leds, d.manufacture) // 格式化字符串
    }; // 结束代码块
    p.text( // 执行语句
        egui::Pos2::new(icon_rect.right() + 9.0, rect.top() + 32.0), // 字段/参数 egui
        egui::Align2::LEFT_TOP, // 字段/参数 egui
        sub, // 传入或列举 sub
        egui::FontId::proportional(9.5), // 字段/参数 egui
        theme::faint(), // 字段/参数 theme
    ); // 执行语句

    if !switchable { // 条件判断
        p.text( // 执行语句
            egui::Pos2::new(rect.right() - 48.0, rect.top() + 34.0), // 字段/参数 egui
            egui::Align2::RIGHT_TOP, // 字段/参数 egui
            "不可独立控制", // 执行语句
            egui::FontId::proportional(8.5), // 字段/参数 egui
            theme::faint(), // 字段/参数 theme
        ); // 执行语句
    } // 结束代码块
    let changed = ui_kit::switch_at( // 绑定变量 changed
        ui, // 传入或列举 ui
        switch_rect, // 传入或列举 switch_rect
        egui::Id::new(("hw_dev_switch", &key)), // 字段/参数 egui
        &mut on, // 执行语句
        switchable, // 传入或列举 switchable
    ) // 结束代码块
    .changed() // 调用方法 changed
        && switchable; // 执行语句
    if changed && before != on { // 条件判断
        ctx.cfg.lighting.set_device_enabled(&key, on); // 执行语句
        ctx.actions.push(PageAction::Save); // 执行语句
        ctx.actions.push(PageAction::ApplyAura); // 执行语句
    } // 结束代码块

    if resp.hovered() // 条件判断
        && !switch_rect.contains(ui.input(|i| i.pointer.hover_pos()).unwrap_or_default()) // 执行语句
    { // 开始代码块
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    resp.clicked() // 执行语句
        && !switch_rect.contains(ui.input(|i| i.pointer.interact_pos()).unwrap_or_default()) // 执行语句
} // 结束代码块

// ---- detail -----------------------------------------------------------------（中文说明）

fn detail_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 detail_card
    let devices = ctx.view.devices().to_vec(); // 绑定变量 devices
    let sel = selected(ctx, ui); // 绑定变量 sel
    let mut toggle: Option<(String, bool)> = None; // 声明可变变量 toggle
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "设备详情"); // 字段/参数 ui_kit
        ui.add_space(6.0); // 执行语句
        let Some(d) = devices.get(sel) else { // 绑定变量 Some
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::subtext(), // 字段/参数 theme
                "没有可展示的设备", // 执行语句
                "Aura 服务在线但没有返回任何灯效设备。", // 执行语句
                None, // 空选项值
            ); // 执行语句
            return; // 返回结果
        }; // 结束代码块

        let key = d.key(); // 绑定变量 key
        let switchable = ctx.view.aura.switchable_devices.contains(&key); // 绑定变量 switchable
        let mut on = ctx.cfg.lighting.device_enabled(&key); // 声明可变变量 on
        ui.horizontal(|ui| { // 执行语句
            let (r, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover()); // 解构绑定变量
            ui.painter() // 执行语句
                .rect_filled(r, egui::Rounding::same(9.0), theme::accent_soft()); // 调用方法 rect_filled
            ui.painter().text( // 执行语句
                r.center(), // 执行语句
                egui::Align2::CENTER_CENTER, // 字段/参数 egui
                d.icon(), // 执行语句
                egui::FontId::proportional(19.0), // 字段/参数 egui
                theme::accent(), // 字段/参数 theme
            ); // 执行语句
            ui.vertical(|ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(d.display_name()) // 执行语句
                        .size(13.5) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                ui.label( // 执行语句
                    RichText::new(if d.manufacture.is_empty() { // 执行语句
                        "厂商未报告".to_string() // 执行语句
                    } else { // 否则分支
                        d.manufacture.clone() // 执行语句
                    }) // 结束代码块
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
            if !switchable { // 条件判断
                ui_kit::status_pill(ui, "不可独立控制", theme::subtext()); // 字段/参数 ui_kit
            } else if on { // 否则若满足条件
                ui_kit::status_pill(ui, "灯光开启", theme::mint()); // 字段/参数 ui_kit
            } else { // 否则分支
                ui_kit::status_pill(ui, "灯光已熄灭", theme::amber()); // 字段/参数 ui_kit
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
        ui.add_space(8.0); // 执行语句

        ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
            ui_kit::kv_row(ui, "类型", &d.kind, theme::text()); // 字段/参数 ui_kit
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "厂商", // 执行语句
                if d.manufacture.is_empty() { // 条件判断
                    "n/a" // 执行语句
                } else { // 否则分支
                    d.manufacture.as_str() // 执行语句
                }, // 结束代码块
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "模型", // 执行语句
                if d.model.is_empty() { // 条件判断
                    "n/a" // 执行语句
                } else { // 否则分支
                    d.model.as_str() // 执行语句
                }, // 结束代码块
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row(ui, "灯珠", &format!("{} 颗", d.leds), theme::accent()); // 字段/参数 ui_kit
            let matrix = if d.width > 0 && d.height > 0 { // 绑定变量 matrix
                format!("{} × {}", d.width, d.height) // 格式化字符串
            } else { // 否则分支
                "n/a".to_string() // 执行语句
            }; // 结束代码块
            ui_kit::kv_row(ui, "矩阵", &matrix, theme::subtext()); // 字段/参数 ui_kit
            ui_kit::kv_row(ui, "序号", &format!("#{}", d.index), theme::subtext()); // 字段/参数 ui_kit
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "灯光开关", // 执行语句
                if switchable { // 条件判断
                    if on { // 条件判断
                        "开启" // 执行语句
                    } else { // 否则分支
                        "关闭（软件熄灭）" // 执行语句
                    } // 结束代码块
                } else { // 否则分支
                    "不可独立控制" // 执行语句
                }, // 结束代码块
                if switchable && !on { // 条件判断
                    theme::amber() // 字段/参数 theme
                } else { // 否则分支
                    theme::subtext() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
        }); // 结束代码块

        if !switchable { // 条件判断
            ui.add_space(8.0); // 执行语句
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::amber(), // 字段/参数 theme
                "该设备没有独立灯光通道", // 执行语句
                "Aura 的 Group 同步状态里没有这台设备的 LED 节点，软件无法只熄灭它而不影响其他设备。开关保留为「不可独立控制」，不会伪造成功。", // 执行语句
                None, // 空选项值
            ); // 执行语句
        } // 结束代码块

        ui.add_space(10.0); // 执行语句
        ui_kit::notice_card( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            theme::amber(), // 字段/参数 theme
            "温度 / 转速未接入", // 执行语句
            "温度与转速需 Asusgio3 驱动通道，本版未接入；这里只展示 Aura COM 能报告的灯效规格。", // 执行语句
            None, // 空选项值
        ); // 执行语句

        ui.add_space(10.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("接口") // 执行语句
                .size(10.5) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::text()), // 调用方法 color
        ); // 执行语句
        ui.add_space(4.0); // 执行语句
        ui_kit::kv_row(ui, "Aura COM", "✓ 可用（免管理员）", theme::mint()); // 字段/参数 ui_kit
        ui_kit::kv_row(ui, "Asusgio3", "✗ 需管理员", theme::amber()); // 字段/参数 ui_kit
    }); // 结束代码块
    if let Some((key, on)) = toggle { // 模式匹配条件分支
        ctx.cfg.lighting.set_device_enabled(&key, on); // 执行语句
        ctx.actions.push(PageAction::Save); // 执行语句
        ctx.actions.push(PageAction::ApplyAura); // 执行语句
    } // 结束代码块
} // 结束代码块

// ---- fan channels -----------------------------------------------------------（中文说明：通道）

fn channels_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 channels_card
    let fans = &ctx.view.fans; // 绑定变量 fans
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "风扇通道"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    if fans.can_write { "可写" } else { "只读" }, // 条件判断
                    if fans.can_write { // 条件判断
                        theme::mint_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::extreme() // 字段/参数 theme
                    }, // 结束代码块
                    if fans.can_write { // 条件判断
                        theme::mint() // 字段/参数 theme
                    } else { // 否则分支
                        theme::subtext() // 字段/参数 theme
                    }, // 结束代码块
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        if fans.channels.is_empty() { // 条件判断
            let body = fans // 绑定变量 body
                .error // 调用方法 error
                .clone() // 克隆数据
                .unwrap_or_else(|| "未读到风扇标定表。".to_string()); // 调用方法 unwrap_or_else
            ui_kit::notice_card(ui, theme::amber(), "风扇通道不可用", &body, None); // 字段/参数 ui_kit
            return; // 返回结果
        } // 结束代码块
        let n = fans.channels.len(); // 绑定变量 n
        let gap = 10.0; // 绑定变量 gap
        let cols = if ctx.compact { 1 } else { n.min(4) }; // 绑定变量 cols
        let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(140.0); // 绑定变量 w
        for chunk in 0..((n + cols - 1) / cols) { // 遍历循环
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
                for j in 0..cols { // 遍历循环
                    let idx = chunk * cols + j; // 绑定变量 idx
                    let Some(ch) = fans.channels.get(idx) else { // 绑定变量 Some
                        break; // 跳出循环
                    }; // 结束代码块
                    if j > 0 { // 条件判断
                        ui.add_space(gap); // 执行语句
                    } // 结束代码块
                    ui.allocate_ui_with_layout( // 执行语句
                        Vec2::new(w, 0.0), // 执行语句
                        Layout::top_down(Align::Min), // 执行语句
                        |ui| { // 执行语句
                            ui.set_width(w); // 执行语句
                            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                                ui.set_min_width(ui.available_width()); // 执行语句
                                ui.label( // 执行语句
                                    RichText::new(&ch.name) // 执行语句
                                        .size(10.5) // 调用方法 size
                                        .strong() // 调用方法 strong
                                        .color(theme::text()), // 调用方法 color
                                ); // 执行语句
                                ui.add_space(3.0); // 执行语句
                                ui.horizontal(|ui| { // 执行语句
                                    let rpm = if ch.max_rpm > 0 { // 绑定变量 rpm
                                        format!("{}", ch.max_rpm) // 格式化字符串
                                    } else { // 否则分支
                                        "n/a".to_string() // 执行语句
                                    }; // 结束代码块
                                    ui_kit::mono(ui, &rpm, 15.0, theme::text()); // 字段/参数 ui_kit
                                    ui.label( // 执行语句
                                        RichText::new("RPM 上限").size(8.5).color(theme::faint()), // 执行语句
                                    ); // 执行语句
                                }); // 结束代码块
                                ui.add_space(2.0); // 执行语句
                                ui.horizontal(|ui| { // 执行语句
                                    ui_kit::badge(ui, "只读", theme::extreme(), theme::subtext()); // 字段/参数 ui_kit
                                    ui.label( // 执行语句
                                        RichText::new(format!("最低 {}%", ch.min_duty)) // 执行语句
                                            .size(8.5) // 调用方法 size
                                            .color(theme::faint()), // 调用方法 color
                                    ); // 执行语句
                                }); // 结束代码块
                            }); // 结束代码块
                        }, // 结束代码块
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块
