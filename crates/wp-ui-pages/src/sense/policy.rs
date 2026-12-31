//! 锁屏策略：场景预设、离开判定、锁定动作、解锁策略、安全兜底、授权人脸。

use super::{fmt_minutes, setting_row, two_col, SenseCtx, AWAY_STEPS}; // 引入模块 super::
use wp_domain::config::LockAction; // 引入模块 wp_domain::config::LockAction
use wp_ui_kit::kit::{self as ui_kit, CamFrame}; // 引入模块 wp_ui_kit::kit::
use crate::PageAction; // 引入模块 crate::PageAction
use wp_ui_kit::theme; // 引入模块 wp_ui_kit::theme
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Layout, RichText, Rounding, Sense, Stroke, Ui, Vec2}; // 引入模块 egui::

pub fn ui(ctx: &mut SenseCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    ui.horizontal(|ui| { // 执行语句
        ui_kit::page_title(ui, "锁屏策略", "离开多久锁 · 谁能解锁"); // 字段/参数 ui_kit
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
            ui_kit::status_pill( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                if ctx.cfg.enable { // 条件判断
                    "策略已启用" // 执行语句
                } else { // 否则分支
                    "已停用" // 执行语句
                }, // 结束代码块
                if ctx.cfg.enable { // 条件判断
                    theme::accent() // 字段/参数 theme
                } else { // 否则分支
                    theme::faint() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            super::master_switch(ui, ctx); // 字段/参数 super
        }); // 结束代码块
    }); // 结束代码块
    ui.add_space(10.0); // 执行语句

    presets(ctx, ui); // 调用 presets
    ui.add_space(12.0); // 执行语句

    two_col(ui, ctx.compact, 0.5, 12.0, |ui, right| { // 调用 two_col
        if !right { // 条件判断
            away_card(ctx, ui); // 调用 away_card
            ui.add_space(12.0); // 执行语句
            actions_card(ctx, ui); // 调用 actions_card
        } else { // 否则分支
            unlock_card(ctx, ui); // 调用 unlock_card
            ui.add_space(12.0); // 执行语句
            fallback_card(ctx, ui); // 调用 fallback_card
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(12.0); // 执行语句

    two_col(ui, ctx.compact, 0.5, 12.0, |ui, right| { // 调用 two_col
        if !right { // 条件判断
            faces_card(ctx, ui); // 调用 faces_card
        } else { // 否则分支
            recent_card(ctx, ui); // 调用 recent_card
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- 场景预设 ---------------------------------------------------------------

struct Preset { // 定义结构体 Preset
    name: &'static str, // 字段/参数 name
    desc: &'static str, // 字段/参数 desc
    away: u32, // 字段/参数 away
    pin: bool, // 字段/参数 pin
    stranger: bool, // 字段/参数 stranger
    auto_unlock: bool, // 字段/参数 auto_unlock
} // 结束代码块

const PRESETS: [Preset; 3] = [ // 定义常量 PRESETS
    Preset { // 构造或分支 Preset
        name: "办公室", // 字段/参数 name
        desc: "30s · 应用锁屏 · 已录入人脸自动解锁", // 字段/参数 desc
        away: 30, // 字段/参数 away
        pin: false, // 字段/参数 pin
        stranger: true, // 字段/参数 stranger
        auto_unlock: true, // 字段/参数 auto_unlock
    }, // 结束代码块
    Preset { // 构造或分支 Preset
        name: "家庭", // 字段/参数 name
        desc: "60s · 仅本人解锁", // 字段/参数 desc
        away: 60, // 字段/参数 away
        pin: false, // 字段/参数 pin
        stranger: false, // 字段/参数 stranger
        auto_unlock: true, // 字段/参数 auto_unlock
    }, // 结束代码块
    Preset { // 构造或分支 Preset
        name: "公共空间", // 字段/参数 name
        desc: "10s · 仅手动解锁 · 陌生人立即锁定", // 字段/参数 desc
        away: 10, // 字段/参数 away
        pin: true, // 字段/参数 pin
        stranger: true, // 字段/参数 stranger
        auto_unlock: false, // 字段/参数 auto_unlock
    }, // 结束代码块
]; // 执行语句

fn selected_preset(cfg: &wp_domain::config::SenseCfg) -> Option<usize> { // 定义函数 selected_preset
    // 设计稿只按「离开秒数 + 是否要 PIN」区分预设：这三组在二维上已互不相同，
    // 再把陌生人策略算进来会让用户手动改过它之后整组预设都显示未选中。
    PRESETS // 执行语句
        .iter() // 调用方法 iter
        .position(|p| p.away == cfg.away_secs && p.pin == cfg.require_pin) // 调用方法 position
} // 结束代码块

fn presets(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 presets
    let selected = selected_preset(ctx.cfg); // 绑定变量 selected
    let cols = if ctx.compact || ui.available_width() < 620.0 { // 绑定变量 cols
        1 // 执行语句
    } else { // 否则分支
        3 // 执行语句
    }; // 结束代码块
    let gap = 12.0; // 绑定变量 gap
    let w = ui.available_width(); // 绑定变量 w
    let card_w = (w - gap * (cols as f32 - 1.0)) / cols as f32; // 绑定变量 card_w

    let mut clicked: Option<usize> = None; // 声明可变变量 clicked
    for row in 0..(PRESETS.len() + cols - 1) / cols { // 遍历循环
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = gap; // 赋值 ui.spacing_mut().item...
            for c in 0..cols { // 遍历循环
                let i = row * cols + c; // 绑定变量 i
                if i >= PRESETS.len() { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let p = &PRESETS[i]; // 绑定变量 p
                let on = selected == Some(i); // 绑定变量 on
                let resp = egui::Frame::none() // 绑定变量 resp
                    .fill(if on { // 调用方法 fill
                        theme::accent_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::card() // 字段/参数 theme
                    }) // 结束代码块
                    .stroke(Stroke::new( // 调用方法 stroke
                        if on { 1.5_f32 } else { 1.0_f32 }, // 条件判断
                        if on { theme::accent() } else { theme::border() }, // 条件判断
                    )) // 执行语句
                    .rounding(Rounding::same(ui_kit::CARD_R)) // 调用方法 rounding
                    .inner_margin(egui::Margin::symmetric(14.0, 12.0)) // 调用方法 inner_margin
                    .show(ui, |ui| { // 调用方法 show
                        // `Frame::show` 继承父 Ui 的排版方向；网格在
                        // `horizontal_top` 里，必须显式切成竖向，否则卡片内容横排。
                        ui.vertical(|ui| { // 执行语句
                            ui.set_width(card_w - 28.0); // 执行语句
                            ui.horizontal(|ui| { // 执行语句
                                ui.label( // 执行语句
                                    RichText::new(p.name) // 执行语句
                                        .size(12.5) // 调用方法 size
                                        .strong() // 调用方法 strong
                                        .color(theme::text()), // 调用方法 color
                                ); // 执行语句
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                                    if on { // 条件判断
                                        ui_kit::badge(ui, "当前", theme::accent(), theme::card()); // 字段/参数 ui_kit
                                    } // 结束代码块
                                }); // 结束代码块
                            }); // 结束代码块
                            ui.add_space(2.0); // 执行语句
                            ui.label(RichText::new(p.desc).size(9.5).color(if on { // 执行语句
                                theme::accent_deep() // 字段/参数 theme
                            } else { // 否则分支
                                theme::faint() // 字段/参数 theme
                            })); // 执行语句
                        }); // 结束代码块
                    }) // 结束代码块
                    .response; // 调用方法 response
                let resp = resp // 绑定变量 resp
                    .interact(Sense::click()) // 调用方法 interact
                    .on_hover_cursor(egui::CursorIcon::PointingHand); // 调用方法 on_hover_cursor
                if resp.clicked() { // 条件判断
                    clicked = Some(i); // 赋值 clicked
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块
    } // 结束代码块

    if let Some(i) = clicked { // 模式匹配条件分支
        let p = &PRESETS[i]; // 绑定变量 p
        ctx.cfg.away_secs = p.away; // 赋值 ctx.cfg.away_secs
        ctx.cfg.require_pin = p.pin; // 赋值 ctx.cfg.require_pin
        ctx.cfg.stranger_lock = p.stranger; // 赋值 ctx.cfg.stranger_lock
        ctx.cfg.auto_unlock = p.auto_unlock; // 赋值 ctx.cfg.auto_unlock
        ctx.actions.push(PageAction::Save); // 执行语句
    } // 结束代码块
} // 结束代码块

// ---- 离开判定 ---------------------------------------------------------------

fn away_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 away_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "离开判定"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new("三步协同 · 避免误锁") // 执行语句
                        .size(9.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句

        let idx = super::away_index(ctx.cfg.away_secs); // 绑定变量 idx
        let labels: Vec<String> = AWAY_STEPS.iter().map(|s| format!("{}s", s)).collect(); // 绑定变量 labels
        let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect(); // 绑定变量 refs
        let picked = { // 绑定变量 picked
            let mut picked = None; // 声明可变变量 picked
            setting_row( // 调用 setting_row
                ui, // 传入或列举 ui
                "人脸消失时长", // 执行语句
                "连续检测不到人脸达到此时长后锁定；没有摄像头时不进行感知", // 执行语句
                super::segments_width(ui, &refs), // 字段/参数 super
                |ui| { // 执行语句
                    picked = super::segmented_right(ui, &refs, idx); // 赋值 picked
                }, // 结束代码块
            ); // 执行语句
            picked // 执行语句
        }; // 结束代码块
        if let Some(i) = picked { // 模式匹配条件分支
            ctx.cfg.away_secs = AWAY_STEPS[i.min(AWAY_STEPS.len() - 1)]; // 赋值 ctx.cfg.away_secs
            ctx.actions.push(PageAction::Save); // 执行语句
        } // 结束代码块

        setting_row( // 调用 setting_row
            ui, // 传入或列举 ui
            "二次确认", // 执行语句
            "倒计时结束前再做一次宽松检测，防止转头误判", // 执行语句
            40.0, // 执行语句
            |ui| { // 执行语句
                ui_kit::switch(ui, &mut ctx.cfg.confirm_second_pass); // 字段/参数 ui_kit
            }, // 结束代码块
        ); // 执行语句
        setting_row( // 调用 setting_row
            ui, // 传入或列举 ui
            "全屏暂停", // 执行语句
            "检测到视频 / 游戏 / 演示窗口时不判定离开", // 执行语句
            40.0, // 执行语句
            |ui| { // 执行语句
                ui_kit::switch(ui, &mut ctx.cfg.exempt_fullscreen); // 字段/参数 ui_kit
            }, // 结束代码块
        ); // 执行语句
        setting_row( // 调用 setting_row
            ui, // 传入或列举 ui
            "输入活动续期", // 执行语句
            "键鼠有输入时重置计时（最长豁免 5 分钟）", // 执行语句
            40.0, // 执行语句
            |ui| { // 执行语句
                let mut on = ctx.cfg.input_reset_secs > 0; // 声明可变变量 on
                ui_kit::switch(ui, &mut on); // 字段/参数 ui_kit
                if !on && ctx.cfg.input_reset_secs > 0 { // 条件判断
                    ctx.cfg.input_reset_secs = 0; // 赋值 ctx.cfg.input_reset_secs
                    ctx.actions.push(PageAction::Save); // 执行语句
                } else if on && ctx.cfg.input_reset_secs == 0 { // 否则若满足条件
                    ctx.cfg.input_reset_secs = 180; // 赋值 ctx.cfg.input_reset_secs
                    ctx.actions.push(PageAction::Save); // 执行语句
                } // 结束代码块
            }, // 结束代码块
        ); // 执行语句
        if ctx.cfg.input_reset_secs > 0 { // 条件判断
            let mut v = ctx.cfg.input_reset_secs as f32; // 声明可变变量 v
            ui.add_space(2.0); // 执行语句
            if ui_kit::coarse_slider(ui, &mut v, 0.0, 300.0, theme::accent()) { // 条件判断
                ctx.cfg.input_reset_secs = v.round() as u32; // 赋值 ctx.cfg.input_reset_secs
                ctx.actions.push(PageAction::Save); // 执行语句
            } // 结束代码块
            ui.horizontal(|ui| { // 执行语句
                ui.label(RichText::new("0").size(8.5).color(theme::faint())); // 执行语句
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    ui.label(RichText::new("上限 5 分").size(8.5).color(theme::faint())); // 执行语句
                    ui.label( // 执行语句
                        RichText::new(format!( // 执行语句
                            "当前 {} 分", // 执行语句
                            fmt_minutes(std::time::Duration::from_secs( // 调用 fmt_minutes
                                ctx.cfg.input_reset_secs as u64 // 执行语句
                            )) // 执行语句
                        )) // 执行语句
                        .size(8.5) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::accent_deep()), // 调用方法 color
                    ); // 执行语句
                }); // 结束代码块
            }); // 结束代码块
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- 锁定动作 ---------------------------------------------------------------

const ACTIONS: [LockAction; 4] = [ // 定义常量 ACTIONS
    LockAction::Lock, // 执行语句
    LockAction::MonitorOff, // 执行语句
    LockAction::Mute, // 执行语句
    LockAction::Blur, // 执行语句
]; // 执行语句

fn action_icon(a: LockAction) -> &'static str { // 定义函数 action_icon
    match a { // 模式匹配分支
        LockAction::Lock => "🔒", // 匹配分支处理
        LockAction::MonitorOff => "⏻", // 匹配分支处理
        LockAction::Mute => "🔇", // 匹配分支处理
        LockAction::Blur => "▣", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn action_desc(a: LockAction) -> &'static str { // 定义函数 action_desc
    match a { // 模式匹配分支
        LockAction::Lock => "按上方锁屏方式执行", // 匹配分支处理
        LockAction::MonitorOff => "关闭显示器", // 匹配分支处理
        LockAction::Mute => "暂停媒体", // 匹配分支处理
        LockAction::Blur => "隐藏壁纸", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn actions_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 actions_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "锁定动作"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new("可叠加 · 按顺序执行") // 执行语句
                        .size(9.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句

        let cols = if ui.available_width() < 420.0 { 2 } else { 4 }; // 绑定变量 cols
        let gap = 10.0; // 绑定变量 gap
        let w = ui.available_width(); // 绑定变量 w
        let tile_w = (w - gap * (cols as f32 - 1.0)) / cols as f32; // 绑定变量 tile_w

        let mut toggled: Option<LockAction> = None; // 声明可变变量 toggled
        for row in 0..(ACTIONS.len() + cols - 1) / cols { // 遍历循环
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = gap; // 赋值 ui.spacing_mut().item...
                for c in 0..cols { // 遍历循环
                    let i = row * cols + c; // 绑定变量 i
                    if i >= ACTIONS.len() { // 条件判断
                        continue; // 跳过本轮继续循环
                    } // 结束代码块
                    let a = ACTIONS[i]; // 绑定变量 a
                    let on = ctx.cfg.lock_actions.contains(&a); // 绑定变量 on
                    let resp = egui::Frame::none() // 绑定变量 resp
                        .fill(if on { // 调用方法 fill
                            theme::accent_soft() // 字段/参数 theme
                        } else { // 否则分支
                            theme::card() // 字段/参数 theme
                        }) // 结束代码块
                        .stroke(Stroke::new( // 调用方法 stroke
                            if on { 1.2_f32 } else { 1.0_f32 }, // 条件判断
                            if on { theme::accent() } else { theme::border() }, // 条件判断
                        )) // 执行语句
                        .rounding(Rounding::same(ui_kit::CTL_R)) // 调用方法 rounding
                        .inner_margin(egui::Margin::symmetric(12.0, 9.0)) // 调用方法 inner_margin
                        .show(ui, |ui| { // 调用方法 show
                            ui.vertical(|ui| { // 执行语句
                                ui.set_width(tile_w - 24.0); // 执行语句
                                ui.horizontal(|ui| { // 执行语句
                                    ui.spacing_mut().item_spacing.x = 6.0; // 赋值 ui.spacing_mut().item...
                                    ui.label(RichText::new(action_icon(a)).size(11.5).color( // 执行语句
                                        if on { // 条件判断
                                            theme::accent() // 字段/参数 theme
                                        } else { // 否则分支
                                            theme::subtext() // 字段/参数 theme
                                        }, // 结束代码块
                                    )); // 执行语句
                                    ui.label( // 执行语句
                                        RichText::new(a.label()) // 执行语句
                                            .size(11.0) // 调用方法 size
                                            .strong() // 调用方法 strong
                                            .color(theme::text()), // 调用方法 color
                                    ); // 执行语句
                                }); // 结束代码块
                                ui.label( // 执行语句
                                    RichText::new(action_desc(a)) // 执行语句
                                        .size(9.0) // 调用方法 size
                                        .color(theme::faint()), // 调用方法 color
                                ); // 执行语句
                            }); // 结束代码块
                        }) // 结束代码块
                        .response; // 调用方法 response
                    let resp = resp // 绑定变量 resp
                        .interact(Sense::click()) // 调用方法 interact
                        .on_hover_cursor(egui::CursorIcon::PointingHand); // 调用方法 on_hover_cursor
                    if resp.clicked() { // 条件判断
                        toggled = Some(a); // 赋值 toggled
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        } // 结束代码块

        let mut warn = false; // 声明可变变量 warn
        if let Some(a) = toggled { // 模式匹配条件分支
            let mut set: Vec<LockAction> = ctx.cfg.lock_actions.clone(); // 声明可变变量 set
            if let Some(pos) = set.iter().position(|x| *x == a) { // 模式匹配条件分支
                set.remove(pos); // 执行语句
                if a == LockAction::Lock { // 条件判断
                    warn = true; // 赋值 warn
                } // 结束代码块
            } else { // 否则分支
                set.push(a); // 执行语句
            } // 结束代码块
            // 固定顺序：Blur → MonitorOff → Mute → Lock（先软动作，后硬动作）。
            let order = [ // 绑定变量 order
                LockAction::Blur, // 执行语句
                LockAction::MonitorOff, // 执行语句
                LockAction::Mute, // 执行语句
                LockAction::Lock, // 执行语句
            ]; // 执行语句
            let mut rebuilt: Vec<LockAction> = Vec::new(); // 声明可变变量 rebuilt
            for o in order { // 遍历循环
                if set.contains(&o) { // 条件判断
                    rebuilt.push(o); // 执行语句
                } // 结束代码块
            } // 结束代码块
            if !rebuilt.contains(&LockAction::Lock) { // 条件判断
                rebuilt.push(LockAction::Lock); // 执行语句
                warn = true; // 赋值 warn
            } // 结束代码块
            if rebuilt != ctx.cfg.lock_actions { // 条件判断
                ctx.cfg.lock_actions = rebuilt; // 赋值 ctx.cfg.lock_actions
                ctx.actions.push(PageAction::Save); // 执行语句
            } // 结束代码块
            if warn { // 条件判断
                super::flash(ui, "policy.need_lock", 2.5); // 字段/参数 super
            } // 结束代码块
        } // 结束代码块

        if super::flashing(ui, "policy.need_lock") { // 条件判断
            ui.label( // 执行语句
                RichText::new("必须保留锁屏动作：已自动补回「锁定屏幕」") // 执行语句
                    .size(9.5) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::danger()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块

        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "应用锁屏会保留本地识别并自动解除；系统锁屏进入 Windows 安全桌面，摄像头只能用于唤醒提示。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

// ---- 解锁策略 ---------------------------------------------------------------

fn unlock_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 unlock_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        let current_faces = ctx.view.faces.iter().filter(|f| f.current).count(); // 绑定变量 current_faces
        let has_faces = current_faces > 0; // 绑定变量 has_faces
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "解锁策略"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(if has_faces { // 执行语句
                        format!( // 格式化字符串
                            "{} 位已录入 · 阈值 {:.0}% / {:.0}%", // 执行语句
                            current_faces, // 传入或列举 current_faces
                            ctx.cfg.face_threshold_for( // 执行语句
                                wp_domain::domain::sense::model::FaceModelKind::Sface128 // 字段/参数 wp_domain
                            ) * 100.0, // 执行语句
                            ctx.cfg.face_threshold_for( // 执行语句
                                wp_domain::domain::sense::model::FaceModelKind::ArcFace512 // 字段/参数 wp_domain
                            ) * 100.0 // 执行语句
                        ) // 结束代码块
                    } else if ctx.view.camera_live { // 否则若满足条件
                        "摄像头已连接 · 尚未录入人脸".to_string() // 执行语句
                    } else { // 否则分支
                        "等待摄像头".to_string() // 执行语句
                    }) // 结束代码块
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句

        let mut mode = ctx.cfg.lock_mode; // 声明可变变量 mode
        setting_row( // 调用 setting_row
            ui, // 传入或列举 ui
            "锁屏方式", // 执行语句
            match mode { // 模式匹配分支
                wp_domain::config::LockMode::App => { // 匹配分支处理
                    "应用内全屏锁屏；识别到已录入人脸可自动解除（默认，推荐）" // 执行语句
                } // 结束代码块
                wp_domain::config::LockMode::System => { // 匹配分支处理
                    "调用 Win+L 进入 Windows 安全桌面；人回来只能唤醒，无法自动登录" // 执行语句
                } // 结束代码块
            }, // 结束代码块
            150.0, // 执行语句
            |ui| { // 执行语句
                let sel = if mode == wp_domain::config::LockMode::System { // 绑定变量 sel
                    1 // 执行语句
                } else { // 否则分支
                    0 // 执行语句
                }; // 结束代码块
                if let Some(i) = super::segmented_right(ui, &["应用锁屏", "系统锁屏"], sel) // 模式匹配条件分支
                { // 开始代码块
                    mode = if i == 1 { // 赋值 mode
                        wp_domain::config::LockMode::System // 字段/参数 wp_domain
                    } else { // 否则分支
                        wp_domain::config::LockMode::App // 字段/参数 wp_domain
                    }; // 结束代码块
                } // 结束代码块
            }, // 结束代码块
        ); // 执行语句
        if mode != ctx.cfg.lock_mode { // 条件判断
            ctx.cfg.lock_mode = mode; // 赋值 ctx.cfg.lock_mode
            ctx.actions.push(PageAction::Save); // 执行语句
        } // 结束代码块
        if ctx.cfg.lock_mode == wp_domain::config::LockMode::System { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::amber(), // 字段/参数 theme
                "系统锁屏无法由应用解锁", // 执行语句
                "Win+L 会进入 Windows 安全桌面，第三方程序不能注入凭据。想要“回来自动解锁”，请选择应用锁屏；系统锁屏下人脸只用于点亮屏幕和提示。", // 执行语句
                None, // 空选项值
            ); // 执行语句
        } // 结束代码块

        setting_row( // 调用 setting_row
            ui, // 传入或列举 ui
            "回到座位自动解锁", // 执行语句
            if !has_faces { // 条件判断
                "需先在下方「授权人脸」中录入至少一张人脸" // 执行语句
            } else if ctx.cfg.lock_mode == wp_domain::config::LockMode::System { // 否则若满足条件
                "系统锁屏下仅唤醒屏幕；Windows 安全桌面仍需人工认证" // 执行语句
            } else if ctx.cfg.require_pin { // 否则若满足条件
                "当前为「仅手动解锁」，自动解锁不会触发" // 执行语句
            } else if ctx.view.camera_live { // 否则若满足条件
                "识别到已录入本人后立即解除应用级全屏锁屏" // 执行语句
            } else { // 否则分支
                "摄像头尚未出帧；恢复后自动生效" // 执行语句
            }, // 结束代码块
            40.0, // 执行语句
            |ui| { // 执行语句
                let mut on = ctx.cfg.auto_unlock; // 声明可变变量 on
                if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                    ctx.cfg.auto_unlock = on; // 赋值 ctx.cfg.auto_unlock
                    ctx.actions.push(PageAction::Save); // 执行语句
                } // 结束代码块
            }, // 结束代码块
        ); // 执行语句

        let mut manual_only = ctx.cfg.require_pin; // 声明可变变量 manual_only
        setting_row( // 调用 setting_row
            ui, // 传入或列举 ui
            "解锁方式", // 执行语句
            if manual_only { // 条件判断
                "不提供 PIN 输入；锁屏后只能点「手动解除应用锁屏」" // 执行语句
            } else { // 否则分支
                "命中已录入本人即自动解除；画面中的其他人脸不会阻止解锁" // 执行语句
            }, // 结束代码块
            146.0, // 执行语句
            |ui| { // 执行语句
                let sel = if manual_only { 1 } else { 0 }; // 绑定变量 sel
                if let Some(i) = super::segmented_right(ui, &["人脸自动", "仅手动"], sel) { // 模式匹配条件分支
                    manual_only = i == 1; // 赋值 manual_only
                } // 结束代码块
            }, // 结束代码块
        ); // 执行语句
        if manual_only != ctx.cfg.require_pin { // 条件判断
            ctx.cfg.require_pin = manual_only; // 赋值 ctx.cfg.require_pin
            ctx.actions.push(PageAction::Save); // 执行语句
        } // 结束代码块

        const VERIFY_STEPS: [u32; 4] = [60, 180, 300, 600]; // 定义常量 VERIFY_STEPS
        let verify_sel = VERIFY_STEPS // 绑定变量 verify_sel
            .iter() // 调用方法 iter
            .position(|s| *s == ctx.cfg.verify_interval_secs) // 调用方法 position
            .unwrap_or(1); // 调用方法 unwrap_or
        setting_row( // 调用 setting_row
            ui, // 传入或列举 ui
            "身份验证间隔", // 执行语句
            "定时核验主身份；期间约每秒巡检多张人脸，没有本人时未授权人脸会提前锁定", // 执行语句
            250.0, // 执行语句
            |ui| { // 执行语句
                if let Some(i) = super::segmented_right( // 模式匹配条件分支
                    ui, // 传入或列举 ui
                    &["1 分钟", "3 分钟", "5 分钟", "10 分钟"], // 执行语句
                    verify_sel, // 传入或列举 verify_sel
                ) { // 执行语句
                    ctx.cfg.verify_interval_secs = VERIFY_STEPS[i.min(VERIFY_STEPS.len() - 1)]; // 赋值 ctx.cfg.verify_interv...
                    ctx.actions.push(PageAction::Save); // 执行语句
                } // 结束代码块
            }, // 结束代码块
        ); // 执行语句

        const FAIL_STEPS: [u32; 4] = [3, 5, 10, 20]; // 定义常量 FAIL_STEPS
        let fail_sel = FAIL_STEPS // 绑定变量 fail_sel
            .iter() // 调用方法 iter
            .position(|s| *s == ctx.cfg.verify_fail_limit) // 调用方法 position
            .unwrap_or(1); // 调用方法 unwrap_or
        setting_row( // 调用 setting_row
            ui, // 传入或列举 ui
            "连续失败锁定", // 执行语句
            "解锁期间连续这么多次定时验证未通过就立即锁屏；验证成功或手动解锁后重新计数", // 执行语句
            250.0, // 执行语句
            |ui| { // 执行语句
                if let Some(i) = // 模式匹配条件分支
                    super::segmented_right(ui, &["3 次", "5 次", "10 次", "20 次"], fail_sel) // 字段/参数 super
                { // 开始代码块
                    ctx.cfg.verify_fail_limit = FAIL_STEPS[i.min(FAIL_STEPS.len() - 1)]; // 赋值 ctx.cfg.verify_fail_l...
                    ctx.actions.push(PageAction::Save); // 执行语句
                } // 结束代码块
            }, // 结束代码块
        ); // 执行语句

        ui.add_space(10.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("双模型相似度阈值") // 执行语句
                .size(11.5) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::text()), // 调用方法 color
        ); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "两套模型使用各自的分数分布分别判定；任意一套稳定命中已录入本人即可解锁。", // 执行语句
            ) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        for kind in wp_domain::domain::sense::model::FaceModelKind::ALL { // 遍历循环
            let (lo, hi) = kind.threshold_range(); // 解构绑定变量
            ui.horizontal(|ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(kind.label()) // 执行语句
                        .size(9.8) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    ui_kit::badge( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        &format!("{:.0}%", ctx.cfg.face_threshold_for(kind) * 100.0), // 执行语句
                        theme::accent_soft(), // 字段/参数 theme
                        theme::accent_deep(), // 字段/参数 theme
                    ); // 执行语句
                }); // 结束代码块
            }); // 结束代码块
            let mut threshold = ctx.cfg.face_threshold_for(kind).clamp(lo, hi); // 声明可变变量 threshold
            if ui_kit::coarse_slider(ui, &mut threshold, lo, hi, theme::accent()) { // 条件判断
                ctx.cfg.set_face_threshold_for(kind, threshold); // 执行语句
                ctx.actions.push(PageAction::Save); // 执行语句
            } // 结束代码块
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "默认 {:.0}% · 推荐 {:.0}%–{:.0}%", // 执行语句
                    kind.default_threshold() * 100.0, // 执行语句
                    (kind.default_threshold() - 0.05) * 100.0, // 执行语句
                    (kind.default_threshold() + 0.05) * 100.0 // 执行语句
                )) // 执行语句
                .size(8.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            ui.add_space(4.0); // 执行语句
        } // 结束代码块
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "使用最近约 3–4 秒的多帧综合相似度：至少两帧一致且均值达到阈值才解锁，单帧高分不会单独放行。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句

        ui.add_space(10.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "立即解锁条件"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(if has_faces { // 执行语句
                        "识别到已录入本人即判定" // 执行语句
                    } else { // 否则分支
                        "录入人脸后才能自动解锁" // 执行语句
                    }) // 结束代码块
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        let face = ctx.view.status.face.as_ref(); // 绑定变量 face
        let lowest_threshold = wp_domain::domain::sense::model::FaceModelKind::ALL // 绑定变量 lowest_threshold
            .iter() // 调用方法 iter
            .map(|kind| ctx.cfg.face_threshold_for(*kind)) // 映射转换值
            .fold(f32::INFINITY, f32::min); // 调用方法 fold
        let similarity_ok = face.and_then(|f| { // 绑定变量 similarity_ok
            f.verified // 执行语句
                .then(|| f.enrolled && f.similarity >= lowest_threshold) // 调用方法 then
        }); // 结束代码块
        let items: [(&str, Option<bool>); 6] = [ // 绑定变量 items
            ("本地已录入至少一张人脸", Some(has_faces)), // 执行语句
            ( // 开始代码块
                "锁屏方式为应用锁屏", // 执行语句
                Some(ctx.cfg.lock_mode == wp_domain::config::LockMode::App), // 构造有值选项
            ), // 结束代码块
            ("自动解锁开关已开启", Some(ctx.cfg.auto_unlock)), // 执行语句
            ("最近一次验证相似度达到阈值", similarity_ok), // 执行语句
            ("摄像头正在出帧", Some(ctx.view.camera_live)), // 执行语句
            ("画面中的其他人脸不阻止本人解锁", Some(true)), // 执行语句
        ]; // 执行语句
        // 行优先铺：读起来是「左、右、左、右」，而不是先读完整列。
        let rows = (items.len() + 1) / 2; // 绑定变量 rows
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 12.0; // 赋值 ui.spacing_mut().item...
            let w = (ui.available_width() - 12.0) / 2.0; // 绑定变量 w
            for col in 0..2 { // 遍历循环
                ui.allocate_ui_with_layout(Vec2::new(w, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                    ui.set_width(w); // 执行语句
                    for r in 0..rows { // 遍历循环
                        let idx = r * 2 + col; // 绑定变量 idx
                        let Some((text, ok)) = items.get(idx) else { // 绑定变量 Some
                            continue; // 跳过本轮继续循环
                        }; // 结束代码块
                        match ok { // 模式匹配分支
                            Some(true) => super::check_item(ui, true, text, theme::mint()), // 构造有值选项
                            Some(false) => super::check_item(ui, false, text, theme::danger()), // 构造有值选项
                            None => super::pending_item(ui, text), // 匹配分支处理
                        } // 结束代码块
                    } // 结束代码块
                }); // 结束代码块
            } // 结束代码块
        }); // 结束代码块
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "「—」表示还没有完成一次定时验证；只有确实命中本地特征库的人脸才会触发自动解锁。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句

        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("ⓘ").size(10.5).color(theme::accent())); // 执行语句
            ui.label( // 执行语句
                RichText::new( // 执行语句
                    "应用锁屏由本程序绘制和解除，不注入系统密码；切到 Windows 系统锁屏后无法绕过安全桌面。", // 执行语句
                ) // 结束代码块
                    .size(9.0) // 调用方法 size
                    .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

// ---- 安全兜底 ---------------------------------------------------------------

fn fallback_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 fallback_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "安全兜底"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new("防止把自己锁在外面") // 执行语句
                        .size(9.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        let cols = if ui.available_width() < 380.0 { 1 } else { 2 }; // 绑定变量 cols
        let gap = 10.0; // 绑定变量 gap
        let w = ui.available_width(); // 绑定变量 w
        let cell_w = (w - gap * (cols as f32 - 1.0)) / cols as f32; // 绑定变量 cell_w
        let items: [(&str, &str, &str, &str); 4] = [ // 绑定变量 items
            ( // 开始代码块
                "policy.fb_pin", // 执行语句
                "识别未命中", // 执行语句
                "保留「手动解除应用锁屏」入口", // 执行语句
                "已生效", // 执行语句
            ), // 结束代码块
            ( // 开始代码块
                "policy.fb_cam", // 执行语句
                "摄像头不可用", // 执行语句
                "暂停智能感知，不自动锁屏", // 执行语句
                "已生效", // 执行语句
            ), // 结束代码块
            ( // 开始代码块
                "policy.fb_stranger", // 执行语句
                "陌生人脸", // 执行语句
                "本人出现时仍可立即解除", // 执行语句
                if ctx.cfg.stranger_lock { // 条件判断
                    "已生效" // 执行语句
                } else { // 否则分支
                    "已关闭" // 执行语句
                }, // 结束代码块
            ), // 结束代码块
            ( // 开始代码块
                "policy.fb_mislock", // 执行语句
                "系统锁屏", // 执行语句
                "由 Windows 安全桌面完成认证", // 执行语句
                "安全桌面", // 执行语句
            ), // 结束代码块
        ]; // 执行语句
        for row in 0..(items.len() + cols - 1) / cols { // 遍历循环
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = gap; // 赋值 ui.spacing_mut().item...
                for c in 0..cols { // 遍历循环
                    let i = row * cols + c; // 绑定变量 i
                    if i >= items.len() { // 条件判断
                        continue; // 跳过本轮继续循环
                    } // 结束代码块
                    let (key, title, desc, state) = items[i]; // 解构绑定变量
                    ui.allocate_ui_with_layout( // 执行语句
                        Vec2::new(cell_w, 0.0), // 执行语句
                        Layout::top_down(Align::Min), // 执行语句
                        |ui| { // 执行语句
                            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                                ui.horizontal(|ui| { // 执行语句
                                    ui.label( // 执行语句
                                        RichText::new(title) // 执行语句
                                            .size(11.0) // 调用方法 size
                                            .strong() // 调用方法 strong
                                            .color(theme::text()), // 调用方法 color
                                    ); // 执行语句
                                    let _ = key; // 绑定变量 _
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                                        ui_kit::badge( // 字段/参数 ui_kit
                                            ui, // 传入或列举 ui
                                            state, // 传入或列举 state
                                            if state == "已生效" { // 条件判断
                                                theme::mint_soft() // 字段/参数 theme
                                            } else { // 否则分支
                                                theme::extreme() // 字段/参数 theme
                                            }, // 结束代码块
                                            if state == "已生效" { // 条件判断
                                                theme::mint() // 字段/参数 theme
                                            } else { // 否则分支
                                                theme::faint() // 字段/参数 theme
                                            }, // 结束代码块
                                        ); // 执行语句
                                    }); // 结束代码块
                                }); // 结束代码块
                                ui.label(RichText::new(desc).size(9.3).color(theme::faint())); // 执行语句
                            }); // 结束代码块
                        }, // 结束代码块
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        } // 结束代码块
        ui.add_space(4.0); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "没有摄像头时完全不进行智能感知，也不会改用键鼠空闲检测锁屏；陌生人锁定后，已录入本人出现在画面中会立即解除。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

// ---- 授权人脸 ---------------------------------------------------------------

fn faces_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 faces_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        let count = ctx.view.faces.iter().filter(|f| f.current).count(); // 绑定变量 count
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "授权人脸"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(format!( // 执行语句
                        "{count} 人 · 128 + 512 双模型 · {}", // 执行语句
                        if ctx.view.model_ready { // 条件判断
                            "双模型就绪" // 执行语句
                        } else { // 否则分支
                            "模型准备中" // 执行语句
                        } // 结束代码块
                    )) // 执行语句
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        ui.label( // 执行语句
            RichText::new(format!("推理后端：{}", ctx.view.compute_backend)) // 执行语句
                .size(9.0) // 调用方法 size
                .color(if ctx.view.compute_backend.starts_with("DirectML") { // 调用方法 color
                    theme::mint() // 字段/参数 theme
                } else { // 否则分支
                    theme::faint() // 字段/参数 theme
                }), // 执行语句
        ); // 执行语句
        ui.add_space(4.0); // 执行语句

        ui.label( // 执行语句
            RichText::new( // 执行语句
                "录入一次会同时生成 SFace 128 维与 ArcFace 512 维两套特征；识别时两套模型同时参与，不需要切换或重新录入。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(6.0); // 执行语句

        for status in &ctx.view.model_statuses { // 遍历循环
            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                ui.horizontal(|ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new(status.kind.label()) // 执行语句
                            .size(11.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                        let (text, color) = if status.ready { // 解构绑定变量
                            ("已就绪", theme::mint()) // 执行语句
                        } else if status.downloading { // 否则若满足条件
                            ("下载中", theme::amber()) // 执行语句
                        } else if status.error.is_some() { // 否则若满足条件
                            ("等待重试", theme::danger()) // 执行语句
                        } else { // 否则分支
                            ("未下载", theme::faint()) // 执行语句
                        }; // 结束代码块
                        ui.label(RichText::new(text).size(9.0).color(color)); // 执行语句
                    }); // 结束代码块
                }); // 结束代码块
                ui.label( // 执行语句
                    RichText::new(format!( // 执行语句
                        "{} · 约 {:.0} MB · {}", // 执行语句
                        status.kind.description(), // 执行语句
                        status.kind.approx_mb(), // 执行语句
                        status.kind.license() // 执行语句
                    )) // 执行语句
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
                if status.downloading { // 条件判断
                    let total = status.total.max(1) as f32; // 绑定变量 total
                    let frac = (status.downloaded as f32 / total).clamp(0.0, 1.0); // 绑定变量 frac
                    ui.add( // 执行语句
                        egui::ProgressBar::new(frac) // 字段/参数 egui
                            .desired_width(ui.available_width()) // 调用方法 desired_width
                            .fill(theme::accent()) // 调用方法 fill
                            .text(format!( // 调用方法 text
                                "{:.1} / {:.1} MB", // 执行语句
                                status.downloaded as f64 / 1_048_576.0, // 执行语句
                                status.total as f64 / 1_048_576.0 // 执行语句
                            )), // 执行语句
                    ); // 执行语句
                } else if !status.ready { // 否则若满足条件
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        if ui_kit::primary_button(ui, "下载", false).clicked() { // 条件判断
                            ctx.actions.push(PageAction::DownloadFaceModel(status.kind)); // 执行语句
                        } // 结束代码块
                        if ui_kit::small_button(ui, "导入离线模型").clicked() { // 条件判断
                            ctx.actions.push(PageAction::ImportFaceModel(status.kind)); // 执行语句
                        } // 结束代码块
                        if let Some(retry) = status.retry_in { // 模式匹配条件分支
                            ui.label( // 执行语句
                                RichText::new(format!( // 执行语句
                                    "{} 分 {} 秒后自动重试", // 执行语句
                                    retry.as_secs() / 60, // 执行语句
                                    retry.as_secs() % 60 // 执行语句
                                )) // 执行语句
                                .size(8.8) // 调用方法 size
                                .color(theme::faint()), // 调用方法 color
                            ); // 执行语句
                        } // 结束代码块
                    }); // 结束代码块
                } // 结束代码块
                if let Some(err) = status.error.as_ref() { // 模式匹配条件分支
                    ui.label( // 执行语句
                        RichText::new(format!("最近一次失败：{err}")) // 执行语句
                            .size(8.8) // 调用方法 size
                            .color(theme::danger()), // 调用方法 color
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(4.0); // 执行语句
        } // 结束代码块

        if cfg!(windows) && !ctx.view.runtime_ready { // 条件判断
            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                ui.horizontal(|ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new("ONNX Runtime + DirectML") // 执行语句
                            .size(10.5) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                        ui.label( // 执行语句
                            RichText::new(if ctx.view.runtime_downloading { // 执行语句
                                "后台下载中" // 执行语句
                            } else { // 否则分支
                                "未就绪" // 执行语句
                            }) // 结束代码块
                            .size(9.0) // 调用方法 size
                            .color(if ctx.view.runtime_downloading { // 调用方法 color
                                theme::amber() // 字段/参数 theme
                            } else { // 否则分支
                                theme::faint() // 字段/参数 theme
                            }), // 执行语句
                        ); // 执行语句
                    }); // 结束代码块
                }); // 结束代码块
                ui.label( // 执行语句
                    RichText::new( // 执行语句
                        "Windows GPU 加速所需；缺失时仍可用 CPU。启动后台自动下载，失败后每 10 分钟重试一次。", // 执行语句
                    ) // 结束代码块
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
                if let Some(err) = ctx.view.runtime_error.as_ref() { // 模式匹配条件分支
                    ui.label( // 执行语句
                        RichText::new(format!("最近一次失败：{err}")) // 执行语句
                            .size(8.8) // 调用方法 size
                            .color(theme::danger()), // 调用方法 color
                    ); // 执行语句
                } // 结束代码块
                if let Some(retry) = ctx.view.runtime_retry_in { // 模式匹配条件分支
                    ui.label( // 执行语句
                        RichText::new(format!( // 执行语句
                            "{} 分 {} 秒后自动重试", // 执行语句
                            retry.as_secs() / 60, // 执行语句
                            retry.as_secs() % 60 // 执行语句
                        )) // 执行语句
                        .size(8.8) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                } // 结束代码块
                if !ctx.view.runtime_downloading // 条件判断
                    && ui_kit::small_button(ui, "手动下载运行库").clicked() // 执行语句
                { // 开始代码块
                    ctx.actions.push(PageAction::DownloadSenseDependencies); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(4.0); // 执行语句
        } // 结束代码块
        let missing = ctx.view.model_statuses.iter().any(|status| !status.ready) // 绑定变量 missing
            || (cfg!(windows) && !ctx.view.runtime_ready); // 执行语句
        if missing { // 条件判断
            ui.horizontal_wrapped(|ui| { // 执行语句
                if ui_kit::primary_button(ui, "下载全部缺失依赖", false).clicked() { // 条件判断
                    ctx.actions.push(PageAction::DownloadSenseDependencies); // 执行语句
                } // 结束代码块
                ui.label( // 执行语句
                    RichText::new(format!( // 执行语句
                        "下载失败会等待 {} 分钟后自动重试；也可随时手动下载", // 执行语句
                        ctx.view.dependency_retry_secs / 60 // 执行语句
                    )) // 执行语句
                    .size(8.8) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
            ui.add_space(6.0); // 执行语句
        } // 结束代码块

        if let Some(enroll) = ctx.view.enrolling.as_ref() { // 模式匹配条件分支
            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                ui.horizontal(|ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new(format!("正在录入「{}」", enroll.name)) // 执行语句
                            .size(11.5) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                        if ui_kit::small_button(ui, "取消录入").clicked() { // 条件判断
                            ctx.actions.push(PageAction::CancelFaceEnroll); // 执行语句
                        } // 结束代码块
                    }); // 结束代码块
                }); // 结束代码块
                ui.add_space(6.0); // 执行语句
                let current = (enroll.samples + 1).min(enroll.needed.max(1)); // 绑定变量 current
                ui_kit::camera_frame( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    220.0, // 执行语句
                    &CamFrame { // 执行语句
                        label: if ctx.view.camera_live { // 字段/参数 label
                            "录入取景 · 128 + 512 同步采样".to_string() // 执行语句
                        } else { // 否则分支
                            "等待摄像头画面".to_string() // 执行语句
                        }, // 结束代码块
                        present: false, // 字段/参数 present
                        authorized: false, // 字段/参数 authorized
                        masked: false, // 字段/参数 masked
                        live: ctx.view.camera_live, // 字段/参数 live
                        texture: ctx.view.preview_tex.clone(), // 字段/参数 texture
                        bbox: ctx.view.preview_bbox, // 字段/参数 bbox
                        face_count: ctx.view.face_count, // 字段/参数 face_count
                        overlay: Some(ui_kit::CamOverlay { // 字段/参数 overlay
                            title: format!( // 字段/参数 title
                                "第 {current}/{} 步 · {}", // 执行语句
                                enroll.needed, // 执行语句
                                enroll.pose.label() // 执行语句
                            ), // 结束代码块
                            detail: enroll.hint.clone(), // 字段/参数 detail
                            progress: Some((enroll.samples, enroll.needed)), // 字段/参数 progress
                        }), // 执行语句
                    }, // 结束代码块
                ); // 执行语句
                ui.add_space(6.0); // 执行语句
                let frac = enroll.samples as f32 / enroll.needed.max(1) as f32; // 绑定变量 frac
                ui.add( // 执行语句
                    egui::ProgressBar::new(frac) // 字段/参数 egui
                        .desired_width(ui.available_width()) // 调用方法 desired_width
                        .fill(theme::accent()) // 调用方法 fill
                        .text(format!( // 调用方法 text
                            "{} / {} 个角度 · 当前：{}", // 执行语句
                            enroll.samples, // 执行语句
                            enroll.needed, // 执行语句
                            enroll.pose.label() // 执行语句
                        )), // 执行语句
                ); // 执行语句
                ui.label( // 执行语句
                    RichText::new(&enroll.hint) // 执行语句
                        .size(10.5) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::accent()), // 调用方法 color
                ); // 执行语句
                ui.label( // 执行语句
                    RichText::new( // 执行语句
                        "画面中会提示当前动作；依次完成正面、左侧、右侧、抬头、低头。每个角度只采样一帧，并同时生成 128 / 512 两套特征。", // 执行语句
                    ) // 结束代码块
                        .size(9.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
            ui.add_space(8.0); // 执行语句
        } else { // 否则分支
            ui.label( // 执行语句
                RichText::new("录入姓名") // 执行语句
                    .size(10.5) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::text()), // 调用方法 color
            ); // 执行语句
            ui.add_space(3.0); // 执行语句
            let name_id = egui::Id::new("sense.face.enroll_name"); // 绑定变量 name_id
            let mut name = ui // 声明可变变量 name
                .data(|d| d.get_temp::<String>(name_id)) // 调用方法 data
                .unwrap_or_default(); // 调用方法 unwrap_or_default
            let resp = ui.add( // 绑定变量 resp
                egui::TextEdit::singleline(&mut name) // 字段/参数 egui
                    .hint_text("例如：张三") // 调用方法 hint_text
                    .desired_width(f32::INFINITY), // 调用方法 desired_width
            ); // 执行语句
            let submit = resp.lost_focus() // 绑定变量 submit
                && ui.input(|i| i.key_pressed(egui::Key::Enter)) // 执行语句
                && !name.trim().is_empty(); // 执行语句
            ui.data_mut(|d| d.insert_temp(name_id, name.clone())); // 执行语句
            ui.add_space(5.0); // 执行语句
            ui.horizontal(|ui| { // 执行语句
                let start = ui_kit::primary_button(ui, "开始录入", false).clicked(); // 绑定变量 start
                if submit || start { // 条件判断
                    if name.trim().is_empty() { // 条件判断
                        super::flash(ui, "policy.face_name", 2.0); // 字段/参数 super
                    } else { // 否则分支
                        ctx.actions // 执行语句
                            .push(PageAction::StartFaceEnroll(name.trim().to_string())); // 追加元素
                    } // 结束代码块
                } // 结束代码块
                if !ctx.view.camera_live { // 条件判断
                    if ui_kit::small_button(ui, "请求摄像头权限").clicked() { // 条件判断
                        ctx.actions.push(PageAction::RequestCameraPermission); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
            if super::flashing(ui, "policy.face_name") { // 条件判断
                ui.label( // 执行语句
                    RichText::new("请先填写姓名") // 执行语句
                        .size(9.0) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::danger()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
            ui.label( // 执行语句
                RichText::new(if ctx.view.camera_live { // 执行语句
                    "录入会引导完成 5 个角度，侧脸和俯仰样本能明显提高解锁命中率。" // 执行语句
                } else { // 否则分支
                    "没有可用摄像头时无法录入，也不会进行智能感知；接上摄像头后会自动重试。" // 执行语句
                }) // 结束代码块
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
        } // 结束代码块

        if count == 0 { // 条件判断
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::amber(), // 字段/参数 theme
                "尚无授权人脸", // 执行语句
                "128 / 512 两套模型都没有可用档案时不会进行人脸匹配，也不会把用户当成陌生人；请先录入。", // 执行语句
                None, // 空选项值
            ); // 执行语句
        } // 结束代码块
        if !ctx.view.faces.is_empty() { // 条件判断
            let gap = 10.0; // 绑定变量 gap
            let w = ui.available_width(); // 绑定变量 w
            let cols = if w < 420.0 { 2 } else { 3 }; // 绑定变量 cols
            let cell_w = (w - gap * (cols as f32 - 1.0)) / cols as f32; // 绑定变量 cell_w
            let confirm_id = egui::Id::new("sense.face.delete_confirm"); // 绑定变量 confirm_id
            let confirm = ui // 绑定变量 confirm
                .data(|d| d.get_temp::<String>(confirm_id)) // 调用方法 data
                .unwrap_or_default(); // 调用方法 unwrap_or_default
            let mut next_confirm = confirm.clone(); // 声明可变变量 next_confirm
            let mut delete: Option<String> = None; // 声明可变变量 delete
            let faces = ctx.view.faces.clone(); // 绑定变量 faces
            for row in 0..(faces.len() + cols - 1) / cols { // 遍历循环
                ui.horizontal_top(|ui| { // 执行语句
                    ui.spacing_mut().item_spacing.x = gap; // 赋值 ui.spacing_mut().item...
                    for c in 0..cols { // 遍历循环
                        let i = row * cols + c; // 绑定变量 i
                        let Some(face) = faces.get(i) else { // 绑定变量 Some
                            continue; // 跳过本轮继续循环
                        }; // 结束代码块
                        ui.allocate_ui_with_layout( // 执行语句
                            Vec2::new(cell_w, 0.0), // 执行语句
                            Layout::top_down(Align::Min), // 执行语句
                            |ui| { // 执行语句
                                ui.set_width(cell_w); // 执行语句
                                ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                                    ui.horizontal(|ui| { // 执行语句
                                        let (a, _) = ui // 解构绑定变量
                                            .allocate_exact_size(Vec2::splat(34.0), Sense::hover()); // 调用方法 allocate_exact_size
                                        let p = ui.painter(); // 绑定变量 p
                                        p.circle_filled(a.center(), 17.0, theme::accent_soft()); // 执行语句
                                        p.text( // 执行语句
                                            a.center(), // 执行语句
                                            egui::Align2::CENTER_CENTER, // 字段/参数 egui
                                            face.name.chars().next().unwrap_or('人').to_string(), // 执行语句
                                            egui::FontId::proportional(14.0), // 字段/参数 egui
                                            theme::accent_deep(), // 字段/参数 theme
                                        ); // 执行语句
                                        ui.vertical(|ui| { // 执行语句
                                            ui.label( // 执行语句
                                                RichText::new(&face.name) // 执行语句
                                                    .size(11.0) // 调用方法 size
                                                    .strong() // 调用方法 strong
                                                    .color(theme::text()), // 调用方法 color
                                            ); // 执行语句
                                            ui.label( // 执行语句
                                                RichText::new(format!( // 执行语句
                                                    "{} 组特征 · {}", // 执行语句
                                                    face.samples, // 执行语句
                                                    face.models // 执行语句
                                                        .iter() // 调用方法 iter
                                                        .map(|kind| kind.label()) // 映射转换值
                                                        .collect::<Vec<_>>() // 收集为集合
                                                        .join(" + ") // 调用方法 join
                                                )) // 执行语句
                                                .size(9.0) // 调用方法 size
                                                .color(theme::faint()), // 调用方法 color
                                            ); // 执行语句
                                            if face.models.len() // 条件判断
                                                < wp_domain::domain::sense::model::FaceModelKind::ALL // 执行语句
                                                    .len() // 调用方法 len
                                            { // 开始代码块
                                                ui_kit::badge( // 字段/参数 ui_kit
                                                    ui, // 传入或列举 ui
                                                    "建议补录双模型", // 执行语句
                                                    theme::amber_soft(), // 字段/参数 theme
                                                    theme::amber(), // 字段/参数 theme
                                                ); // 执行语句
                                            } // 结束代码块
                                        }); // 结束代码块
                                    }); // 结束代码块
                                    ui.add_space(3.0); // 执行语句
                                    if confirm == face.name { // 条件判断
                                        ui.horizontal(|ui| { // 执行语句
                                            if ui_kit::primary_button(ui, "确认删除", true) // 条件判断
                                                .clicked() // 调用方法 clicked
                                            { // 开始代码块
                                                delete = Some(face.name.clone()); // 赋值 delete
                                            } // 结束代码块
                                            if ui_kit::small_button(ui, "取消").clicked() { // 条件判断
                                                next_confirm.clear(); // 执行语句
                                            } // 结束代码块
                                        }); // 结束代码块
                                    } else if ui_kit::small_button(ui, "删除").clicked() { // 否则若满足条件
                                        next_confirm = face.name.clone(); // 赋值 next_confirm
                                    } // 结束代码块
                                }); // 结束代码块
                            }, // 结束代码块
                        ); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
            } // 结束代码块
            if let Some(name) = delete { // 模式匹配条件分支
                next_confirm.clear(); // 执行语句
                ctx.actions.push(PageAction::DeleteFace(name)); // 执行语句
            } // 结束代码块
            ui.data_mut(|d| d.insert_temp(confirm_id, next_confirm)); // 执行语句
        } // 结束代码块

        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new(format!( // 执行语句
                "特征只保存在本机：{}；不上传云端。缩略图仅用于本地管理。", // 执行语句
                ctx.view.face_store_path.display() // 执行语句
            )) // 执行语句
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

// ---- 最近锁定 ---------------------------------------------------------------

fn recent_card(ctx: &mut SenseCtx, ui: &mut Ui) { // 定义函数 recent_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "最近锁定"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(format!("今日 {} 次", ctx.view.locked_today)) // 执行语句
                        .size(9.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        let rows: Vec<&(String, String)> = ctx // 绑定变量 rows
            .view // 调用方法 view
            .events // 调用方法 events
            .iter() // 调用方法 iter
            .filter(|(_, t)| t.contains("锁定") || t.contains("锁屏") || t.contains("陌生人")) // 按条件过滤
            .take(4) // 调用方法 take
            .collect(); // 收集为集合
        if rows.is_empty() { // 条件判断
            ui.label( // 执行语句
                RichText::new("今日尚无锁定记录。") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        for (time, text) in rows { // 遍历循环
            let (fill, color) = if text.contains("陌生人") { // 解构绑定变量
                (theme::danger_soft(), theme::danger()) // 执行语句
            } else if text.contains("手动") { // 否则若满足条件
                (theme::extreme(), theme::subtext()) // 执行语句
            } else { // 否则分支
                (theme::amber_soft(), theme::amber()) // 执行语句
            }; // 结束代码块
            ui.horizontal(|ui| { // 执行语句
                ui_kit::mono(ui, time, 9.0, theme::faint()); // 字段/参数 ui_kit
                ui.label(RichText::new(text).size(10.5).color(theme::text())); // 执行语句
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    ui_kit::badge( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        if text.contains("陌生人") { // 条件判断
                            "已拦截" // 执行语句
                        } else if text.contains("手动") { // 否则若满足条件
                            "手动" // 执行语句
                        } else if ctx.cfg.lock_mode // 否则若满足条件
                            == wp_domain::config::LockMode::System // 执行语句
                        { // 开始代码块
                            "Win+L" // 执行语句
                        } else { // 否则分支
                            "应用锁" // 执行语句
                        }, // 结束代码块
                        fill, // 传入或列举 fill
                        color, // 传入或列举 color
                    ); // 执行语句
                }); // 结束代码块
            }); // 结束代码块
        } // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui_kit::kv_row( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "陌生人快照", // 执行语句
            if ctx.cfg.stranger_snapshot { // 条件判断
                "开 · 保存在 faces/strangers" // 执行语句
            } else { // 否则分支
                "关" // 执行语句
            }, // 结束代码块
            theme::faint(), // 字段/参数 theme
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块
