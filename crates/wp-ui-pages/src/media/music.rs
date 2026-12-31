//! 音乐页：目录、播放控制、曲目列表。

use super::{header, list, player, MediaCtx}; // 引入模块 super::
use wp_ui_kit::kit as ui_kit; // 引入模块 wp_ui_kit::kit as ui_kit
use wp_ui_kit::theme; // 引入模块 wp_ui_kit::theme
use eframe::egui; // 引入模块 eframe::egui

pub fn ui(ctx: &mut MediaCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    header(ctx, ui); // 调用 header
    ui.add_space(12.0); // 执行语句
    player(ctx, ui); // 调用 player
    ui.add_space(12.0); // 执行语句

    if !ctx.compact { // 条件判断
        let total = ui.available_width(); // 绑定变量 total
        let gap = 12.0; // 绑定变量 gap
        let lw = (total * 0.32).max(250.0); // 绑定变量 lw
        let rw = (total - gap - lw).max(260.0); // 绑定变量 rw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout( // 执行语句
                egui::vec2(lw, 0.0), // 字段/参数 egui
                egui::Layout::top_down(egui::Align::Min), // 字段/参数 egui
                |ui| { // 执行语句
                    ui.set_width(lw); // 执行语句
                    now_playing(ctx, ui); // 调用 now_playing
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(gap); // 执行语句
            ui.allocate_ui_with_layout( // 执行语句
                egui::vec2(rw, 0.0), // 字段/参数 egui
                egui::Layout::top_down(egui::Align::Min), // 字段/参数 egui
                |ui| { // 执行语句
                    ui.set_width(rw); // 执行语句
                    list(ctx, ui); // 调用 list
                }, // 结束代码块
            ); // 执行语句
        }); // 结束代码块
    } else { // 否则分支
        now_playing(ctx, ui); // 调用 now_playing
        ui.add_space(12.0); // 执行语句
        list(ctx, ui); // 调用 list
    } // 结束代码块
} // 结束代码块

fn now_playing(ctx: &mut MediaCtx, ui: &mut egui::Ui) { // 定义函数 now_playing
    let st = ctx.state; // 绑定变量 st
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        let (rect, _) = ui.allocate_exact_size( // 解构绑定变量
            egui::vec2(ui.available_width(), 150.0), // 字段/参数 egui
            egui::Sense::hover(), // 字段/参数 egui
        ); // 执行语句
        let mut mesh = egui::Mesh::default(); // 声明可变变量 mesh
        mesh.colored_vertex(rect.left_top(), theme::video1()); // 执行语句
        mesh.colored_vertex(rect.right_top(), theme::video1()); // 执行语句
        mesh.colored_vertex(rect.left_bottom(), theme::video2()); // 执行语句
        mesh.colored_vertex(rect.right_bottom(), theme::video2()); // 执行语句
        mesh.add_triangle(0, 1, 2); // 执行语句
        mesh.add_triangle(1, 3, 2); // 执行语句
        ui.painter().add(egui::Shape::mesh(mesh)); // 执行语句
        ui.painter().circle_stroke( // 执行语句
            rect.center(), // 执行语句
            40.0, // 执行语句
            egui::Stroke::new( // 字段/参数 egui
                1.2_f32, // 执行语句
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 40), // 字段/参数 egui
            ), // 结束代码块
        ); // 执行语句
        ui.painter().circle_stroke( // 执行语句
            rect.center(), // 执行语句
            28.0, // 执行语句
            egui::Stroke::new( // 字段/参数 egui
                1.2_f32, // 执行语句
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 28), // 字段/参数 egui
            ), // 结束代码块
        ); // 执行语句
        ui.painter().text( // 执行语句
            rect.center(), // 执行语句
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            "♪", // 执行语句
            egui::FontId::proportional(42.0), // 字段/参数 egui
            theme::accent(), // 字段/参数 theme
        ); // 执行语句
        let label = if st.title.is_empty() { // 绑定变量 label
            "等待选择曲目" // 执行语句
        } else { // 否则分支
            &st.title // 执行语句
        }; // 结束代码块
        ui.painter().text( // 执行语句
            egui::pos2(rect.center().x, rect.bottom() - 30.0), // 字段/参数 egui
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            label, // 传入或列举 label
            egui::FontId::proportional(11.0), // 字段/参数 egui
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 200), // 字段/参数 egui
        ); // 执行语句
        ui.painter().text( // 执行语句
            egui::pos2(rect.center().x, rect.bottom() - 14.0), // 字段/参数 egui
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            format!("音乐来源：{}", ctx.source), // 格式化字符串
            egui::FontId::proportional(9.0), // 字段/参数 egui
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 130), // 字段/参数 egui
        ); // 执行语句
    }); // 结束代码块
    ui.add_space(12.0); // 执行语句
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "播放提示"); // 字段/参数 ui_kit
        ui.add_space(4.0); // 执行语句
        ui.label( // 执行语句
            egui::RichText::new( // 字段/参数 egui
                "音乐在后台通过 mpv 播放，不会更改桌面壁纸；切到其他页面仍会继续。\
                 单击曲目开始播放，右键在资源管理器中定位。", // 执行语句
            ) // 结束代码块
            .size(10.5) // 调用方法 size
            .color(theme::subtext()), // 调用方法 color
        ); // 执行语句
        ui.add_space(6.0); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::badge( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                if ctx.mpv_ready { // 条件判断
                    "mpv 已就绪" // 执行语句
                } else { // 否则分支
                    "mpv 待准备" // 执行语句
                }, // 结束代码块
                if ctx.mpv_ready { // 条件判断
                    theme::mint_soft() // 字段/参数 theme
                } else { // 否则分支
                    theme::amber_soft() // 字段/参数 theme
                }, // 结束代码块
                if ctx.mpv_ready { // 条件判断
                    theme::mint() // 字段/参数 theme
                } else { // 否则分支
                    theme::amber() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
            if let Some(p) = st.path.as_deref() { // 模式匹配条件分支
                ui.label( // 执行语句
                    egui::RichText::new(wp_domain::contracts::media::short_name(p)) // 字段/参数 egui
                        .size(10.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块
