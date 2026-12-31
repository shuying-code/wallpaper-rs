//! 控制面板：整机状态 + 一键切换场景。
//!
//! 诚实降级：本机没有可信的温度序列（MSAcpi 类为空），所以温度历史只显示
//! 说明卡；双环是由配置推导的「示意」值，不冒充硬件读数。

use super::HwCtx; // 引入模块 super::HwCtx
use crate::PageAction; // 引入模块 crate::PageAction
use wp_ui_kit::{kit as ui_kit, theme}; // 引入模块 wp_ui_kit::
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Color32, Layout, RichText, Vec2}; // 引入模块 egui::

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    let compact = ctx.compact; // 绑定变量 compact

    ui.add_space(2.0); // 执行语句
    ui_kit::page_title(ui, "控制面板", "整机状态 · 一键切换场景"); // 字段/参数 ui_kit
    ui.add_space(12.0); // 执行语句

    metric_row(ctx, ui); // 调用 metric_row
    ui.add_space(12.0); // 执行语句

    split_cols(ui, compact, 0.62, ctx, perf_card, scene_card); // 调用 split_cols
    ui.add_space(12.0); // 执行语句
    split_cols(ui, compact, 0.62, ctx, history_card, services_card); // 调用 split_cols
} // 结束代码块

// ---- metrics ---------------------------------------------------------------（中文说明）

fn metric_row(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 metric_row
    let view = ctx.view; // 绑定变量 view
    let compact = ctx.compact; // 绑定变量 compact
    let gap = 12.0; // 绑定变量 gap

    let cpu_known = view.system.cpu_load >= 0.0; // 绑定变量 cpu_known
    let cpu_load = if cpu_known { // 绑定变量 cpu_load
        format!("{:.0}", view.system.cpu_load.clamp(0.0, 100.0)) // 格式化字符串
    } else { // 否则分支
        "—".to_string() // 执行语句
    }; // 结束代码块
    let cpu_unit = if cpu_known { "%" } else { "" }; // 绑定变量 cpu_unit
    let cpu_name = if view.system.cpu_name.is_empty() { // 绑定变量 cpu_name
        "CPU 型号未读取".to_string() // 执行语句
    } else { // 否则分支
        truncate(&view.system.cpu_name, if compact { 16 } else { 30 }) // 调用 truncate
    }; // 结束代码块
    let mem_total = view.system.mem_total_gb; // 绑定变量 mem_total
    let mem_used = view.system.mem_used_gb; // 绑定变量 mem_used
    let mem_known = mem_total > 0.0; // 绑定变量 mem_known
    let mem_frac = if mem_total > 0.0 { // 绑定变量 mem_frac
        (mem_used / mem_total).clamp(0.0, 1.0) // 执行语句
    } else { // 否则分支
        0.0 // 执行语句
    }; // 结束代码块
    let gpu_max = if compact { 12 } else { 13 }; // 绑定变量 gpu_max
    let gpu = if view.system.gpu_name.is_empty() { // 绑定变量 gpu
        "未识别".to_string() // 执行语句
    } else { // 否则分支
        truncate(&view.system.gpu_name, gpu_max) // 调用 truncate
    }; // 结束代码块
    let gpu_full = if view.system.gpu_name.is_empty() { // 绑定变量 gpu_full
        "GPU 型号未读取".to_string() // 执行语句
    } else { // 否则分支
        truncate(&view.system.gpu_name, if compact { 14 } else { 38 }) // 调用 truncate
    }; // 结束代码块
    let aura_ready = view.aura_ready(); // 绑定变量 aura_ready
    let mode = view.aura.active_mode.clone().unwrap_or_else(|| { // 绑定变量 mode
        if aura_ready { // 条件判断
            "读取中".to_string() // 执行语句
        } else { // 否则分支
            "不可用".to_string() // 执行语句
        } // 结束代码块
    }); // 结束代码块
    let lamp_color = if aura_ready { // 绑定变量 lamp_color
        theme::accent() // 字段/参数 theme
    } else { // 否则分支
        theme::faint() // 字段/参数 theme
    }; // 结束代码块

    if compact { // 条件判断
        let total = ui.available_width(); // 绑定变量 total
        let w = ((total - gap) / 2.0).max(110.0); // 绑定变量 w
        let cw = (w - 30.0).max(60.0); // 绑定变量 cw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "CPU 占用", &cpu_load, cpu_unit, theme::accent()); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.add( // 执行语句
                    egui::Label::new(RichText::new(&cpu_name).size(9.5).color(theme::faint())) // 字段/参数 egui
                        .truncate(), // 调用方法 truncate
                ); // 执行语句
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                if mem_known { // 条件判断
                    ui_kit::metric( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        "内存", // 执行语句
                        &format!("{mem_used:.1}"), // 执行语句
                        &format!("/ {mem_total:.1} GB"), // 执行语句
                        theme::text(), // 字段/参数 theme
                    ); // 执行语句
                } else { // 否则分支
                    ui_kit::metric(ui, "内存", "n/a", "", theme::subtext()); // 字段/参数 ui_kit
                } // 结束代码块
                ui.add_space(6.0); // 执行语句
                ui_kit::bar(ui, mem_frac, theme::accent2(), 5.0); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(gap); // 执行语句
        let total = ui.available_width(); // 绑定变量 total
        let w = ((total - gap) / 2.0).max(110.0); // 绑定变量 w
        let cw = (w - 30.0).max(60.0); // 绑定变量 cw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "GPU 型号", &gpu, "", theme::text()); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.add( // 执行语句
                    egui::Label::new(RichText::new(&gpu_full).size(9.5).color(theme::faint())) // 字段/参数 egui
                        .truncate(), // 调用方法 truncate
                ); // 执行语句
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "灯效", &truncate(&mode, 10), "", lamp_color); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.label( // 执行语句
                    RichText::new(format!( // 执行语句
                        "{} 灯珠 · {} 台设备", // 执行语句
                        view.aura.led_count, // 执行语句
                        view.devices().len() // 执行语句
                    )) // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
    } else { // 否则分支
        let w = ((ui.available_width() - gap * 3.0) / 4.0).max(150.0); // 绑定变量 w
        let cw = (w - 30.0).max(60.0); // 绑定变量 cw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "CPU 占用", &cpu_load, cpu_unit, theme::accent()); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.add( // 执行语句
                    egui::Label::new(RichText::new(&cpu_name).size(9.5).color(theme::faint())) // 字段/参数 egui
                        .truncate(), // 调用方法 truncate
                ); // 执行语句
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                if mem_known { // 条件判断
                    ui_kit::metric( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        "内存", // 执行语句
                        &format!("{mem_used:.1}"), // 执行语句
                        &format!("/ {mem_total:.1} GB"), // 执行语句
                        theme::text(), // 字段/参数 theme
                    ); // 执行语句
                } else { // 否则分支
                    ui_kit::metric(ui, "内存", "n/a", "", theme::subtext()); // 字段/参数 ui_kit
                } // 结束代码块
                ui.add_space(6.0); // 执行语句
                ui_kit::bar(ui, mem_frac, theme::accent2(), 5.0); // 字段/参数 ui_kit
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "GPU 型号", &gpu, "", theme::text()); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.add( // 执行语句
                    egui::Label::new(RichText::new(&gpu_full).size(9.5).color(theme::faint())) // 字段/参数 egui
                        .truncate(), // 调用方法 truncate
                ); // 执行语句
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "灯效", &truncate(&mode, 10), "", lamp_color); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.label( // 执行语句
                    RichText::new(format!( // 执行语句
                        "{} 灯珠 · {} 台设备", // 执行语句
                        view.aura.led_count, // 执行语句
                        view.devices().len() // 执行语句
                    )) // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 一片指标位：先钉死栏宽，再画卡片，卡片内宽 = 栏宽 - 两侧 padding。
fn metric_cell(ui: &mut egui::Ui, w: f32, cw: f32, contents: impl FnOnce(&mut egui::Ui)) { // 定义函数 metric_cell
    ui.allocate_ui_with_layout(Vec2::new(w, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
        ui.set_max_width(w); // 执行语句
        ui.set_min_width(w); // 执行语句
        ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
            ui.set_min_width(cw); // 执行语句
            ui.set_max_width(cw); // 执行语句
            ui.set_min_height(66.0); // 执行语句
            contents(ui); // 调用 contents
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- rings + scenes ---------------------------------------------------------（中文说明）

fn ring_block(ui: &mut egui::Ui, frac: f32, color: Color32, label: &str) { // 定义函数 ring_block
    // 必须固定宽度：`vertical_centered` 会吃掉全部剩余宽度，把同一行的
    // 键值列挤成 0 宽、文字溢出到隔壁卡片上（实测缺陷）。
    ui.allocate_ui_with_layout( // 执行语句
        Vec2::new(104.0, 118.0), // 执行语句
        Layout::top_down(Align::Center), // 执行语句
        |ui| { // 执行语句
            ui.set_width(104.0); // 执行语句
            ui_kit::ring(ui, 88.0, frac, color, &format!("{:.0}%", frac * 100.0)); // 字段/参数 ui_kit
            ui.add_space(4.0); // 执行语句
            ui.label(RichText::new(label).size(9.8).color(theme::faint())); // 执行语句
        }, // 结束代码块
    ); // 执行语句
} // 结束代码块

fn perf_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 perf_card
    let preset = preset_index(&ctx.cfg.fans.preset); // 绑定变量 preset
    let hysteresis = ctx.cfg.fans.hysteresis_c; // 绑定变量 hysteresis
    let takeover = ctx.cfg.fans.takeover; // 绑定变量 takeover
    let poll_ms = ctx.cfg.poll_ms; // 绑定变量 poll_ms
    let base: f32 = match preset { // 绑定变量 base
        0 => 0.34, // 匹配分支处理
        2 => 0.88, // 匹配分支处理
        3 => 0.62, // 匹配分支处理
        _ => 0.56, // 匹配分支处理
    }; // 结束代码块
    let perf = (base + if takeover { 0.04_f32 } else { 0.0 }).clamp(0.05, 1.0); // 绑定变量 perf
    let noise: f32 = (0.86_f32 - hysteresis as f32 * 0.09).clamp(0.12, 0.95); // 绑定变量 noise

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "性能与散热"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge(ui, "示意", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(2.0); // 执行语句
        kv_strip(ui, preset, hysteresis, takeover, poll_ms, perf, noise); // 调用 kv_strip
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("双环由当前预设与滞回配置推导，仅表达策略倾向，不是实时传感器读数。") // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

fn scene_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 scene_card
    let selected = preset_index(&ctx.cfg.fans.preset); // 绑定变量 selected
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "场景预设"); // 字段/参数 ui_kit
        ui.add_space(4.0); // 执行语句
        if let Some(i) = ui_kit::segmented(ui, &["静音", "均衡", "性能", "自定义"], selected) // 模式匹配条件分支
        { // 开始代码块
            let key = preset_key(i); // 绑定变量 key
            if ctx.cfg.fans.preset != key { // 条件判断
                ctx.cfg.fans.preset = key.to_string(); // 赋值 ctx.cfg.fans.preset
                ctx.actions.push(PageAction::Save); // 执行语句
            } // 结束代码块
        } // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new(preset_desc(preset_index(&ctx.cfg.fans.preset))) // 执行语句
                .size(10.0) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
        ); // 执行语句
        ui.add_space(10.0); // 执行语句
        if ui_kit::primary_button(ui, "一键切换场景", false).clicked() { // 条件判断
            ctx.actions.push(PageAction::RefreshHardware); // 执行语句
        } // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("会同步写入风扇预设；灯效按 Aura COM 当前能力下发。") // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(4.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::status_pill(ui, "配置即存", theme::subtext()); // 字段/参数 ui_kit
            ui_kit::status_pill( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                if ctx.view.aura_ready() { // 条件判断
                    "Aura 在线" // 执行语句
                } else { // 否则分支
                    "Aura 离线" // 执行语句
                }, // 结束代码块
                if ctx.view.aura_ready() { // 条件判断
                    theme::mint() // 字段/参数 theme
                } else { // 否则分支
                    theme::amber() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

/// 双环 + 配置键值：宽窗三列并排，窄窗改为双环一行、键值两列。
fn kv_strip( // 定义函数 kv_strip
    ui: &mut egui::Ui, // 字段/参数 ui
    preset: usize, // 字段/参数 preset
    hysteresis: u8, // 字段/参数 hysteresis
    takeover: bool, // 字段/参数 takeover
    poll_ms: u64, // 字段/参数 poll_ms
    perf: f32, // 字段/参数 perf
    noise: f32, // 字段/参数 noise
) { // 执行语句
    let total = ui.available_width(); // 绑定变量 total
    let rows = [ // 绑定变量 rows
        ("风扇预设", preset_label(preset).to_string(), theme::text()), // 执行语句
        ("拐点滞回", format!("{} °C", hysteresis), theme::text()), // 执行语句
        ( // 开始代码块
            "控制接管", // 执行语句
            if takeover { "开" } else { "关" }.to_string(), // 条件判断
            if takeover { // 条件判断
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::subtext() // 字段/参数 theme
            }, // 结束代码块
        ), // 结束代码块
        ("采样间隔", format!("{} ms", poll_ms), theme::subtext()), // 执行语句
    ]; // 执行语句

    if total < 540.0 { // 条件判断
        // 窄窗：两环各占一半，键值折成两列，避免把卡片撑出视口。
        let half = (total * 0.5).clamp(96.0, 220.0); // 绑定变量 half
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout( // 执行语句
                Vec2::new(half, 0.0), // 执行语句
                Layout::top_down(Align::Center), // 执行语句
                |ui| { // 执行语句
                    ui.set_width(half); // 执行语句
                    ring_block(ui, perf, theme::accent(), "性能预期"); // 调用 ring_block
                }, // 结束代码块
            ); // 执行语句
            ui.allocate_ui_with_layout( // 执行语句
                Vec2::new(half, 0.0), // 执行语句
                Layout::top_down(Align::Center), // 执行语句
                |ui| { // 执行语句
                    ui.set_width(half); // 执行语句
                    ring_block(ui, noise, theme::mint(), "噪音预期"); // 调用 ring_block
                }, // 结束代码块
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        let gap = 10.0; // 绑定变量 gap
        let cw = ((total - gap) / 2.0).max(80.0); // 绑定变量 cw
        for pair in 0..2 { // 遍历循环
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
                for j in 0..2 { // 遍历循环
                    let idx = pair * 2 + j; // 绑定变量 idx
                    let Some((k, v, c)) = rows.get(idx) else { // 绑定变量 Some
                        break; // 跳出循环
                    }; // 结束代码块
                    if j > 0 { // 条件判断
                        ui.add_space(gap); // 执行语句
                    } // 结束代码块
                    ui.allocate_ui_with_layout( // 执行语句
                        Vec2::new(cw, 0.0), // 执行语句
                        Layout::top_down(Align::Min), // 执行语句
                        |ui| { // 执行语句
                            ui.set_max_width(cw); // 执行语句
                            ui.set_min_width(cw); // 执行语句
                            ui_kit::kv_row(ui, k, v, *c); // 字段/参数 ui_kit
                        }, // 结束代码块
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(4.0); // 执行语句
        } // 结束代码块
        return; // 返回结果
    } // 结束代码块

    let ring_area = 236.0; // 绑定变量 ring_area
    let gap = 14.0; // 绑定变量 gap
    let kv_w = (total - ring_area - gap).max(120.0); // 绑定变量 kv_w
    ui.horizontal_top(|ui| { // 执行语句
        ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
        ui.allocate_ui_with_layout( // 执行语句
            Vec2::new(ring_area, 0.0), // 执行语句
            Layout::left_to_right(Align::Min), // 执行语句
            |ui| { // 执行语句
                ui.set_width(ring_area); // 执行语句
                ring_block(ui, perf, theme::accent(), "性能预期"); // 调用 ring_block
                ring_block(ui, noise, theme::mint(), "噪音预期"); // 调用 ring_block
            }, // 结束代码块
        ); // 执行语句
        ui.add_space(gap); // 执行语句
        ui.allocate_ui_with_layout(Vec2::new(kv_w, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
            ui.set_max_width(kv_w); // 执行语句
            ui.set_min_width(kv_w); // 执行语句
            for (k, v, c) in rows.iter() { // 遍历循环
                ui_kit::kv_row(ui, k, v, *c); // 字段/参数 ui_kit
            } // 结束代码块
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- history + services -----------------------------------------------------（中文说明：服务）

fn history_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 history_card
    let sys = &ctx.view.system; // 绑定变量 sys
    let cpu = sys // 绑定变量 cpu
        .cpu_temp_c // 调用方法 cpu_temp_c
        .map(|t| format!("{t:.0} °C")) // 映射转换值
        .unwrap_or_else(|| "n/a".to_string()); // 调用方法 unwrap_or_else
    let gpu = sys // 绑定变量 gpu
        .gpu_temp_c // 调用方法 gpu_temp_c
        .map(|t| format!("{t:.0} °C")) // 映射转换值
        .unwrap_or_else(|| "n/a".to_string()); // 调用方法 unwrap_or_else

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "温度历史"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new("近 60 秒 · 最多保留 5 分钟") // 执行语句
                        .size(9.5) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui_kit::notice_card( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            theme::amber(), // 字段/参数 theme
            "温度读取不可用", // 执行语句
            "本机 MSAcpi_ThermalZoneTemperature 为空，Armoury Crate 自己也是从硬件驱动读；这里不编造曲线。", // 执行语句
            None, // 空选项值
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("本帧读数").size(9.5).color(theme::faint())); // 执行语句
            ui_kit::mono(ui, "CPU", 9.5, theme::faint()); // 字段/参数 ui_kit
            ui_kit::mono( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                &cpu, // 执行语句
                12.0, // 执行语句
                if sys.cpu_temp_c.is_some() { // 条件判断
                    theme::mint() // 字段/参数 theme
                } else { // 否则分支
                    theme::subtext() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(12.0); // 执行语句
            ui_kit::mono(ui, "GPU", 9.5, theme::faint()); // 字段/参数 ui_kit
            ui_kit::mono( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                &gpu, // 执行语句
                12.0, // 执行语句
                if sys.gpu_temp_c.is_some() { // 条件判断
                    theme::mint() // 字段/参数 theme
                } else { // 否则分支
                    theme::subtext() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn services_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 services_card
    let view = ctx.view; // 绑定变量 view
    let ready = view.aura_ready(); // 绑定变量 ready
    let aura_note = view // 绑定变量 aura_note
        .aura_note() // 调用方法 aura_note
        .map(|s| truncate(&s, 26)) // 映射转换值
        .unwrap_or_else(|| "尚未采样".to_string()); // 调用方法 unwrap_or_else
    let fan_text = match &view.fans.error { // 绑定变量 fan_text
        Some(err) => truncate(err, 24), // 构造有值选项
        None => format!("{} 路 · 只读", view.fans.channels.len()), // 匹配分支处理
    }; // 结束代码块

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "服务与后台"); // 字段/参数 ui_kit
        ui.add_space(6.0); // 执行语句
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "Aura 服务", // 执行语句
            &aura_note, // 执行语句
            if ready { theme::mint() } else { theme::amber() }, // 条件判断
        ); // 执行语句
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "Aura 灯珠", // 执行语句
            &format!( // 执行语句
                "{} 颗 · {} 台设备", // 执行语句
                view.aura.led_count, // 执行语句
                view.devices().len() // 执行语句
            ), // 结束代码块
            theme::subtext(), // 字段/参数 theme
        ); // 执行语句
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "Fan 通道", // 执行语句
            &fan_text, // 执行语句
            if view.fans.error.is_some() { // 条件判断
                theme::amber() // 字段/参数 theme
            } else { // 否则分支
                theme::subtext() // 字段/参数 theme
            }, // 结束代码块
        ); // 执行语句
        let adu_cfg = &ctx.cfg.adu_guard; // 绑定变量 adu_cfg
        let adu = &view.adu_guard; // 绑定变量 adu
        let adu_th = wp_domain::contracts::hardware::effective_threshold( // 绑定变量 adu_th
            adu_cfg.handle_threshold, // 执行语句
        ); // 执行语句
        let (adu_text, adu_color) = if !adu_cfg.enabled { // 解构绑定变量
            ("已关闭".to_string(), theme::faint()) // 执行语句
        } else if adu.current_handles >= adu_th { // 否则若满足条件
            ( // 开始代码块
                format!( // 格式化字符串
                    "泄漏告警 · {} 句柄", // 执行语句
                    wp_domain::contracts::hardware::format_handles( // 字段/参数 wp_domain
                        adu.current_handles // 执行语句
                    ) // 结束代码块
                ), // 结束代码块
                theme::danger(), // 字段/参数 theme
            ) // 结束代码块
        } else if adu.total_kills > 0 { // 否则若满足条件
            ( // 开始代码块
                format!("守护中 · 已结束 {} 次", adu.total_kills), // 格式化字符串
                theme::mint(), // 字段/参数 theme
            ) // 结束代码块
        } else if !adu.processes.is_empty() { // 否则若满足条件
            ( // 开始代码块
                format!( // 格式化字符串
                    "守护中 · {} 句柄", // 执行语句
                    wp_domain::contracts::hardware::format_handles( // 字段/参数 wp_domain
                        adu.current_handles // 执行语句
                    ) // 结束代码块
                ), // 结束代码块
                theme::mint(), // 字段/参数 theme
            ) // 结束代码块
        } else { // 否则分支
            ("守护中 · ADU 未运行".to_string(), theme::mint()) // 执行语句
        }; // 结束代码块
        ui_kit::kv_row(ui, "ADU 守护", &adu_text, adu_color); // 字段/参数 ui_kit
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "采样间隔", // 执行语句
            &format!("{} ms", ctx.cfg.poll_ms), // 执行语句
            theme::subtext(), // 字段/参数 theme
        ); // 执行语句
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "版本", // 执行语句
            &format!("v{} · Windows", env!("CARGO_PKG_VERSION")), // 执行语句
            theme::faint(), // 字段/参数 theme
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::status_pill( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                if ready { // 条件判断
                    "Aura 已连接" // 执行语句
                } else { // 否则分支
                    "Aura 未连接" // 执行语句
                }, // 结束代码块
                if ready { theme::mint() } else { theme::amber() }, // 条件判断
            ); // 执行语句
            ui_kit::status_pill(ui, "EC 驱动只读", theme::subtext()); // 字段/参数 ui_kit
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- helpers ----------------------------------------------------------------（中文说明）

fn split_cols( // 定义函数 split_cols
    ui: &mut egui::Ui, // 字段/参数 ui
    compact: bool, // 字段/参数 compact
    frac: f32, // 字段/参数 frac
    ctx: &mut HwCtx, // 字段/参数 ctx
    left: fn(&mut HwCtx, &mut egui::Ui), // 字段/参数 left
    right: fn(&mut HwCtx, &mut egui::Ui), // 字段/参数 right
) { // 执行语句
    if compact { // 条件判断
        left(ctx, ui); // 调用 left
        ui.add_space(12.0); // 执行语句
        right(ctx, ui); // 调用 right
        return; // 返回结果
    } // 结束代码块
    let total = ui.available_width(); // 绑定变量 total
    let gap = 12.0; // 绑定变量 gap
    let lw = ((total - gap) * frac).max(240.0); // 绑定变量 lw
    let rw = (total - gap - lw).max(240.0); // 绑定变量 rw
    ui.horizontal_top(|ui| { // 执行语句
        ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
        ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
            ui.set_width(lw); // 执行语句
            left(ctx, ui); // 调用 left
        }); // 结束代码块
        ui.add_space(gap); // 执行语句
        ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
            ui.set_width(rw); // 执行语句
            right(ctx, ui); // 调用 right
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn preset_index(p: &str) -> usize { // 定义函数 preset_index
    match p { // 模式匹配分支
        "silent" => 0, // 匹配分支处理
        "turbo" => 2, // 匹配分支处理
        "custom" => 3, // 匹配分支处理
        _ => 1, // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn preset_key(i: usize) -> &'static str { // 定义函数 preset_key
    match i { // 模式匹配分支
        0 => "silent", // 匹配分支处理
        2 => "turbo", // 匹配分支处理
        3 => "custom", // 匹配分支处理
        _ => "standard", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn preset_label(i: usize) -> &'static str { // 定义函数 preset_label
    match i { // 模式匹配分支
        0 => "静音", // 匹配分支处理
        2 => "性能", // 匹配分支处理
        3 => "自定义", // 匹配分支处理
        _ => "均衡", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn preset_desc(i: usize) -> &'static str { // 定义函数 preset_desc
    match i { // 模式匹配分支
        0 => "静音：曲线整体下压，优先降低转速与噪音。", // 匹配分支处理
        2 => "性能：曲线提前拉高，优先压制温度。", // 匹配分支处理
        3 => "自定义：使用 Fan Xpert 页里手动编辑的曲线。", // 匹配分支处理
        _ => "均衡：日常使用的散热与噪音折中。", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn truncate(s: &str, max: usize) -> String { // 定义函数 truncate
    let mut out = String::new(); // 声明可变变量 out
    for (i, ch) in s.chars().enumerate() { // 遍历循环
        if i >= max { // 条件判断
            out.push('…'); // 执行语句
            break; // 跳出循环
        } // 结束代码块
        out.push(ch); // 执行语句
    } // 结束代码块
    out // 执行语句
} // 结束代码块
