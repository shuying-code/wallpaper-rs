//! 智能感知：实时画面、在场时间线、当前状态、离开后自动锁屏、隐私与冲突。

use super::{fmt_minutes, two_col, wide_ghost, wide_primary, SenseCtx, AWAY_STEPS}; // 引入模块 super::
use wp_domain::contracts::sense::Presence; // 引入模块 wp_domain::contracts::sense::Presence
use wp_ui_kit::kit::{self as ui_kit, CamFrame}; // 引入模块 wp_ui_kit::kit::
use crate::PageAction; // 引入模块 crate::PageAction
use wp_ui_kit::theme; // 引入模块 wp_ui_kit::theme
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Color32, Id, Layout, RichText, Rounding, Sense, Stroke, Ui, Vec2}; // 引入模块 egui::

pub fn ui(ctx: &mut SenseCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    let presence = ctx.view.status.presence; // 绑定变量 presence
    let cam_failed = ctx.view.camera_error.is_some(); // 绑定变量 cam_failed
    ui.horizontal(|ui| { // 执行语句
        ui_kit::page_title( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "智能感知", // 执行语句
            if !ctx.cfg.enable { // 条件判断
                "总开关关闭 · 摄像头与后台任务均已停止" // 执行语句
            } else if ctx.view.camera_live { // 否则若满足条件
                "实时多脸巡检 · 人走锁屏 · 人回自动解锁" // 执行语句
            } else if cam_failed { // 否则若满足条件
                "没有摄像头时不进行智能感知" // 执行语句
            } else { // 否则分支
                "摄像头连接中 · 出帧后开始感知" // 执行语句
            }, // 结束代码块
        ); // 执行语句
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
            let (text, color) = if !ctx.cfg.enable { // 解构绑定变量
                ("总开关已关闭", theme::faint()) // 执行语句
            } else { // 否则分支
                match presence { // 模式匹配分支
                    Presence::Present => ("保护中 · 在场", theme::mint()), // 匹配分支处理
                    Presence::Countdown => ("即将锁定", theme::amber()), // 匹配分支处理
                    Presence::Locked => ("已锁定", theme::subtext()), // 匹配分支处理
                    Presence::Stranger => ("陌生人已锁定", theme::danger()), // 匹配分支处理
                    Presence::Unknown => ( // 匹配分支处理
                        if ctx.view.camera_live { // 条件判断
                            "等待检测" // 执行语句
                        } else if cam_failed { // 否则若满足条件
                            "无摄像头 · 感知暂停" // 执行语句
                        } else { // 否则分支
                            "摄像头连接中" // 执行语句
                        }, // 结束代码块
                        theme::faint(), // 字段/参数 theme
                    ), // 结束代码块
                } // 结束代码块
            }; // 结束代码块
            ui_kit::status_pill(ui, text, color); // 字段/参数 ui_kit
            ui.add_space(8.0); // 执行语句
            super::master_switch(ui, ctx); // 字段/参数 super
        }); // 结束代码块
    }); // 结束代码块
    ui.add_space(10.0); // 执行语句

    // 右栏放「当前状态 / 自动锁屏 / 隐私」，1100–1300px 时必须给它更多宽度，
    // 否则三格小指标会把「Win+L 锁屏」折成两行。
    let ratio = if ui.available_width() < 1300.0 { // 绑定变量 ratio
        0.62 // 执行语句
    } else { // 否则分支
        0.70 // 执行语句
    }; // 结束代码块
    two_col(ui, ctx.compact, ratio, 12.0, |ui, right| { // 调用 two_col
        if !right { // 条件判断
            camera_card(ctx, ui); // 调用 camera_card
            ui.add_space(12.0); // 执行语句
            timeline_card(ctx, ui); // 调用 timeline_card
        } else { // 否则分支
            status_card(ctx, ui); // 调用 status_card
            ui.add_space(12.0); // 执行语句
            auto_lock_card(ctx, ui); // 调用 auto_lock_card
            ui.add_space(12.0); // 执行语句
            privacy_card(ctx, ui); // 调用 privacy_card
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- 实时画面 ---------------------------------------------------------------

fn camera_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 camera_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        let tab_id = Id::new("sense.cam.tab"); // 绑定变量 tab_id
        let mut tab = ui.data(|d| d.get_temp::<usize>(tab_id)).unwrap_or(0); // 声明可变变量 tab
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "摄像头画面"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                let seg = super::segmented_ltr(ui, &["实时", "打码"], tab.min(1), 100.0); // 绑定变量 seg
                if let Some(i) = seg { // 模式匹配条件分支
                    ctx.cfg.privacy_mask = i == 1; // 赋值 ctx.cfg.privacy_mask
                    tab = i; // 赋值 tab
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.data_mut(|d| d.insert_temp(tab_id, tab)); // 执行语句
        ui.add_space(8.0); // 执行语句

        let present = matches!(ctx.view.status.presence, Presence::Present); // 绑定变量 present
        let cam_live = ctx.view.camera_live; // 绑定变量 cam_live
        ui_kit::camera_frame( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            300.0, // 执行语句
            &CamFrame { // 执行语句
                label: if cam_live { // 字段/参数 label
                    format!( // 格式化字符串
                        "CAM · {}×{} · {:.1} FPS", // 执行语句
                        ctx.view.preview_size.0, ctx.view.preview_size.1, ctx.view.fps // 执行语句
                    ) // 结束代码块
                } else { // 否则分支
                    "等待摄像头画面".into() // 执行语句
                }, // 结束代码块
                present, // 传入或列举 present
                authorized: ctx // 字段/参数 authorized
                    .view // 调用方法 view
                    .status // 调用方法 status
                    .face // 调用方法 face
                    .as_ref() // 调用方法 as_ref
                    .map(|f| f.enrolled) // 映射转换值
                    .unwrap_or(false), // 调用方法 unwrap_or
                masked: ctx.cfg.privacy_mask, // 字段/参数 masked
                live: cam_live, // 字段/参数 live
                texture: ctx.view.preview_tex.clone(), // 字段/参数 texture
                bbox: ctx.view.preview_bbox, // 字段/参数 bbox
                face_count: ctx.view.face_count, // 字段/参数 face_count
                overlay: ctx // 字段/参数 overlay
                    .view // 调用方法 view
                    .enrolling // 调用方法 enrolling
                    .as_ref() // 调用方法 as_ref
                    .map(|enroll| ui_kit::CamOverlay { // 映射转换值
                        title: format!( // 字段/参数 title
                            "录入第 {}/{} 步 · {}", // 执行语句
                            (enroll.samples + 1).min(enroll.needed.max(1)), // 执行语句
                            enroll.needed, // 执行语句
                            enroll.pose.label() // 执行语句
                        ), // 结束代码块
                        detail: enroll.hint.clone(), // 字段/参数 detail
                        progress: Some((enroll.samples, enroll.needed)), // 字段/参数 progress
                    }), // 执行语句
            }, // 结束代码块
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        let w = ui.available_width(); // 绑定变量 w
        let cw = (w - 30.0) / 4.0; // 绑定变量 cw
        let na = "—"; // 绑定变量 na
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 10.0; // 赋值 ui.spacing_mut().item...
            for (label, value, unit, color) in [ // 遍历循环
                ( // 开始代码块
                    "帧率", // 执行语句
                    if cam_live { // 条件判断
                        format!("{:.1}", ctx.view.fps) // 格式化字符串
                    } else { // 否则分支
                        na.to_string() // 执行语句
                    }, // 结束代码块
                    "fps", // 执行语句
                    theme::text(), // 字段/参数 theme
                ), // 结束代码块
                ( // 开始代码块
                    "验证间隔", // 执行语句
                    format!("{}", ctx.cfg.verify_interval_secs / 60), // 格式化字符串
                    "分钟", // 执行语句
                    theme::text(), // 字段/参数 theme
                ), // 结束代码块
                ( // 开始代码块
                    "上次验证", // 执行语句
                    ctx.view // 执行语句
                        .last_verify_ago // 调用方法 last_verify_ago
                        .map(fmt_short) // 映射转换值
                        .unwrap_or_else(|| na.to_string()), // 调用方法 unwrap_or_else
                    "", // 执行语句
                    theme::text(), // 字段/参数 theme
                ), // 结束代码块
                ( // 开始代码块
                    "下次验证", // 执行语句
                    ctx.view // 执行语句
                        .next_verify_in // 调用方法 next_verify_in
                        .map(fmt_short) // 映射转换值
                        .unwrap_or_else(|| "—".to_string()), // 调用方法 unwrap_or_else
                    "", // 执行语句
                    theme::accent(), // 字段/参数 theme
                ), // 结束代码块
            ] { // 执行语句
                ui.allocate_ui_with_layout( // 执行语句
                    Vec2::new(cw, 0.0), // 执行语句
                    Layout::top_down(Align::Min), // 执行语句
                    |ui| { // 执行语句
                        ui.set_width(cw); // 执行语句
                        ui_kit::metric(ui, label, &value, unit, color); // 字段/参数 ui_kit
                    }, // 结束代码块
                ); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        for line in camera_status_lines(ctx) { // 遍历循环
            ui.label(RichText::new(line).size(9.5).color(theme::faint())); // 执行语句
        } // 结束代码块
        if !cam_live { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.horizontal_wrapped(|ui| { // 执行语句
                if ui_kit::small_button(ui, "请求系统摄像头权限").clicked() { // 条件判断
                    ctx.actions.push(PageAction::RequestCameraPermission); // 执行语句
                } // 结束代码块
                ui.label( // 执行语句
                    RichText::new("会打开系统隐私授权页；授权后等待摄像头自动重连") // 执行语句
                        .size(9.5) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn camera_status_lines(ctx: &SenseCtx) -> Vec<String> { // 定义函数 camera_status_lines
    if ctx.view.camera_live { // 条件判断
        let mut lines = vec![ // 声明可变变量 lines
            format!("推理后端：{}", ctx.view.compute_backend), // 格式化字符串
            "画面本地处理、不上传；识别到已录入本人即解锁，其他人脸不会阻止。".to_string(), // 执行语句
            format!( // 格式化字符串
                "连续验证失败 {}/{} 次后立即锁屏；验证成功或手动解锁后重新计数。", // 执行语句
                ctx.view.verify_failures, ctx.cfg.verify_fail_limit // 执行语句
            ), // 结束代码块
        ]; // 执行语句
        if ctx.view.unknown_faces > 0 { // 条件判断
            lines.push(format!( // 执行语句
                "画面中有 {} 张未授权人脸；没有本人时确认后将锁定。", // 执行语句
                ctx.view.unknown_faces // 执行语句
            )); // 执行语句
        } // 结束代码块
        if let Some(cam) = &ctx.view.camera { // 模式匹配条件分支
            lines.push(format!("状态：{cam}")); // 执行语句
        } // 结束代码块
        return lines; // 返回结果
    } // 结束代码块
    if !ctx.cfg.enable { // 条件判断
        return vec!["智能感知已关闭；摄像头与自动锁屏都不会运行。".to_string()]; // 返回结果
    } // 结束代码块
    let mut lines = // 声明可变变量 lines
        vec!["没有可用摄像头时不进行智能感知，也不会改用键鼠空闲检测锁屏。".to_string()]; // 执行语句
    if let Some(err) = &ctx.view.camera_error { // 模式匹配条件分支
        lines.push(format!("采集失败：{err}")); // 执行语句
    } else if !ctx.view.camera_status.is_empty() { // 否则若满足条件
        lines.push(format!("采集状态：{}", ctx.view.camera_status)); // 执行语句
    } // 结束代码块
    lines // 执行语句
} // 结束代码块

// ---- 在场时间线 -------------------------------------------------------------

fn timeline_notes(ctx: &SenseCtx) -> Vec<String> { // 定义函数 timeline_notes
    let mut notes = vec!["时间线展示本次连续识别状态；今日锁定与离开次数会持久化。".to_string()]; // 声明可变变量 notes
    if !ctx.view.camera_live { // 条件判断
        notes.push("没有摄像头时感知暂停；时间线只保留此前的人脸在场记录。".to_string()); // 执行语句
    } // 结束代码块
    notes // 执行语句
} // 结束代码块

fn timeline_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 timeline_card
    let st = &ctx.view.status; // 绑定变量 st
    let hold = st.present_for.as_secs() as f32; // 绑定变量 hold
    let away = st.away_for.as_secs() as f32; // 绑定变量 away
    let has_presence_history = hold + away > 0.5; // 绑定变量 has_presence_history
    let ratio = if has_presence_history { // 绑定变量 ratio
        (hold / (hold + away)).clamp(0.02, 0.98) // 执行语句
    } else { // 否则分支
        0.0 // 执行语句
    }; // 结束代码块
    let presence = st.presence; // 绑定变量 presence
    // 今日统计是持久化的真实计数；事件流只保留本次启动的最近 40 条，
    // 不能拿它冒充「今日离开次数」。
    let leave_count = ctx.view.away_today; // 绑定变量 leave_count
    let timeline_title = if ctx.view.camera_live { // 绑定变量 timeline_title
        "近 60 分钟 · 绿=在场 · 灰=离开" // 执行语句
    } else { // 否则分支
        "本次状态示意 · 未保存历史采样" // 执行语句
    }; // 结束代码块

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "在场时间线"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(timeline_title) // 执行语句
                        .size(9.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句

        ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
            let bars = 60usize; // 绑定变量 bars
            let gap = 2.0; // 绑定变量 gap
            let w = ui.available_width(); // 绑定变量 w
            let cell = ((w - gap * (bars as f32 - 1.0)) / bars as f32).max(1.0); // 绑定变量 cell
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover()); // 解构绑定变量
            let painter = ui.painter(); // 绑定变量 painter
            for i in 0..bars { // 遍历循环
                let f = i as f32 / (bars as f32 - 1.0); // 绑定变量 f
                // 没有真实历史时整条灰掉；不要用固定占比伪装成 60 分钟采样。
                let mut color = if has_presence_history && f < ratio { // 声明可变变量 color
                    theme::mint() // 字段/参数 theme
                } else { // 否则分支
                    theme::border() // 字段/参数 theme
                }; // 结束代码块
                if presence == Presence::Countdown && i + 5 >= bars { // 条件判断
                    color = theme::amber(); // 赋值 color
                } // 结束代码块
                if matches!(presence, Presence::Locked | Presence::Stranger) { // 条件判断
                    color = theme::border(); // 赋值 color
                } // 结束代码块
                let r = egui::Rect::from_min_size( // 绑定变量 r
                    egui::pos2(rect.left() + i as f32 * (cell + gap), rect.top()), // 字段/参数 egui
                    Vec2::new(cell, rect.height()), // 执行语句
                ); // 执行语句
                painter.rect_filled(r, Rounding::same(1.5), color); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(5.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new(if ctx.view.camera_live { // 执行语句
                    "60 分钟前" // 执行语句
                } else { // 否则分支
                    "示意起点" // 执行语句
                }) // 结束代码块
                .size(8.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label(RichText::new("现在").size(8.5).color(theme::faint())); // 执行语句
                ui.label( // 执行语句
                    RichText::new(if ctx.view.camera_live { // 执行语句
                        "30 分钟前" // 执行语句
                    } else { // 否则分支
                        "示意" // 执行语句
                    }) // 结束代码块
                    .size(8.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(10.0); // 执行语句

        let w = ui.available_width(); // 绑定变量 w
        let cw = (w - 30.0) / 4.0; // 绑定变量 cw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 10.0; // 赋值 ui.spacing_mut().item...
            let present_text = if has_presence_history { // 绑定变量 present_text
                fmt_minutes(st.present_for) // 调用 fmt_minutes
            } else { // 否则分支
                "—".to_string() // 执行语句
            }; // 结束代码块
            ui.allocate_ui_with_layout(Vec2::new(cw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(cw); // 执行语句
                ui_kit::metric( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    "在场时长", // 执行语句
                    &present_text, // 执行语句
                    if has_presence_history { "min" } else { "" }, // 条件判断
                    theme::mint(), // 字段/参数 theme
                ); // 执行语句
                ui_kit::bar( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    if has_presence_history { ratio } else { 0.0 }, // 条件判断
                    theme::mint(), // 字段/参数 theme
                    4.0, // 执行语句
                ); // 执行语句
            }); // 结束代码块
            ui.allocate_ui_with_layout(Vec2::new(cw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(cw); // 执行语句
                let color = if leave_count > 0 { // 绑定变量 color
                    theme::amber() // 字段/参数 theme
                } else { // 否则分支
                    theme::subtext() // 字段/参数 theme
                }; // 结束代码块
                ui_kit::metric(ui, "离开次数", &format!("{}", leave_count), "次", color); // 字段/参数 ui_kit
                ui_kit::bar( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    (leave_count as f32 / 8.0).clamp(0.04, 1.0), // 执行语句
                    theme::amber(), // 字段/参数 theme
                    4.0, // 执行语句
                ); // 执行语句
            }); // 结束代码块
            ui.allocate_ui_with_layout(Vec2::new(cw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(cw); // 执行语句
                ui_kit::metric(ui, "平均响应", "—", "接入后显示", theme::subtext()); // 字段/参数 ui_kit
                ui_kit::bar(ui, 0.0, theme::border2(), 4.0); // 字段/参数 ui_kit
            }); // 结束代码块
            ui.allocate_ui_with_layout(Vec2::new(cw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(cw); // 执行语句
                ui_kit::metric(ui, "误锁屏", "—", "接入后显示", theme::subtext()); // 字段/参数 ui_kit
                ui_kit::bar(ui, 0.0, theme::border2(), 4.0); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块

        ui.add_space(12.0); // 执行语句
        for note in timeline_notes(ctx) { // 遍历循环
            ui.label(RichText::new(note).size(9.0).color(theme::faint())); // 执行语句
        } // 结束代码块
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "最近事件"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::ghost_button(ui, "全部记录  ›"); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(2.0); // 执行语句
        if ctx.view.events.is_empty() { // 条件判断
            ui.label( // 执行语句
                RichText::new("本次启动尚无事件。") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        for (time, text) in ctx.view.events.iter().take(5) { // 遍历循环
            event_row(ui, time, text); // 调用 event_row
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn event_badge(text: &str) -> (&'static str, Color32, Color32) { // 定义函数 event_badge
    if text.contains("陌生人") { // 条件判断
        ("陌生人", theme::danger_soft(), theme::danger()) // 执行语句
    } else if text.contains("返回") || text.contains("解锁") { // 否则若满足条件
        ("自动解锁", theme::mint_soft(), theme::mint()) // 执行语句
    } else if text.contains("离开") || text.contains("锁定") || text.contains("锁屏") { // 否则若满足条件
        ("已锁定", theme::amber_soft(), theme::amber()) // 执行语句
    } else { // 否则分支
        ("已识别", theme::extreme(), theme::subtext()) // 执行语句
    } // 结束代码块
} // 结束代码块

fn event_row(ui: &mut Ui, time: &str, text: &str) { // 定义函数 event_row
    let (label, fill, color) = event_badge(text); // 解构绑定变量
    ui.horizontal(|ui| { // 执行语句
        ui.spacing_mut().item_spacing.x = 9.0; // 赋值 ui.spacing_mut().item...
        let (dot, _) = ui.allocate_exact_size(Vec2::splat(5.0), Sense::hover()); // 解构绑定变量
        ui.painter().circle_filled(dot.center(), 2.5, color); // 执行语句
        ui_kit::mono(ui, time, 9.0, theme::faint()); // 字段/参数 ui_kit
        ui.label(RichText::new(text).size(11.0).color(theme::text())); // 执行语句
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
            ui_kit::badge(ui, label, fill, color); // 字段/参数 ui_kit
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- 当前状态 ---------------------------------------------------------------

fn presence_color(p: Presence) -> Color32 { // 定义函数 presence_color
    match p { // 模式匹配分支
        Presence::Present => theme::mint(), // 匹配分支处理
        Presence::Countdown => theme::amber(), // 匹配分支处理
        Presence::Stranger => theme::danger(), // 匹配分支处理
        Presence::Locked | Presence::Unknown => theme::subtext(), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn status_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 status_card
    let st = &ctx.view.status; // 绑定变量 st
    let color = presence_color(st.presence); // 绑定变量 color
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "当前状态"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(if ctx.cfg.enable { // 执行语句
                        if ctx.view.camera_live { // 条件判断
                            format!("每 {} 分钟验证一次", ctx.cfg.verify_interval_secs / 60) // 格式化字符串
                        } else if ctx.view.camera_error.is_some() { // 否则若满足条件
                            "无摄像头 · 感知暂停".to_string() // 执行语句
                        } else { // 否则分支
                            "摄像头连接中".to_string() // 执行语句
                        } // 结束代码块
                    } else { // 否则分支
                        "保护已停用".to_string() // 执行语句
                    }) // 结束代码块
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 10.0; // 赋值 ui.spacing_mut().item...
            let (avatar, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover()); // 解构绑定变量
            let p = ui.painter(); // 绑定变量 p
            p.circle_filled(avatar.center(), 19.0, theme::extreme()); // 执行语句
            p.circle_stroke( // 执行语句
                avatar.center(), // 执行语句
                19.0, // 执行语句
                Stroke::new(1.0_f32, theme::border2()), // 执行语句
            ); // 执行语句
            p.text( // 执行语句
                avatar.center(), // 执行语句
                egui::Align2::CENTER_CENTER, // 字段/参数 egui
                "人", // 执行语句
                egui::FontId::proportional(15.0), // 字段/参数 egui
                color, // 传入或列举 color
            ); // 执行语句
            ui.vertical(|ui| { // 执行语句
                ui.horizontal(|ui| { // 执行语句
                    ui.spacing_mut().item_spacing.x = 7.0; // 赋值 ui.spacing_mut().item...
                    ui.label( // 执行语句
                        RichText::new(st.presence.label()) // 执行语句
                            .size(20.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(color), // 调用方法 color
                    ); // 执行语句
                    if let Some(face) = st.face.as_ref().filter(|_| ctx.view.camera_live) { // 模式匹配条件分支
                        if !face.verified { // 条件判断
                            ui_kit::badge(ui, "待验证", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                        } else if face.enrolled { // 否则若满足条件
                            ui_kit::badge(ui, "已授权", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                        } else if face.authorized { // 否则若满足条件
                            ui_kit::badge(ui, "仅在场", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                        } else { // 否则分支
                            ui_kit::badge(ui, "未授权", theme::danger_soft(), theme::danger()); // 字段/参数 ui_kit
                        } // 结束代码块
                    } // 结束代码块
                }); // 结束代码块
                let detail = if !ctx.cfg.enable { // 绑定变量 detail
                    "智能感知总开关已关闭 · 摄像头与所有后台任务均已停止".to_string() // 执行语句
                } else if !ctx.view.camera_live { // 否则若满足条件
                    if ctx.view.camera_error.is_some() { // 条件判断
                        "未检测到可用摄像头 · 智能感知暂停（不会改用键鼠空闲锁屏）".to_string() // 执行语句
                    } else { // 否则分支
                        "摄像头正在连接或等待首帧；出帧前不进行离开判定".to_string() // 执行语句
                    } // 结束代码块
                } else if ctx.view.unknown_faces > 0 { // 否则若满足条件
                    format!( // 格式化字符串
                        "画面中 {} 人：已识别 {} 人，未授权 {} 人 · 正在确认", // 执行语句
                        ctx.view.face_count.max(1), // 执行语句
                        ctx.view.known_faces, // 执行语句
                        ctx.view.unknown_faces // 执行语句
                    ) // 结束代码块
                } else if let Some(face) = st.face.as_ref().filter(|f| f.verified) { // 否则若满足条件
                    if face.enrolled { // 条件判断
                        format!( // 格式化字符串
                            "{} · 相似度 {:.0}% · 上次验证 {} · 人脸框 {}", // 执行语句
                            face.name, // 执行语句
                            face.similarity * 100.0, // 执行语句
                            ctx.view // 执行语句
                                .last_verify_ago // 调用方法 last_verify_ago
                                .map(fmt_short) // 映射转换值
                                .unwrap_or_else(|| "—".to_string()), // 调用方法 unwrap_or_else
                            ctx.view.face_count.max(1) // 执行语句
                        ) // 结束代码块
                    } else { // 否则分支
                        format!( // 格式化字符串
                            "最近一次验证未命中本地人脸库 · 相似度 {:.0}%", // 执行语句
                            face.similarity * 100.0 // 执行语句
                        ) // 结束代码块
                    } // 结束代码块
                } else if st.face.is_some() { // 否则若满足条件
                    format!( // 格式化字符串
                        "画面中有人脸 · 实时核对身份中{}", // 执行语句
                        ctx.view // 执行语句
                            .next_verify_in // 调用方法 next_verify_in
                            .map(|d| format!("（下次定时验证 {} 后）", fmt_short(d))) // 映射转换值
                            .unwrap_or_default() // 调用方法 unwrap_or_default
                    ) // 结束代码块
                } else { // 否则分支
                    format!("未检测到人脸 · 连续在场 {}", fmt_clock(st.present_for)) // 格式化字符串
                }; // 结束代码块
                ui.label(RichText::new(detail).size(9.5).color(theme::faint())); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(10.0); // 执行语句

        let w = ui.available_width(); // 绑定变量 w
        // 窄栏时三格并排会让值折行，改为竖排三个 soft_block。
        let cols = if w < 330.0 { 1 } else { 3 }; // 绑定变量 cols
        let cw = (w - 10.0 * (cols as f32 - 1.0)) / cols as f32; // 绑定变量 cw
        let unlock = if ctx.cfg.lock_mode == wp_domain::config::LockMode::System { // 绑定变量 unlock
            "系统认证" // 执行语句
        } else if ctx.view.faces.is_empty() { // 否则若满足条件
            "需先录入" // 执行语句
        } else if !ctx.view.camera_live { // 否则若满足条件
            "等待摄像头" // 执行语句
        } else if ctx.cfg.require_pin || !ctx.cfg.auto_unlock { // 否则若满足条件
            "仅手动" // 执行语句
        } else { // 否则分支
            "自动" // 执行语句
        }; // 结束代码块
        let first = ctx // 绑定变量 first
            .cfg // 调用方法 cfg
            .lock_actions // 调用方法 lock_actions
            .first() // 调用方法 first
            .map(|a| a.label()) // 映射转换值
            .unwrap_or("未配置"); // 调用方法 unwrap_or
        let cells: [(&str, String); 3] = [ // 绑定变量 cells
            ("离开判定", format!("{}s", ctx.cfg.away_secs)), // 执行语句
            ("锁屏动作", first.to_string()), // 执行语句
            ("解锁方式", unlock.to_string()), // 执行语句
        ]; // 执行语句
        let mut idx = 0; // 声明可变变量 idx
        while idx < cells.len() { // 条件循环
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 10.0; // 赋值 ui.spacing_mut().item...
                for (k, v) in cells.iter().skip(idx).take(cols) { // 遍历循环
                    ui.allocate_ui_with_layout( // 执行语句
                        Vec2::new(cw, 0.0), // 执行语句
                        Layout::top_down(Align::Min), // 执行语句
                        |ui| { // 执行语句
                            ui.set_width(cw); // 执行语句
                            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                                ui.label(RichText::new(*k).size(9.0).color(theme::faint())); // 执行语句
                                ui.add( // 执行语句
                                    egui::Label::new( // 字段/参数 egui
                                        RichText::new(v).size(12.5).strong().color(theme::text()), // 执行语句
                                    ) // 结束代码块
                                    .wrap_mode(egui::TextWrapMode::Truncate), // 调用方法 wrap_mode
                                ); // 执行语句
                            }); // 结束代码块
                        }, // 结束代码块
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            idx += cols; // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn fmt_clock(d: std::time::Duration) -> String { // 定义函数 fmt_clock
    let s = d.as_secs(); // 绑定变量 s
    format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60) // 格式化字符串
} // 结束代码块

fn fmt_short(d: std::time::Duration) -> String { // 定义函数 fmt_short
    let s = d.as_secs(); // 绑定变量 s
    if s < 60 { // 条件判断
        format!("{s}s") // 格式化字符串
    } else if s < 3600 { // 否则若满足条件
        format!("{}m{:02}s", s / 60, s % 60) // 格式化字符串
    } else { // 否则分支
        format!("{}h{:02}m", s / 3600, (s / 60) % 60) // 格式化字符串
    } // 结束代码块
} // 结束代码块

// ---- 离开后自动锁屏 ---------------------------------------------------------

fn auto_lock_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 auto_lock_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "离开后自动锁屏"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new("拖动阈值即时生效") // 执行语句
                        .size(9.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 6.0; // 赋值 ui.spacing_mut().item...
            ui_kit::mono(ui, &format!("{}", ctx.cfg.away_secs), 30.0, theme::text()); // 字段/参数 ui_kit
            ui.label(RichText::new("秒后锁定").size(11.0).color(theme::subtext())); // 执行语句
        }); // 结束代码块
        ui.label( // 执行语句
            RichText::new(if ctx.view.camera_live { // 执行语句
                "连续检测不到人脸开始计时；没有摄像头时不会锁屏" // 执行语句
            } else { // 否则分支
                "没有可用摄像头：智能感知暂停，不会用键鼠空闲计时" // 执行语句
            }) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句

        let idx = super::away_index(ctx.cfg.away_secs); // 绑定变量 idx
        let labels: Vec<String> = AWAY_STEPS.iter().map(|s| format!("{}s", s)).collect(); // 绑定变量 labels
        let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect(); // 绑定变量 refs
        if let Some(i) = ui_kit::segmented(ui, &refs, idx) { // 模式匹配条件分支
            ctx.cfg.away_secs = AWAY_STEPS[i.min(AWAY_STEPS.len() - 1)]; // 赋值 ctx.cfg.away_secs
            ctx.actions.push(PageAction::Save); // 执行语句
        } // 结束代码块
        ui.add_space(6.0); // 执行语句
        let frac = (ctx.cfg.away_secs as f32 / 180.0).clamp(0.02, 1.0); // 绑定变量 frac
        ui_kit::tick_bar(ui, frac, theme::accent()); // 字段/参数 ui_kit
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("0s").size(8.5).color(theme::faint())); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label(RichText::new("180s").size(8.5).color(theme::faint())); // 执行语句
                ui.label(RichText::new("90s").size(8.5).color(theme::faint())); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(10.0); // 执行语句

        let w = ui.available_width(); // 绑定变量 w
        let bw = (w - 10.0) / 2.0; // 绑定变量 bw
        ui.horizontal(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 10.0; // 赋值 ui.spacing_mut().item...
            if wide_primary(ui, "立即锁定", true, bw).clicked() { // 条件判断
                ctx.actions.push(PageAction::LockNow); // 执行语句
            } // 结束代码块
            if wide_ghost(ui, "我还在", bw).clicked() { // 条件判断
                ctx.actions.push(PageAction::StillHere); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(4.0); // 执行语句
        let note = if let Some((time, text)) = ctx.view.events.first() { // 绑定变量 note
            format!("上次事件 {} · {}", time, text) // 格式化字符串
        } else { // 否则分支
            "尚无锁定记录".to_string() // 执行语句
        }; // 结束代码块
        ui.label(RichText::new(note).size(8.8).color(theme::faint())); // 执行语句
    }); // 结束代码块
} // 结束代码块

// ---- 隐私与冲突 -------------------------------------------------------------

fn privacy_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 privacy_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "隐私与冲突"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                let n = [ // 绑定变量 n
                    ctx.cfg.privacy_mask, // 执行语句
                    ctx.cfg.exempt_fullscreen, // 执行语句
                    ctx.cfg.stranger_snapshot, // 执行语句
                ] // 结束代码块
                .iter() // 调用方法 iter
                .filter(|v| **v) // 按条件过滤
                .count(); // 调用方法 count
                ui.label( // 执行语句
                    RichText::new(format!("{} 项保护", n)) // 执行语句
                        .size(9.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(4.0); // 执行语句
        // 每行的标签必须与它真正写回的字段一致：之前「摄像头占用」写的是
        // `stranger_snapshot`（陌生人快照），「本地推理」写的是预览打码，
        // 用户根本不知道自己关了什么。
        let rows: [(&str, &str, &str, Color32); 3] = [ // 绑定变量 rows
            ( // 开始代码块
                "预览打码", // 执行语句
                "预览画面遮住人脸区域", // 执行语句
                if ctx.cfg.privacy_mask { // 条件判断
                    "已打码" // 执行语句
                } else { // 否则分支
                    "原画" // 执行语句
                }, // 结束代码块
                theme::subtext(), // 字段/参数 theme
            ), // 结束代码块
            ( // 开始代码块
                "全屏播放不锁屏", // 执行语句
                "视频 / 游戏 / 演示时暂停判定", // 执行语句
                "暂停判定", // 执行语句
                theme::subtext(), // 字段/参数 theme
            ), // 结束代码块
            ( // 开始代码块
                "陌生人快照", // 执行语句
                "检测到未授权人脸时留一帧本地画面", // 执行语句
                if ctx.cfg.stranger_snapshot { // 条件判断
                    "留痕" // 执行语句
                } else { // 否则分支
                    "不留" // 执行语句
                }, // 结束代码块
                theme::subtext(), // 字段/参数 theme
            ), // 结束代码块
        ]; // 执行语句
        let mut on = [ // 声明可变变量 on
            ctx.cfg.privacy_mask, // 执行语句
            ctx.cfg.exempt_fullscreen, // 执行语句
            ctx.cfg.stranger_snapshot, // 执行语句
        ]; // 执行语句
        for (i, (k, desc, value, color)) in rows.iter().enumerate() { // 遍历循环
            let mut v = on[i]; // 声明可变变量 v
            super::switch_row(ui, &mut v, k, value, *color); // 字段/参数 super
            ui.label(RichText::new(*desc).size(9.0).color(theme::faint())); // 执行语句
            ui.add_space(2.0); // 执行语句
            on[i] = v; // 赋值 on[i]
        } // 结束代码块
        ctx.cfg.privacy_mask = on[0]; // 赋值 ctx.cfg.privacy_mask
        ctx.cfg.exempt_fullscreen = on[1]; // 赋值 ctx.cfg.exempt_fullsc...
        ctx.cfg.stranger_snapshot = on[2]; // 赋值 ctx.cfg.stranger_snap...

        ui.add_space(4.0); // 执行语句
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "摄像头", // 执行语句
            if ctx.view.camera_live { // 条件判断
                "已连接 · 定时验证" // 执行语句
            } else { // 否则分支
                "未连接 · 感知暂停" // 执行语句
            }, // 结束代码块
            if ctx.view.camera_live { // 条件判断
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::faint() // 字段/参数 theme
            }, // 结束代码块
        ); // 执行语句

        ui.add_space(6.0); // 执行语句
        ui_kit::notice_card( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            if ctx.cfg.lock_mode == wp_domain::config::LockMode::App { // 条件判断
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::amber() // 字段/参数 theme
            }, // 结束代码块
            if ctx.cfg.lock_mode == wp_domain::config::LockMode::App { // 条件判断
                "应用锁屏 · 可自动解锁" // 执行语句
            } else { // 否则分支
                "系统锁屏 · 无法自动解锁" // 执行语句
            }, // 结束代码块
            if ctx.cfg.lock_mode == wp_domain::config::LockMode::App { // 条件判断
                "应用内全屏锁屏识别到已授权人脸后自动解除；它不是 Windows 安全桌面，不能替代系统级安全登录。" // 执行语句
            } else { // 否则分支
                "Win+L 进入 LogonUI 安全桌面，第三方程序无法注入凭据；人回来只能唤醒屏幕，仍需 Windows 认证。" // 执行语句
            }, // 结束代码块
            None, // 空选项值
        ); // 执行语句
        ui.add_space(4.0); // 执行语句
        let bw = ui.available_width(); // 绑定变量 bw
        if super::wide_ghost(ui, "管理授权人脸", bw).clicked() { // 条件判断
            ctx.actions.push(PageAction::ManageFaces); // 执行语句
        } // 结束代码块
        ui.label( // 执行语句
            RichText::new(format!( // 执行语句
                "本地已录入 {} 位 · 特征保存在配置目录 faces/gallery.json", // 执行语句
                ctx.view.faces.len() // 执行语句
            )) // 执行语句
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(4.0); // 执行语句
        if let Some(face) = ctx.view.status.face.as_ref() { // 模式匹配条件分支
            if face.enrolled { // 条件判断
                ui.label( // 执行语句
                    RichText::new(format!( // 执行语句
                        "最近识别：{} · 相似度 {:.1}% · 阈值 {:.0}% / {:.0}%", // 执行语句
                        face.name, // 执行语句
                        face.similarity * 100.0, // 执行语句
                        ctx.cfg.face_threshold_for( // 执行语句
                            wp_domain::domain::sense::model::FaceModelKind::Sface128 // 字段/参数 wp_domain
                        ) * 100.0, // 执行语句
                        ctx.cfg.face_threshold_for( // 执行语句
                            wp_domain::domain::sense::model::FaceModelKind::ArcFace512 // 字段/参数 wp_domain
                        ) * 100.0 // 执行语句
                    )) // 执行语句
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            } else if face.authorized { // 否则若满足条件
                ui.label( // 执行语句
                    RichText::new("本地人脸库为空：当前只做在场检测，不会自动解锁") // 执行语句
                        .size(9.0) // 调用方法 size
                        .color(theme::amber()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块
