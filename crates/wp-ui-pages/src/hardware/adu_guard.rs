//! 华硕 `ADU.exe` 句柄泄漏守护页面：实时句柄趋势 + 自动/手动强制结束 + 历史记录。

use super::HwCtx; // 引入模块 super::HwCtx
use wp_domain::contracts::hardware::{effective_threshold, format_handles}; // 引入模块 wp_domain::contracts::hardware::
use crate::PageAction; // 引入模块 crate::PageAction
use wp_ui_kit::{kit as ui_kit, theme}; // 引入模块 wp_ui_kit::
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Layout, RichText, Vec2}; // 引入模块 egui::

const THRESHOLD_OPTIONS: &[(u32, &str)] = &[ // 定义常量 THRESHOLD_OPTIONS
    (2_000, "2,000"), // 执行语句
    (5_000, "5,000"), // 执行语句
    (10_000, "10,000"), // 执行语句
    (20_000, "20,000"), // 执行语句
]; // 执行语句
const POLL_OPTIONS: &[(u64, &str)] = &[(5, "5 秒"), (10, "10 秒"), (30, "30 秒"), (60, "60 秒")]; // 定义常量 POLL_OPTIONS

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    let compact = ctx.compact; // 绑定变量 compact

    ui.add_space(2.0); // 执行语句
    ui_kit::page_title( // 字段/参数 ui_kit
        ui, // 传入或列举 ui
        "ADU 句柄守护", // 执行语句
        "监控华硕 ADU.exe 句柄泄漏 · 超阈值自动强制结束", // 执行语句
    ); // 执行语句
    ui.add_space(12.0); // 执行语句

    metric_row(ctx, ui); // 调用 metric_row
    ui.add_space(12.0); // 执行语句

    split_cols(ui, compact, 0.58, ctx, monitor_card, policy_card); // 调用 split_cols
    ui.add_space(12.0); // 执行语句

    history_card(ctx, ui); // 调用 history_card
} // 结束代码块

// ---- metrics ---------------------------------------------------------------（中文说明）

fn metric_row(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 metric_row
    let snap = &ctx.view.adu_guard; // 绑定变量 snap
    let cfg = &ctx.cfg.adu_guard; // 绑定变量 cfg
    let compact = ctx.compact; // 绑定变量 compact
    let gap = 12.0; // 绑定变量 gap
    let threshold = effective_threshold(cfg.handle_threshold); // 绑定变量 threshold

    let (status_text, status_color) = if !snap.supported { // 解构绑定变量
        ("仅 Windows", theme::amber()) // 执行语句
    } else if cfg.enabled { // 否则若满足条件
        ("运行中", theme::mint()) // 执行语句
    } else { // 否则分支
        ("已暂停", theme::subtext()) // 执行语句
    }; // 结束代码块
    let status_sub = format!( // 绑定变量 status_sub
        "自动结束：{} · 每 {}s", // 执行语句
        if cfg.auto_kill { "开" } else { "关" }, // 条件判断
        cfg.poll_secs.clamp(3, 300) // 执行语句
    ); // 执行语句

    let has_adu = !snap.processes.is_empty(); // 绑定变量 has_adu
    let handle_color = if !has_adu { // 绑定变量 handle_color
        theme::subtext() // 字段/参数 theme
    } else if snap.current_handles >= threshold { // 否则若满足条件
        theme::danger() // 字段/参数 theme
    } else if snap.current_handles >= threshold * 7 / 10 { // 否则若满足条件
        theme::amber() // 字段/参数 theme
    } else { // 否则分支
        theme::mint() // 字段/参数 theme
    }; // 结束代码块
    let handle_value = if has_adu { // 绑定变量 handle_value
        format_handles(snap.current_handles) // 调用 format_handles
    } else { // 否则分支
        "未运行".to_string() // 执行语句
    }; // 结束代码块
    let handle_unit = if has_adu { "句柄" } else { "" }; // 绑定变量 handle_unit
    let handle_frac = (snap.current_handles as f32 / threshold as f32).clamp(0.0, 1.0); // 绑定变量 handle_frac

    let peak_value = format_handles(snap.peak_handles); // 绑定变量 peak_value
    let peak_sub = format!("触发阈值：{}", format_handles(threshold)); // 绑定变量 peak_sub
    let kills_value = snap.total_kills.to_string(); // 绑定变量 kills_value
    let last_check_sub = match &snap.last_check_time { // 绑定变量 last_check_sub
        Some(ts) => format!("最近巡检 {ts}"), // 构造有值选项
        None => "等待首次巡检".to_string(), // 匹配分支处理
    }; // 结束代码块

    if compact { // 条件判断
        let total = ui.available_width(); // 绑定变量 total
        let w = ((total - gap) / 2.0).max(110.0); // 绑定变量 w
        let cw = (w - 30.0).max(60.0); // 绑定变量 cw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "守护状态", status_text, "", status_color); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.label(RichText::new(&status_sub).size(9.5).color(theme::faint())); // 执行语句
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "ADU 当前句柄", &handle_value, handle_unit, handle_color); // 字段/参数 ui_kit
                ui.add_space(6.0); // 执行语句
                ui_kit::bar(ui, handle_frac, handle_color, 5.0); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(gap); // 执行语句
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "本次最高峰值", &peak_value, "句柄", theme::text()); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.label(RichText::new(&peak_sub).size(9.5).color(theme::faint())); // 执行语句
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "累计强制结束", &kills_value, "次", theme::accent()); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.label( // 执行语句
                    RichText::new(&last_check_sub) // 执行语句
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
                ui_kit::metric(ui, "守护状态", status_text, "", status_color); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.label(RichText::new(&status_sub).size(9.5).color(theme::faint())); // 执行语句
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "ADU 当前句柄", &handle_value, handle_unit, handle_color); // 字段/参数 ui_kit
                ui.add_space(6.0); // 执行语句
                ui_kit::bar(ui, handle_frac, handle_color, 5.0); // 字段/参数 ui_kit
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "本次最高峰值", &peak_value, "句柄", theme::text()); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.label(RichText::new(&peak_sub).size(9.5).color(theme::faint())); // 执行语句
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            metric_cell(ui, w, cw, |ui| { // 调用 metric_cell
                ui_kit::metric(ui, "累计强制结束", &kills_value, "次", theme::accent()); // 字段/参数 ui_kit
                ui.add_space(3.0); // 执行语句
                ui.label( // 执行语句
                    RichText::new(&last_check_sub) // 执行语句
                        .size(9.5) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块
} // 结束代码块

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

// ---- monitor + policy ------------------------------------------------------（中文说明）

fn monitor_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 monitor_card
    let snap = &ctx.view.adu_guard; // 绑定变量 snap
    let threshold = effective_threshold(ctx.cfg.adu_guard.handle_threshold); // 绑定变量 threshold
    let elevated = ctx.view.elevated; // 绑定变量 elevated

    let (pill_text, pill_color) = if snap.needs_admin && !elevated { // 解构绑定变量
        ("需管理员权限", theme::amber()) // 执行语句
    } else if snap.processes.is_empty() { // 否则若满足条件
        ("未检测到 ADU", theme::subtext()) // 执行语句
    } else if snap.current_handles >= threshold { // 否则若满足条件
        ("检测到泄漏", theme::danger()) // 执行语句
    } else { // 否则分支
        ("句柄正常", theme::mint()) // 执行语句
    }; // 结束代码块

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "实时监控与句柄趋势"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::status_pill(ui, pill_text, pill_color); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块

        if snap.needs_admin && !elevated { // 条件判断
            ui.add_space(6.0); // 执行语句
            if ui_kit::notice_card( // 条件判断
                ui, // 传入或列举 ui
                theme::amber(), // 字段/参数 theme
                "需要管理员权限", // 执行语句
                "ADU.exe 由系统服务拉起时，普通权限可能无法读取句柄数或强制结束进程。", // 执行语句
                Some("以管理员身份重启"), // 构造有值选项
            ) { // 执行语句
                ctx.actions.push(PageAction::RestartElevated); // 执行语句
            } // 结束代码块
        } // 结束代码块

        ui.add_space(8.0); // 执行语句
        let y_max = (threshold as f32 * 1.2) // 绑定变量 y_max
            .max(snap.peak_handles as f32 * 1.15) // 调用方法 max
            .max(1000.0); // 调用方法 max
        let chart_color = if snap.current_handles >= threshold { // 绑定变量 chart_color
            theme::danger() // 字段/参数 theme
        } else if snap.current_handles >= threshold * 7 / 10 { // 否则若满足条件
            theme::amber() // 字段/参数 theme
        } else { // 否则分支
            theme::accent() // 字段/参数 theme
        }; // 结束代码块
        if snap.handle_history.len() >= 2 { // 条件判断
            ui_kit::line_chart(ui, 118.0, &snap.handle_history, y_max, chart_color); // 字段/参数 ui_kit
            ui.add_space(4.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "近 {} 次采样 · 图表上限 {} · 告警阈值 {}", // 执行语句
                    snap.handle_history.len(), // 执行语句
                    format_handles(y_max as u32), // 调用 format_handles
                    format_handles(threshold) // 调用 format_handles
                )) // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } else { // 否则分支
            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                ui.set_min_width(ui.available_width()); // 执行语句
                ui.add_space(22.0); // 执行语句
                ui.vertical_centered(|ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new("等待更多采样点以绘制句柄趋势曲线…") // 执行语句
                            .size(10.5) // 调用方法 size
                            .color(theme::subtext()), // 调用方法 color
                    ); // 执行语句
                }); // 结束代码块
                ui.add_space(22.0); // 执行语句
            }); // 结束代码块
        } // 结束代码块

        ui.add_space(10.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("当前活动进程") // 执行语句
                .size(10.5) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::subtext()), // 调用方法 color
        ); // 执行语句
        ui.add_space(4.0); // 执行语句
        if snap.processes.is_empty() { // 条件判断
            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                ui.set_min_width(ui.available_width()); // 执行语句
                ui.label( // 执行语句
                    RichText::new("当前未检测到 ADU.exe 进程运行。") // 执行语句
                        .size(10.5) // 调用方法 size
                        .color(theme::subtext()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        } else { // 否则分支
            for proc_info in &snap.processes { // 遍历循环
                let over = proc_info.handles >= threshold; // 绑定变量 over
                ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                    ui.set_min_width(ui.available_width()); // 执行语句
                    ui.horizontal(|ui| { // 执行语句
                        ui_kit::mono(ui, &format!("PID {}", proc_info.pid), 11.0, theme::text()); // 字段/参数 ui_kit
                        ui.add_space(8.0); // 执行语句
                        ui.label( // 执行语句
                            RichText::new(format!("{} 句柄", format_handles(proc_info.handles))) // 执行语句
                                .size(11.0) // 调用方法 size
                                .strong() // 调用方法 strong
                                .color(if over { theme::danger() } else { theme::text() }), // 调用方法 color
                        ); // 执行语句
                        ui.add_space(6.0); // 执行语句
                        ui.label( // 执行语句
                            RichText::new(format!("{} MB", proc_info.working_set_mb)) // 执行语句
                                .size(10.0) // 调用方法 size
                                .color(theme::subtext()), // 调用方法 color
                        ); // 执行语句
                        ui.add_space(6.0); // 执行语句
                        if over { // 条件判断
                            ui_kit::badge(ui, "泄漏超标", theme::danger_soft(), theme::danger()); // 字段/参数 ui_kit
                        } else { // 否则分支
                            ui_kit::badge(ui, "正常", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                        } // 结束代码块
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                            if ui_kit::small_button(ui, "强制结束").clicked() { // 条件判断
                                ctx.actions // 执行语句
                                    .push(PageAction::AduGuardKillNow(Some(proc_info.pid))); // 追加元素
                            } // 结束代码块
                        }); // 结束代码块
                    }); // 结束代码块
                }); // 结束代码块
                ui.add_space(4.0); // 执行语句
            } // 结束代码块
        } // 结束代码块

        if let Some(note) = &snap.last_note { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(note).size(9.8).color(theme::subtext())); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn policy_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 policy_card
    let cfg = &mut ctx.cfg.adu_guard; // 绑定变量 cfg

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "自动清理策略与控制"); // 字段/参数 ui_kit
        ui.add_space(6.0); // 执行语句

        ui.horizontal(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new("后台持续监控（托盘隐藏时仍生效）") // 执行语句
                    .size(11.0) // 调用方法 size
                    .color(theme::text()), // 调用方法 color
            ); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if ui_kit::switch(ui, &mut cfg.enabled).changed() { // 条件判断
                    ctx.actions.push(PageAction::Save); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句

        ui.horizontal(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new("超阈值自动强制结束 ADU.exe") // 执行语句
                    .size(11.0) // 调用方法 size
                    .color(theme::text()), // 调用方法 color
            ); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if ui_kit::switch(ui, &mut cfg.auto_kill).changed() { // 条件判断
                    ctx.actions.push(PageAction::Save); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(10.0); // 执行语句

        ui.label( // 执行语句
            RichText::new("泄漏句柄阈值") // 执行语句
                .size(10.5) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
        ); // 执行语句
        ui.add_space(4.0); // 执行语句
        let th_labels: Vec<&str> = THRESHOLD_OPTIONS.iter().map(|(_, l)| *l).collect(); // 绑定变量 th_labels
        let th_sel = THRESHOLD_OPTIONS // 绑定变量 th_sel
            .iter() // 调用方法 iter
            .position(|(v, _)| *v == cfg.handle_threshold) // 调用方法 position
            .unwrap_or(1); // 调用方法 unwrap_or
        if let Some(i) = ui_kit::segmented(ui, &th_labels, th_sel) { // 模式匹配条件分支
            let next = THRESHOLD_OPTIONS[i].0; // 绑定变量 next
            if cfg.handle_threshold != next { // 条件判断
                cfg.handle_threshold = next; // 赋值 cfg.handle_threshold
                ctx.actions.push(PageAction::Save); // 执行语句
            } // 结束代码块
        } // 结束代码块
        ui.add_space(10.0); // 执行语句

        ui.label(RichText::new("巡检间隔").size(10.5).color(theme::subtext())); // 执行语句
        ui.add_space(4.0); // 执行语句
        let poll_labels: Vec<&str> = POLL_OPTIONS.iter().map(|(_, l)| *l).collect(); // 绑定变量 poll_labels
        let poll_sel = POLL_OPTIONS // 绑定变量 poll_sel
            .iter() // 调用方法 iter
            .position(|(v, _)| *v == cfg.poll_secs) // 调用方法 position
            .unwrap_or(1); // 调用方法 unwrap_or
        if let Some(i) = ui_kit::segmented(ui, &poll_labels, poll_sel) { // 模式匹配条件分支
            let next = POLL_OPTIONS[i].0; // 绑定变量 next
            if cfg.poll_secs != next { // 条件判断
                cfg.poll_secs = next; // 赋值 cfg.poll_secs
                ctx.actions.push(PageAction::Save); // 执行语句
            } // 结束代码块
        } // 结束代码块
        ui.add_space(12.0); // 执行语句

        ui.horizontal_wrapped(|ui| { // 执行语句
            if ui_kit::small_button(ui, "立即检测").clicked() { // 条件判断
                ctx.actions.push(PageAction::AduGuardCheckNow); // 执行语句
            } // 结束代码块
            if ui_kit::primary_button(ui, "立即强制结束 ADU.exe", true).clicked() { // 条件判断
                ctx.actions.push(PageAction::AduGuardKillNow(None)); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(10.0); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "触发策略：句柄连续 2 次达到阈值（或单次超过 2 倍阈值）时立即自动强制结束，\
                 防止内核句柄池耗尽拖垮任务管理器与浏览器。", // 执行语句
            ) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

// ---- history ---------------------------------------------------------------（中文说明）

fn history_card(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 history_card
    let history = &ctx.view.adu_guard.kill_history; // 绑定变量 history

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "已强制结束记录"); // 字段/参数 ui_kit
            ui.add_space(6.0); // 执行语句
            ui_kit::badge( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                &format!("共 {} 条", history.len()), // 执行语句
                theme::accent_soft(), // 字段/参数 theme
                theme::accent(), // 字段/参数 theme
            ); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if !history.is_empty() && ui_kit::ghost_button(ui, "清空记录").clicked() { // 条件判断
                    ctx.actions.push(PageAction::AduGuardClearHistory); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句

        if history.is_empty() { // 条件判断
            ui.label( // 执行语句
                RichText::new( // 执行语句
                    "暂无强制结束记录。当 ADU.exe 出现句柄泄漏被自动拦截，或你手动点击强制结束后，会在此留档。", // 执行语句
                ) // 结束代码块
                .size(10.5) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块

        egui::ScrollArea::vertical() // 字段/参数 egui
            .id_salt("adu_guard_history_scroll") // 调用方法 id_salt
            .max_height(260.0) // 调用方法 max_height
            .show(ui, |ui| { // 调用方法 show
                for ev in history { // 遍历循环
                    let over = ev.handles >= ev.threshold; // 绑定变量 over
                    ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                        ui.set_min_width(ui.available_width()); // 执行语句
                        ui.horizontal_wrapped(|ui| { // 执行语句
                            ui_kit::mono(ui, &ev.timestamp, 10.0, theme::faint()); // 字段/参数 ui_kit
                            if ev.auto { // 条件判断
                                ui_kit::badge( // 字段/参数 ui_kit
                                    ui, // 传入或列举 ui
                                    "自动拦截", // 执行语句
                                    theme::accent_soft(), // 字段/参数 theme
                                    theme::accent(), // 字段/参数 theme
                                ); // 执行语句
                            } else { // 否则分支
                                ui_kit::badge(ui, "手动结束", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                            } // 结束代码块
                            ui_kit::mono(ui, &format!("PID {}", ev.pid), 10.5, theme::text()); // 字段/参数 ui_kit
                            ui.label( // 执行语句
                                RichText::new(format!( // 执行语句
                                    "{} 句柄 / 阈值 {}", // 执行语句
                                    format_handles(ev.handles), // 调用 format_handles
                                    format_handles(ev.threshold) // 调用 format_handles
                                )) // 执行语句
                                .size(10.5) // 调用方法 size
                                .color(if over { // 调用方法 color
                                    theme::danger() // 字段/参数 theme
                                } else { // 否则分支
                                    theme::text() // 字段/参数 theme
                                }), // 执行语句
                            ); // 执行语句
                            ui.label( // 执行语句
                                RichText::new(format!("{} MB", ev.working_set_mb)) // 执行语句
                                    .size(10.0) // 调用方法 size
                                    .color(theme::subtext()), // 调用方法 color
                            ); // 执行语句
                            if ev.success { // 条件判断
                                ui_kit::badge(ui, "已结束", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                            } else { // 否则分支
                                ui_kit::badge(ui, "失败", theme::danger_soft(), theme::danger()); // 字段/参数 ui_kit
                            } // 结束代码块
                        }); // 结束代码块
                        if !ev.message.is_empty() { // 条件判断
                            ui.add_space(2.0); // 执行语句
                            ui.label(RichText::new(&ev.message).size(9.5).color(theme::subtext())); // 执行语句
                        } // 结束代码块
                    }); // 结束代码块
                    ui.add_space(4.0); // 执行语句
                } // 结束代码块
            }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- layout helper ---------------------------------------------------------（中文说明：辅助方法）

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
