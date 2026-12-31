//! 视频页：视频库 + 投放到 mpv 独立窗口。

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
        let lw = (total - gap) * 0.72; // 绑定变量 lw
        let rw = (total - gap - lw).max(230.0); // 绑定变量 rw
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 0.0; // 赋值 ui.spacing_mut().item...
            ui.allocate_ui_with_layout( // 执行语句
                egui::vec2(lw, 0.0), // 字段/参数 egui
                egui::Layout::top_down(egui::Align::Min), // 字段/参数 egui
                |ui| { // 执行语句
                    ui.set_width(lw); // 执行语句
                    list(ctx, ui); // 调用 list
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(gap); // 执行语句
            ui.allocate_ui_with_layout( // 执行语句
                egui::vec2(rw, 0.0), // 字段/参数 egui
                egui::Layout::top_down(egui::Align::Min), // 字段/参数 egui
                |ui| { // 执行语句
                    ui.set_width(rw); // 执行语句
                    video_card(ctx, ui); // 调用 video_card
                }, // 结束代码块
            ); // 执行语句
        }); // 结束代码块
    } else { // 否则分支
        list(ctx, ui); // 调用 list
        ui.add_space(12.0); // 执行语句
        video_card(ctx, ui); // 调用 video_card
    } // 结束代码块
} // 结束代码块

fn video_card(ctx: &mut MediaCtx, ui: &mut egui::Ui) { // 定义函数 video_card
    let st = ctx.state; // 绑定变量 st
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "播放窗口"); // 字段/参数 ui_kit
        ui.add_space(6.0); // 执行语句
        let (rect, _) = ui.allocate_exact_size( // 解构绑定变量
            egui::vec2(ui.available_width(), 130.0), // 字段/参数 egui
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
        ui.painter().text( // 执行语句
            rect.center(), // 执行语句
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            "▶", // 执行语句
            egui::FontId::proportional(38.0), // 字段/参数 egui
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 180), // 字段/参数 egui
        ); // 执行语句
        if let Some(p) = st.path.as_deref() { // 模式匹配条件分支
            ui.painter().text( // 执行语句
                egui::pos2(rect.left() + 10.0, rect.bottom() - 12.0), // 字段/参数 egui
                egui::Align2::LEFT_BOTTOM, // 字段/参数 egui
                wp_domain::contracts::media::short_name(p), // 字段/参数 wp_domain
                egui::FontId::proportional(9.5), // 字段/参数 egui
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 170), // 字段/参数 egui
            ); // 执行语句
        } // 结束代码块
        ui.add_space(8.0); // 执行语句
        if ui_kit::primary_button(ui, "在独立窗口播放", false).clicked() { // 条件判断
            if let Some(id) = ctx.selected { // 模式匹配条件分支
                ctx.actions.push(super::MediaAction::Play(ctx.kind, id)); // 执行语句
            } else if let Some(t) = ctx.lib.tracks(ctx.kind).first() { // 否则若满足条件
                ctx.actions.push(super::MediaAction::Play(ctx.kind, t.id)); // 执行语句
            } // 结束代码块
        } // 结束代码块
        ui.add_space(4.0); // 执行语句
        if ui_kit::small_button(ui, "全屏播放").clicked() { // 条件判断
            ctx.actions.push(super::MediaAction::Fullscreen); // 执行语句
        } // 结束代码块
        ui.add_space(8.0); // 执行语句
        ui.label( // 执行语句
            egui::RichText::new( // 字段/参数 egui
                "视频由 mpv 弹出独立窗口播放，可拖动 / 全屏；关闭播放器窗口即可退出。\
                 动态壁纸与视频播放互不影响。", // 执行语句
            ) // 结束代码块
            .size(10.0) // 调用方法 size
            .color(theme::subtext()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块
