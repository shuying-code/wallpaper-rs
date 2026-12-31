//! ATK 键盘页：设备中心 / 灯效 / 改键 / 高级键 / 点阵屏 / 性能 / 宏 / 配置 / 键盘测试。
//!
//! 所有设备数据都来自后台采样快照；页面只改本地配置并发出「下发」动作。
//! 未连接时仍可查看本地配置，但所有下发按钮禁用，并显示真实失败原因。

use super::HwCtx; // 引入模块 super::HwCtx
use wp_domain::contracts::hardware::keyboard::{ // 引入模块 wp_domain::contracts::hardware::keybo...
    mode_label, KeyTriplet, KeyboardSnapshot, LIGHT_MODES, // 执行语句
}; // 结束代码块
use wp_domain::config::{ // 引入模块 wp_domain::config::
    AdvancedKeyCfg, KeyBindingCfg, KeyboardCfg, KeyboardMacroCfg, KeyboardMacroStepCfg, // 构造或分支 AdvancedKeyCfg
}; // 结束代码块
use crate::PageAction; // 引入模块 crate::PageAction
use wp_ui_kit::{kit as ui_kit, theme}; // 引入模块 wp_ui_kit::
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Color32, Layout, RichText, Rounding, Sense, Stroke, Vec2}; // 引入模块 egui::
use std::collections::BTreeSet; // 引入模块 std::collections::BTreeSet

const PRESET_COLORS: [(&str, &str); 10] = [ // 定义常量 PRESET_COLORS
    ("#C8645A", "赤陶"), // 执行语句
    ("#FF4D4F", "红"), // 执行语句
    ("#FF9F1C", "橙"), // 执行语句
    ("#FFD166", "黄"), // 执行语句
    ("#7BD88F", "绿"), // 执行语句
    ("#3ED9C8", "青"), // 执行语句
    ("#3E7BFA", "蓝"), // 执行语句
    ("#8B5CF6", "紫"), // 执行语句
    ("#F472B6", "粉"), // 执行语句
    ("#FFFFFF", "白"), // 执行语句
]; // 执行语句

const SLEEP_OPTIONS: [(&str, u32); 5] = [ // 定义常量 SLEEP_OPTIONS
    ("1 分钟", 60), // 执行语句
    ("3 分钟", 180), // 执行语句
    ("5 分钟", 300), // 执行语句
    ("10 分钟", 600), // 执行语句
    ("30 分钟", 1800), // 执行语句
]; // 执行语句

const ADV_MODIFIERS: [(&str, u8); 4] = [ // 定义常量 ADV_MODIFIERS
    ("Ctrl", 0x01), // 执行语句
    ("Shift", 0x02), // 执行语句
    ("Alt", 0x04), // 执行语句
    ("Win", 0x08), // 执行语句
]; // 执行语句

/// YOGO75 PRO 点阵屏模式（ATK HUB v3 `Ws` 表）。
const DOT_MODES: [(&str, i16); 13] = [ // 定义常量 DOT_MODES
    ("全灭", -1), // 执行语句
    ("星空", 0), // 执行语句
    ("幽灵", 1), // 执行语句
    ("扫描", 2), // 执行语句
    ("光芒", 3), // 执行语句
    ("雨滴", 4), // 执行语句
    ("终端", 5), // 执行语句
    ("打字", 7), // 执行语句
    ("夜间烟花", 8), // 执行语句
    ("心跳音乐", 9), // 执行语句
    ("今日心情", 10), // 执行语句
    ("数据穿梭", 11), // 执行语句
    ("YOGO", 12), // 执行语句
]; // 执行语句

#[derive(Clone, Copy, PartialEq, Eq)] // 派生常用特征实现
enum KbPage { // 定义枚举 KbPage
    Lighting, // 构造或分支 Lighting
    Remap, // 构造或分支 Remap
    Advanced, // 构造或分支 Advanced
    Dot, // 构造或分支 Dot
    Performance, // 构造或分支 Performance
    Macro, // 构造或分支 Macro
    Profile, // 构造或分支 Profile
    Test, // 构造或分支 Test
} // 结束代码块

impl KbPage { // 实现方法或特征
    const ALL: [KbPage; 8] = [ // 定义常量 ALL
        KbPage::Lighting, // 执行语句
        KbPage::Remap, // 执行语句
        KbPage::Advanced, // 执行语句
        KbPage::Dot, // 执行语句
        KbPage::Performance, // 执行语句
        KbPage::Macro, // 执行语句
        KbPage::Profile, // 执行语句
        KbPage::Test, // 执行语句
    ]; // 执行语句

    fn id(self) -> &'static str { // 定义函数 id
        match self { // 模式匹配分支
            KbPage::Lighting => "lighting", // 匹配分支处理
            KbPage::Remap => "remap", // 匹配分支处理
            KbPage::Advanced => "advanced", // 匹配分支处理
            KbPage::Dot => "dot", // 匹配分支处理
            KbPage::Performance => "performance", // 匹配分支处理
            KbPage::Macro => "macro", // 匹配分支处理
            KbPage::Profile => "profile", // 匹配分支处理
            KbPage::Test => "test", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    fn label(self) -> &'static str { // 定义函数 label
        match self { // 模式匹配分支
            KbPage::Lighting => "灯效", // 匹配分支处理
            KbPage::Remap => "改键", // 匹配分支处理
            KbPage::Advanced => "高级键", // 匹配分支处理
            KbPage::Dot => "点阵屏", // 匹配分支处理
            KbPage::Performance => "性能", // 匹配分支处理
            KbPage::Macro => "宏", // 匹配分支处理
            KbPage::Profile => "配置", // 匹配分支处理
            KbPage::Test => "键盘测试", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    fn from_cfg(s: &str) -> Self { // 定义函数 from_cfg
        Self::ALL // 执行语句
            .iter() // 调用方法 iter
            .copied() // 调用方法 copied
            .find(|p| p.id() == s) // 调用方法 find
            .unwrap_or(KbPage::Lighting) // 调用方法 unwrap_or
    } // 结束代码块
} // 结束代码块

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    let snap = &ctx.view.keyboard; // 绑定变量 snap
    let ready = ctx.view.keyboard_ready(); // 绑定变量 ready
    ui.add_space(2.0); // 执行语句
    ui_kit::page_title( // 字段/参数 ui_kit
        ui, // 传入或列举 ui
        "键盘", // 执行语句
        &format!( // 执行语句
            "ATK YOGO75 PRO · Evision V2 · {}", // 执行语句
            if ready { // 条件判断
                format!("固件 {}", snap.firmware) // 格式化字符串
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
            .keyboard_note() // 调用方法 keyboard_note
            .unwrap_or_else(|| "尚未读到 ATK 键盘。".to_string()); // 调用方法 unwrap_or_else
        if ui_kit::notice_card(ui, theme::amber(), "键盘不可用", &note, Some("重新检测")) { // 条件判断
            ctx.actions.push(PageAction::RefreshHardware); // 执行语句
        } // 结束代码块
        ui.add_space(12.0); // 执行语句
    } // 结束代码块

    let mut page = KbPage::from_cfg(&ctx.cfg.keyboard.page); // 声明可变变量 page
    ui.horizontal_wrapped(|ui| { // 执行语句
        ui.spacing_mut().item_spacing.x = 6.0; // 赋值 ui.spacing_mut().item...
        for p in KbPage::ALL { // 遍历循环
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
                ctx.cfg.keyboard.page = p.id().to_string(); // 赋值 ctx.cfg.keyboard.page
            } // 结束代码块
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(12.0); // 执行语句

    match page { // 模式匹配分支
        KbPage::Lighting => lighting_tab(ctx, ui), // 匹配分支处理
        KbPage::Remap => remap_tab(ctx, ui), // 匹配分支处理
        KbPage::Advanced => advanced_tab(ctx, ui), // 匹配分支处理
        KbPage::Dot => dot_tab(ctx, ui), // 匹配分支处理
        KbPage::Performance => performance_tab(ctx, ui), // 匹配分支处理
        KbPage::Macro => macro_tab(ctx, ui), // 匹配分支处理
        KbPage::Profile => profile_tab(ctx, ui), // 匹配分支处理
        KbPage::Test => test_tab(ctx, ui), // 匹配分支处理
    } // 结束代码块

    ui.add_space(10.0); // 执行语句
    ui.label( // 执行语句
        RichText::new( // 执行语句
            "键盘控制使用 ATK Evision V2 私有 HID 协议，与 ATK HUB v3 同源；恢复出厂设置在「配置 → 设备信息与维护」中提供，不调用 Bootloader / 刷机。", // 执行语句
        ) // 结束代码块
        .size(9.5) // 调用方法 size
        .color(theme::faint()), // 调用方法 color
    ); // 执行语句
} // 结束代码块

// ---- device center ---------------------------------------------------------（中文说明）

fn device_center(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 device_center
    let snap = ctx.view.keyboard.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    let height = if ctx.compact { 190.0 } else { 210.0 }; // 绑定变量 height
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
            let _ = keyboard_canvas(ui, &snap, &ctx.cfg.keyboard, 0, None, None, height, true); // 绑定变量 _
            ui.add_space(8.0); // 执行语句
            device_info(ctx, ui, &snap); // 调用 device_info
        } else { // 否则分支
            let total = ui.available_width(); // 绑定变量 total
            let gap = 16.0; // 绑定变量 gap
            let lw = ((total - gap) * 0.62).max(360.0); // 绑定变量 lw
            let rw = (total - gap - lw).max(280.0); // 绑定变量 rw
            ui.horizontal_top(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
                ui.allocate_ui_with_layout( // 执行语句
                    Vec2::new(lw, 0.0), // 执行语句
                    Layout::top_down(Align::Min), // 执行语句
                    |ui| { // 执行语句
                        ui.set_width(lw); // 执行语句
                        let _ = keyboard_canvas( // 绑定变量 _
                            ui, // 传入或列举 ui
                            &snap, // 执行语句
                            &ctx.cfg.keyboard, // 执行语句
                            0, // 执行语句
                            None, // 空选项值
                            None, // 空选项值
                            height, // 传入或列举 height
                            true, // 布尔常量值
                        ); // 执行语句
                    }, // 结束代码块
                ); // 执行语句
                ui.add_space(gap); // 执行语句
                ui.allocate_ui_with_layout( // 执行语句
                    Vec2::new(rw, 0.0), // 执行语句
                    Layout::top_down(Align::Min), // 执行语句
                    |ui| { // 执行语句
                        ui.set_width(rw); // 执行语句
                        device_info(ctx, ui, &snap); // 调用 device_info
                    }, // 结束代码块
                ); // 执行语句
            }); // 结束代码块
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn device_info(_ctx: &HwCtx, ui: &mut egui::Ui, snap: &KeyboardSnapshot) { // 定义函数 device_info
    let ready = snap.health_ok(); // 绑定变量 ready
    ui.horizontal(|ui| { // 执行语句
        ui_kit::status_pill( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            if ready { "在线" } else { "未连接" }, // 条件判断
            if ready { theme::mint() } else { theme::amber() }, // 条件判断
        ); // 执行语句
        ui_kit::badge(ui, "USB 有线", theme::extreme(), theme::subtext()); // 字段/参数 ui_kit
        if snap.protocol > 0 { // 条件判断
            ui_kit::badge(ui, "EVISION V2", theme::accent_soft(), theme::accent()); // 字段/参数 ui_kit
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(6.0); // 执行语句
    ui.label( // 执行语句
        RichText::new(if snap.name.is_empty() { // 执行语句
            "ATK YOGO75 PRO" // 执行语句
        } else { // 否则分支
            &snap.name // 执行语句
        }) // 结束代码块
        .size(17.0) // 调用方法 size
        .strong() // 调用方法 strong
        .color(theme::text()), // 调用方法 color
    ); // 执行语句
    ui.label( // 执行语句
        RichText::new("75% 配列 · 三模键盘 · 逐键 RGB") // 执行语句
            .size(10.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
    ); // 执行语句
    ui.add_space(8.0); // 执行语句
    ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
        let firmware = if ready && !snap.firmware.is_empty() { // 绑定变量 firmware
            snap.firmware.clone() // 执行语句
        } else { // 否则分支
            "n/a".to_string() // 执行语句
        }; // 结束代码块
        let vid_pid = if ready && snap.vid != 0 && snap.pid != 0 { // 绑定变量 vid_pid
            format!("{:04X} / {:04X}", snap.vid, snap.pid) // 格式化字符串
        } else { // 否则分支
            "n/a".to_string() // 执行语句
        }; // 结束代码块
        let lighting = if ready && snap.light_mode_count > 0 { // 绑定变量 lighting
            format!( // 格式化字符串
                "{} 种 · 亮度上限 {}", // 执行语句
                snap.light_mode_count, snap.max_brightness // 执行语句
            ) // 结束代码块
        } else { // 否则分支
            "n/a".to_string() // 执行语句
        }; // 结束代码块
        ui_kit::kv_row(ui, "固件", &firmware, theme::text()); // 字段/参数 ui_kit
        ui_kit::kv_row(ui, "协议", "EVISION V2", theme::subtext()); // 字段/参数 ui_kit
        ui_kit::kv_row(ui, "VID / PID", &vid_pid, theme::subtext()); // 字段/参数 ui_kit
        ui_kit::kv_row(ui, "灯效模式", &lighting, theme::subtext()); // 字段/参数 ui_kit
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

// ---- lighting ---------------------------------------------------------------（中文说明）

fn lighting_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 lighting_tab
    let snap = ctx.view.keyboard.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    let playing = ctx.keyboard_applying; // 绑定变量 playing
    let mut apply = false; // 声明可变变量 apply

    if ctx.compact { // 条件判断
        lighting_preview(ctx, ui, &snap); // 调用 lighting_preview
        ui.add_space(12.0); // 执行语句
        lighting_modes(ctx, ui); // 调用 lighting_modes
        ui.add_space(12.0); // 执行语句
        lighting_params(ctx, ui, &snap); // 调用 lighting_params
    } else { // 否则分支
        let total = ui.available_width(); // 绑定变量 total
        let gap = 12.0; // 绑定变量 gap
        let lw = ((total - gap) * 0.58).max(380.0); // 绑定变量 lw
        let rw = (total - gap - lw).max(300.0); // 绑定变量 rw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(lw); // 执行语句
                lighting_preview(ctx, ui, &snap); // 调用 lighting_preview
                ui.add_space(12.0); // 执行语句
                lighting_modes(ctx, ui); // 调用 lighting_modes
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(rw); // 执行语句
                lighting_params(ctx, ui, &snap); // 调用 lighting_params
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块
    ui.add_space(12.0); // 执行语句

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !playing; // 绑定变量 can
            if ui // 条件判断
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用到键盘", false)) // 调用方法 add_enabled_ui
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                apply = true; // 赋值 apply
            } // 结束代码块
            if playing { // 条件判断
                ui.spinner(); // 执行语句
                ui.label( // 执行语句
                    RichText::new("正在写入灯效…") // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::amber()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label( // 执行语句
                    RichText::new("键盘未连接，灯效只保存在本地") // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if lighting_dirty(&snap, &ctx.cfg.keyboard) { // 条件判断
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else if ready { // 否则若满足条件
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(10.0).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
        ui.add_space(4.0); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "下发流程：读取当前 0x14 配置 → 只修改灯效字段 → 0x15 写回 56 字节 + 8 字节提交包。不会改动改键与性能字段。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块

    if apply { // 条件判断
        ctx.actions.push(PageAction::ApplyKeyboardLighting); // 执行语句
    } // 结束代码块
} // 结束代码块

fn lighting_preview(ctx: &HwCtx, ui: &mut egui::Ui, snap: &KeyboardSnapshot) { // 定义函数 lighting_preview
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "灯效预览"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::mono( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!( // 执行语句
                        "{} · {}%", // 执行语句
                        mode_label(ctx.cfg.keyboard.lighting_mode), // 调用 mode_label
                        ctx.cfg.keyboard.brightness // 执行语句
                    ), // 结束代码块
                    9.5, // 执行语句
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        let _ = keyboard_canvas( // 绑定变量 _
            ui, // 传入或列举 ui
            snap, // 传入或列举 snap
            &ctx.cfg.keyboard, // 执行语句
            0, // 执行语句
            None, // 空选项值
            None, // 空选项值
            if ctx.compact { 190.0 } else { 240.0 }, // 条件判断
            true, // 布尔常量值
        ); // 执行语句
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("预览按真实 YOGO75 物理布局绘制，颜色为当前待下发灯效的近似示意；实际灯珠排布以固件为准。") // 执行语句
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

fn lighting_modes(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 lighting_modes
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "灯效模式"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("{} 种", LIGHT_MODES.len()), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        let cols = if ctx.compact { 2 } else { 4 }; // 绑定变量 cols
        let gap = 6.0; // 绑定变量 gap
        let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(80.0); // 绑定变量 w
        for chunk in 0..((LIGHT_MODES.len() + cols - 1) / cols) { // 遍历循环
            ui.horizontal(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = gap; // 赋值 ui.spacing_mut().item...
                for j in 0..cols { // 遍历循环
                    let idx = chunk * cols + j; // 绑定变量 idx
                    let Some((id, name)) = LIGHT_MODES.get(idx) else { // 绑定变量 Some
                        break; // 跳出循环
                    }; // 结束代码块
                    let selected = ctx.cfg.keyboard.lighting_mode == *id; // 绑定变量 selected
                    let text = RichText::new(*name).size(10.0).color(if selected { // 绑定变量 text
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
                        .rounding(Rounding::same(7.0)) // 调用方法 rounding
                        .min_size(Vec2::new(w, 30.0)); // 调用方法 min_size
                    if ui.add(btn).clicked() && !selected { // 条件判断
                        ctx.cfg.keyboard.lighting_mode = *id; // 赋值 ctx.cfg.keyboard.ligh...
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(5.0); // 执行语句
        } // 结束代码块
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "自定义（253）与音乐律动（254）需要额外的逐键 LED / 音乐同步命令，本版未验证，请使用 ATK HUB v3 设置。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

fn lighting_params(ctx: &mut HwCtx, ui: &mut egui::Ui, snap: &KeyboardSnapshot) { // 定义函数 lighting_params
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "灯效设置"); // 字段/参数 ui_kit
        ui.add_space(10.0); // 执行语句

        let max_b = snap.max_brightness.max(90); // 绑定变量 max_b
        let mut bright = ctx.cfg.keyboard.brightness.min(max_b) as f32; // 声明可变变量 bright
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("亮度").size(10.5).color(theme::subtext())); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::mono(ui, &format!("{:.0}%", bright), 11.0, theme::text()); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        if ui_kit::coarse_slider(ui, &mut bright, 0.0, max_b as f32, theme::accent()) { // 条件判断
            ctx.cfg.keyboard.brightness = bright.round() as u8; // 赋值 ctx.cfg.keyboard.brig...
        } // 结束代码块
        ui.add_space(8.0); // 执行语句

        let mut speed = ctx.cfg.keyboard.speed.min(4) as f32; // 声明可变变量 speed
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("速度").size(10.5).color(theme::subtext())); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::mono(ui, &format!("{:.0}", speed), 11.0, theme::text()); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        if ui_kit::coarse_slider(ui, &mut speed, 0.0, 4.0, theme::accent()) { // 条件判断
            ctx.cfg.keyboard.speed = speed.round() as u8; // 赋值 ctx.cfg.keyboard.speed
        } // 结束代码块
        ui.add_space(10.0); // 执行语句

        ui.label(RichText::new("颜色").size(10.5).color(theme::subtext())); // 执行语句
        ui.add_space(4.0); // 执行语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            for (hex, name) in PRESET_COLORS { // 遍历循环
                let color = ui_kit::parse_hex(hex); // 绑定变量 color
                let selected = ctx.cfg.keyboard.color.eq_ignore_ascii_case(hex); // 绑定变量 selected
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click()); // 解构绑定变量
                ui.painter().circle_filled(rect.center(), 10.0, color); // 执行语句
                if selected { // 条件判断
                    ui.painter().circle_stroke( // 执行语句
                        rect.center(), // 执行语句
                        12.0, // 执行语句
                        Stroke::new(2.0_f32, theme::accent()), // 执行语句
                    ); // 执行语句
                } // 结束代码块
                if resp.clicked() { // 条件判断
                    ctx.cfg.keyboard.color = hex.to_string(); // 赋值 ctx.cfg.keyboard.color
                } // 结束代码块
                resp.on_hover_text(name); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        let mut rgb = { // 声明可变变量 rgb
            let c = ui_kit::parse_hex(&ctx.cfg.keyboard.color); // 绑定变量 c
            [c.r(), c.g(), c.b()] // 执行语句
        }; // 结束代码块
        ui.horizontal(|ui| { // 执行语句
            let mut hex = ctx.cfg.keyboard.color.clone(); // 声明可变变量 hex
            let edit = ui.add( // 绑定变量 edit
                egui::TextEdit::singleline(&mut hex) // 字段/参数 egui
                    .desired_width(86.0) // 调用方法 desired_width
                    .hint_text("#RRGGBB"), // 调用方法 hint_text
            ); // 执行语句
            if edit.changed() { // 条件判断
                let trimmed = hex.trim(); // 绑定变量 trimmed
                if trimmed.len() == 7 // 条件判断
                    && trimmed.starts_with('#') // 执行语句
                    && trimmed[1..].chars().all(|c| c.is_ascii_hexdigit()) // 执行语句
                { // 开始代码块
                    ctx.cfg.keyboard.color = trimmed.to_ascii_uppercase(); // 赋值 ctx.cfg.keyboard.color
                } else { // 否则分支
                    ctx.cfg.keyboard.color = hex; // 赋值 ctx.cfg.keyboard.color
                } // 结束代码块
            } // 结束代码块
            if ui.color_edit_button_srgb(&mut rgb).changed() { // 条件判断
                ctx.cfg.keyboard.color = ui_kit::to_hex(Color32::from_rgb(rgb[0], rgb[1], rgb[2])); // 赋值 ctx.cfg.keyboard.color
            } // 结束代码块
            ui.label( // 执行语句
                RichText::new(format!("RGB {} / {} / {}", rgb[0], rgb[1], rgb[2])) // 执行语句
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("全彩模式").size(10.5).color(theme::subtext())); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                let mut on = ctx.cfg.keyboard.colorful; // 声明可变变量 on
                if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                    ctx.cfg.keyboard.colorful = on; // 赋值 ctx.cfg.keyboard.colo...
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句
        ui.separator(); // 执行语句
        ui.add_space(8.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("设备读数") // 执行语句
                .size(10.0) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::text()), // 调用方法 color
        ); // 执行语句
        ui.add_space(4.0); // 执行语句
        if let Some(f) = snap.keyfunc.as_ref() { // 模式匹配条件分支
            ui_kit::kv_row(ui, "模式", mode_label(f.led_mode), theme::subtext()); // 字段/参数 ui_kit
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "亮度 / 速度", // 执行语句
                &format!("{}% / {}", f.brightness, 6u8.saturating_sub(f.speed)), // 执行语句
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "颜色", // 执行语句
                &format!("#{:02X}{:02X}{:02X}", f.color[0], f.color[1], f.color[2]), // 执行语句
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "全彩", // 执行语句
                if f.colorful { "开" } else { "关" }, // 条件判断
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
        } else { // 否则分支
            ui.label( // 执行语句
                RichText::new("未读到设备灯效配置") // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn lighting_dirty(snap: &KeyboardSnapshot, cfg: &KeyboardCfg) -> bool { // 定义函数 lighting_dirty
    let Some(f) = snap.keyfunc.as_ref() else { // 绑定变量 Some
        return true; // 返回结果
    }; // 结束代码块
    let color = ui_kit::parse_hex(&cfg.color); // 绑定变量 color
    (cfg.lighting_mode != 0 && !f.led_on) // 执行语句
        || f.led_mode != cfg.lighting_mode // 执行语句
        || f.brightness != cfg.brightness.min(90) // 执行语句
        || 6u8.saturating_sub(f.speed) != cfg.speed.min(4) // 执行语句
        || f.colorful != cfg.colorful // 执行语句
        || f.color != [color.r(), color.g(), color.b()] // 执行语句
} // 结束代码块

// ---- remap -----------------------------------------------------------------（中文说明：映射）

fn remap_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 remap_tab
    let snap = ctx.view.keyboard.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    let mut layer = // 声明可变变量 layer
        ui.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_layer"), || 0u8)); // 执行语句
    let mut selected = ui.data_mut(|d| { // 声明可变变量 selected
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_selected"), || None::<usize>) // 执行语句
    }); // 结束代码块

    if ctx.compact { // 条件判断
        remap_board(ctx, ui, &snap, &mut layer, &mut selected); // 调用 remap_board
        ui.add_space(12.0); // 执行语句
        remap_catalog(ctx, ui, &snap, layer, selected); // 调用 remap_catalog
    } else { // 否则分支
        let total = ui.available_width(); // 绑定变量 total
        let gap = 12.0; // 绑定变量 gap
        let lw = ((total - gap) * 0.60).max(400.0); // 绑定变量 lw
        let rw = (total - gap - lw).max(300.0); // 绑定变量 rw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(lw); // 执行语句
                remap_board(ctx, ui, &snap, &mut layer, &mut selected); // 调用 remap_board
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(rw); // 执行语句
                remap_catalog(ctx, ui, &snap, layer, selected); // 调用 remap_catalog
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块
    ui.data_mut(|d| { // 执行语句
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_layer"), || 0u8) = layer; // 赋值 *d.get_temp_mut_or_in...
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_selected"), || None::<usize>) = // 赋值 *d.get_temp_mut_or_in...
            selected; // 执行语句
    }); // 结束代码块
    let _ = ready; // 绑定变量 _
} // 结束代码块

fn remap_board( // 定义函数 remap_board
    ctx: &mut HwCtx, // 字段/参数 ctx
    ui: &mut egui::Ui, // 字段/参数 ui
    snap: &KeyboardSnapshot, // 字段/参数 snap
    layer: &mut u8, // 字段/参数 layer
    selected: &mut Option<usize>, // 字段/参数 selected
) { // 执行语句
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "键位布局"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("本地记录 {} 个改键", ctx.cfg.keyboard.remaps.len()), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            for (id, label) in [(0u8, "基础层"), (1u8, "Fn 层")] { // 遍历循环
                let on = *layer == id; // 绑定变量 on
                if ui // 条件判断
                    .selectable_label(on, RichText::new(label).size(10.5)) // 调用方法 selectable_label
                    .clicked() // 调用方法 clicked
                { // 开始代码块
                    *layer = id; // 赋值 *layer
                } // 结束代码块
            } // 结束代码块
            ui.add_space(8.0); // 执行语句
            if snap.health_ok() { // 条件判断
                let custom = if *layer == 0 { // 绑定变量 custom
                    snap.base_customized() // 执行语句
                } else { // 否则分支
                    snap.fn_customized() // 执行语句
                }; // 结束代码块
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    if custom { // 条件判断
                        "当前层有自定义" // 执行语句
                    } else { // 否则分支
                        "当前层为默认键位" // 执行语句
                    }, // 结束代码块
                    if custom { // 条件判断
                        theme::accent_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::extreme() // 字段/参数 theme
                    }, // 结束代码块
                    if custom { // 条件判断
                        theme::accent() // 字段/参数 theme
                    } else { // 否则分支
                        theme::faint() // 字段/参数 theme
                    }, // 结束代码块
                ); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        if let Some(idx) = keyboard_canvas( // 模式匹配条件分支
            ui, // 传入或列举 ui
            snap, // 传入或列举 snap
            &ctx.cfg.keyboard, // 执行语句
            *layer, // 执行语句
            *selected, // 执行语句
            None, // 空选项值
            if ctx.compact { 200.0 } else { 250.0 }, // 条件判断
            true, // 布尔常量值
        ) { // 执行语句
            *selected = Some(idx); // 赋值 *selected
        } // 结束代码块
        ui.add_space(8.0); // 执行语句
        if let Some(idx) = *selected { // 模式匹配条件分支
            let t = snap.effective(*layer, idx); // 绑定变量 t
            let stage_key = KeyboardCfg::remap_key(*layer, idx); // 绑定变量 stage_key
            let staged = ctx.cfg.keyboard.remaps.get(&stage_key); // 绑定变量 staged
            let synced = staged.map(|b| binding_matches(b, t)).unwrap_or(false); // 绑定变量 synced
            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                ui.horizontal(|ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new(format!("已选择：{} (#{idx})", key_display(t, idx))) // 执行语句
                            .size(11.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    if synced { // 条件判断
                        ui_kit::badge(ui, "已写入 · 与设备一致", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                    } else if staged.is_some() { // 否则若满足条件
                        ui_kit::badge(ui, "本地已暂存", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                    } // 结束代码块
                }); // 结束代码块
                ui.add_space(3.0); // 执行语句
                ui_kit::kv_row( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    "原始三元组", // 执行语句
                    &format!("{:02X} {:02X} {:02X}", t.class, t.code, t.code1), // 执行语句
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
                ui_kit::kv_row( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    "来源", // 执行语句
                    if synced { // 条件判断
                        "设备当前（与本地记录一致）" // 执行语句
                    } else if staged.is_some() { // 否则若满足条件
                        "本地暂存（尚未下发）" // 执行语句
                    } else if t.is_zero() { // 否则若满足条件
                        "空键位" // 执行语句
                    } else { // 否则分支
                        "设备当前 / 默认回退" // 执行语句
                    }, // 结束代码块
                    if synced { // 条件判断
                        theme::mint() // 字段/参数 theme
                    } else if staged.is_some() { // 否则若满足条件
                        theme::amber() // 字段/参数 theme
                    } else { // 否则分支
                        theme::faint() // 字段/参数 theme
                    }, // 结束代码块
                ); // 执行语句
            }); // 结束代码块
        } else { // 否则分支
            ui.label( // 执行语句
                RichText::new("点击上方键盘中的任意键查看键位并选择新功能。") // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn remap_catalog( // 定义函数 remap_catalog
    ctx: &mut HwCtx, // 字段/参数 ctx
    ui: &mut egui::Ui, // 字段/参数 ui
    snap: &KeyboardSnapshot, // 字段/参数 snap
    layer: u8, // 字段/参数 layer
    selected: Option<usize>, // 字段/参数 selected
) { // 执行语句
    let groups = key_catalog(); // 绑定变量 groups
    let mut group = // 声明可变变量 group
        ui.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_group"), || 0usize)); // 执行语句
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "按键功能"); // 字段/参数 ui_kit
        ui.add_space(6.0); // 执行语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            for (i, (name, _)) in groups.iter().enumerate() { // 遍历循环
                if ui // 条件判断
                    .selectable_label(group == i, RichText::new(*name).size(10.0)) // 调用方法 selectable_label
                    .clicked() // 调用方法 clicked
                { // 开始代码块
                    group = i; // 赋值 group
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句

        let Some(idx) = selected else { // 绑定变量 Some
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::subtext(), // 字段/参数 theme
                "先选择一个键", // 执行语句
                "在左侧键盘布局中点击目标键，再从下方选择要绑定的功能。", // 执行语句
                None, // 空选项值
            ); // 执行语句
            return; // 返回结果
        }; // 结束代码块
        let Some((_, items)) = groups.get(group) else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        let stage_key = KeyboardCfg::remap_key(layer, idx); // 绑定变量 stage_key
        let staged = ctx.cfg.keyboard.remaps.get(&stage_key).cloned(); // 绑定变量 staged
        let synced = staged // 绑定变量 synced
            .as_ref() // 调用方法 as_ref
            .map(|b| binding_matches(b, snap.effective(layer, idx))) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        ui.label( // 执行语句
            RichText::new(format!( // 执行语句
                "目标键位：{} · {}", // 执行语句
                key_display(snap.effective(layer, idx), idx), // 调用 key_display
                if layer == 0 { "基础层" } else { "Fn 层" } // 条件判断
            )) // 执行语句
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(5.0); // 执行语句
        let cols = if ctx.compact { 3 } else { 4 }; // 绑定变量 cols
        let gap = 5.0; // 绑定变量 gap
        let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(64.0); // 绑定变量 w
        for chunk in 0..((items.len() + cols - 1) / cols) { // 遍历循环
            ui.horizontal(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = gap; // 赋值 ui.spacing_mut().item...
                for j in 0..cols { // 遍历循环
                    let Some(binding) = items.get(chunk * cols + j) else { // 绑定变量 Some
                        break; // 跳出循环
                    }; // 结束代码块
                    let selected_binding = staged.as_ref() == Some(binding); // 绑定变量 selected_binding
                    let btn = egui::Button::new(RichText::new(&binding.label).size(9.5).color( // 绑定变量 btn
                        if selected_binding { // 条件判断
                            theme::accent() // 字段/参数 theme
                        } else { // 否则分支
                            theme::text() // 字段/参数 theme
                        }, // 结束代码块
                    )) // 执行语句
                    .fill(if selected_binding { // 调用方法 fill
                        theme::accent_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::extreme() // 字段/参数 theme
                    }) // 结束代码块
                    .stroke(Stroke::new( // 调用方法 stroke
                        1.0_f32, // 执行语句
                        if selected_binding { // 条件判断
                            theme::accent() // 字段/参数 theme
                        } else { // 否则分支
                            theme::border() // 字段/参数 theme
                        }, // 结束代码块
                    )) // 执行语句
                    .rounding(Rounding::same(6.0)) // 调用方法 rounding
                    .min_size(Vec2::new(w, 27.0)); // 调用方法 min_size
                    if ui.add(btn).clicked() { // 条件判断
                        ctx.cfg.keyboard.advanced.remove(&stage_key); // 执行语句
                        ctx.cfg // 执行语句
                            .keyboard // 调用方法 keyboard
                            .remaps // 调用方法 remaps
                            .insert(stage_key.clone(), binding.clone()); // 插入键值元素
                        ctx.actions.push(PageAction::Save); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(4.0); // 执行语句
        } // 结束代码块
        ui.add_space(8.0); // 执行语句
        ui.separator(); // 执行语句
        ui.add_space(8.0); // 执行语句
        if let Some(binding) = staged { // 模式匹配条件分支
            let badge_text = if synced { // 绑定变量 badge_text
                format!("已写入设备：{}", binding.label) // 格式化字符串
            } else { // 否则分支
                format!("待写入：{}", binding.label) // 格式化字符串
            }; // 结束代码块
            ui.horizontal(|ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &badge_text, // 执行语句
                    if synced { // 条件判断
                        theme::mint_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::amber_soft() // 字段/参数 theme
                    }, // 结束代码块
                    if synced { // 条件判断
                        theme::mint() // 字段/参数 theme
                    } else { // 否则分支
                        theme::amber() // 字段/参数 theme
                    }, // 结束代码块
                ); // 执行语句
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    let clear_label = if synced { // 绑定变量 clear_label
                        "清除本地记录" // 执行语句
                    } else { // 否则分支
                        "清除" // 执行语句
                    }; // 结束代码块
                    if ui_kit::ghost_button(ui, clear_label).clicked() { // 条件判断
                        ctx.cfg.keyboard.remaps.remove(&stage_key); // 执行语句
                        ctx.actions.push(PageAction::Save); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
            ui.add_space(6.0); // 执行语句
            let can = snap.health_ok() && !ctx.keyboard_applying; // 绑定变量 can
            if ui // 条件判断
                .add_enabled_ui(can, |ui| { // 调用方法 add_enabled_ui
                    ui_kit::primary_button( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        if synced { // 条件判断
                            "重新写入" // 执行语句
                        } else { // 否则分支
                            "下发当前键位" // 执行语句
                        }, // 结束代码块
                        false, // 布尔常量值
                    ) // 结束代码块
                }) // 结束代码块
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                ctx.actions.push(PageAction::ApplyKeyboardKeymap { // 执行语句
                    layer, // 传入或列举 layer
                    index: idx as u16, // 字段/参数 index
                    binding: binding.clone(), // 字段/参数 binding
                }); // 结束代码块
            } // 结束代码块
            ui.label( // 执行语句
                RichText::new(if synced { // 执行语句
                    "该键位已写入键盘；清除只会删除本地记录，不会恢复固件默认键位；可用设置页「恢复出厂设置」复位。" // 执行语句
                } else { // 否则分支
                    "写入前会把当前 / 默认矩阵备份到配置目录（armoury/keyboard/*.json）。"
                }) // 结束代码块
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } else { // 否则分支
            ui.label( // 执行语句
                RichText::new( // 执行语句
                    "尚未暂存改键。选择功能后会先记在本地，点「下发当前键位」才会写入固件。", // 执行语句
                ) // 结束代码块
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(9.5).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    ui.data_mut(|d| { // 执行语句
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_group"), || 0usize) = group; // 赋值 *d.get_temp_mut_or_in...
    }); // 结束代码块
} // 结束代码块

// ---- advanced keys ----------------------------------------------------------（中文说明）

fn advanced_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 advanced_tab
    let snap = ctx.view.keyboard.clone(); // 绑定变量 snap
    let mut selected = ui.data_mut(|d| { // 声明可变变量 selected
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_advanced_selected"), || { // 执行语句
            first_advanced_index(&ctx.cfg.keyboard) // 调用 first_advanced_index
        }) // 结束代码块
    }); // 结束代码块

    if ctx.compact { // 条件判断
        advanced_board(ctx, ui, &snap, &mut selected); // 调用 advanced_board
        ui.add_space(12.0); // 执行语句
        advanced_editor(ctx, ui, &snap, selected); // 调用 advanced_editor
    } else { // 否则分支
        let total = ui.available_width(); // 绑定变量 total
        let gap = 12.0; // 绑定变量 gap
        let lw = ((total - gap) * 0.60).max(400.0); // 绑定变量 lw
        let rw = (total - gap - lw).max(320.0); // 绑定变量 rw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(lw); // 执行语句
                advanced_board(ctx, ui, &snap, &mut selected); // 调用 advanced_board
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(rw); // 执行语句
                advanced_editor(ctx, ui, &snap, selected); // 调用 advanced_editor
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块

    ui.data_mut(|d| { // 执行语句
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_advanced_selected"), || None::<usize>) = // 赋值 *d.get_temp_mut_or_in...
            selected; // 执行语句
    }); // 结束代码块
} // 结束代码块

fn first_advanced_index(cfg: &KeyboardCfg) -> Option<usize> { // 定义函数 first_advanced_index
    cfg.advanced // 执行语句
        .keys() // 调用方法 keys
        .find_map(|key| key.strip_prefix("base:").and_then(|i| i.parse().ok())) // 调用方法 find_map
} // 结束代码块

fn advanced_board( // 定义函数 advanced_board
    ctx: &mut HwCtx, // 字段/参数 ctx
    ui: &mut egui::Ui, // 字段/参数 ui
    snap: &KeyboardSnapshot, // 字段/参数 snap
    selected: &mut Option<usize>, // 字段/参数 selected
) { // 执行语句
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "高级键布局"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("本地记录 {} 个高级键", ctx.cfg.keyboard.advanced.len()), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("选择要设置高级功能的按键；Evision V2 仅提供连发与组合键。") // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        if let Some(idx) = keyboard_canvas( // 模式匹配条件分支
            ui, // 传入或列举 ui
            snap, // 传入或列举 snap
            &ctx.cfg.keyboard, // 执行语句
            0, // 执行语句
            *selected, // 执行语句
            None, // 空选项值
            if ctx.compact { 210.0 } else { 260.0 }, // 条件判断
            true, // 布尔常量值
        ) { // 执行语句
            *selected = Some(idx); // 赋值 *selected
        } // 结束代码块
        ui.add_space(8.0); // 执行语句
        if let Some(idx) = *selected { // 模式匹配条件分支
            let t = snap.effective(0, idx); // 绑定变量 t
            ui_kit::soft_block(ui, |ui| { // 字段/参数 ui_kit
                ui.horizontal(|ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new(format!("已选择：{} (#{idx})", key_display(t, idx))) // 执行语句
                            .size(11.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    if let Some(adv) = advanced_from_triplet(t) { // 模式匹配条件分支
                        ui_kit::badge( // 字段/参数 ui_kit
                            ui, // 传入或列举 ui
                            if adv.kind == "fire" { // 条件判断
                                "设备：连发" // 执行语句
                            } else { // 否则分支
                                "设备：组合键" // 执行语句
                            }, // 结束代码块
                            theme::mint_soft(), // 字段/参数 theme
                            theme::mint(), // 字段/参数 theme
                        ); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
                ui.add_space(3.0); // 执行语句
                ui_kit::kv_row( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    "设备三元组", // 执行语句
                    &format!("{:02X} {:02X} {:02X}", t.class, t.code, t.code1), // 执行语句
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            }); // 结束代码块
        } else { // 否则分支
            ui.label( // 执行语句
                RichText::new("点击上方键盘中的任意键开始配置高级键。") // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn advanced_editor( // 定义函数 advanced_editor
    ctx: &mut HwCtx, // 字段/参数 ctx
    ui: &mut egui::Ui, // 字段/参数 ui
    snap: &KeyboardSnapshot, // 字段/参数 snap
    selected: Option<usize>, // 字段/参数 selected
) { // 执行语句
    let ready = snap.health_ok(); // 绑定变量 ready
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "高级键设置"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if let Some(idx) = selected { // 模式匹配条件分支
                    let stage_key = KeyboardCfg::advanced_key(0, idx); // 绑定变量 stage_key
                    if ctx.cfg.keyboard.advanced.contains_key(&stage_key) { // 条件判断
                        ui_kit::badge(ui, "本地已暂存", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句

        let Some(idx) = selected else { // 绑定变量 Some
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::subtext(), // 字段/参数 theme
                "先选择一个键", // 执行语句
                "在左侧键盘布局中点击目标键，再选择「连发」或「组合键」。", // 执行语句
                None, // 空选项值
            ); // 执行语句
            return; // 返回结果
        }; // 结束代码块

        let stage_key = KeyboardCfg::advanced_key(0, idx); // 绑定变量 stage_key
        let triple = snap.effective(0, idx); // 绑定变量 triple
        let device_cfg = advanced_from_triplet(triple); // 绑定变量 device_cfg
        let mut draft = ctx // 声明可变变量 draft
            .cfg // 调用方法 cfg
            .keyboard // 调用方法 keyboard
            .advanced // 调用方法 advanced
            .get(&stage_key) // 调用方法 get
            .cloned() // 调用方法 cloned
            .or_else(|| device_cfg.clone()) // 调用方法 or_else
            .unwrap_or_else(default_advanced_key); // 调用方法 unwrap_or_else
        let before = draft.clone(); // 绑定变量 before

        ui.label( // 执行语句
            RichText::new(format!("目标键位：{} · 基础层", key_display(triple, idx))) // 执行语句
                .size(10.0) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
        ); // 执行语句
        ui.add_space(6.0); // 执行语句
        let kind_index = if draft.kind == "combo" { 1 } else { 0 }; // 绑定变量 kind_index
        if let Some(new_kind) = ui_kit::segmented(ui, &["连发", "组合键"], kind_index) { // 模式匹配条件分支
            let kind = if new_kind == 1 { "combo" } else { "fire" }; // 绑定变量 kind
            if draft.kind != kind { // 条件判断
                draft.kind = kind.to_string(); // 赋值 draft.kind
            } // 结束代码块
        } // 结束代码块
        ui.add_space(8.0); // 执行语句

        if draft.kind == "combo" { // 条件判断
            ui.label( // 执行语句
                RichText::new("组合键修饰键（最多同时选择 2 个）") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            ui.add_space(4.0); // 执行语句
            ui.horizontal_wrapped(|ui| { // 执行语句
                for (label, bit) in ADV_MODIFIERS { // 遍历循环
                    let mut on = draft.modifiers & bit != 0; // 声明可变变量 on
                    if ui.checkbox(&mut on, label).changed() { // 条件判断
                        let active = draft.modifiers.count_ones(); // 绑定变量 active
                        if on { // 条件判断
                            if active < 2 { // 条件判断
                                draft.modifiers |= bit; // 执行语句
                            } // 结束代码块
                        } else { // 否则分支
                            draft.modifiers &= !bit; // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(8.0); // 执行语句
            ui.horizontal(|ui| { // 执行语句
                ui.label(RichText::new("基础键").size(10.0).color(theme::subtext())); // 执行语句
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    egui::ComboBox::from_id_salt("kb_advanced_target") // 字段/参数 egui
                        .selected_text( // 调用方法 selected_text
                            RichText::new(if draft.target.label.is_empty() { // 执行语句
                                hid_usage_label(draft.target.code1).to_string() // 调用 hid_usage_label
                            } else { // 否则分支
                                draft.target.label.clone() // 执行语句
                            }) // 结束代码块
                            .size(10.0), // 调用方法 size
                        ) // 结束代码块
                        .width(150.0) // 调用方法 width
                        .show_ui(ui, |ui| { // 调用方法 show_ui
                            for (group, items) in key_catalog() { // 遍历循环
                                let usable: Vec<_> = items // 绑定变量 usable
                                    .into_iter() // 调用方法 into_iter
                                    .filter(|b| b.class == 0x10 && b.code == 0 && b.code1 != 0) // 按条件过滤
                                    .collect(); // 收集为集合
                                if usable.is_empty() { // 条件判断
                                    continue; // 跳过本轮继续循环
                                } // 结束代码块
                                ui.label(RichText::new(group).size(9.0).color(theme::faint())); // 执行语句
                                ui.horizontal_wrapped(|ui| { // 执行语句
                                    for binding in usable { // 遍历循环
                                        let selected = draft.target == binding; // 绑定变量 selected
                                        if ui // 条件判断
                                            .selectable_label( // 调用方法 selectable_label
                                                selected, // 传入或列举 selected
                                                RichText::new(&binding.label).size(9.5), // 执行语句
                                            ) // 结束代码块
                                            .clicked() // 调用方法 clicked
                                        { // 开始代码块
                                            draft.target = binding; // 赋值 draft.target
                                        } // 结束代码块
                                    } // 结束代码块
                                }); // 结束代码块
                                ui.add_space(2.0); // 执行语句
                            } // 结束代码块
                        }); // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "写入：0x10 · 修饰 0x{:02X} · 键 {}", // 执行语句
                    draft.modifiers, // 执行语句
                    hid_usage_label(draft.target.code1) // 调用 hid_usage_label
                )) // 执行语句
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } else { // 否则分支
            let continuous = draft.count == 255; // 绑定变量 continuous
            ui.horizontal(|ui| { // 执行语句
                ui.label(RichText::new("连发间隔").size(10.0).color(theme::subtext())); // 执行语句
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    ui.add( // 执行语句
                        egui::DragValue::new(&mut draft.interval_ms) // 字段/参数 egui
                            .range(1..=254) // 调用方法 range
                            .suffix(" ms"), // 调用方法 suffix
                    ); // 执行语句
                }); // 结束代码块
            }); // 结束代码块
            ui.add_space(6.0); // 执行语句
            ui.horizontal(|ui| { // 执行语句
                ui.label(RichText::new("触发次数").size(10.0).color(theme::subtext())); // 执行语句
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    ui.add_enabled( // 执行语句
                        !continuous, // 执行语句
                        egui::DragValue::new(&mut draft.count) // 字段/参数 egui
                            .range(1..=254) // 调用方法 range
                            .suffix(" 次"), // 调用方法 suffix
                    ); // 执行语句
                }); // 结束代码块
            }); // 结束代码块
            let mut cont = continuous; // 声明可变变量 cont
            if ui.checkbox(&mut cont, "持续触发（直到松开）").changed() { // 条件判断
                draft.count = if cont { 255 } else { 10 }; // 赋值 draft.count
            } // 结束代码块
            ui.add_space(4.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "写入：0x70 · 间隔 {} ms · 次数 {}", // 执行语句
                    draft.interval_ms, // 执行语句
                    if draft.count == 255 { // 条件判断
                        "持续".to_string() // 执行语句
                    } else { // 否则分支
                        draft.count.to_string() // 执行语句
                    } // 结束代码块
                )) // 执行语句
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块

        if draft != before { // 条件判断
            ctx.cfg // 执行语句
                .keyboard // 调用方法 keyboard
                .advanced // 调用方法 advanced
                .insert(stage_key.clone(), draft.clone()); // 插入键值元素
            ctx.actions.push(PageAction::Save); // 执行语句
        } // 结束代码块

        ui.add_space(10.0); // 执行语句
        ui.separator(); // 执行语句
        ui.add_space(8.0); // 执行语句
        let binding = advanced_binding(&draft); // 绑定变量 binding
        let staged = ctx.cfg.keyboard.advanced.get(&stage_key).cloned(); // 绑定变量 staged
        let synced = staged // 绑定变量 synced
            .as_ref() // 调用方法 as_ref
            .map(|adv| binding_matches(&advanced_binding(adv), triple)) // 映射转换值
            .unwrap_or_else(|| binding_matches(&binding, triple)); // 调用方法 unwrap_or_else
        if let Some(adv) = staged.as_ref() { // 模式匹配条件分支
            ui_kit::badge( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                &format!("本地暂存：{}", advanced_summary(adv)), // 执行语句
                theme::amber_soft(), // 字段/参数 theme
                theme::amber(), // 字段/参数 theme
            ); // 执行语句
            ui.add_space(6.0); // 执行语句
        } // 结束代码块
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !ctx.keyboard_applying; // 绑定变量 can
            if ui // 条件判断
                .add_enabled_ui(can, |ui| { // 调用方法 add_enabled_ui
                    ui_kit::primary_button( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        if synced { // 条件判断
                            "重新写入高级键" // 执行语句
                        } else { // 否则分支
                            "下发高级键" // 执行语句
                        }, // 结束代码块
                        false, // 布尔常量值
                    ) // 结束代码块
                }) // 结束代码块
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                ctx.cfg.keyboard.remaps.remove(&stage_key); // 执行语句
                ctx.actions.push(PageAction::Save); // 执行语句
                ctx.actions.push(PageAction::ApplyKeyboardKeymap { // 执行语句
                    layer: 0, // 字段/参数 layer
                    index: idx as u16, // 字段/参数 index
                    binding: binding.clone(), // 字段/参数 binding
                }); // 结束代码块
            } // 结束代码块
            if ui // 条件判断
                .add_enabled_ui(ready && !ctx.keyboard_applying, |ui| { // 调用方法 add_enabled_ui
                    ui_kit::ghost_button(ui, "恢复默认键位") // 字段/参数 ui_kit
                }) // 结束代码块
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                ctx.cfg.keyboard.advanced.remove(&stage_key); // 执行语句
                ctx.cfg.keyboard.remaps.remove(&stage_key); // 执行语句
                ctx.actions.push(PageAction::Save); // 执行语句
                ctx.actions.push(PageAction::ApplyKeyboardKeymap { // 执行语句
                    layer: 0, // 字段/参数 layer
                    index: idx as u16, // 字段/参数 index
                    binding: KeyBindingCfg::none(), // 字段/参数 binding
                }); // 结束代码块
            } // 结束代码块
            if ctx.keyboard_applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber())); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "Evision V2 实测只支持连发（0x70）与组合键（0x10）。TGL / MT / SOCD / DKS 属于其他 BYKB / 磁轴固件，本页不伪造这些选项。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(9.5).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn default_advanced_key() -> AdvancedKeyCfg { // 定义函数 default_advanced_key
    AdvancedKeyCfg { // 构造或分支 AdvancedKeyCfg
        kind: "fire".to_string(), // 字段/参数 kind
        interval_ms: 50, // 字段/参数 interval_ms
        count: 10, // 字段/参数 count
        modifiers: 0x01, // 字段/参数 modifiers
        target: KeyBindingCfg::new(0x10, 0, 0x04, "A"), // 字段/参数 target
    } // 结束代码块
} // 结束代码块

fn advanced_from_triplet(t: KeyTriplet) -> Option<AdvancedKeyCfg> { // 定义函数 advanced_from_triplet
    // Evision V2（YOGO75 PRO）的连发键类别是 0x70；0x14 属于旧版 Evision V1。
    if t.class == 0x70 && t.code > 0 && t.code1 > 0 { // 条件判断
        return Some(AdvancedKeyCfg { // 返回结果
            kind: "fire".to_string(), // 字段/参数 kind
            interval_ms: t.code, // 字段/参数 interval_ms
            count: t.code1, // 字段/参数 count
            modifiers: 0, // 字段/参数 modifiers
            target: KeyBindingCfg::none(), // 字段/参数 target
        }); // 结束代码块
    } // 结束代码块
    if t.class == 0x10 && t.code > 0 && t.code1 > 0 { // 条件判断
        return Some(AdvancedKeyCfg { // 返回结果
            kind: "combo".to_string(), // 字段/参数 kind
            interval_ms: 50, // 字段/参数 interval_ms
            count: 10, // 字段/参数 count
            modifiers: t.code, // 字段/参数 modifiers
            target: KeyBindingCfg::new(0x10, 0, t.code1, hid_usage_label(t.code1)), // 字段/参数 target
        }); // 结束代码块
    } // 结束代码块
    None // 空选项值
} // 结束代码块

fn advanced_binding(adv: &AdvancedKeyCfg) -> KeyBindingCfg { // 定义函数 advanced_binding
    if adv.kind == "combo" { // 条件判断
        let mut label = String::new(); // 声明可变变量 label
        for (name, bit) in ADV_MODIFIERS { // 遍历循环
            if adv.modifiers & bit != 0 { // 条件判断
                if !label.is_empty() { // 条件判断
                    label.push('+'); // 执行语句
                } // 结束代码块
                label.push_str(name); // 执行语句
            } // 结束代码块
        } // 结束代码块
        if !label.is_empty() { // 条件判断
            label.push('+'); // 执行语句
        } // 结束代码块
        label.push_str(if adv.target.label.is_empty() { // 执行语句
            hid_usage_label(adv.target.code1) // 调用 hid_usage_label
        } else { // 否则分支
            &adv.target.label // 执行语句
        }); // 结束代码块
        KeyBindingCfg::new(0x10, adv.modifiers, adv.target.code1, label) // 执行语句
    } else { // 否则分支
        KeyBindingCfg::new( // 执行语句
            0x70, // 执行语句
            adv.interval_ms.max(1), // 执行语句
            adv.count.max(1), // 执行语句
            advanced_summary(adv), // 调用 advanced_summary
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

fn advanced_summary(adv: &AdvancedKeyCfg) -> String { // 定义函数 advanced_summary
    if adv.kind == "combo" { // 条件判断
        let mut label = String::new(); // 声明可变变量 label
        for (name, bit) in ADV_MODIFIERS { // 遍历循环
            if adv.modifiers & bit != 0 { // 条件判断
                if !label.is_empty() { // 条件判断
                    label.push('+'); // 执行语句
                } // 结束代码块
                label.push_str(name); // 执行语句
            } // 结束代码块
        } // 结束代码块
        if !label.is_empty() { // 条件判断
            label.push('+'); // 执行语句
        } // 结束代码块
        label.push_str(if adv.target.label.is_empty() { // 执行语句
            hid_usage_label(adv.target.code1) // 调用 hid_usage_label
        } else { // 否则分支
            &adv.target.label // 执行语句
        }); // 结束代码块
        label // 执行语句
    } else if adv.count == 255 { // 否则若满足条件
        format!("连发 {}ms·持续", adv.interval_ms) // 格式化字符串
    } else { // 否则分支
        format!("连发 {}ms×{}", adv.interval_ms, adv.count) // 格式化字符串
    } // 结束代码块
} // 结束代码块

// ---- dot screen -------------------------------------------------------------（中文说明：屏幕）

fn dot_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 dot_tab
    let snap = ctx.view.keyboard.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    let mut apply = false; // 声明可变变量 apply

    if ctx.compact { // 条件判断
        dot_preview(ctx, ui); // 调用 dot_preview
        ui.add_space(12.0); // 执行语句
        dot_settings(ctx, ui, &snap); // 调用 dot_settings
    } else { // 否则分支
        let total = ui.available_width(); // 绑定变量 total
        let gap = 12.0; // 绑定变量 gap
        let lw = ((total - gap) * 0.52).max(360.0); // 绑定变量 lw
        let rw = (total - gap - lw).max(340.0); // 绑定变量 rw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(lw); // 执行语句
                dot_preview(ctx, ui); // 调用 dot_preview
            }); // 结束代码块
            ui.add_space(gap); // 执行语句
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| { // 执行语句
                ui.set_width(rw); // 执行语句
                dot_settings(ctx, ui, &snap); // 调用 dot_settings
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块
    ui.add_space(12.0); // 执行语句
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !ctx.keyboard_applying; // 绑定变量 can
            if ui // 条件判断
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用到点阵屏", false)) // 调用方法 add_enabled_ui
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                apply = true; // 赋值 apply
            } // 结束代码块
            if ctx.keyboard_applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label( // 执行语句
                    RichText::new("正在写入点阵屏…") // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::amber()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if dot_dirty(&snap, &ctx.cfg.keyboard) { // 条件判断
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else if ready { // 否则若满足条件
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(9.5).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
        ui.add_space(4.0); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "下发流程：读取 0x14 → 只修改 LedTFT 字段 → 0x15 写回。全灭使用亮度 0，不改灯效或按键性能。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
    if apply { // 条件判断
        ctx.actions.push(PageAction::ApplyKeyboardDotLight); // 执行语句
    } // 结束代码块
} // 结束代码块

fn dot_preview(ctx: &HwCtx, ui: &mut egui::Ui) { // 定义函数 dot_preview
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "点阵屏预览"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::mono( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!( // 执行语句
                        "{} · {}", // 执行语句
                        dot_display_name(&ctx.cfg.keyboard), // 调用 dot_display_name
                        ctx.cfg.keyboard.dot_brightness // 执行语句
                    ), // 结束代码块
                    9.5, // 执行语句
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        let width = ui.available_width().max(260.0); // 绑定变量 width
        let height = if ctx.compact { 150.0 } else { 190.0 }; // 绑定变量 height
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover()); // 解构绑定变量
        let p = ui.painter_at(rect); // 绑定变量 p
        p.rect( // 执行语句
            rect, // 传入或列举 rect
            Rounding::same(10.0), // 执行语句
            Color32::from_rgb(8, 8, 10), // 执行语句
            Stroke::new(1.0_f32, theme::border()), // 执行语句
        ); // 执行语句
        let cols = 16usize; // 绑定变量 cols
        let rows = 6usize; // 绑定变量 rows
        let pad = 16.0; // 绑定变量 pad
        let cw = (rect.width() - pad * 2.0) / cols as f32; // 绑定变量 cw
        let ch = (rect.height() - pad * 2.0) / rows as f32; // 绑定变量 ch
        let base = ui_kit::parse_hex(&ctx.cfg.keyboard.dot_color); // 绑定变量 base
        let bright = ctx.cfg.keyboard.dot_brightness as f32 / 255.0; // 绑定变量 bright
        for y in 0..rows { // 遍历循环
            for x in 0..cols { // 遍历循环
                let intensity = dot_intensity(&ctx.cfg.keyboard, x, y, cols, rows); // 绑定变量 intensity
                if intensity <= 0.02 { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let color = Color32::from_rgba_unmultiplied( // 绑定变量 color
                    base.r(), // 执行语句
                    base.g(), // 执行语句
                    base.b(), // 执行语句
                    (intensity * bright * 255.0) as u8, // 执行语句
                ); // 执行语句
                let center = egui::pos2( // 绑定变量 center
                    rect.left() + pad + x as f32 * cw + cw * 0.5, // 执行语句
                    rect.top() + pad + y as f32 * ch + ch * 0.5, // 执行语句
                ); // 执行语句
                p.circle_filled(center, (cw.min(ch) * 0.24).max(2.0), color); // 执行语句
            } // 结束代码块
        } // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("矩阵预览为模式示意；真实点阵分辨率与动画由固件绘制。") // 执行语句
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

fn dot_intensity(cfg: &KeyboardCfg, x: usize, y: usize, cols: usize, rows: usize) -> f32 { // 定义函数 dot_intensity
    let mode = if cfg.dot_brightness == 0 { // 绑定变量 mode
        -1 // 执行语句
    } else { // 否则分支
        cfg.dot_mode as i16 // 执行语句
    }; // 结束代码块
    let fx = x as f32 / cols as f32; // 绑定变量 fx
    let fy = y as f32 / rows as f32; // 绑定变量 fy
    match mode { // 模式匹配分支
        -1 => 0.0, // 匹配分支处理
        0 => { // 匹配分支处理
            let h = ((x * 73 + y * 131 + 17) % 97) as f32 / 97.0; // 绑定变量 h
            if h > 0.78 { // 条件判断
                h // 执行语句
            } else { // 否则分支
                0.0 // 执行语句
            } // 结束代码块
        } // 结束代码块
        1 => { // 匹配分支处理
            let dx = fx - 0.5; // 绑定变量 dx
            let dy = fy - 0.55; // 绑定变量 dy
            (1.0 - (dx * dx * 8.0 + dy * dy * 12.0)).max(0.0) * 0.9 // 执行语句
        } // 结束代码块
        2 => { // 匹配分支处理
            let line = (x as f32 * 0.8) % cols as f32; // 绑定变量 line
            if (line - 8.0).abs() < 1.2 { // 条件判断
                0.95 // 执行语句
            } else { // 否则分支
                0.12 // 执行语句
            } // 结束代码块
        } // 结束代码块
        3 => { // 匹配分支处理
            let dx = fx - 0.5; // 绑定变量 dx
            let dy = fy - 0.5; // 绑定变量 dy
            (1.0 - (dx * dx + dy * dy).sqrt() * 2.2).max(0.0) // 执行语句
        } // 结束代码块
        4 => { // 匹配分支处理
            let h = ((x * 31 + y * 7) % 11) as f32 / 11.0; // 绑定变量 h
            if h > 0.55 { // 条件判断
                0.85 // 执行语句
            } else { // 否则分支
                0.15 // 执行语句
            } // 结束代码块
        } // 结束代码块
        5 => { // 匹配分支处理
            if x < 9 && y % 2 == 0 { // 条件判断
                0.8 // 执行语句
            } else { // 否则分支
                0.08 // 执行语句
            } // 结束代码块
        } // 结束代码块
        7 => { // 匹配分支处理
            let h = ((x * 17 + y * 29 + 5) % 13) as f32 / 13.0; // 绑定变量 h
            if h > 0.5 { // 条件判断
                0.9 // 执行语句
            } else { // 否则分支
                0.05 // 执行语句
            } // 结束代码块
        } // 结束代码块
        8 => { // 匹配分支处理
            let dx = fx - 0.5; // 绑定变量 dx
            let dy = fy - 0.6; // 绑定变量 dy
            let d = (dx * dx + dy * dy).sqrt(); // 绑定变量 d
            if (d - 0.25).abs() < 0.08 { // 条件判断
                1.0 // 执行语句
            } else { // 否则分支
                0.0 // 执行语句
            } // 结束代码块
        } // 结束代码块
        9 => { // 匹配分支处理
            let wave = ((x as f32 * 0.65).sin() * 0.5 + 0.5) * (1.0 - (fy - 0.5).abs() * 2.0); // 绑定变量 wave
            wave.max(0.0) * 0.9 // 执行语句
        } // 结束代码块
        10 => { // 匹配分支处理
            let dx = (fx - 0.5).abs(); // 绑定变量 dx
            let dy = fy - 0.55; // 绑定变量 dy
            (1.0 - (dx * 6.0 + dy.abs() * 4.0)).max(0.0) // 执行语句
        } // 结束代码块
        11 => { // 匹配分支处理
            let h = ((x * 3 + y * 5) % 17) as f32 / 17.0; // 绑定变量 h
            if h > 0.7 { // 条件判断
                0.95 // 执行语句
            } else { // 否则分支
                0.1 // 执行语句
            } // 结束代码块
        } // 结束代码块
        12 => { // 匹配分支处理
            if (6..=9).contains(&x) && (1..=3).contains(&y) { // 条件判断
                0.9 // 执行语句
            } else { // 否则分支
                0.05 // 执行语句
            } // 结束代码块
        } // 结束代码块
        _ => 0.0, // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn dot_settings(ctx: &mut HwCtx, ui: &mut egui::Ui, snap: &KeyboardSnapshot) { // 定义函数 dot_settings
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "点阵屏设置"); // 字段/参数 ui_kit
        ui.add_space(8.0); // 执行语句

        ui.label(RichText::new("显示模式").size(10.5).color(theme::subtext())); // 执行语句
        ui.add_space(5.0); // 执行语句
        let cols = if ctx.compact { 3 } else { 4 }; // 绑定变量 cols
        let gap = 5.0; // 绑定变量 gap
        let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(68.0); // 绑定变量 w
        for chunk in 0..((DOT_MODES.len() + cols - 1) / cols) { // 遍历循环
            ui.horizontal(|ui| { // 执行语句
                ui.spacing_mut().item_spacing.x = gap; // 赋值 ui.spacing_mut().item...
                for j in 0..cols { // 遍历循环
                    let Some((name, value)) = DOT_MODES.get(chunk * cols + j) else { // 绑定变量 Some
                        break; // 跳出循环
                    }; // 结束代码块
                    let selected = dot_mode_value(&ctx.cfg.keyboard) == *value; // 绑定变量 selected
                    let text = RichText::new(*name).size(9.5).color(if selected { // 绑定变量 text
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
                        .rounding(Rounding::same(7.0)) // 调用方法 rounding
                        .min_size(Vec2::new(w, 28.0)); // 调用方法 min_size
                    if ui.add(btn).clicked() && !selected { // 条件判断
                        if *value < 0 { // 条件判断
                            ctx.cfg.keyboard.dot_mode = 0; // 赋值 ctx.cfg.keyboard.dot_...
                            ctx.cfg.keyboard.dot_brightness = 0; // 赋值 ctx.cfg.keyboard.dot_...
                        } else { // 否则分支
                            if ctx.cfg.keyboard.dot_brightness == 0 { // 条件判断
                                ctx.cfg.keyboard.dot_brightness = 75; // 赋值 ctx.cfg.keyboard.dot_...
                            } // 结束代码块
                            ctx.cfg.keyboard.dot_mode = *value as u8; // 赋值 ctx.cfg.keyboard.dot_...
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(4.0); // 执行语句
        } // 结束代码块
        ui.label( // 执行语句
            RichText::new("自定义（6）需在 ATK HUB v3 上传图像 / 动画；本页不伪造上传通道。") // 执行语句
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句

        let off = ctx.cfg.keyboard.dot_brightness == 0; // 绑定变量 off
        let mut brightness = ctx.cfg.keyboard.dot_brightness as f32; // 声明可变变量 brightness
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("亮度").size(10.5).color(theme::subtext())); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::mono(ui, &format!("{:.0} / 255", brightness), 11.0, theme::text()); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        if ui_kit::coarse_slider(ui, &mut brightness, 0.0, 255.0, theme::accent()) { // 条件判断
            ctx.cfg.keyboard.dot_brightness = brightness.round() as u8; // 赋值 ctx.cfg.keyboard.dot_...
        } // 结束代码块
        ui.add_space(8.0); // 执行语句

        let mut speed = ctx.cfg.keyboard.dot_speed.min(6) as f32; // 声明可变变量 speed
        ui.horizontal(|ui| { // 执行语句
            ui.label(RichText::new("速度").size(10.5).color(theme::subtext())); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::mono(ui, &format!("{:.0}", speed), 11.0, theme::text()); // 字段/参数 ui_kit
            }); // 结束代码块
        }); // 结束代码块
        if ui_kit::coarse_slider(ui, &mut speed, 0.0, 6.0, theme::accent()) { // 条件判断
            ctx.cfg.keyboard.dot_speed = speed.round() as u8; // 赋值 ctx.cfg.keyboard.dot_...
        } // 结束代码块
        ui.add_space(8.0); // 执行语句

        let color_allowed = !off && ctx.cfg.keyboard.dot_mode != 8; // 绑定变量 color_allowed
        if color_allowed { // 条件判断
            ui.label(RichText::new("颜色").size(10.5).color(theme::subtext())); // 执行语句
            ui.add_space(4.0); // 执行语句
            ui.horizontal_wrapped(|ui| { // 执行语句
                for (hex, name) in PRESET_COLORS { // 遍历循环
                    let color = ui_kit::parse_hex(hex); // 绑定变量 color
                    let selected = ctx.cfg.keyboard.dot_color.eq_ignore_ascii_case(hex); // 绑定变量 selected
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click()); // 解构绑定变量
                    ui.painter().circle_filled(rect.center(), 10.0, color); // 执行语句
                    if selected { // 条件判断
                        ui.painter().circle_stroke( // 执行语句
                            rect.center(), // 执行语句
                            12.0, // 执行语句
                            Stroke::new(2.0_f32, theme::accent()), // 执行语句
                        ); // 执行语句
                    } // 结束代码块
                    if resp.clicked() { // 条件判断
                        ctx.cfg.keyboard.dot_color = hex.to_string(); // 赋值 ctx.cfg.keyboard.dot_...
                    } // 结束代码块
                    resp.on_hover_text(name); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(6.0); // 执行语句
            let mut rgb = { // 声明可变变量 rgb
                let c = ui_kit::parse_hex(&ctx.cfg.keyboard.dot_color); // 绑定变量 c
                [c.r(), c.g(), c.b()] // 执行语句
            }; // 结束代码块
            ui.horizontal(|ui| { // 执行语句
                let mut hex = ctx.cfg.keyboard.dot_color.clone(); // 声明可变变量 hex
                if ui // 条件判断
                    .add( // 调用方法 add
                        egui::TextEdit::singleline(&mut hex) // 字段/参数 egui
                            .desired_width(86.0) // 调用方法 desired_width
                            .hint_text("#RRGGBB"), // 调用方法 hint_text
                    ) // 结束代码块
                    .changed() // 调用方法 changed
                { // 开始代码块
                    let trimmed = hex.trim(); // 绑定变量 trimmed
                    if trimmed.len() == 7 // 条件判断
                        && trimmed.starts_with('#') // 执行语句
                        && trimmed[1..].chars().all(|c| c.is_ascii_hexdigit()) // 执行语句
                    { // 开始代码块
                        ctx.cfg.keyboard.dot_color = trimmed.to_ascii_uppercase(); // 赋值 ctx.cfg.keyboard.dot_...
                    } // 结束代码块
                } // 结束代码块
                if ui.color_edit_button_srgb(&mut rgb).changed() { // 条件判断
                    ctx.cfg.keyboard.dot_color = // 赋值 ctx.cfg.keyboard.dot_...
                        ui_kit::to_hex(Color32::from_rgb(rgb[0], rgb[1], rgb[2])); // 字段/参数 ui_kit
                } // 结束代码块
            }); // 结束代码块
        } else if !off { // 否则若满足条件
            ui.label( // 执行语句
                RichText::new("此模式固定使用内置配色，颜色不可调。") // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块

        ui.add_space(10.0); // 执行语句
        ui.separator(); // 执行语句
        ui.add_space(8.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("设备读数") // 执行语句
                .size(10.0) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::text()), // 调用方法 color
        ); // 执行语句
        ui.add_space(4.0); // 执行语句
        if let Some(f) = snap.keyfunc.as_ref() { // 模式匹配条件分支
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "模式", // 执行语句
                if f.dot_brightness == 0 { // 条件判断
                    "全灭".to_string() // 执行语句
                } else { // 否则分支
                    dot_mode_name_ui(f.dot_mode) // 调用 dot_mode_name_ui
                } // 结束代码块
                .as_str(), // 调用方法 as_str
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "亮度 / 速度", // 执行语句
                &format!("{} / {}", f.dot_brightness, 6u8.saturating_sub(f.dot_speed)), // 执行语句
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "颜色", // 执行语句
                &format!( // 执行语句
                    "#{:02X}{:02X}{:02X}", // 执行语句
                    f.dot_color[0], f.dot_color[1], f.dot_color[2] // 执行语句
                ), // 结束代码块
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
        } else { // 否则分支
            ui.label( // 执行语句
                RichText::new("未读到设备点阵配置") // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn dot_mode_value(cfg: &KeyboardCfg) -> i16 { // 定义函数 dot_mode_value
    if cfg.dot_brightness == 0 { // 条件判断
        -1 // 执行语句
    } else { // 否则分支
        cfg.dot_mode as i16 // 执行语句
    } // 结束代码块
} // 结束代码块

fn dot_display_name(cfg: &KeyboardCfg) -> String { // 定义函数 dot_display_name
    let mode = dot_mode_value(cfg); // 绑定变量 mode
    if mode < 0 { // 条件判断
        return "全灭".to_string(); // 返回结果
    } // 结束代码块
    dot_mode_name_ui(mode as u8) // 调用 dot_mode_name_ui
} // 结束代码块

fn dot_mode_name_ui(mode: u8) -> String { // 定义函数 dot_mode_name_ui
    if mode == 6 { // 条件判断
        return "自定义".to_string(); // 返回结果
    } // 结束代码块
    DOT_MODES // 执行语句
        .iter() // 调用方法 iter
        .find(|(_, value)| *value >= 0 && *value as u8 == mode) // 调用方法 find
        .map(|(name, _)| (*name).to_string()) // 映射转换值
        .unwrap_or_else(|| "未知模式".to_string()) // 调用方法 unwrap_or_else
} // 结束代码块

fn dot_dirty(snap: &KeyboardSnapshot, cfg: &KeyboardCfg) -> bool { // 定义函数 dot_dirty
    let Some(f) = snap.keyfunc.as_ref() else { // 绑定变量 Some
        return true; // 返回结果
    }; // 结束代码块
    let color = ui_kit::parse_hex(&cfg.dot_color); // 绑定变量 color
    f.dot_mode != cfg.dot_mode // 执行语句
        || f.dot_brightness != cfg.dot_brightness // 执行语句
        || 6u8.saturating_sub(f.dot_speed) != cfg.dot_speed.min(6) // 执行语句
        || f.dot_color != [color.r(), color.g(), color.b()] // 执行语句
} // 结束代码块

// ---- performance ------------------------------------------------------------（中文说明）

fn performance_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 performance_tab
    let snap = ctx.view.keyboard.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    let mut apply = false; // 声明可变变量 apply
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "按键性能"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if performance_dirty(&snap, &ctx.cfg.keyboard) { // 条件判断
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else if ready { // 否则若满足条件
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(10.0); // 执行语句

        setting_switch( // 调用 setting_switch
            ui, // 传入或列举 ui
            "Win 键锁定", // 执行语句
            "锁定后 Win 键不触发，避免游戏中误切桌面", // 执行语句
            &mut ctx.cfg.keyboard.win_lock, // 执行语句
        ); // 执行语句
        setting_switch( // 调用 setting_switch
            ui, // 传入或列举 ui
            "WASD 与方向键互换", // 执行语句
            "把 W/A/S/D 与 ↑/←/↓/→ 对调", // 执行语句
            &mut ctx.cfg.keyboard.wasd_exchange, // 执行语句
        ); // 执行语句
        setting_switch( // 调用 setting_switch
            ui, // 传入或列举 ui
            "Win / Mac 模式", // 执行语句
            "切换 macOS 键位映射（Ctrl / Command / Alt）", // 执行语句
            &mut ctx.cfg.keyboard.mac_mode, // 执行语句
        ); // 执行语句
        setting_switch( // 调用 setting_switch
            ui, // 传入或列举 ui
            "六键无冲", // 执行语句
            "开启后同时按下多键不互相屏蔽", // 执行语句
            &mut ctx.cfg.keyboard.six_key, // 执行语句
        ); // 执行语句
        setting_switch( // 调用 setting_switch
            ui, // 传入或列举 ui
            "低延迟模式", // 执行语句
            "把扫描延迟写到 0；关闭时恢复固件默认值 2", // 执行语句
            &mut ctx.cfg.keyboard.low_latency, // 执行语句
        ); // 执行语句
        ui.add_space(10.0); // 执行语句
        ui.separator(); // 执行语句
        ui.add_space(10.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new("睡眠时间") // 执行语句
                    .size(12.0) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::text()), // 调用方法 color
            ); // 执行语句
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                let current = SLEEP_OPTIONS // 绑定变量 current
                    .iter() // 调用方法 iter
                    .find(|(_, v)| *v == ctx.cfg.keyboard.sleep_time) // 调用方法 find
                    .map(|(n, _)| *n) // 映射转换值
                    .unwrap_or("自定义"); // 调用方法 unwrap_or
                egui::ComboBox::from_id_salt("kb_sleep") // 字段/参数 egui
                    .selected_text(RichText::new(current).size(10.0)) // 调用方法 selected_text
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        for (name, value) in SLEEP_OPTIONS { // 遍历循环
                            ui.selectable_value(&mut ctx.cfg.keyboard.sleep_time, value, name); // 执行语句
                        } // 结束代码块
                    }); // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.label( // 执行语句
            RichText::new("只暴露已通过 0x14 / 0x15 验证的字段；未确认的磁轴参数不会显示成可调。") // 执行语句
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(12.0); // 执行语句
        if let Some(f) = snap.keyfunc.as_ref() { // 模式匹配条件分支
            ui.label( // 执行语句
                RichText::new("设备读数") // 执行语句
                    .size(10.0) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::text()), // 调用方法 color
            ); // 执行语句
            ui.add_space(4.0); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "Win 锁", // 执行语句
                if f.win_lock { "开" } else { "关" }, // 条件判断
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "WASD 互换", // 执行语句
                if f.wasd_exchange { "开" } else { "关" }, // 条件判断
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "Mac 模式", // 执行语句
                if f.mac_win { "开" } else { "关" }, // 条件判断
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "六键无冲", // 执行语句
                if f.six_key { "开" } else { "关" }, // 条件判断
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "扫描延迟", // 执行语句
                &format!( // 执行语句
                    "{}（{}）", // 执行语句
                    f.scan_delay, // 执行语句
                    if f.scan_delay == 0 { // 条件判断
                        "低延迟" // 执行语句
                    } else { // 否则分支
                        "默认" // 执行语句
                    } // 结束代码块
                ), // 结束代码块
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
            ui_kit::kv_row( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "睡眠时间", // 执行语句
                &format!("{} 秒", f.sleep_time), // 执行语句
                theme::subtext(), // 字段/参数 theme
            ); // 执行语句
        } // 结束代码块
        ui.add_space(12.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !ctx.keyboard_applying; // 绑定变量 can
            if ui // 条件判断
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用到键盘", false)) // 调用方法 add_enabled_ui
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                apply = true; // 赋值 apply
            } // 结束代码块
            if ctx.keyboard_applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber())); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(10.0).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    if apply { // 条件判断
        ctx.actions.push(PageAction::ApplyKeyboardPerformance); // 执行语句
    } // 结束代码块
} // 结束代码块

fn performance_dirty(snap: &KeyboardSnapshot, cfg: &KeyboardCfg) -> bool { // 定义函数 performance_dirty
    let Some(f) = snap.keyfunc.as_ref() else { // 绑定变量 Some
        return true; // 返回结果
    }; // 结束代码块
    f.win_lock != cfg.win_lock // 执行语句
        || f.wasd_exchange != cfg.wasd_exchange // 执行语句
        || f.mac_win != cfg.mac_mode // 执行语句
        || f.six_key != cfg.six_key // 执行语句
        || f.scan_delay != if cfg.low_latency { 0 } else { 2 } // 执行语句
        || f.sleep_time != cfg.sleep_time // 执行语句
} // 结束代码块

fn setting_switch(ui: &mut egui::Ui, title: &str, desc: &str, value: &mut bool) { // 定义函数 setting_switch
    ui.horizontal(|ui| { // 执行语句
        ui.vertical(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new(title) // 执行语句
                    .size(12.0) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::text()), // 调用方法 color
            ); // 执行语句
            ui.label(RichText::new(desc).size(9.5).color(theme::faint())); // 执行语句
        }); // 结束代码块
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
            ui_kit::switch(ui, value); // 字段/参数 ui_kit
        }); // 结束代码块
    }); // 结束代码块
    ui.add_space(8.0); // 执行语句
} // 结束代码块

// ---- macro ------------------------------------------------------------------（中文说明）

fn macro_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 macro_tab
    let snap = ctx.view.keyboard.clone(); // 绑定变量 snap
    let ready = snap.health_ok(); // 绑定变量 ready
    let mut add = false; // 声明可变变量 add
    let mut remove = None; // 声明可变变量 remove
    let mut apply = false; // 声明可变变量 apply
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "宏编辑"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                if ui_kit::small_button(ui, "+ 新建宏").clicked() { // 条件判断
                    add = true; // 赋值 add
                } // 结束代码块
                let n = ctx.cfg.keyboard.macros.len(); // 绑定变量 n
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("{n} / 16 槽位"), // 执行语句
                    if n > 16 { // 条件判断
                        theme::danger_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::extreme() // 字段/参数 theme
                    }, // 结束代码块
                    if n > 16 { // 条件判断
                        theme::danger() // 字段/参数 theme
                    } else { // 否则分支
                        theme::subtext() // 字段/参数 theme
                    }, // 结束代码块
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui_kit::notice_card( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            theme::accent(), // 字段/参数 theme
            "宏可写入键盘固件", // 执行语句
            "Evision V2 使用 0x2D 写入宏数据包，最多 16 个宏槽位；每次下发会覆盖设备上现有的 16 个宏槽位。每个步骤按「延时 → 按下 → 按住时长 → 抬起」生成动作。写入前会把本地宏定义与数据包备份到配置目录（备份不含设备原有宏）。", // 执行语句
            None, // 空选项值
        ); // 执行语句
        if ctx.cfg.keyboard.macros.len() > 16 { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("宏数量超过固件上限 16 个，下发会被拒绝；请先删除多余宏。") // 执行语句
                    .size(9.5) // 调用方法 size
                    .color(theme::danger()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        ui.add_space(8.0); // 执行语句
        if ctx.cfg.keyboard.macros.is_empty() { // 条件判断
            ui.label( // 执行语句
                RichText::new("还没有宏。点击右上角「+ 新建宏」开始编辑。") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        for (mi, m) in ctx.cfg.keyboard.macros.iter_mut().enumerate() { // 遍历循环
            egui::Frame::none() // 字段/参数 egui
                .fill(theme::extreme()) // 调用方法 fill
                .stroke(Stroke::new(1.0_f32, theme::border())) // 调用方法 stroke
                .rounding(Rounding::same(9.0)) // 调用方法 rounding
                .inner_margin(egui::Margin::symmetric(10.0, 8.0)) // 调用方法 inner_margin
                .show(ui, |ui| { // 调用方法 show
                    ui.horizontal(|ui| { // 执行语句
                        ui.label( // 执行语句
                            RichText::new(format!("宏 {}", mi + 1)) // 执行语句
                                .size(9.0) // 调用方法 size
                                .color(theme::faint()), // 调用方法 color
                        ); // 执行语句
                        ui.add( // 执行语句
                            egui::TextEdit::singleline(&mut m.name) // 字段/参数 egui
                                .hint_text("宏名称") // 调用方法 hint_text
                                .desired_width(150.0), // 调用方法 desired_width
                        ); // 执行语句
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                            if ui_kit::ghost_button(ui, "删除宏").clicked() { // 条件判断
                                remove = Some(mi); // 赋值 remove
                            } // 结束代码块
                        }); // 结束代码块
                    }); // 结束代码块
                    ui.add_space(4.0); // 执行语句
                    let mut remove_step: Option<usize> = None; // 声明可变变量 remove_step
                    for (si, step) in m.steps.iter_mut().enumerate() { // 遍历循环
                        ui.horizontal(|ui| { // 执行语句
                            ui.label( // 执行语句
                                RichText::new(format!("{}", si + 1)) // 执行语句
                                    .size(9.0) // 调用方法 size
                                    .color(theme::faint()), // 调用方法 color
                            ); // 执行语句
                            ui.add( // 执行语句
                                egui::TextEdit::singleline(&mut step.key) // 字段/参数 egui
                                    .hint_text("按键，如 A / Enter") // 调用方法 hint_text
                                    .desired_width(120.0), // 调用方法 desired_width
                            ); // 执行语句
                            ui.add( // 执行语句
                                egui::DragValue::new(&mut step.delay_ms) // 字段/参数 egui
                                    .range(0..=5000) // 调用方法 range
                                    .suffix(" ms"), // 调用方法 suffix
                            ); // 执行语句
                            ui.label(RichText::new("按住").size(9.0).color(theme::faint())); // 执行语句
                            ui.add( // 执行语句
                                egui::DragValue::new(&mut step.hold_ms) // 字段/参数 egui
                                    .range(1..=5000) // 调用方法 range
                                    .suffix(" ms"), // 调用方法 suffix
                            ); // 执行语句
                            if ui_kit::ghost_button(ui, "×").clicked() { // 条件判断
                                remove_step = Some(si); // 赋值 remove_step
                            } // 结束代码块
                        }); // 结束代码块
                    } // 结束代码块
                    if let Some(si) = remove_step { // 模式匹配条件分支
                        m.steps.remove(si); // 执行语句
                    } // 结束代码块
                    if ui_kit::small_button(ui, "+ 添加步骤").clicked() { // 条件判断
                        m.steps.push(KeyboardMacroStepCfg { // 执行语句
                            key: "A".to_string(), // 字段/参数 key
                            delay_ms: 30, // 字段/参数 delay_ms
                            hold_ms: 30, // 字段/参数 hold_ms
                        }); // 结束代码块
                    } // 结束代码块
                }); // 结束代码块
            ui.add_space(6.0); // 执行语句
        } // 结束代码块
        if let Some(mi) = remove { // 模式匹配条件分支
            ctx.cfg.keyboard.macros.remove(mi); // 执行语句
        } // 结束代码块
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let can = ready // 绑定变量 can
                && !ctx.keyboard_applying // 执行语句
                && !ctx.cfg.keyboard.macros.is_empty() // 执行语句
                && ctx.cfg.keyboard.macros.len() <= 16; // 执行语句
            if ui // 条件判断
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "下发宏到键盘", false)) // 调用方法 add_enabled_ui
                .inner // 调用方法 inner
                .clicked() // 调用方法 clicked
            { // 开始代码块
                apply = true; // 赋值 apply
            } // 结束代码块
            if ctx.keyboard_applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label( // 执行语句
                    RichText::new("正在写入宏…") // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::amber()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint())); // 执行语句
            } else if ctx.cfg.keyboard.macros.is_empty() { // 否则若满足条件
                ui.label( // 执行语句
                    RichText::new("请先新建至少 1 个宏；空表不会覆盖设备现有宏") // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(4.0); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "提示：宏键位绑定在「改键 › 宏」分组中（0x60），选择 M1–M16 后下发到目标键即可触发对应宏。", // 执行语句
            ) // 结束代码块
            .size(9.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(msg).size(9.5).color(if ok { // 执行语句
                theme::mint() // 字段/参数 theme
            } else { // 否则分支
                theme::danger() // 字段/参数 theme
            })); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    if add { // 条件判断
        let n = ctx.cfg.keyboard.macros.len() + 1; // 绑定变量 n
        ctx.cfg.keyboard.macros.push(KeyboardMacroCfg { // 执行语句
            name: format!("宏 {n}"), // 字段/参数 name
            steps: vec![KeyboardMacroStepCfg { // 字段/参数 steps
                key: "A".to_string(), // 字段/参数 key
                delay_ms: 30, // 字段/参数 delay_ms
                hold_ms: 30, // 字段/参数 hold_ms
            }], // 执行语句
        }); // 结束代码块
        ctx.actions.push(PageAction::Save); // 执行语句
    } // 结束代码块
    if apply { // 条件判断
        ctx.actions.push(PageAction::ApplyKeyboardMacros); // 执行语句
    } // 结束代码块
} // 结束代码块

// ---- profiles ---------------------------------------------------------------（中文说明：文件）

fn profile_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 profile_tab
    let mut apply_name: Option<String> = None; // 声明可变变量 apply_name
    let mut delete_name: Option<String> = None; // 声明可变变量 delete_name
    let mut save_profile = false; // 声明可变变量 save_profile
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "本机配置"); // 字段/参数 ui_kit
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("配置保存灯效、性能、改键、高级键、点阵屏与宏到本地；切换配置只更新本地，仍需手动下发到键盘。") // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui.add( // 执行语句
                egui::TextEdit::singleline(&mut ctx.cfg.keyboard.active_profile) // 字段/参数 egui
                    .hint_text("配置名称") // 调用方法 hint_text
                    .desired_width(180.0), // 调用方法 desired_width
            ); // 执行语句
            if ui_kit::primary_button(ui, "保存当前配置", false).clicked() { // 条件判断
                save_profile = true; // 赋值 save_profile
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        if ctx.cfg.keyboard.profiles.is_empty() { // 条件判断
            ui.label( // 执行语句
                RichText::new("暂无本机配置。") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        for p in ctx.cfg.keyboard.profiles.clone() { // 遍历循环
            ui.horizontal(|ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(&p.name) // 执行语句
                        .size(11.5) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("{} 改键 / {} 宏", p.remaps.len(), p.macros.len()), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                    if ui_kit::ghost_button(ui, "删除").clicked() { // 条件判断
                        delete_name = Some(p.name.clone()); // 赋值 delete_name
                    } // 结束代码块
                    if ui_kit::small_button(ui, "应用").clicked() { // 条件判断
                        apply_name = Some(p.name.clone()); // 赋值 apply_name
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
            ui.add_space(4.0); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(12.0); // 执行语句

    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "设备信息与维护"); // 字段/参数 ui_kit
        ui.add_space(8.0); // 执行语句
        let snap = &ctx.view.keyboard; // 绑定变量 snap
        let ready = snap.health_ok(); // 绑定变量 ready
        let model = if snap.name.is_empty() { // 绑定变量 model
            "ATK YOGO75 PRO".to_string() // 执行语句
        } else { // 否则分支
            snap.name.clone() // 执行语句
        }; // 结束代码块
        let firmware = if ready && !snap.firmware.is_empty() { // 绑定变量 firmware
            snap.firmware.clone() // 执行语句
        } else { // 否则分支
            "n/a".to_string() // 执行语句
        }; // 结束代码块
        let vid_pid = if ready && snap.vid != 0 && snap.pid != 0 { // 绑定变量 vid_pid
            format!("{:04X} / {:04X}", snap.vid, snap.pid) // 格式化字符串
        } else { // 否则分支
            "n/a".to_string() // 执行语句
        }; // 结束代码块
        ui_kit::kv_row(ui, "型号", &model, theme::text()); // 字段/参数 ui_kit
        ui_kit::kv_row(ui, "固件", &firmware, theme::subtext()); // 字段/参数 ui_kit
        ui_kit::kv_row(ui, "协议", "EVISION V2", theme::subtext()); // 字段/参数 ui_kit
        ui_kit::kv_row(ui, "VID / PID", &vid_pid, theme::subtext()); // 字段/参数 ui_kit
        ui.add_space(8.0); // 执行语句
        ui_kit::card_title(ui, "恢复出厂设置"); // 字段/参数 ui_kit
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "与 ATK HUB v3 同款 0x31 复位：键盘自行恢复全部出厂数据（灯效 / 键位 / 宏 / 性能），\
                 会丢弃设备上的自定义设置。", // 执行语句
            ) // 结束代码块
            .size(9.5) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        let confirm_id = egui::Id::new("hardware.keyboard.factory_reset_confirm"); // 绑定变量 confirm_id
        let confirmed = ui.data(|d| d.get_temp::<bool>(confirm_id)).unwrap_or(false); // 绑定变量 confirmed
        let mut next_confirmed = confirmed; // 声明可变变量 next_confirmed
        let mut do_reset = false; // 声明可变变量 do_reset
        ui.horizontal(|ui| { // 执行语句
            let can = ready && !ctx.keyboard_applying; // 绑定变量 can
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
                    RichText::new("键盘全部设置将被清零，可能短暂离线，再次点击确认。") // 执行语句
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
            if ctx.keyboard_applying { // 条件判断
                ui.spinner(); // 执行语句
                ui.label( // 执行语句
                    RichText::new("正在下发复位命令…") // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::amber()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
            if !ready { // 条件判断
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint())); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        if do_reset { // 条件判断
            ctx.actions.push(PageAction::ResetKeyboardFactory); // 执行语句
        } // 结束代码块
        ui.data_mut(|d| d.insert_temp(confirm_id, next_confirmed)); // 执行语句
        ui.add_space(6.0); // 执行语句
        ui_kit::notice_card( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            theme::amber(), // 字段/参数 theme
            "固件升级请在 ATK HUB 中操作", // 执行语句
            "本程序不调用 Bootloader 或刷机命令，避免把键盘置于无法恢复的状态。", // 执行语句
            None, // 空选项值
        ); // 执行语句
    }); // 结束代码块

    if save_profile { // 条件判断
        let name = ctx.cfg.keyboard.active_profile.trim().to_string(); // 绑定变量 name
        if !name.is_empty() { // 条件判断
            ctx.cfg.keyboard.save_profile(&name); // 执行语句
            ctx.actions.push(PageAction::Save); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if let Some(name) = apply_name { // 模式匹配条件分支
        if ctx.cfg.keyboard.load_profile(&name) { // 条件判断
            ctx.actions.push(PageAction::Save); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if let Some(name) = delete_name { // 模式匹配条件分支
        ctx.cfg.keyboard.profiles.retain(|p| p.name != name); // 执行语句
        if ctx.cfg.keyboard.active_profile == name { // 条件判断
            ctx.cfg.keyboard.active_profile.clear(); // 执行语句
        } // 结束代码块
        ctx.actions.push(PageAction::Save); // 执行语句
    } // 结束代码块
} // 结束代码块

// ---- keyboard test ----------------------------------------------------------（中文说明：键盘、测试）

fn test_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) { // 定义函数 test_tab
    let snap = ctx.view.keyboard.clone(); // 绑定变量 snap
    let pressed = pressed_hid_usages(ui); // 绑定变量 pressed
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "键盘测试"); // 字段/参数 ui_kit
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("按下 {} 键", pressed.len()), // 执行语句
                    theme::accent_soft(), // 字段/参数 theme
                    theme::accent(), // 字段/参数 theme
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句
        let _ = keyboard_canvas( // 绑定变量 _
            ui, // 传入或列举 ui
            &snap, // 执行语句
            &ctx.cfg.keyboard, // 执行语句
            0, // 执行语句
            None, // 空选项值
            Some(&pressed), // 构造有值选项
            if ctx.compact { 220.0 } else { 280.0 }, // 条件判断
            true, // 布尔常量值
        ); // 执行语句
        ui.add_space(8.0); // 执行语句
        if pressed.is_empty() { // 条件判断
            ui.label( // 执行语句
                RichText::new("按下键盘按键即可在上方高亮；请保持本窗口聚焦。") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } else { // 否则分支
            ui.horizontal_wrapped(|ui| { // 执行语句
                for usage in &pressed { // 遍历循环
                    ui_kit::badge( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        hid_usage_label(*usage), // 调用 hid_usage_label
                        theme::accent_soft(), // 字段/参数 theme
                        theme::accent(), // 字段/参数 theme
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        } // 结束代码块
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new("测试只读取 Windows 前台键盘事件，不通过 HID 轮询；不会影响键盘固件。") // 执行语句
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

fn pressed_hid_usages(ui: &egui::Ui) -> BTreeSet<u8> { // 定义函数 pressed_hid_usages
    let keys = ui.input(|i| i.keys_down.clone()); // 绑定变量 keys
    let mut out = BTreeSet::new(); // 声明可变变量 out
    for key in keys { // 遍历循环
        if let Some(usage) = egui_key_usage(key) { // 模式匹配条件分支
            out.insert(usage); // 执行语句
        } // 结束代码块
    } // 结束代码块
    // 修饰键不在 egui::Key 里，单独映射成 HID 修饰键哨兵值。
    let mods = ui.input(|i| i.modifiers); // 绑定变量 mods
    if mods.ctrl { // 条件判断
        out.insert(0xE0); // 执行语句
    } // 结束代码块
    if mods.shift { // 条件判断
        out.insert(0xE1); // 执行语句
    } // 结束代码块
    if mods.alt { // 条件判断
        out.insert(0xE2); // 执行语句
    } // 结束代码块
    if mods.mac_cmd || mods.command { // 条件判断
        out.insert(0xE3); // 执行语句
    } // 结束代码块
    out // 执行语句
} // 结束代码块

// ---- keyboard canvas --------------------------------------------------------（中文说明：键盘）

fn layout_rows() -> Vec<Vec<(u16, f32)>> { // 定义函数 layout_rows
    vec![ // 执行语句
        (0..=15).map(|i| (i, 1.0)).collect(), // 执行语句
        (16..=30) // 执行语句
            .map(|i| (i, if i == 29 { 2.3 } else { 1.0 })) // 映射转换值
            .collect(), // 收集为集合
        vec![ // 执行语句
            (32, 1.8), // 执行语句
            (33, 1.0), // 执行语句
            (34, 1.0), // 执行语句
            (35, 1.0), // 执行语句
            (36, 1.0), // 执行语句
            (37, 1.0), // 执行语句
            (38, 1.0), // 执行语句
            (39, 1.0), // 执行语句
            (40, 1.0), // 执行语句
            (41, 1.0), // 执行语句
            (42, 1.0), // 执行语句
            (43, 1.0), // 执行语句
            (44, 1.0), // 执行语句
            (45, 1.8), // 执行语句
            (31, 1.0), // 执行语句
        ], // 结束代码块
        vec![ // 执行语句
            (48, 2.0), // 执行语句
            (49, 1.0), // 执行语句
            (50, 1.0), // 执行语句
            (51, 1.0), // 执行语句
            (52, 1.0), // 执行语句
            (53, 1.0), // 执行语句
            (54, 1.0), // 执行语句
            (55, 1.0), // 执行语句
            (56, 1.0), // 执行语句
            (57, 1.0), // 执行语句
            (58, 1.0), // 执行语句
            (59, 1.0), // 执行语句
            (61, 2.5), // 执行语句
            (62, 1.0), // 执行语句
        ], // 结束代码块
        vec![ // 执行语句
            (64, 2.2), // 执行语句
            (66, 1.0), // 执行语句
            (67, 1.0), // 执行语句
            (68, 1.0), // 执行语句
            (69, 1.0), // 执行语句
            (70, 1.0), // 执行语句
            (71, 1.0), // 执行语句
            (72, 1.0), // 执行语句
            (73, 1.0), // 执行语句
            (74, 1.0), // 执行语句
            (75, 1.0), // 执行语句
            (77, 2.0), // 执行语句
            (78, 1.0), // 执行语句
            (63, 1.0), // 执行语句
        ], // 结束代码块
        vec![ // 执行语句
            (80, 1.3), // 执行语句
            (81, 1.3), // 执行语句
            (82, 1.3), // 执行语句
            (85, 6.4), // 执行语句
            (89, 1.0), // 执行语句
            (90, 1.0), // 执行语句
            (92, 1.0), // 执行语句
            (93, 1.0), // 执行语句
            (94, 1.0), // 执行语句
            (95, 1.0), // 执行语句
        ], // 结束代码块
    ] // 结束代码块
} // 结束代码块

fn extra_keys() -> [u16; 5] { // 定义函数 extra_keys
    [46, 47, 112, 114, 113] // 执行语句
} // 结束代码块

fn keyboard_canvas( // 定义函数 keyboard_canvas
    ui: &mut egui::Ui, // 字段/参数 ui
    snap: &KeyboardSnapshot, // 字段/参数 snap
    cfg: &KeyboardCfg, // 字段/参数 cfg
    layer: u8, // 字段/参数 layer
    selected: Option<usize>, // 字段/参数 selected
    pressed: Option<&BTreeSet<u8>>, // 字段/参数 pressed
    height: f32, // 字段/参数 height
    show_labels: bool, // 字段/参数 show_labels
) -> Option<usize> { // 执行语句
    let width = ui.available_width().max(240.0); // 绑定变量 width
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover()); // 解构绑定变量
    let p = ui.painter_at(rect); // 绑定变量 p
    p.rect( // 执行语句
        rect, // 传入或列举 rect
        Rounding::same(12.0), // 执行语句
        theme::extreme(), // 字段/参数 theme
        Stroke::new(1.0_f32, theme::border()), // 执行语句
    ); // 执行语句
    let pad = 10.0; // 绑定变量 pad
    let gap = 2.5; // 绑定变量 gap
    let rows = layout_rows(); // 绑定变量 rows
    let main_h = height * 0.78; // 绑定变量 main_h
    let row_h = (main_h - pad * 2.0 - gap * (rows.len() as f32 - 1.0)) / rows.len() as f32; // 绑定变量 row_h
    let max_units = rows // 绑定变量 max_units
        .iter() // 调用方法 iter
        .map(|r| r.iter().map(|(_, w)| *w).sum::<f32>()) // 映射转换值
        .fold(16.6_f32, f32::max) // 调用方法 fold
        .max(16.6); // 调用方法 max
    let unit_w = (rect.width() - pad * 2.0) / max_units; // 绑定变量 unit_w
    let mut clicked = None; // 声明可变变量 clicked
    let pointer = ui.input(|i| i.pointer.interact_pos()); // 绑定变量 pointer
    for (row_i, row) in rows.iter().enumerate() { // 遍历循环
        let y = rect.top() + pad + row_i as f32 * (row_h + gap); // 绑定变量 y
        let mut x = rect.left() + pad; // 声明可变变量 x
        for (idx, units) in row { // 遍历循环
            let kw = units * unit_w - gap; // 绑定变量 kw
            let kr = egui::Rect::from_min_size( // 绑定变量 kr
                egui::pos2(x, y), // 字段/参数 egui
                Vec2::new(kw.max(8.0), row_h.max(10.0)), // 执行语句
            ); // 执行语句
            x += units * unit_w; // 执行语句
            draw_key( // 调用 draw_key
                &p, // 执行语句
                kr, // 传入或列举 kr
                *idx, // 执行语句
                snap, // 传入或列举 snap
                cfg, // 传入或列举 cfg
                layer, // 传入或列举 layer
                selected, // 传入或列举 selected
                pressed, // 传入或列举 pressed
                show_labels, // 传入或列举 show_labels
                &mut clicked, // 执行语句
                pointer, // 传入或列举 pointer
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块
    // 扩展键：显示在主键区下方的一排小键帽。
    let strip_y = rect.top() + main_h + 4.0; // 绑定变量 strip_y
    let strip_h = (rect.bottom() - strip_y - 8.0).max(12.0); // 绑定变量 strip_h
    let slot_w = (rect.width() - pad * 2.0 - gap * 4.0) / 5.0; // 绑定变量 slot_w
    for (i, idx) in extra_keys().iter().enumerate() { // 遍历循环
        let kr = egui::Rect::from_min_size( // 绑定变量 kr
            egui::pos2(rect.left() + pad + i as f32 * (slot_w + gap), strip_y), // 字段/参数 egui
            Vec2::new(slot_w, strip_h), // 执行语句
        ); // 执行语句
        draw_key( // 调用 draw_key
            &p, // 执行语句
            kr, // 传入或列举 kr
            *idx, // 执行语句
            snap, // 传入或列举 snap
            cfg, // 传入或列举 cfg
            layer, // 传入或列举 layer
            selected, // 传入或列举 selected
            pressed, // 传入或列举 pressed
            show_labels, // 传入或列举 show_labels
            &mut clicked, // 执行语句
            pointer, // 传入或列举 pointer
        ); // 执行语句
    } // 结束代码块
    clicked // 执行语句
} // 结束代码块

#[allow(clippy::too_many_arguments)] // 忽略指定编译警告
fn draw_key( // 定义函数 draw_key
    p: &egui::Painter, // 字段/参数 p
    rect: egui::Rect, // 字段/参数 rect
    idx: u16, // 字段/参数 idx
    snap: &KeyboardSnapshot, // 字段/参数 snap
    cfg: &KeyboardCfg, // 字段/参数 cfg
    layer: u8, // 字段/参数 layer
    selected: Option<usize>, // 字段/参数 selected
    pressed: Option<&BTreeSet<u8>>, // 字段/参数 pressed
    show_labels: bool, // 字段/参数 show_labels
    clicked: &mut Option<usize>, // 字段/参数 clicked
    pointer: Option<egui::Pos2>, // 字段/参数 pointer
) { // 执行语句
    let t = snap.effective(layer, idx as usize); // 绑定变量 t
    let is_pressed = pressed // 绑定变量 is_pressed
        .map(|set| t.class == 0x10 && triplet_pressed(t, set)) // 映射转换值
        .unwrap_or(false); // 调用方法 unwrap_or
    let is_selected = selected == Some(idx as usize); // 绑定变量 is_selected
    let key_color = preview_key_color(cfg, idx as usize); // 绑定变量 key_color
    let fill = if is_pressed { // 绑定变量 fill
        theme::accent() // 字段/参数 theme
    } else if is_selected { // 否则若满足条件
        theme::accent_soft() // 字段/参数 theme
    } else { // 否则分支
        ui_kit::with_alpha(key_color, 28) // 字段/参数 ui_kit
    }; // 结束代码块
    let stroke = if is_pressed || is_selected { // 绑定变量 stroke
        Stroke::new(1.6_f32, theme::accent()) // 执行语句
    } else { // 否则分支
        Stroke::new(0.8_f32, ui_kit::with_alpha(key_color, 80)) // 执行语句
    }; // 结束代码块
    p.rect(rect, Rounding::same(3.0), fill, stroke); // 执行语句
    if show_labels && rect.height() > 10.0 { // 条件判断
        let label = key_label(t, idx as usize); // 绑定变量 label
        if !label.is_empty() { // 条件判断
            let size = (rect.height() * 0.34).clamp(5.5, 8.5); // 绑定变量 size
            p.text( // 执行语句
                rect.center(), // 执行语句
                egui::Align2::CENTER_CENTER, // 字段/参数 egui
                label, // 传入或列举 label
                egui::FontId::proportional(size), // 字段/参数 egui
                if is_pressed { // 条件判断
                    Color32::WHITE // 执行语句
                } else { // 否则分支
                    theme::subtext() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if let Some(pos) = pointer { // 模式匹配条件分支
        if rect.contains(pos) && p.ctx().input(|i| i.pointer.any_click()) { // 条件判断
            *clicked = Some(idx as usize); // 赋值 *clicked
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 键盘测试用：判断一个 `0x10` 键盘三元组是否被当前按下的键满足。
fn triplet_pressed(t: KeyTriplet, set: &BTreeSet<u8>) -> bool { // 定义函数 triplet_pressed
    if t.code == 0 && t.code1 == 0 { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let mods_ok = if t.code == 0 { // 绑定变量 mods_ok
        true // 布尔常量值
    } else { // 否则分支
        // 固件修饰位：0x01/0x10 = Ctrl，0x02/0x20 = Shift，0x04/0x40 = Alt，0x08/0x80 = Win。
        modifier_bit_pressed((0x01, 0xE0, 0x10), t.code, set) // 调用 modifier_bit_pressed
            && modifier_bit_pressed((0x02, 0xE1, 0x20), t.code, set) // 执行语句
            && modifier_bit_pressed((0x04, 0xE2, 0x40), t.code, set) // 执行语句
            && modifier_bit_pressed((0x08, 0xE3, 0x80), t.code, set) // 执行语句
    }; // 结束代码块
    let key_ok = t.code1 == 0 || set.contains(&t.code1); // 绑定变量 key_ok
    mods_ok && key_ok // 执行语句
} // 结束代码块

fn modifier_bit_pressed(bits: (u8, u8, u8), code: u8, set: &BTreeSet<u8>) -> bool { // 定义函数 modifier_bit_pressed
    let (left, usage, right) = bits; // 解构绑定变量
    if code & (left | right) == 0 { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    set.contains(&usage) // 执行语句
} // 结束代码块

fn preview_key_color(cfg: &KeyboardCfg, idx: usize) -> Color32 { // 定义函数 preview_key_color
    let brightness = (cfg.brightness.min(90) as f32 / 90.0).clamp(0.15, 1.0); // 绑定变量 brightness
    if cfg.lighting_mode == 4 { // 条件判断
        let hue = (idx as f32 * 0.027) % 1.0; // 绑定变量 hue
        let c = hsv_to_rgb(hue, 0.55, brightness); // 绑定变量 c
        Color32::from_rgb(c.0, c.1, c.2) // 执行语句
    } else { // 否则分支
        let c = ui_kit::parse_hex(&cfg.color); // 绑定变量 c
        Color32::from_rgb( // 执行语句
            (c.r() as f32 * brightness) as u8, // 执行语句
            (c.g() as f32 * brightness) as u8, // 执行语句
            (c.b() as f32 * brightness) as u8, // 执行语句
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) { // 定义函数 hsv_to_rgb
    let h = h.rem_euclid(1.0) * 6.0; // 绑定变量 h
    let i = h.floor() as i32; // 绑定变量 i
    let f = h - i as f32; // 绑定变量 f
    let p = v * (1.0 - s); // 绑定变量 p
    let q = v * (1.0 - s * f); // 绑定变量 q
    let t = v * (1.0 - s * (1.0 - f)); // 绑定变量 t
    let (r, g, b) = match i % 6 { // 解构绑定变量
        0 => (v, t, p), // 匹配分支处理
        1 => (q, v, p), // 匹配分支处理
        2 => (p, v, t), // 匹配分支处理
        3 => (p, q, v), // 匹配分支处理
        4 => (t, p, v), // 匹配分支处理
        _ => (v, p, q), // 匹配分支处理
    }; // 结束代码块
    ((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8) // 执行语句
} // 结束代码块

// ---- key labels -------------------------------------------------------------（中文说明）

fn key_label(t: KeyTriplet, idx: usize) -> String { // 定义函数 key_label
    if t.is_zero() { // 条件判断
        return fallback_label(idx).to_string(); // 返回结果
    } // 结束代码块
    match t.class { // 模式匹配分支
        0x10 => { // 匹配分支处理
            if t.code != 0 { // 条件判断
                let m = modifier_label(t.code); // 绑定变量 m
                if t.code1 == 0 { // 条件判断
                    m.to_string() // 执行语句
                } else { // 否则分支
                    format!("{m}+{}", hid_usage_label(t.code1)) // 格式化字符串
                } // 结束代码块
            } else if t.code1 != 0 { // 否则若满足条件
                hid_usage_label(t.code1).to_string() // 调用 hid_usage_label
            } else { // 否则分支
                fallback_label(idx).to_string() // 调用 fallback_label
            } // 结束代码块
        } // 结束代码块
        0x30 => consumer_label(t.code, t.code1).to_string(), // 匹配分支处理
        0x50 => special_label(t.code).to_string(), // 匹配分支处理
        0x60 | 0x61 => { // 匹配分支处理
            if t.code < 16 { // 条件判断
                format!("M{}", t.code + 1) // 格式化字符串
            } else { // 否则分支
                "宏".to_string() // 执行语句
            } // 结束代码块
        } // 结束代码块
        0x70 => "连发".to_string(), // 匹配分支处理
        _ => format!("{:02X}:{:02X}", t.class, t.code), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn key_display(t: KeyTriplet, idx: usize) -> String { // 定义函数 key_display
    let label = key_label(t, idx); // 绑定变量 label
    if label.is_empty() { // 条件判断
        format!("键位 {idx}") // 格式化字符串
    } else { // 否则分支
        label // 执行语句
    } // 结束代码块
} // 结束代码块

fn binding_matches(binding: &KeyBindingCfg, t: KeyTriplet) -> bool { // 定义函数 binding_matches
    binding.class == t.class && binding.code == t.code && binding.code1 == t.code1 // 执行语句
} // 结束代码块

fn modifier_label(code: u8) -> &'static str { // 定义函数 modifier_label
    match code { // 模式匹配分支
        0x01 => "LCtrl", // 匹配分支处理
        0x02 => "LShift", // 匹配分支处理
        0x04 => "LAlt", // 匹配分支处理
        0x08 => "Win", // 匹配分支处理
        0x10 => "RCtrl", // 匹配分支处理
        0x20 => "RShift", // 匹配分支处理
        0x40 => "RAlt", // 匹配分支处理
        0x80 => "RWin", // 匹配分支处理
        _ => "Mod", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn hid_usage_label(usage: u8) -> &'static str { // 定义函数 hid_usage_label
    match usage { // 模式匹配分支
        0x04 => "A", // 匹配分支处理
        0x05 => "B", // 匹配分支处理
        0x06 => "C", // 匹配分支处理
        0x07 => "D", // 匹配分支处理
        0x08 => "E", // 匹配分支处理
        0x09 => "F", // 匹配分支处理
        0x0A => "G", // 匹配分支处理
        0x0B => "H", // 匹配分支处理
        0x0C => "I", // 匹配分支处理
        0x0D => "J", // 匹配分支处理
        0x0E => "K", // 匹配分支处理
        0x0F => "L", // 匹配分支处理
        0x10 => "M", // 匹配分支处理
        0x11 => "N", // 匹配分支处理
        0x12 => "O", // 匹配分支处理
        0x13 => "P", // 匹配分支处理
        0x14 => "Q", // 匹配分支处理
        0x15 => "R", // 匹配分支处理
        0x16 => "S", // 匹配分支处理
        0x17 => "T", // 匹配分支处理
        0x18 => "U", // 匹配分支处理
        0x19 => "V", // 匹配分支处理
        0x1A => "W", // 匹配分支处理
        0x1B => "X", // 匹配分支处理
        0x1C => "Y", // 匹配分支处理
        0x1D => "Z", // 匹配分支处理
        0x1E => "1", // 匹配分支处理
        0x1F => "2", // 匹配分支处理
        0x20 => "3", // 匹配分支处理
        0x21 => "4", // 匹配分支处理
        0x22 => "5", // 匹配分支处理
        0x23 => "6", // 匹配分支处理
        0x24 => "7", // 匹配分支处理
        0x25 => "8", // 匹配分支处理
        0x26 => "9", // 匹配分支处理
        0x27 => "0", // 匹配分支处理
        0x28 => "Enter", // 匹配分支处理
        0x29 => "Esc", // 匹配分支处理
        0x2A => "Backspace", // 匹配分支处理
        0x2B => "Tab", // 匹配分支处理
        0x2C => "Space", // 匹配分支处理
        0x2D => "-", // 匹配分支处理
        0x2E => "=", // 匹配分支处理
        0x2F => "[", // 匹配分支处理
        0x30 => "]", // 匹配分支处理
        0x31 => "\\", // 匹配分支处理
        0x33 => ";", // 匹配分支处理
        0x34 => "'", // 匹配分支处理
        0x35 => "`", // 匹配分支处理
        0x36 => ",", // 匹配分支处理
        0x37 => ".", // 匹配分支处理
        0x38 => "/", // 匹配分支处理
        0x39 => "Caps", // 匹配分支处理
        0x3A => "F1", // 匹配分支处理
        0x3B => "F2", // 匹配分支处理
        0x3C => "F3", // 匹配分支处理
        0x3D => "F4", // 匹配分支处理
        0x3E => "F5", // 匹配分支处理
        0x3F => "F6", // 匹配分支处理
        0x40 => "F7", // 匹配分支处理
        0x41 => "F8", // 匹配分支处理
        0x42 => "F9", // 匹配分支处理
        0x43 => "F10", // 匹配分支处理
        0x44 => "F11", // 匹配分支处理
        0x45 => "F12", // 匹配分支处理
        0x46 => "PrtSc", // 匹配分支处理
        0x47 => "ScrLk", // 匹配分支处理
        0x48 => "Pause", // 匹配分支处理
        0x49 => "Insert", // 匹配分支处理
        0x4A => "Home", // 匹配分支处理
        0x4B => "PgUp", // 匹配分支处理
        0x4C => "Delete", // 匹配分支处理
        0x4D => "End", // 匹配分支处理
        0x4E => "PgDn", // 匹配分支处理
        0x4F => "→", // 匹配分支处理
        0x50 => "←", // 匹配分支处理
        0x51 => "↓", // 匹配分支处理
        0x52 => "↑", // 匹配分支处理
        0x53 => "NumLk", // 匹配分支处理
        0x54 => "Num/", // 匹配分支处理
        0x55 => "Num*", // 匹配分支处理
        0x56 => "Num-", // 匹配分支处理
        0x57 => "Num+", // 匹配分支处理
        0x58 => "NumEnter", // 匹配分支处理
        0x59 => "Num1", // 匹配分支处理
        0x5A => "Num2", // 匹配分支处理
        0x5B => "Num3", // 匹配分支处理
        0x5C => "Num4", // 匹配分支处理
        0x5D => "Num5", // 匹配分支处理
        0x5E => "Num6", // 匹配分支处理
        0x5F => "Num7", // 匹配分支处理
        0x60 => "Num8", // 匹配分支处理
        0x61 => "Num9", // 匹配分支处理
        0x62 => "Num0", // 匹配分支处理
        0x63 => "Num.", // 匹配分支处理
        0x64 => "<", // 匹配分支处理
        0x65 => "Menu", // 匹配分支处理
        0x66 => "Power", // 匹配分支处理
        0x67 => "=", // 匹配分支处理
        0x68 => "F13", // 匹配分支处理
        0x69 => "F14", // 匹配分支处理
        0x6A => "F15", // 匹配分支处理
        0x6B => "F16", // 匹配分支处理
        0x6C => "F17", // 匹配分支处理
        0x6D => "F18", // 匹配分支处理
        0x6E => "F19", // 匹配分支处理
        0x6F => "F20", // 匹配分支处理
        0x70 => "F21", // 匹配分支处理
        0x71 => "F22", // 匹配分支处理
        0x72 => "F23", // 匹配分支处理
        0x73 => "F24", // 匹配分支处理
        0xE0 => "LCtrl", // 匹配分支处理
        0xE1 => "LShift", // 匹配分支处理
        0xE2 => "LAlt", // 匹配分支处理
        0xE3 => "Win", // 匹配分支处理
        0xE4 => "RCtrl", // 匹配分支处理
        0xE5 => "RShift", // 匹配分支处理
        0xE6 => "RAlt", // 匹配分支处理
        0xE7 => "RWin", // 匹配分支处理
        _ => "键", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn consumer_label(code: u8, code1: u8) -> &'static str { // 定义函数 consumer_label
    match code as u16 | (code1 as u16) << 8 { // 模式匹配分支
        0x006F => "亮度-", // 匹配分支处理
        0x0070 => "亮度+", // 匹配分支处理
        0x00B3 => "快进", // 匹配分支处理
        0x00B4 => "快退", // 匹配分支处理
        0x00B5 => "下一曲", // 匹配分支处理
        0x00B6 => "上一曲", // 匹配分支处理
        0x00B7 => "停止", // 匹配分支处理
        0x00CD => "播放/暂停", // 匹配分支处理
        0x00E2 => "静音", // 匹配分支处理
        0x00E9 => "音量+", // 匹配分支处理
        0x00EA => "音量-", // 匹配分支处理
        0x018A => "邮件", // 匹配分支处理
        0x0192 => "计算器", // 匹配分支处理
        0x0194 => "我的电脑", // 匹配分支处理
        0x0221 => "搜索", // 匹配分支处理
        0x0223 => "主页", // 匹配分支处理
        0x0224 => "后退", // 匹配分支处理
        0x0225 => "前进", // 匹配分支处理
        0x0227 => "刷新", // 匹配分支处理
        0x0228 => "收藏", // 匹配分支处理
        0x01CB => "旋钮左", // 匹配分支处理
        0x00CF => "旋钮按下", // 匹配分支处理
        _ => "多媒体", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn special_label(code: u8) -> &'static str { // 定义函数 special_label
    match code { // 模式匹配分支
        0x02 => "Fn", // 匹配分支处理
        0x41 => "特殊 41", // 匹配分支处理
        0x47 => "旋钮右", // 匹配分支处理
        0x48 => "旋钮左", // 匹配分支处理
        _ => "特殊键", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn fallback_label(idx: usize) -> &'static str { // 定义函数 fallback_label
    match idx { // 模式匹配分支
        0 => "Esc", // 匹配分支处理
        1 => "F1", // 匹配分支处理
        2 => "F2", // 匹配分支处理
        3 => "F3", // 匹配分支处理
        4 => "F4", // 匹配分支处理
        5 => "F5", // 匹配分支处理
        6 => "F6", // 匹配分支处理
        7 => "F7", // 匹配分支处理
        8 => "F8", // 匹配分支处理
        9 => "F9", // 匹配分支处理
        10 => "F10", // 匹配分支处理
        11 => "F11", // 匹配分支处理
        12 => "F12", // 匹配分支处理
        16 => "`", // 匹配分支处理
        17 => "1", // 匹配分支处理
        18 => "2", // 匹配分支处理
        19 => "3", // 匹配分支处理
        20 => "4", // 匹配分支处理
        21 => "5", // 匹配分支处理
        22 => "6", // 匹配分支处理
        23 => "7", // 匹配分支处理
        24 => "8", // 匹配分支处理
        25 => "9", // 匹配分支处理
        26 => "0", // 匹配分支处理
        27 => "-", // 匹配分支处理
        28 => "=", // 匹配分支处理
        29 => "Backspace", // 匹配分支处理
        30 => "Insert", // 匹配分支处理
        31 => "Tab", // 匹配分支处理
        32 => "Q", // 匹配分支处理
        33 => "W", // 匹配分支处理
        34 => "E", // 匹配分支处理
        35 => "R", // 匹配分支处理
        36 => "T", // 匹配分支处理
        37 => "Y", // 匹配分支处理
        38 => "U", // 匹配分支处理
        39 => "I", // 匹配分支处理
        40 => "O", // 匹配分支处理
        41 => "P", // 匹配分支处理
        42 => "[", // 匹配分支处理
        43 => "]", // 匹配分支处理
        44 => "\\", // 匹配分支处理
        45 => "Del", // 匹配分支处理
        48 => "Caps", // 匹配分支处理
        49 => "A", // 匹配分支处理
        50 => "S", // 匹配分支处理
        51 => "D", // 匹配分支处理
        52 => "F", // 匹配分支处理
        53 => "G", // 匹配分支处理
        54 => "H", // 匹配分支处理
        55 => "J", // 匹配分支处理
        56 => "K", // 匹配分支处理
        57 => "L", // 匹配分支处理
        58 => ";", // 匹配分支处理
        59 => "'", // 匹配分支处理
        61 => "Enter", // 匹配分支处理
        62 => "PgUp", // 匹配分支处理
        63 => "PgDn", // 匹配分支处理
        64 => "LShift", // 匹配分支处理
        66 => "Z", // 匹配分支处理
        67 => "X", // 匹配分支处理
        68 => "C", // 匹配分支处理
        69 => "V", // 匹配分支处理
        70 => "B", // 匹配分支处理
        71 => "N", // 匹配分支处理
        72 => "M", // 匹配分支处理
        73 => ",", // 匹配分支处理
        74 => ".", // 匹配分支处理
        75 => "/", // 匹配分支处理
        77 => "RShift", // 匹配分支处理
        78 => "↑", // 匹配分支处理
        80 => "LCtrl", // 匹配分支处理
        81 => "Win", // 匹配分支处理
        82 => "LAlt", // 匹配分支处理
        85 => "Space", // 匹配分支处理
        89 => "RAlt", // 匹配分支处理
        90 => "Fn", // 匹配分支处理
        92 => "RCtrl", // 匹配分支处理
        93 => "←", // 匹配分支处理
        94 => "↓", // 匹配分支处理
        95 => "→", // 匹配分支处理
        46 => "Delete", // 匹配分支处理
        47 => "旋钮", // 匹配分支处理
        112 => "旋钮+", // 匹配分支处理
        113 => "旋钮-", // 匹配分支处理
        114 => "静音", // 匹配分支处理
        _ => "", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

// ---- key catalog ------------------------------------------------------------（中文说明）

fn key_catalog() -> Vec<(&'static str, Vec<KeyBindingCfg>)> { // 定义函数 key_catalog
    let letters = (0x04u8..=0x1D) // 绑定变量 letters
        .map(|u| KeyBindingCfg::new(0x10, 0, u, hid_usage_label(u))) // 映射转换值
        .collect::<Vec<_>>(); // 收集为集合
    let numbers = (0x1Eu8..=0x27) // 绑定变量 numbers
        .map(|u| KeyBindingCfg::new(0x10, 0, u, hid_usage_label(u))) // 映射转换值
        .collect::<Vec<_>>(); // 收集为集合
    let mut functions = vec![ // 声明可变变量 functions
        KeyBindingCfg::new(0x10, 0, 0x29, "Esc"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x2B, "Tab"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x39, "CapsLock"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x28, "Enter"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x2A, "Backspace"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x2C, "Space"), // 执行语句
    ]; // 执行语句
    for u in 0x3Au8..=0x45 { // 遍历循环
        functions.push(KeyBindingCfg::new(0x10, 0, u, hid_usage_label(u))); // 执行语句
    } // 结束代码块
    let navigation = vec![ // 绑定变量 navigation
        KeyBindingCfg::new(0x10, 0, 0x49, "Insert"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x4C, "Delete"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x4A, "Home"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x4D, "End"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x4B, "PageUp"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x4E, "PageDown"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x52, "↑"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x51, "↓"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x50, "←"), // 执行语句
        KeyBindingCfg::new(0x10, 0, 0x4F, "→"), // 执行语句
    ]; // 执行语句
    let media = vec![ // 绑定变量 media
        KeyBindingCfg::new(0x30, 0xE2, 0x00, "静音"), // 执行语句
        KeyBindingCfg::new(0x30, 0xE9, 0x00, "音量+"), // 执行语句
        KeyBindingCfg::new(0x30, 0xEA, 0x00, "音量-"), // 执行语句
        KeyBindingCfg::new(0x30, 0xCD, 0x00, "播放/暂停"), // 执行语句
        KeyBindingCfg::new(0x30, 0xB5, 0x00, "下一曲"), // 执行语句
        KeyBindingCfg::new(0x30, 0xB6, 0x00, "上一曲"), // 执行语句
        KeyBindingCfg::new(0x30, 0x6F, 0x00, "亮度-"), // 执行语句
        KeyBindingCfg::new(0x30, 0x70, 0x00, "亮度+"), // 执行语句
        KeyBindingCfg::new(0x30, 0x92, 0x01, "计算器"), // 执行语句
        KeyBindingCfg::new(0x30, 0x21, 0x02, "搜索"), // 执行语句
    ]; // 执行语句
    let macros = (0..16u8) // 绑定变量 macros
        .map(|i| KeyBindingCfg::new(0x60, i, 0, format!("M{}", i + 1))) // 映射转换值
        .collect::<Vec<_>>(); // 收集为集合
    let system = vec![ // 绑定变量 system
        KeyBindingCfg::none(), // 执行语句
        KeyBindingCfg::new(0x10, 0x01, 0, "Ctrl"), // 执行语句
        KeyBindingCfg::new(0x10, 0x02, 0, "Shift"), // 执行语句
        KeyBindingCfg::new(0x10, 0x04, 0, "Alt"), // 执行语句
        KeyBindingCfg::new(0x10, 0x08, 0, "Win"), // 执行语句
        KeyBindingCfg::new(0x50, 0x02, 0, "Fn"), // 执行语句
    ]; // 执行语句
    vec![ // 执行语句
        ("字母", letters), // 执行语句
        ("数字", numbers), // 执行语句
        ("功能", functions), // 执行语句
        ("导航", navigation), // 执行语句
        ("多媒体", media), // 执行语句
        ("宏", macros), // 执行语句
        ("系统", system), // 执行语句
    ] // 结束代码块
} // 结束代码块

// egui Key -> HID usage（用于键盘测试）。
fn egui_key_usage(key: egui::Key) -> Option<u8> { // 定义函数 egui_key_usage
    use egui::Key as K; // 引入模块 egui::Key as K
    Some(match key { // 构造有值选项
        K::A => 0x04, // 匹配分支处理
        K::B => 0x05, // 匹配分支处理
        K::C => 0x06, // 匹配分支处理
        K::D => 0x07, // 匹配分支处理
        K::E => 0x08, // 匹配分支处理
        K::F => 0x09, // 匹配分支处理
        K::G => 0x0A, // 匹配分支处理
        K::H => 0x0B, // 匹配分支处理
        K::I => 0x0C, // 匹配分支处理
        K::J => 0x0D, // 匹配分支处理
        K::K => 0x0E, // 匹配分支处理
        K::L => 0x0F, // 匹配分支处理
        K::M => 0x10, // 匹配分支处理
        K::N => 0x11, // 匹配分支处理
        K::O => 0x12, // 匹配分支处理
        K::P => 0x13, // 匹配分支处理
        K::Q => 0x14, // 匹配分支处理
        K::R => 0x15, // 匹配分支处理
        K::S => 0x16, // 匹配分支处理
        K::T => 0x17, // 匹配分支处理
        K::U => 0x18, // 匹配分支处理
        K::V => 0x19, // 匹配分支处理
        K::W => 0x1A, // 匹配分支处理
        K::X => 0x1B, // 匹配分支处理
        K::Y => 0x1C, // 匹配分支处理
        K::Z => 0x1D, // 匹配分支处理
        K::Num1 => 0x1E, // 匹配分支处理
        K::Num2 => 0x1F, // 匹配分支处理
        K::Num3 => 0x20, // 匹配分支处理
        K::Num4 => 0x21, // 匹配分支处理
        K::Num5 => 0x22, // 匹配分支处理
        K::Num6 => 0x23, // 匹配分支处理
        K::Num7 => 0x24, // 匹配分支处理
        K::Num8 => 0x25, // 匹配分支处理
        K::Num9 => 0x26, // 匹配分支处理
        K::Num0 => 0x27, // 匹配分支处理
        K::Enter => 0x28, // 匹配分支处理
        K::Escape => 0x29, // 匹配分支处理
        K::Backspace => 0x2A, // 匹配分支处理
        K::Tab => 0x2B, // 匹配分支处理
        K::Space => 0x2C, // 匹配分支处理
        K::Minus => 0x2D, // 匹配分支处理
        K::Equals | K::Plus => 0x2E, // 匹配分支处理
        K::OpenBracket => 0x2F, // 匹配分支处理
        K::CloseBracket => 0x30, // 匹配分支处理
        K::Backslash | K::Pipe => 0x31, // 匹配分支处理
        K::Semicolon | K::Colon => 0x33, // 匹配分支处理
        K::Quote => 0x34, // 匹配分支处理
        K::Backtick => 0x35, // 匹配分支处理
        K::Comma => 0x36, // 匹配分支处理
        K::Period => 0x37, // 匹配分支处理
        K::Slash | K::Questionmark => 0x38, // 匹配分支处理
        K::F1 => 0x3A, // 匹配分支处理
        K::F2 => 0x3B, // 匹配分支处理
        K::F3 => 0x3C, // 匹配分支处理
        K::F4 => 0x3D, // 匹配分支处理
        K::F5 => 0x3E, // 匹配分支处理
        K::F6 => 0x3F, // 匹配分支处理
        K::F7 => 0x40, // 匹配分支处理
        K::F8 => 0x41, // 匹配分支处理
        K::F9 => 0x42, // 匹配分支处理
        K::F10 => 0x43, // 匹配分支处理
        K::F11 => 0x44, // 匹配分支处理
        K::F12 => 0x45, // 匹配分支处理
        K::Insert => 0x49, // 匹配分支处理
        K::Delete => 0x4C, // 匹配分支处理
        K::Home => 0x4A, // 匹配分支处理
        K::End => 0x4D, // 匹配分支处理
        K::PageUp => 0x4B, // 匹配分支处理
        K::PageDown => 0x4E, // 匹配分支处理
        K::ArrowRight => 0x4F, // 匹配分支处理
        K::ArrowLeft => 0x50, // 匹配分支处理
        K::ArrowDown => 0x51, // 匹配分支处理
        K::ArrowUp => 0x52, // 匹配分支处理
        _ => return None, // 匹配分支处理
    }) // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn advanced_fire_and_combo_triplets() { // 定义函数 advanced_fire_and_combo_triplets
        let fire = AdvancedKeyCfg { // 绑定变量 fire
            kind: "fire".to_string(), // 字段/参数 kind
            interval_ms: 50, // 字段/参数 interval_ms
            count: 10, // 字段/参数 count
            modifiers: 0, // 字段/参数 modifiers
            target: KeyBindingCfg::none(), // 字段/参数 target
        }; // 结束代码块
        let binding = advanced_binding(&fire); // 绑定变量 binding
        assert_eq!((binding.class, binding.code, binding.code1), (0x70, 50, 10)); // 断言校验结果
        let decoded = advanced_from_triplet(KeyTriplet::new(0x70, 50, 10)).expect("fire"); // 绑定变量 decoded
        assert_eq!(decoded.kind, "fire"); // 断言校验结果
        assert_eq!((decoded.interval_ms, decoded.count), (50, 10)); // 断言校验结果
        // 0x14 只属于旧版 Evision V1，0x72 不是连发类别；都不能误判成高级键。
        assert!(advanced_from_triplet(KeyTriplet::new(0x14, 50, 10)).is_none()); // 断言校验结果
        assert!(advanced_from_triplet(KeyTriplet::new(0x72, 50, 10)).is_none()); // 断言校验结果

        let combo = AdvancedKeyCfg { // 绑定变量 combo
            kind: "combo".to_string(), // 字段/参数 kind
            interval_ms: 50, // 字段/参数 interval_ms
            count: 10, // 字段/参数 count
            modifiers: 0x03, // 字段/参数 modifiers
            target: KeyBindingCfg::new(0x10, 0, 0x04, "A"), // 字段/参数 target
        }; // 结束代码块
        let binding = advanced_binding(&combo); // 绑定变量 binding
        assert_eq!( // 断言校验结果
            (binding.class, binding.code, binding.code1), // 执行语句
            (0x10, 0x03, 0x04) // 执行语句
        ); // 执行语句
        let decoded = advanced_from_triplet(KeyTriplet::new(0x10, 0x03, 0x04)).expect("combo"); // 绑定变量 decoded
        assert_eq!(decoded.kind, "combo"); // 断言校验结果
        assert_eq!(decoded.modifiers, 0x03); // 断言校验结果
        assert_eq!(decoded.target.code1, 0x04); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn dot_off_and_mode_names() { // 定义函数 dot_off_and_mode_names
        let mut cfg = KeyboardCfg::default(); // 声明可变变量 cfg
        cfg.dot_brightness = 0; // 赋值 cfg.dot_brightness
        assert_eq!(dot_mode_value(&cfg), -1); // 断言校验结果
        assert_eq!(dot_display_name(&cfg), "全灭"); // 断言校验结果
        cfg.dot_brightness = 75; // 赋值 cfg.dot_brightness
        cfg.dot_mode = 12; // 赋值 cfg.dot_mode
        assert_eq!(dot_mode_value(&cfg), 12); // 断言校验结果
        assert_eq!(dot_display_name(&cfg), "YOGO"); // 断言校验结果
        assert_eq!(dot_mode_name_ui(8), "夜间烟花"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn macro_catalog_has_sixteen_slots() { // 定义函数 macro_catalog_has_sixteen_slots
        let groups = key_catalog(); // 绑定变量 groups
        let macros = groups // 绑定变量 macros
            .iter() // 调用方法 iter
            .find(|(name, _)| *name == "宏") // 调用方法 find
            .map(|(_, items)| items) // 映射转换值
            .expect("macro group"); // 提取结果值
        assert_eq!(macros.len(), 16); // 断言校验结果
        assert_eq!(macros[0].label, "M1"); // 断言校验结果
        assert_eq!( // 断言校验结果
            (macros[0].class, macros[0].code, macros[0].code1), // 执行语句
            (0x60, 0, 0) // 执行语句
        ); // 执行语句
        assert_eq!(key_label(KeyTriplet::new(0x60, 1, 0), 0), "M2"); // 断言校验结果
    } // 结束代码块
} // 结束代码块
