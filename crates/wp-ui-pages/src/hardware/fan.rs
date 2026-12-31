//! Fan Xpert：曲线编辑 + 通道只读读数。
//!
//! 诚实降级：Asusgio3 只允许 SYSTEM / Administrators，普通会话返回
//! E_ACCESSDENIED，所以曲线只写本地配置、不下发主板；转速与温度显示 n/a。

use super::HwCtx; // 引入模块 super::HwCtx
use wp_domain::config::{CurvePoint, FansCfg}; // 引入模块 wp_domain::config::
use crate::PageAction; // 引入模块 crate::PageAction
use wp_ui_kit::{kit as ui_kit, theme}; // 引入模块 wp_ui_kit::
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Layout, RichText, Vec2}; // 引入模块 egui::

const PRESET_LABELS: [&str; 4] = ["静音", "标准", "性能", "自定义"]; // 定义常量 PRESET_LABELS
const PRESET_KEYS: [&str; 4] = ["silent", "standard", "turbo", "custom"]; // 定义常量 PRESET_KEYS

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    ui.add_space(2.0); // 执行语句
    ui_kit::page_title(ui, "散热 Fan Xpert", "曲线编辑 · 实时转速需管理员"); // 字段/参数 ui_kit
    ui.add_space(12.0); // 执行语句

    let elevated = ctx.view.elevated; // 绑定变量 elevated
    let request = ui_kit::notice_card( // 绑定变量 request
        ui, // 传入或列举 ui
        if elevated { // 条件判断
            theme::accent() // 字段/参数 theme
        } else { // 否则分支
            theme::amber() // 字段/参数 theme
        }, // 结束代码块
        if elevated { // 条件判断
            "管理员权限已授予" // 执行语句
        } else { // 否则分支
            "需要管理员权限" // 执行语句
        }, // 结束代码块
        if elevated { // 条件判断
            r"当前进程已提升权限，可以访问仅限 Administrators 的硬件通道；风扇写入协议仍未接入，曲线仅保存到本地配置。" // 执行语句
        } else { // 否则分支
            r"\\.\Asusgio3 的 SDDL 只允许 SYSTEM/Administrators；AsusFanControlService 对普通会话返回 E_ACCESSDENIED。可以点右侧按钮直接弹出系统 UAC 授权，重启后以管理员模式运行。" // 执行语句
        }, // 结束代码块
        (!elevated).then_some("请求管理员授权"), // 执行语句
    ); // 执行语句
    if request { // 条件判断
        ctx.actions.push(PageAction::RestartElevated); // 执行语句
    } // 结束代码块
    ui.add_space(12.0); // 执行语句

    preset_row(ctx, ui); // 调用 preset_row
    ui.add_space(12.0); // 执行语句

    let custom = ctx.cfg.fans.preset == "custom"; // 绑定变量 custom
    if ctx.compact { // 条件判断
        curve_card(ctx, ui, custom); // 调用 curve_card
        ui.add_space(12.0); // 执行语句
        channels_card(ctx, ui); // 调用 channels_card
    } else { // 否则分支
        let total = ui.available_width(); // 绑定变量 total
        let gap = 12.0; // 绑定变量 gap
        let lw = ((total - gap) * 0.66).max(320.0); // 绑定变量 lw
        let rw = (total - gap - lw).max(240.0); // 绑定变量 rw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(lw); // 执行语句
                curve_card(ctx, ui, custom); // 调用 curve_card
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(rw); // 执行语句
                channels_card(ctx, ui); // 调用 channels_card
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块

    ui.add_space(12.0); // 执行语句
    bottom_card(ctx, ui); // 调用 bottom_card
} // 结束代码块

// ---- preset -----------------------------------------------------------------（中文说明：设置、重置）

fn preset_row(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 preset_row
    let current = PRESET_KEYS // 绑定变量 current
        .iter() // 调用方法 iter
        .position(|k| *k == ctx.cfg.fans.preset) // 调用方法 position
        .unwrap_or(1); // 调用方法 unwrap_or
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "预设"); // 字段/参数 ui_kit
            ui.add_space(10.0); // 执行语句
            if let Some(i) = ui_kit::segmented(ui, &PRESET_LABELS, current) { // 模式匹配条件分支
                let key = PRESET_KEYS.get(i).copied().unwrap_or("standard"); // 绑定变量 key
                if ctx.cfg.fans.preset != key { // 条件判断
                    ctx.cfg.fans.preset = key.to_string(); // 赋值 ctx.cfg.fans.preset
                    ctx.actions.push(PageAction::Save); // 执行语句
                } // 结束代码块
            } // 结束代码块
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new("预设只切换策略；曲线编辑需选「自定义」") // 执行语句
                        .size(9.5) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- curve ------------------------------------------------------------------（中文说明）

fn curve_card(ctx: &mut HwCtx, ui: &mut egui::Ui, enabled: bool) { // 定义函数 curve_card
    let compact = ctx.compact; // 绑定变量 compact
    let hysteresis = ctx.cfg.fans.hysteresis_c; // 绑定变量 hysteresis
    let mut points: Vec<(u8, u8)> = ctx // 声明可变变量 points
        .cfg // 调用方法 cfg
        .fans // 调用方法 fans
        .curve // 调用方法 curve
        .iter() // 调用方法 iter
        .map(|p| (p.temp.min(100), p.duty.min(100))) // 映射转换值
        .collect(); // 收集为集合
    if points.len() < 2 { // 条件判断
        points = default_points(); // 赋值 points
    } // 结束代码块
    let mut edited = false; // 声明可变变量 edited

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "风扇曲线"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    if enabled { "可编辑" } else { "只读" }, // 条件判断
                    if enabled { // 条件判断
                        theme::accent_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::extreme() // 字段/参数 theme
                    }, // 结束代码块
                    if enabled { // 条件判断
                        theme::accent() // 字段/参数 theme
                    } else { // 否则分支
                        theme::subtext() // 字段/参数 theme
                    }, // 结束代码块
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(3.0); // 执行语句
        ui.label( // 执行语句
            RichText::new(format!( // 执行语句
                "拐点 {} 个 · 滞回 {} °C · 拖动节点编辑（横轴温度 / 纵轴占空比）", // 执行语句
                points.len(), // 执行语句
                hysteresis // 执行语句
            )) // 执行语句
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句

        let changed = ui // 绑定变量 changed
            .add_enabled_ui(enabled, |ui| { // 调用方法 add_enabled_ui
                ui_kit::curve_editor(ui, 190.0, &mut points, theme::accent()) // 字段/参数 ui_kit
            }) // 结束代码块
            .inner; // 调用方法 inner

        if changed && enabled { // 条件判断
            ctx.cfg.fans.curve = points // 赋值 ctx.cfg.fans.curve
                .iter() // 调用方法 iter
                .map(|(t, d)| CurvePoint { temp: *t, duty: *d }) // 映射转换值
                .collect(); // 收集为集合
            edited = true; // 赋值 edited
        } // 结束代码块

        ui.add_space(8.0); // 执行语句
        let gap = 8.0; // 绑定变量 gap
        let total = ui.available_width(); // 绑定变量 total
        let cols = if compact { 2 } else { points.len().clamp(2, 7) }; // 绑定变量 cols
        let w = ((total - gap * (cols as f32 - 1.0)) / cols as f32).max(52.0); // 绑定变量 w
        let rows = (points.len() + cols - 1) / cols; // 绑定变量 rows
        for r in 0..rows { // 遍历循环
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
                for j in 0..cols { // 遍历循环
                    let idx = r * cols + j; // 绑定变量 idx
                    let Some((t, d)) = points.get(idx).copied() else { // 绑定变量 Some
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
                                ui.label( // 执行语句
                                    RichText::new(format!("{} °C", t)) // 执行语句
                                        .size(9.0) // 调用方法 size
                                        .color(theme::faint()), // 调用方法 color
                                ); // 执行语句
                                ui_kit::mono(ui, &format!("{}% PWM", d), 11.5, theme::text()); // 字段/参数 ui_kit
                            }); // 结束代码块
                        }, // 结束代码块
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
        } // 结束代码块

        if !enabled { // 条件判断
            ui.add_space(2.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("切换预设到「自定义」后才能编辑曲线。") // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::amber()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    maybe_save(ui, ctx, edited); // 调用 maybe_save
} // 结束代码块

/// 拖动中节流保存，松手时补一次，避免每帧写盘。
fn maybe_save(ui: &egui::Ui, ctx: &mut HwCtx, edited: bool) { // 定义函数 maybe_save
    let now = ui.input(|i| i.time); // 绑定变量 now
    let down = ui.input(|i| i.pointer.any_down()); // 绑定变量 down
    let (dirty, last) = ui.data_mut(|d| { // 解构绑定变量
        let dirty = d.get_temp_mut_or_insert_with(egui::Id::new("hw_fan_dirty"), || false); // 绑定变量 dirty
        if edited { // 条件判断
            *dirty = true; // 赋值 *dirty
        } // 结束代码块
        let is_dirty = *dirty; // 绑定变量 is_dirty
        let last = d.get_temp_mut_or_insert_with(egui::Id::new("hw_fan_save_at"), || 0.0_f64); // 绑定变量 last
        (is_dirty, *last) // 执行语句
    }); // 结束代码块
    let throttled = edited && now - last > 0.6; // 绑定变量 throttled
    let finished = dirty && !down; // 绑定变量 finished
    if throttled || finished { // 条件判断
        ui.data_mut(|d| { // 执行语句
            *d.get_temp_mut_or_insert_with(egui::Id::new("hw_fan_dirty"), || false) = false; // 赋值 *d.get_temp_mut_or_in...
            *d.get_temp_mut_or_insert_with(egui::Id::new("hw_fan_save_at"), || 0.0_f64) = now; // 赋值 *d.get_temp_mut_or_in...
        }); // 结束代码块
        ctx.actions.push(PageAction::Save); // 执行语句
    } // 结束代码块
} // 结束代码块

// ---- channels ---------------------------------------------------------------（中文说明：通道）

fn channels_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 channels_card
    let fans = &ctx.view.fans; // 绑定变量 fans
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "风扇通道"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("{} 路", fans.channels.len()), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        if fans.channels.is_empty() { // 条件判断
            let body = fans // 绑定变量 body
                .error // 调用方法 error
                .clone() // 克隆数据
                .unwrap_or_else(|| "没有读到 FanCalibrationData.xml。".to_string()); // 调用方法 unwrap_or_else
            ui_kit::notice_card(ui, theme::amber(), "风扇通道不可用", &body, None); // 字段/参数 ui_kit
            return; // 返回结果
        } // 结束代码块
        for ch in &fans.channels { // 遍历循环
            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                ui.horizontal(|ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new(&ch.name) // 执行语句
                            .size(10.8) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                        ui_kit::badge(ui, "只读", theme::extreme(), theme::subtext()); // 字段/参数 ui_kit
                    }); // 结束代码块
                }); // 结束代码块
                ui.horizontal(|ui| { // 执行语句
                    let rpm = if ch.max_rpm > 0 { // 绑定变量 rpm
                        format!("{}", ch.max_rpm) // 格式化字符串
                    } else { // 否则分支
                        "n/a".to_string() // 执行语句
                    }; // 结束代码块
                    ui_kit::mono( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        &rpm, // 执行语句
                        15.0, // 执行语句
                        if ch.max_rpm > 0 { // 条件判断
                            theme::text() // 字段/参数 theme
                        } else { // 否则分支
                            theme::faint() // 字段/参数 theme
                        }, // 结束代码块
                    ); // 执行语句
                    ui.label(RichText::new("RPM 上限").size(8.5).color(theme::faint())); // 执行语句
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                        ui.label( // 执行语句
                            RichText::new(format!("最低 {}%", ch.min_duty)) // 执行语句
                                .size(8.5) // 调用方法 size
                                .color(theme::faint()), // 调用方法 color
                        ); // 执行语句
                    }); // 结束代码块
                }); // 结束代码块
                ui.add_space(3.0); // 执行语句
                let duties: Vec<f32> = ch.curve.iter().map(|(_, d)| *d as f32).collect(); // 绑定变量 duties
                ui_kit::sparkline(ui, &duties, theme::accent()); // 字段/参数 ui_kit
            }); // 结束代码块
            ui.add_space(8.0); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- bottom -----------------------------------------------------------------（中文说明）

fn bottom_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 bottom_card
    let profiles = &ctx.view.fans.profiles; // 绑定变量 profiles
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            if ui_kit::ghost_button(ui, "恢复 ASUS 预设曲线").clicked() { // 条件判断
                ctx.cfg.fans.preset = "standard".to_string(); // 赋值 ctx.cfg.fans.preset
                ctx.cfg.fans.curve = FansCfg::default().curve; // 赋值 ctx.cfg.fans.curve
                ctx.actions.push(PageAction::Save); // 执行语句
            } // 结束代码块
            ui.add_space(6.0); // 执行语句
            ui.add_enabled_ui(false, |ui| { // 执行语句
                let _ = ui_kit::small_button(ui, "交还控制"); // 绑定变量 _
            }); // 结束代码块
            ui.label( // 执行语句
                RichText::new("交还控制需管理员；普通会话没有 Asusgio3 写入权限。") // 执行语句
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(if profiles.is_empty() { // 执行语句
                        "未读到 ASUS 预设".to_string() // 执行语句
                    } else { // 否则分支
                        format!("ASUS 预设 {} 套", profiles.len()) // 格式化字符串
                    }) // 结束代码块
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn default_points() -> Vec<(u8, u8)> { // 定义函数 default_points
    FansCfg::default() // 执行语句
        .curve // 调用方法 curve
        .iter() // 调用方法 iter
        .map(|p| (p.temp, p.duty)) // 映射转换值
        .collect() // 收集为集合
} // 结束代码块
