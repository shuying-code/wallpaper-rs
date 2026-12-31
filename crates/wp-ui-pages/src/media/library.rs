//! 音乐库页（音乐馆）：多个免费音乐渠道合并成一个列表，封面卡片 / 列表双视图。
//!
//! 页面只负责绘制与产出动作；网络请求、免费过滤与音乐库自己的 mpv 播放
//! 都在 `App` / `wp_domain::contracts::media::musiclib` 中完成。界面不区分歌曲来源，每首歌都提供
//! 「全渠道搜歌」，可以按歌名 / 歌手跨所有渠道寻找其它可播放版本。

use wp_domain::contracts::media; // 引入模块 wp_domain::contracts::media
use wp_domain::contracts::media::{MusicLibraryView, Provider, Song, ViewMode}; // 引入模块 wp_domain::contracts::media::
use wp_ui_kit::kit as ui_kit; // 引入模块 wp_ui_kit::kit as ui_kit
use wp_ui_kit::theme; // 引入模块 wp_ui_kit::theme
use eframe::egui; // 引入模块 eframe::egui
use egui::{Color32, RichText, Rounding, Stroke, TextureHandle, Vec2}; // 引入模块 egui::
use std::collections::HashMap; // 引入模块 std::collections::HashMap

/// 「音乐库」页请求 `App` 执行的动作。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub enum MusicLibraryAction { // 定义枚举 MusicLibraryAction
    SelectGroup(usize), // 调用 SelectGroup
    SelectTag(String), // 调用 SelectTag
    SetView(ViewMode), // 调用 SetView
    Refresh, // 构造或分支 Refresh
    /// 页首搜索框内容变化。
    SearchInput(String), // 调用 SearchInput
    /// 提交页首搜索。
    SubmitSearch, // 构造或分支 SubmitSearch
    /// 播放当前列表的第 N 首。
    Play(usize), // 调用 Play
    /// 对当前列表的第 N 首执行「全渠道搜歌」。
    SearchSong(usize), // 调用 SearchSong
    /// 播放全渠道搜索结果中的第 N 首。
    PlaySearch(usize), // 调用 PlaySearch
    CloseSearch, // 构造或分支 CloseSearch
    Toggle, // 构造或分支 Toggle
    Prev, // 构造或分支 Prev
    Next, // 构造或分支 Next
    Stop, // 构造或分支 Stop
    Seek(f64), // 调用 Seek
    Volume(f64), // 调用 Volume
    Mute, // 构造或分支 Mute
} // 结束代码块

pub struct LibraryCtx<'a> { // 定义结构体 LibraryCtx
    pub lib: MusicLibraryView<'a>, // 字段/参数 lib
    pub state: &'a media::State, // 字段/参数 state
    pub covers: &'a HashMap<String, Option<TextureHandle>>, // 字段/参数 covers
    pub compact: bool, // 字段/参数 compact
    pub mpv_ready: bool, // 字段/参数 mpv_ready
    pub actions: &'a mut Vec<MusicLibraryAction>, // 字段/参数 actions
    /// 页面可见卡片需要加载的封面（URL, Referer）。
    pub cover_requests: &'a mut Vec<(String, String)>, // 字段/参数 cover_requests
} // 结束代码块

/// 画「音乐库」页。
pub fn ui(ctx: &mut LibraryCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
    hero(ctx, ui); // 调用 hero
    if ctx.lib.search.open { // 条件判断
        ui.add_space(12.0); // 执行语句
        search_panel(ctx, ui); // 调用 search_panel
    } // 结束代码块
    ui.add_space(12.0); // 执行语句
    now_playing(ctx, ui); // 调用 now_playing
    ui.add_space(12.0); // 执行语句
    categories(ctx, ui); // 调用 categories
    ui.add_space(12.0); // 执行语句
    songs(ctx, ui); // 调用 songs
} // 结束代码块

fn hero(ctx: &mut LibraryCtx, ui: &mut egui::Ui) { // 定义函数 hero
    let height = if ctx.compact { 228.0 } else { 206.0 }; // 绑定变量 height
    let (rect, _) = ui.allocate_exact_size( // 解构绑定变量
        Vec2::new(ui.available_width(), height), // 执行语句
        egui::Sense::hover(), // 字段/参数 egui
    ); // 执行语句
    if ui.is_rect_visible(rect) { // 条件判断
        let mut mesh = egui::Mesh::default(); // 声明可变变量 mesh
        mesh.colored_vertex(rect.left_top(), Color32::from_rgb(24, 33, 62)); // 执行语句
        mesh.colored_vertex(rect.right_top(), Color32::from_rgb(42, 56, 112)); // 执行语句
        mesh.colored_vertex(rect.left_bottom(), Color32::from_rgb(10, 14, 26)); // 执行语句
        mesh.colored_vertex(rect.right_bottom(), Color32::from_rgb(16, 22, 40)); // 执行语句
        mesh.add_triangle(0, 1, 2); // 执行语句
        mesh.add_triangle(1, 3, 2); // 执行语句
        ui.painter().add(egui::Shape::mesh(mesh)); // 执行语句

        let disc = egui::pos2(rect.right() - 96.0, rect.center().y - 6.0); // 绑定变量 disc
        ui.painter().circle_filled( // 执行语句
            disc, // 传入或列举 disc
            106.0, // 执行语句
            Color32::from_rgba_unmultiplied(90, 118, 255, 20), // 执行语句
        ); // 执行语句
        for radius in [92.0, 74.0, 56.0, 38.0] { // 遍历循环
            ui.painter().circle_stroke( // 执行语句
                disc, // 传入或列举 disc
                radius, // 传入或列举 radius
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 22)), // 执行语句
            ); // 执行语句
        } // 结束代码块
        ui.painter().circle_filled( // 执行语句
            disc, // 传入或列举 disc
            15.0, // 执行语句
            Color32::from_rgba_unmultiplied(255, 255, 255, 58), // 执行语句
        ); // 执行语句
        ui.painter() // 执行语句
            .circle_filled(disc, 5.0, Color32::from_rgb(32, 42, 82)); // 调用方法 circle_filled
        ui.painter().circle_stroke( // 执行语句
            egui::pos2(rect.left() + 140.0, rect.bottom() + 34.0), // 字段/参数 egui
            92.0, // 执行语句
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 18)), // 执行语句
        ); // 执行语句
    } // 结束代码块

    let inner = rect.shrink2(Vec2::new(20.0, 15.0)); // 绑定变量 inner
    let mut hero = ui.new_child( // 声明可变变量 hero
        egui::UiBuilder::new() // 字段/参数 egui
            .max_rect(inner) // 调用方法 max_rect
            .layout(egui::Layout::top_down(egui::Align::Min)), // 调用方法 layout
    ); // 执行语句
    hero.set_width(inner.width()); // 执行语句
    hero.spacing_mut().item_spacing.y = 5.0; // 赋值 hero.spacing_mut().it...
    hero.horizontal_wrapped(|ui| { // 执行语句
        ui_kit::badge( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "全渠道聚合", // 执行语句
            Color32::from_rgba_unmultiplied(86, 112, 255, 220), // 执行语句
            Color32::WHITE, // 执行语句
        ); // 执行语句
        ui_kit::badge( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            "只收免费完整曲目", // 执行语句
            Color32::from_rgba_unmultiplied(255, 255, 255, 24), // 执行语句
            Color32::from_rgba_unmultiplied(255, 255, 255, 220), // 执行语句
        ); // 执行语句
        if !ctx.mpv_ready { // 条件判断
            ui_kit::badge( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                "mpv 待准备", // 执行语句
                Color32::from_rgba_unmultiplied(255, 184, 77, 38), // 执行语句
                Color32::from_rgb(255, 198, 112), // 执行语句
            ); // 执行语句
        } // 结束代码块
        ui.add_space(4.0); // 执行语句
        if ui_kit::hero_button(ui, "刷新").clicked() { // 条件判断
            ctx.actions.push(MusicLibraryAction::Refresh); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    hero.add_space(1.0); // 执行语句
    hero.label( // 执行语句
        RichText::new("音乐馆") // 执行语句
            .size(if ctx.compact { 25.0 } else { 30.0 }) // 调用方法 size
            .strong() // 调用方法 strong
            .color(Color32::WHITE), // 调用方法 color
    ); // 执行语句
    hero.label( // 执行语句
        RichText::new(if ctx.compact { // 执行语句
            "所有渠道合在一起 · 每首歌都能全渠道搜歌" // 执行语句
        } else { // 否则分支
            "所有渠道的免费音乐合在一起 · 不按来源分栏 · 每首歌都可以全渠道搜歌" // 执行语句
        }) // 结束代码块
        .size(if ctx.compact { 10.0 } else { 11.0 }) // 调用方法 size
        .color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)), // 调用方法 color
    ); // 执行语句
    hero.add_space(5.0); // 执行语句

    let search_width = (hero.available_width() - 100.0).clamp(150.0, 520.0); // 绑定变量 search_width
    hero.horizontal(|ui| { // 执行语句
        let mut keyword = ctx.lib.search.keyword.to_string(); // 声明可变变量 keyword
        let response = egui::Frame::none() // 绑定变量 response
            .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 238)) // 调用方法 fill
            .rounding(Rounding::same(9.0)) // 调用方法 rounding
            .inner_margin(egui::Margin::symmetric(10.0, 4.0)) // 调用方法 inner_margin
            .show(ui, |ui| { // 调用方法 show
                ui.visuals_mut().override_text_color = Some(Color32::from_rgb(24, 30, 42)); // 赋值 ui.visuals_mut().over...
                ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT; // 赋值 ui.visuals_mut().extr...
                ui.add_sized( // 执行语句
                    [search_width.max(120.0), 22.0], // 执行语句
                    egui::TextEdit::singleline(&mut keyword) // 字段/参数 egui
                        .frame(false) // 调用方法 frame
                        .hint_text("搜歌名 / 歌手，全渠道找歌…"), // 调用方法 hint_text
                ) // 结束代码块
            }) // 结束代码块
            .inner; // 调用方法 inner
        if keyword != ctx.lib.search.keyword { // 条件判断
            ctx.actions // 执行语句
                .push(MusicLibraryAction::SearchInput(keyword.clone())); // 追加元素
        } // 结束代码块
        if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) { // 条件判断
            ctx.actions.push(MusicLibraryAction::SubmitSearch); // 执行语句
        } // 结束代码块
        if ui_kit::hero_button(ui, "全渠道搜索").clicked() { // 条件判断
            ctx.actions.push(MusicLibraryAction::SubmitSearch); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn now_playing(ctx: &mut LibraryCtx, ui: &mut egui::Ui) { // 定义函数 now_playing
    let song = ctx.lib.current; // 绑定变量 song
    let st = ctx.state; // 绑定变量 st
    let has = song.is_some() || st.has_media(); // 绑定变量 has
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let cover_size = if ctx.compact { 86.0 } else { 112.0 }; // 绑定变量 cover_size
            cover_widget(ctx, ui, song, cover_size); // 调用 cover_widget
            ui.add_space(14.0); // 执行语句
            ui.vertical(|ui| { // 执行语句
                ui.set_width((ui.available_width() - 4.0).max(80.0)); // 执行语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    let (badge, fill, color) = if !has { // 解构绑定变量
                        ("待播放", theme::extreme(), theme::faint()) // 执行语句
                    } else if st.paused { // 否则若满足条件
                        ("已暂停", theme::amber_soft(), theme::amber()) // 执行语句
                    } else { // 否则分支
                        ("正在播放", theme::mint_soft(), theme::mint()) // 执行语句
                    }; // 结束代码块
                    ui_kit::badge(ui, badge, fill, color); // 字段/参数 ui_kit
                    if has { // 条件判断
                        ui_kit::badge(ui, "免费", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
                    } // 结束代码块
                    if !ctx.mpv_ready { // 条件判断
                        ui_kit::badge(ui, "播放器准备中", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                    } // 结束代码块
                }); // 结束代码块
                let title = song // 绑定变量 title
                    .as_ref() // 调用方法 as_ref
                    .map(|song| song.title.clone()) // 映射转换值
                    .filter(|title| !title.is_empty()) // 按条件过滤
                    .unwrap_or_else(|| "从下方选一首歌开始".to_string()); // 调用方法 unwrap_or_else
                ui.label( // 执行语句
                    RichText::new(title) // 执行语句
                        .size(if ctx.compact { 16.0 } else { 19.0 }) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                let artist = song // 绑定变量 artist
                    .as_ref() // 调用方法 as_ref
                    .map(|song| { // 映射转换值
                        if song.artist.is_empty() { // 条件判断
                            "未知歌手".to_string() // 执行语句
                        } else { // 否则分支
                            song.artist.clone() // 执行语句
                        } // 结束代码块
                    }) // 结束代码块
                    .unwrap_or_else(|| { // 调用方法 unwrap_or_else
                        "音乐馆使用独立播放器，与本地音乐播放器互不影响".to_string() // 执行语句
                    }); // 结束代码块
                ui.label(RichText::new(artist).size(11.0).color(theme::subtext())); // 执行语句
                let extra = song // 绑定变量 extra
                    .as_ref() // 调用方法 as_ref
                    .map(|song| { // 映射转换值
                        if song.album.is_empty() { // 条件判断
                            "音乐来源：音乐馆 · 在线免费".to_string() // 执行语句
                        } else { // 否则分支
                            format!("{} · 音乐来源：音乐馆 · 在线免费", song.album) // 格式化字符串
                        } // 结束代码块
                    }) // 结束代码块
                    .unwrap_or_else(|| "音乐来源：音乐馆 · 在线免费".to_string()); // 调用方法 unwrap_or_else
                ui.label(RichText::new(extra).size(9.8).color(theme::faint())); // 执行语句
            }); // 结束代码块
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| { // 执行语句
                if !ctx.compact && ui_kit::small_button(ui, "停止").clicked() { // 条件判断
                    ctx.actions.push(MusicLibraryAction::Stop); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块

        ui.add_space(10.0); // 执行语句
        progress_bar(ui, st, ctx.actions); // 调用 progress_bar
        ui.add_space(6.0); // 执行语句
        controls(ctx, ui, has); // 调用 controls
        if let Some(error) = ctx.lib.play_error.as_deref() { // 模式匹配条件分支
            ui.add_space(5.0); // 执行语句
            ui.label(RichText::new(error).size(10.0).color(theme::danger())); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn progress_bar(ui: &mut egui::Ui, st: &media::State, actions: &mut Vec<MusicLibraryAction>) { // 定义函数 progress_bar
    let progress = st.progress(); // 绑定变量 progress
    let bar_w = (ui.available_width() - 2.0).max(40.0); // 绑定变量 bar_w
    let (rect, resp) = // 解构绑定变量
        ui.allocate_exact_size(Vec2::new(bar_w, 18.0), egui::Sense::click_and_drag()); // 执行语句
    if (resp.dragged() || resp.clicked()) && st.duration > 0.0 { // 条件判断
        if let Some(pos) = resp.interact_pointer_pos() { // 模式匹配条件分支
            let fraction = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0); // 绑定变量 fraction
            actions.push(MusicLibraryAction::Seek(fraction as f64 * st.duration)); // 执行语句
        } // 结束代码块
    } // 结束代码块
    ui.painter() // 执行语句
        .rect_filled(rect, Rounding::same(3.0), theme::extreme()); // 调用方法 rect_filled
    let filled = // 绑定变量 filled
        egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * progress, rect.height())); // 字段/参数 egui
    ui.painter() // 执行语句
        .rect_filled(filled, Rounding::same(3.0), theme::accent()); // 调用方法 rect_filled
    let knob = egui::pos2(rect.left() + rect.width() * progress, rect.center().y); // 绑定变量 knob
    ui.painter().circle_filled(knob, 6.0, theme::card()); // 执行语句
    ui.painter() // 执行语句
        .circle_stroke(knob, 6.0, Stroke::new(2.0_f32, theme::accent())); // 调用方法 circle_stroke
    ui.horizontal(|ui| { // 执行语句
        ui.label( // 执行语句
            RichText::new(format!( // 执行语句
                "{} / {}", // 执行语句
                media::format_time(st.time), // 字段/参数 media
                media::format_time(st.duration) // 字段/参数 media
            )) // 执行语句
            .size(10.0) // 调用方法 size
            .color(theme::subtext()), // 调用方法 color
        ); // 执行语句
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new(format!("{:.0}%", st.volume)) // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            let mut volume = st.volume as f32; // 声明可变变量 volume
            if ui // 条件判断
                .add( // 调用方法 add
                    egui::Slider::new(&mut volume, 0.0..=130.0) // 字段/参数 egui
                        .show_value(false) // 调用方法 show_value
                        .trailing_fill(true), // 调用方法 trailing_fill
                ) // 结束代码块
                .changed() // 调用方法 changed
            { // 开始代码块
                actions.push(MusicLibraryAction::Volume(volume as f64)); // 执行语句
            } // 结束代码块
            if ui_kit::small_button(ui, if st.muted { "静音中" } else { "静音" }).clicked() { // 条件判断
                actions.push(MusicLibraryAction::Mute); // 执行语句
            } // 结束代码块
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn controls(ctx: &mut LibraryCtx, ui: &mut egui::Ui, has: bool) { // 定义函数 controls
    let paused = ctx.state.paused; // 绑定变量 paused
    ui.horizontal_wrapped(|ui| { // 执行语句
        if ui_kit::small_button(ui, "⏮ 上一首").clicked() { // 条件判断
            ctx.actions.push(MusicLibraryAction::Prev); // 执行语句
        } // 结束代码块
        if ui_kit::primary_button( // 条件判断
            ui, // 传入或列举 ui
            if !has || paused { // 条件判断
                "▶ 播放" // 执行语句
            } else { // 否则分支
                "⏸ 暂停" // 执行语句
            }, // 结束代码块
            false, // 布尔常量值
        ) // 结束代码块
        .clicked() // 调用方法 clicked
        { // 开始代码块
            ctx.actions.push(MusicLibraryAction::Toggle); // 执行语句
        } // 结束代码块
        if ui_kit::small_button(ui, "⏭ 下一首").clicked() { // 条件判断
            ctx.actions.push(MusicLibraryAction::Next); // 执行语句
        } // 结束代码块
        if ctx.compact && ui_kit::small_button(ui, "停止").clicked() { // 条件判断
            ctx.actions.push(MusicLibraryAction::Stop); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    ui.add_space(4.0); // 执行语句
    ui.add( // 执行语句
        egui::Label::new( // 字段/参数 egui
            RichText::new("音乐馆独立播放器 · 不会出现在「音乐播放器」页") // 执行语句
                .size(9.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ) // 结束代码块
        .wrap(), // 调用方法 wrap
    ); // 执行语句
} // 结束代码块

fn search_panel(ctx: &mut LibraryCtx, ui: &mut egui::Ui) { // 定义函数 search_panel
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            ui_kit::card_title(ui, "全渠道搜歌"); // 字段/参数 ui_kit
            if ctx.lib.search.loading { // 条件判断
                ui_kit::badge(ui, "搜索中…", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
            } else { // 否则分支
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("{} 个版本", ctx.lib.search.results.len()), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            } // 结束代码块
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                if ui_kit::small_button(ui, "收起").clicked() { // 条件判断
                    ctx.actions.push(MusicLibraryAction::CloseSearch); // 执行语句
                } // 结束代码块
                if !ctx.lib.search.keyword.trim().is_empty() // 条件判断
                    && ui_kit::small_button(ui, "重新搜索").clicked() // 执行语句
                { // 开始代码块
                    ctx.actions.push(MusicLibraryAction::SubmitSearch); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        let context = if ctx.lib.search.origin_title.is_empty() { // 绑定变量 context
            format!("在所有渠道中搜索「{}」", ctx.lib.search.keyword) // 格式化字符串
        } else { // 否则分支
            format!( // 格式化字符串
                "为《{}》在所有渠道中查找可播放版本 · {}", // 执行语句
                ctx.lib.search.origin_title, ctx.lib.search.keyword // 执行语句
            ) // 结束代码块
        }; // 结束代码块
        ui.label(RichText::new(context).size(10.0).color(theme::faint())); // 执行语句
        ui.add_space(6.0); // 执行语句

        if ctx.lib.search.loading { // 条件判断
            ui.label( // 执行语句
                RichText::new("正在同时搜索所有可用渠道并筛选免费曲目…") // 执行语句
                    .size(10.5) // 调用方法 size
                    .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块
        if let Some(error) = ctx.lib.search.error.as_deref() { // 模式匹配条件分支
            ui_kit::notice_card(ui, theme::danger(), "搜歌失败", error, None); // 字段/参数 ui_kit
            return; // 返回结果
        } // 结束代码块
        if ctx.lib.search.results.is_empty() { // 条件判断
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::accent(), // 字段/参数 theme
                "没有找到可播放版本", // 执行语句
                "换一个歌名 / 歌手关键词再试，或直接播放列表中的其它歌曲。", // 执行语句
                None, // 空选项值
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块
        for index in 0..ctx.lib.search.results.len().min(30) { // 遍历循环
            let song = ctx.lib.search.results[index].clone(); // 绑定变量 song
            search_result_row( // 调用 search_result_row
                ui, // 传入或列举 ui
                &song, // 执行语句
                ctx.covers, // 执行语句
                ctx.cover_requests, // 执行语句
                ctx.actions, // 执行语句
                ctx.compact, // 执行语句
                index, // 传入或列举 index
            ); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn categories(ctx: &mut LibraryCtx, ui: &mut egui::Ui) { // 定义函数 categories
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            ui_kit::card_title(ui, "分类浏览"); // 字段/参数 ui_kit
            ui_kit::badge(ui, "只显示免费", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
            if ctx.lib.loading_categories || ctx.lib.loading_songs { // 条件判断
                ui_kit::badge(ui, "加载中…", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
            } else if ctx.lib.refining { // 否则若满足条件
                ui_kit::badge(ui, "聚合中…", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
            } else { // 否则分支
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    &format!("{} 首", ctx.lib.songs.len()), // 执行语句
                    theme::extreme(), // 字段/参数 theme
                    theme::subtext(), // 字段/参数 theme
                ); // 执行语句
            } // 结束代码块
            ui.add_space(4.0); // 执行语句
            let selected = match ctx.lib.view { // 绑定变量 selected
                ViewMode::Cards => 0, // 匹配分支处理
                ViewMode::List => 1, // 匹配分支处理
            }; // 结束代码块
            if let Some(index) = ui_kit::segmented(ui, &["卡片", "列表"], selected) { // 模式匹配条件分支
                ctx.actions.push(MusicLibraryAction::SetView(if index == 0 { // 执行语句
                    ViewMode::Cards // 执行语句
                } else { // 否则分支
                    ViewMode::List // 执行语句
                })); // 执行语句
            } // 结束代码块
        }); // 结束代码块

        ui.add_space(8.0); // 执行语句
        if ctx.lib.groups.len() > 1 { // 条件判断
            ui.horizontal_wrapped(|ui| { // 执行语句
                for (index, group) in ctx.lib.groups.iter().enumerate() { // 遍历循环
                    let active = index == ctx.lib.group; // 绑定变量 active
                    if chip(ui, &group.name, active).clicked() { // 条件判断
                        ctx.actions.push(MusicLibraryAction::SelectGroup(index)); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(5.0); // 执行语句
        } // 结束代码块
        if let Some(group) = ctx.lib.groups.get(ctx.lib.group) { // 模式匹配条件分支
            ui.horizontal_wrapped(|ui| { // 执行语句
                for tag in &group.tags { // 遍历循环
                    let active = tag.id == ctx.lib.tag; // 绑定变量 active
                    if chip(ui, &tag.name, active).clicked() { // 条件判断
                        ctx.actions // 执行语句
                            .push(MusicLibraryAction::SelectTag(tag.id.clone())); // 追加元素
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        } // 结束代码块
        if ctx.lib.loading_categories && ctx.lib.groups.len() <= 1 { // 条件判断
            ui.add_space(5.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("正在加载更多分类…") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
        } else if let Some(error) = ctx.lib.error.as_deref() { // 否则若满足条件
            if ctx.lib.songs.is_empty() { // 条件判断
                ui.add_space(5.0); // 执行语句
                ui.label(RichText::new(error).size(10.0).color(theme::danger())); // 执行语句
            } // 结束代码块
        } // 结束代码块
        ui.add_space(5.0); // 执行语句
        ui.label( // 执行语句
            RichText::new(format!( // 执行语句
                "{} · {}", // 执行语句
                ctx.lib.active_tag_name(), // 执行语句
                if ctx.lib.info.is_empty() { // 条件判断
                    "正在聚合所有免费音乐渠道" // 执行语句
                } else { // 否则分支
                    ctx.lib.info // 执行语句
                } // 结束代码块
            )) // 执行语句
            .size(10.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

fn songs(ctx: &mut LibraryCtx, ui: &mut egui::Ui) { // 定义函数 songs
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            ui_kit::card_title(ui, &format!("{} · 全部免费歌曲", ctx.lib.active_tag_name())); // 字段/参数 ui_kit
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                if ctx.lib.loading_songs { // 条件判断
                    ui_kit::badge(ui, "正在加载…", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else if ctx.lib.refining { // 否则若满足条件
                    ui_kit::badge(ui, "补充详情中…", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else { // 否则分支
                    ui.label( // 执行语句
                        RichText::new(format!("{} 首", ctx.lib.songs.len())) // 执行语句
                            .size(10.0) // 调用方法 size
                            .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(5.0); // 执行语句

        if ctx.lib.loading_songs && ctx.lib.songs.is_empty() { // 条件判断
            ui.add_space(8.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("正在聚合所有渠道，并筛选可免费完整收听的曲目…") // 执行语句
                    .size(10.5) // 调用方法 size
                    .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块
        if let Some(error) = ctx.lib.error.as_deref() { // 模式匹配条件分支
            if ctx.lib.songs.is_empty() { // 条件判断
                if ui_kit::notice_card(ui, theme::danger(), "歌曲加载失败", error, Some("重试")) // 条件判断
                { // 开始代码块
                    ctx.actions.push(MusicLibraryAction::Refresh); // 执行语句
                } // 结束代码块
                return; // 返回结果
            } // 结束代码块
        } // 结束代码块
        if ctx.lib.songs.is_empty() { // 条件判断
            ui_kit::notice_card( // 字段/参数 ui_kit
                ui, // 传入或列举 ui
                theme::accent(), // 字段/参数 theme
                "这个分类暂时没有免费歌曲", // 执行语句
                "换一个分类或点刷新试试；程序不会展示 VIP / 付费 / 试听曲目。", // 执行语句
                None, // 空选项值
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块

        match ctx.lib.view { // 模式匹配分支
            ViewMode::Cards => song_grid(ctx, ui), // 匹配分支处理
            ViewMode::List => song_rows(ctx, ui), // 匹配分支处理
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn song_grid(ctx: &mut LibraryCtx, ui: &mut egui::Ui) { // 定义函数 song_grid
    let gap = if ctx.compact { 9.0 } else { 12.0 }; // 绑定变量 gap
    let min_width = if ctx.compact { 142.0 } else { 162.0 }; // 绑定变量 min_width
    let available = ui.available_width(); // 绑定变量 available
    let columns = (((available + gap) / (min_width + gap)).floor() as usize).clamp(2, 7); // 绑定变量 columns
    let cell_width = ((available - gap * (columns.saturating_sub(1)) as f32) / columns as f32) // 绑定变量 cell_width
        .floor() // 调用方法 floor
        .max(120.0); // 调用方法 max
    let total = ctx.lib.songs.len().min(300); // 绑定变量 total
    let mut index = 0usize; // 声明可变变量 index
    while index < total { // 条件循环
        ui.horizontal(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = gap; // 赋值 ui.spacing_mut().item...
            for _ in 0..columns { // 遍历循环
                if index >= total { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
                let song = ctx.lib.songs[index].clone(); // 绑定变量 song
                let playing = ctx // 绑定变量 playing
                    .lib // 调用方法 lib
                    .current // 调用方法 current
                    .as_ref() // 调用方法 as_ref
                    .is_some_and(|current| current.same_as(&song)); // 调用方法 is_some_and
                song_card( // 调用 song_card
                    ui, // 传入或列举 ui
                    &song, // 执行语句
                    ctx.covers, // 执行语句
                    ctx.cover_requests, // 执行语句
                    ctx.actions, // 执行语句
                    cell_width, // 传入或列举 cell_width
                    playing, // 传入或列举 playing
                    index, // 传入或列举 index
                ); // 执行语句
                index += 1; // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(gap); // 执行语句
    } // 结束代码块
    if ctx.lib.songs.len() > total { // 条件判断
        ui.label( // 执行语句
            RichText::new(format!("列表较长，仅显示前 {} 首免费歌曲。", total)) // 执行语句
                .size(10.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

fn song_rows(ctx: &mut LibraryCtx, ui: &mut egui::Ui) { // 定义函数 song_rows
    let total = ctx.lib.songs.len().min(300); // 绑定变量 total
    for index in 0..total { // 遍历循环
        let song = ctx.lib.songs[index].clone(); // 绑定变量 song
        let playing = ctx // 绑定变量 playing
            .lib // 调用方法 lib
            .current // 调用方法 current
            .as_ref() // 调用方法 as_ref
            .is_some_and(|current| current.same_as(&song)); // 调用方法 is_some_and
        song_row( // 调用 song_row
            ui, // 传入或列举 ui
            &song, // 执行语句
            index, // 传入或列举 index
            ctx.covers, // 执行语句
            ctx.cover_requests, // 执行语句
            ctx.actions, // 执行语句
            ctx.compact, // 执行语句
            playing, // 传入或列举 playing
        ); // 执行语句
    } // 结束代码块
    if ctx.lib.songs.len() > total { // 条件判断
        ui.label( // 执行语句
            RichText::new(format!("列表较长，仅显示前 {} 首免费歌曲。", total)) // 执行语句
                .size(10.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

fn song_card( // 定义函数 song_card
    ui: &mut egui::Ui, // 字段/参数 ui
    song: &Song, // 字段/参数 song
    covers: &HashMap<String, Option<TextureHandle>>, // 字段/参数 covers
    cover_requests: &mut Vec<(String, String)>, // 字段/参数 cover_requests
    actions: &mut Vec<MusicLibraryAction>, // 字段/参数 actions
    width: f32, // 字段/参数 width
    playing: bool, // 字段/参数 playing
    index: usize, // 字段/参数 index
) { // 执行语句
    let height = width + 86.0; // 绑定变量 height
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click()); // 解构绑定变量
    let pointer = ui.ctx().pointer_hover_pos(); // 绑定变量 pointer
    let hovered = response.hovered(); // 绑定变量 hovered
    ui.painter() // 执行语句
        .rect_filled(rect, Rounding::same(12.0), theme::card()); // 调用方法 rect_filled
    ui.painter().rect_stroke( // 执行语句
        rect, // 传入或列举 rect
        Rounding::same(12.0), // 执行语句
        Stroke::new( // 执行语句
            if playing || hovered { 1.6_f32 } else { 1.0_f32 }, // 条件判断
            if playing || hovered { // 条件判断
                theme::accent() // 字段/参数 theme
            } else { // 否则分支
                theme::border() // 字段/参数 theme
            }, // 结束代码块
        ), // 结束代码块
    ); // 执行语句

    let pad = 8.0; // 绑定变量 pad
    let inner = rect.shrink(pad); // 绑定变量 inner
    let cover_rect = egui::Rect::from_min_size(inner.min, Vec2::new(inner.width(), inner.width())); // 绑定变量 cover_rect
    if ui.is_rect_visible(cover_rect) { // 条件判断
        request_cover(song, covers, cover_requests); // 调用 request_cover
    } // 结束代码块
    paint_cover(ui, cover_rect, song, covers); // 调用 paint_cover
    if playing { // 条件判断
        let badge = egui::Rect::from_min_size( // 绑定变量 badge
            cover_rect.left_top() + Vec2::new(7.0, 7.0), // 执行语句
            Vec2::new(48.0, 20.0), // 执行语句
        ); // 执行语句
        ui.painter() // 执行语句
            .rect_filled(badge, Rounding::same(8.0), theme::accent()); // 调用方法 rect_filled
        ui.painter().text( // 执行语句
            badge.center(), // 执行语句
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            "播放中", // 执行语句
            egui::FontId::proportional(9.5), // 字段/参数 egui
            Color32::WHITE, // 执行语句
        ); // 执行语句
    } // 结束代码块
    if hovered || playing { // 条件判断
        let center = cover_rect.right_bottom() - Vec2::new(18.0, 18.0); // 绑定变量 center
        ui.painter().circle_filled(center, 15.0, theme::accent()); // 执行语句
        ui.painter().text( // 执行语句
            center + Vec2::new(1.0, 0.0), // 执行语句
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            "▶", // 执行语句
            egui::FontId::proportional(13.0), // 字段/参数 egui
            Color32::WHITE, // 执行语句
        ); // 执行语句
    } // 结束代码块
    let title = truncate_text(&song.title, if width < 150.0 { 13 } else { 16 }); // 绑定变量 title
    ui.painter().text( // 执行语句
        egui::pos2(inner.left(), cover_rect.bottom() + 14.0), // 字段/参数 egui
        egui::Align2::LEFT_CENTER, // 字段/参数 egui
        title, // 传入或列举 title
        egui::FontId::proportional(11.8), // 字段/参数 egui
        theme::text(), // 字段/参数 theme
    ); // 执行语句
    let subtitle = truncate_text( // 绑定变量 subtitle
        if song.artist.is_empty() { // 条件判断
            "未知歌手" // 执行语句
        } else { // 否则分支
            &song.artist // 执行语句
        }, // 结束代码块
        if width < 150.0 { 13 } else { 17 }, // 条件判断
    ); // 执行语句
    ui.painter().text( // 执行语句
        egui::pos2(inner.left(), cover_rect.bottom() + 31.0), // 字段/参数 egui
        egui::Align2::LEFT_CENTER, // 字段/参数 egui
        subtitle, // 传入或列举 subtitle
        egui::FontId::proportional(9.6), // 字段/参数 egui
        theme::faint(), // 字段/参数 theme
    ); // 执行语句
    ui.painter().text( // 执行语句
        egui::pos2(inner.right(), cover_rect.bottom() + 31.0), // 字段/参数 egui
        egui::Align2::RIGHT_CENTER, // 字段/参数 egui
        song.duration_text(), // 执行语句
        egui::FontId::proportional(9.2), // 字段/参数 egui
        theme::faint(), // 字段/参数 theme
    ); // 执行语句

    let search_rect = egui::Rect::from_min_size( // 绑定变量 search_rect
        egui::pos2(inner.left(), cover_rect.bottom() + 48.0), // 字段/参数 egui
        Vec2::new(78.0, 21.0), // 执行语句
    ); // 执行语句
    let search_hovered = hovered // 绑定变量 search_hovered
        && pointer // 执行语句
            .map(|pos| search_rect.contains(pos)) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
    paint_search_pill(ui, search_rect, search_hovered); // 调用 paint_search_pill
    if hovered { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    if response.clicked() { // 条件判断
        let on_search = response // 绑定变量 on_search
            .interact_pointer_pos() // 调用方法 interact_pointer_pos
            .map(|pos| search_rect.contains(pos)) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        if on_search { // 条件判断
            actions.push(MusicLibraryAction::SearchSong(index)); // 执行语句
        } else { // 否则分支
            actions.push(MusicLibraryAction::Play(index)); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn song_row( // 定义函数 song_row
    ui: &mut egui::Ui, // 字段/参数 ui
    song: &Song, // 字段/参数 song
    index: usize, // 字段/参数 index
    covers: &HashMap<String, Option<TextureHandle>>, // 字段/参数 covers
    cover_requests: &mut Vec<(String, String)>, // 字段/参数 cover_requests
    actions: &mut Vec<MusicLibraryAction>, // 字段/参数 actions
    compact: bool, // 字段/参数 compact
    playing: bool, // 字段/参数 playing
) { // 执行语句
    let height = if compact { 62.0 } else { 56.0 }; // 绑定变量 height
    let (rect, response) = ui.allocate_exact_size( // 解构绑定变量
        Vec2::new(ui.available_width(), height), // 执行语句
        egui::Sense::click(), // 字段/参数 egui
    ); // 执行语句
    if playing { // 条件判断
        ui.painter() // 执行语句
            .rect_filled(rect, Rounding::same(9.0), theme::accent_soft()); // 调用方法 rect_filled
    } else if response.hovered() { // 否则若满足条件
        ui.painter() // 执行语句
            .rect_filled(rect, Rounding::same(9.0), theme::extreme()); // 调用方法 rect_filled
    } // 结束代码块
    ui.painter().text( // 执行语句
        egui::pos2(rect.left() + 16.0, rect.center().y), // 字段/参数 egui
        egui::Align2::CENTER_CENTER, // 字段/参数 egui
        if playing { // 条件判断
            "▶".to_string() // 执行语句
        } else { // 否则分支
            (index + 1).to_string() // 执行语句
        }, // 结束代码块
        egui::FontId::proportional(10.0), // 字段/参数 egui
        if playing { // 条件判断
            theme::accent() // 字段/参数 theme
        } else { // 否则分支
            theme::faint() // 字段/参数 theme
        }, // 结束代码块
    ); // 执行语句
    let cover_size = if compact { 42.0 } else { 38.0 }; // 绑定变量 cover_size
    let cover_rect = egui::Rect::from_min_size( // 绑定变量 cover_rect
        egui::pos2(rect.left() + 32.0, rect.center().y - cover_size / 2.0), // 字段/参数 egui
        Vec2::splat(cover_size), // 执行语句
    ); // 执行语句
    if ui.is_rect_visible(cover_rect) { // 条件判断
        request_cover(song, covers, cover_requests); // 调用 request_cover
    } // 结束代码块
    paint_cover(ui, cover_rect, song, covers); // 调用 paint_cover

    let search_rect = egui::Rect::from_min_size( // 绑定变量 search_rect
        egui::pos2(rect.right() - 126.0, rect.center().y - 10.0), // 字段/参数 egui
        Vec2::new(78.0, 20.0), // 执行语句
    ); // 执行语句
    let search_hovered = response.hovered() // 绑定变量 search_hovered
        && ui // 执行语句
            .ctx() // 调用方法 ctx
            .pointer_hover_pos() // 调用方法 pointer_hover_pos
            .map(|pos| search_rect.contains(pos)) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
    paint_search_pill(ui, search_rect, search_hovered); // 调用 paint_search_pill

    let text_left = cover_rect.right() + 10.0; // 绑定变量 text_left
    let max_chars = (((search_rect.left() - 10.0 - text_left) / 7.0) as usize).clamp(8, 34); // 绑定变量 max_chars
    ui.painter().text( // 执行语句
        egui::pos2(text_left, rect.center().y - 8.0), // 字段/参数 egui
        egui::Align2::LEFT_CENTER, // 字段/参数 egui
        truncate_text(&song.title, max_chars), // 调用 truncate_text
        egui::FontId::proportional(12.0), // 字段/参数 egui
        theme::text(), // 字段/参数 theme
    ); // 执行语句
    let subtitle = if song.album.is_empty() { // 绑定变量 subtitle
        song.artist.clone() // 执行语句
    } else { // 否则分支
        format!("{} · {}", song.artist, song.album) // 格式化字符串
    }; // 结束代码块
    ui.painter().text( // 执行语句
        egui::pos2(text_left, rect.center().y + 9.0), // 字段/参数 egui
        egui::Align2::LEFT_CENTER, // 字段/参数 egui
        truncate_text(&subtitle, max_chars + 4), // 调用 truncate_text
        egui::FontId::proportional(9.6), // 字段/参数 egui
        theme::faint(), // 字段/参数 theme
    ); // 执行语句
    ui.painter().text( // 执行语句
        egui::pos2(rect.right() - 16.0, rect.center().y), // 字段/参数 egui
        egui::Align2::RIGHT_CENTER, // 字段/参数 egui
        song.duration_text(), // 执行语句
        egui::FontId::proportional(10.0), // 字段/参数 egui
        theme::faint(), // 字段/参数 theme
    ); // 执行语句
    if response.hovered() { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    if response.clicked() { // 条件判断
        let on_search = response // 绑定变量 on_search
            .interact_pointer_pos() // 调用方法 interact_pointer_pos
            .map(|pos| search_rect.contains(pos)) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        if on_search { // 条件判断
            actions.push(MusicLibraryAction::SearchSong(index)); // 执行语句
        } else { // 否则分支
            actions.push(MusicLibraryAction::Play(index)); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn search_result_row( // 定义函数 search_result_row
    ui: &mut egui::Ui, // 字段/参数 ui
    song: &Song, // 字段/参数 song
    covers: &HashMap<String, Option<TextureHandle>>, // 字段/参数 covers
    cover_requests: &mut Vec<(String, String)>, // 字段/参数 cover_requests
    actions: &mut Vec<MusicLibraryAction>, // 字段/参数 actions
    compact: bool, // 字段/参数 compact
    index: usize, // 字段/参数 index
) { // 执行语句
    let height = if compact { 62.0 } else { 56.0 }; // 绑定变量 height
    let (rect, response) = ui.allocate_exact_size( // 解构绑定变量
        Vec2::new(ui.available_width(), height), // 执行语句
        egui::Sense::click(), // 字段/参数 egui
    ); // 执行语句
    if response.hovered() { // 条件判断
        ui.painter() // 执行语句
            .rect_filled(rect, Rounding::same(9.0), theme::extreme()); // 调用方法 rect_filled
    } // 结束代码块
    let cover_size = if compact { 42.0 } else { 38.0 }; // 绑定变量 cover_size
    let cover_rect = egui::Rect::from_min_size( // 绑定变量 cover_rect
        egui::pos2(rect.left() + 10.0, rect.center().y - cover_size / 2.0), // 字段/参数 egui
        Vec2::splat(cover_size), // 执行语句
    ); // 执行语句
    if ui.is_rect_visible(cover_rect) { // 条件判断
        request_cover(song, covers, cover_requests); // 调用 request_cover
    } // 结束代码块
    paint_cover(ui, cover_rect, song, covers); // 调用 paint_cover
    let text_left = cover_rect.right() + 10.0; // 绑定变量 text_left
    let max_chars = (((rect.right() - 190.0 - text_left) / 7.0) as usize).clamp(8, 40); // 绑定变量 max_chars
    ui.painter().text( // 执行语句
        egui::pos2(text_left, rect.center().y - 8.0), // 字段/参数 egui
        egui::Align2::LEFT_CENTER, // 字段/参数 egui
        truncate_text(&song.title, max_chars), // 调用 truncate_text
        egui::FontId::proportional(12.0), // 字段/参数 egui
        theme::text(), // 字段/参数 theme
    ); // 执行语句
    let subtitle = if song.album.is_empty() { // 绑定变量 subtitle
        song.artist.clone() // 执行语句
    } else { // 否则分支
        format!("{} · {}", song.artist, song.album) // 格式化字符串
    }; // 结束代码块
    ui.painter().text( // 执行语句
        egui::pos2(text_left, rect.center().y + 9.0), // 字段/参数 egui
        egui::Align2::LEFT_CENTER, // 字段/参数 egui
        truncate_text(&subtitle, max_chars + 6), // 调用 truncate_text
        egui::FontId::proportional(9.6), // 字段/参数 egui
        theme::faint(), // 字段/参数 theme
    ); // 执行语句
    ui.painter().text( // 执行语句
        egui::pos2(rect.right() - 72.0, rect.center().y), // 字段/参数 egui
        egui::Align2::RIGHT_CENTER, // 字段/参数 egui
        song.duration_text(), // 执行语句
        egui::FontId::proportional(9.6), // 字段/参数 egui
        theme::faint(), // 字段/参数 theme
    ); // 执行语句
    let play_rect = egui::Rect::from_min_size( // 绑定变量 play_rect
        egui::pos2(rect.right() - 62.0, rect.center().y - 11.0), // 字段/参数 egui
        Vec2::new(52.0, 22.0), // 执行语句
    ); // 执行语句
    let hovered_play = response.hovered() // 绑定变量 hovered_play
        && ui // 执行语句
            .ctx() // 调用方法 ctx
            .pointer_hover_pos() // 调用方法 pointer_hover_pos
            .map(|pos| play_rect.contains(pos)) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
    ui.painter().rect_filled( // 执行语句
        play_rect, // 传入或列举 play_rect
        Rounding::same(11.0), // 执行语句
        if hovered_play { // 条件判断
            theme::accent() // 字段/参数 theme
        } else { // 否则分支
            theme::accent_soft() // 字段/参数 theme
        }, // 结束代码块
    ); // 执行语句
    ui.painter().text( // 执行语句
        play_rect.center(), // 执行语句
        egui::Align2::CENTER_CENTER, // 字段/参数 egui
        "▶ 播放", // 执行语句
        egui::FontId::proportional(9.6), // 字段/参数 egui
        if hovered_play { // 条件判断
            Color32::WHITE // 执行语句
        } else { // 否则分支
            theme::accent() // 字段/参数 theme
        }, // 结束代码块
    ); // 执行语句
    if response.hovered() { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    if response.clicked() { // 条件判断
        actions.push(MusicLibraryAction::PlaySearch(index)); // 执行语句
    } // 结束代码块
} // 结束代码块

fn paint_search_pill(ui: &egui::Ui, rect: egui::Rect, hovered: bool) { // 定义函数 paint_search_pill
    ui.painter().rect_filled( // 执行语句
        rect, // 传入或列举 rect
        Rounding::same(10.0), // 执行语句
        if hovered { // 条件判断
            theme::accent() // 字段/参数 theme
        } else { // 否则分支
            theme::accent_soft() // 字段/参数 theme
        }, // 结束代码块
    ); // 执行语句
    ui.painter().text( // 执行语句
        rect.center(), // 执行语句
        egui::Align2::CENTER_CENTER, // 字段/参数 egui
        "全渠道搜歌", // 执行语句
        egui::FontId::proportional(9.2), // 字段/参数 egui
        if hovered { // 条件判断
            Color32::WHITE // 执行语句
        } else { // 否则分支
            theme::accent() // 字段/参数 theme
        }, // 结束代码块
    ); // 执行语句
} // 结束代码块

fn cover_widget(ctx: &mut LibraryCtx, ui: &mut egui::Ui, song: Option<&Song>, size: f32) { // 定义函数 cover_widget
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover()); // 解构绑定变量
    if let Some(song) = song { // 模式匹配条件分支
        request_cover(song, ctx.covers, ctx.cover_requests); // 调用 request_cover
    } // 结束代码块
    paint_cover(ui, rect, song.unwrap_or(&PLACEHOLDER_SONG), ctx.covers); // 调用 paint_cover
} // 结束代码块

fn paint_cover( // 定义函数 paint_cover
    ui: &mut egui::Ui, // 字段/参数 ui
    rect: egui::Rect, // 字段/参数 rect
    song: &Song, // 字段/参数 song
    covers: &HashMap<String, Option<TextureHandle>>, // 字段/参数 covers
) { // 执行语句
    let rounding = Rounding::same(10.0); // 绑定变量 rounding
    let base = theme::accent_deep(); // 绑定变量 base
    ui.painter().rect_filled( // 执行语句
        rect, // 传入或列举 rect
        rounding, // 传入或列举 rounding
        Color32::from_rgba_unmultiplied(base.r().max(20), base.g().max(20), base.b().max(20), 230), // 执行语句
    ); // 执行语句
    ui.painter().circle_filled( // 执行语句
        rect.center() + Vec2::new(rect.width() * 0.28, -rect.height() * 0.28), // 执行语句
        rect.width() * 0.42, // 执行语句
        Color32::from_rgba_unmultiplied(255, 255, 255, 22), // 执行语句
    ); // 执行语句
    let texture = if song.cover.is_empty() { // 绑定变量 texture
        None // 空选项值
    } else { // 否则分支
        covers.get(&song.cover).and_then(|value| value.as_ref()) // 执行语句
    }; // 结束代码块
    if let Some(texture) = texture { // 模式匹配条件分支
        let size = texture.size(); // 绑定变量 size
        let uv = cover_uv(size, rect); // 绑定变量 uv
        ui.painter().image(texture.id(), rect, uv, Color32::WHITE); // 执行语句
    } else { // 否则分支
        ui.painter().text( // 执行语句
            rect.center(), // 执行语句
            egui::Align2::CENTER_CENTER, // 字段/参数 egui
            "♪", // 执行语句
            egui::FontId::proportional((rect.width() * 0.32).clamp(18.0, 34.0)), // 字段/参数 egui
            Color32::from_rgba_unmultiplied(255, 255, 255, 190), // 执行语句
        ); // 执行语句
    } // 结束代码块
    ui.painter() // 执行语句
        .rect_stroke(rect, rounding, Stroke::new(1.0_f32, theme::border())); // 调用方法 rect_stroke
} // 结束代码块

fn cover_uv(size: [usize; 2], rect: egui::Rect) -> egui::Rect { // 定义函数 cover_uv
    let texture_width = size[0] as f32; // 绑定变量 texture_width
    let texture_height = size[1] as f32; // 绑定变量 texture_height
    if texture_width <= 0.0 || texture_height <= 0.0 { // 条件判断
        return egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)); // 返回结果
    } // 结束代码块
    let texture_aspect = texture_width / texture_height; // 绑定变量 texture_aspect
    let target_aspect = rect.width() / rect.height().max(1.0); // 绑定变量 target_aspect
    if texture_aspect > target_aspect { // 条件判断
        let crop = (1.0 - target_aspect / texture_aspect) / 2.0; // 绑定变量 crop
        egui::Rect::from_min_max(egui::pos2(crop, 0.0), egui::pos2(1.0 - crop, 1.0)) // 字段/参数 egui
    } else { // 否则分支
        let crop = (1.0 - texture_aspect / target_aspect) / 2.0; // 绑定变量 crop
        egui::Rect::from_min_max(egui::pos2(0.0, crop), egui::pos2(1.0, 1.0 - crop)) // 字段/参数 egui
    } // 结束代码块
} // 结束代码块

fn request_cover( // 定义函数 request_cover
    song: &Song, // 字段/参数 song
    covers: &HashMap<String, Option<TextureHandle>>, // 字段/参数 covers
    requests: &mut Vec<(String, String)>, // 字段/参数 requests
) { // 执行语句
    if song.cover.is_empty() || covers.contains_key(&song.cover) { // 条件判断
        return; // 返回结果
    } // 结束代码块
    if requests.iter().any(|(url, _)| url == &song.cover) { // 条件判断
        return; // 返回结果
    } // 结束代码块
    requests.push(( // 执行语句
        song.cover.clone(), // 执行语句
        song.provider.cover_referer().to_string(), // 执行语句
    )); // 执行语句
} // 结束代码块

fn truncate_text(text: &str, max_chars: usize) -> String { // 定义函数 truncate_text
    let mut chars = text.chars(); // 声明可变变量 chars
    let mut out = String::new(); // 声明可变变量 out
    for _ in 0..max_chars { // 遍历循环
        match chars.next() { // 模式匹配分支
            Some(ch) => out.push(ch), // 构造有值选项
            None => return out, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
    if chars.next().is_some() { // 条件判断
        out.push('…'); // 执行语句
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 无歌曲时的占位（只用于绘制空封面）。
static PLACEHOLDER_SONG: Song = Song { // 定义静态变量 PLACEHOLDER_SONG
    provider: Provider::Migu, // 字段/参数 provider
    id: String::new(), // 字段/参数 id
    song_id: String::new(), // 字段/参数 song_id
    copyright_id: String::new(), // 字段/参数 copyright_id
    title: String::new(), // 字段/参数 title
    artist: String::new(), // 字段/参数 artist
    album: String::new(), // 字段/参数 album
    duration: 0, // 字段/参数 duration
    cover: String::new(), // 字段/参数 cover
    page: String::new(), // 字段/参数 page
}; // 结束代码块

fn chip(ui: &mut egui::Ui, text: &str, active: bool) -> egui::Response { // 定义函数 chip
    let (fill, color) = if active { // 解构绑定变量
        (theme::accent_soft(), theme::accent()) // 执行语句
    } else { // 否则分支
        (theme::extreme(), theme::subtext()) // 执行语句
    }; // 结束代码块
    ui.add( // 执行语句
        egui::Button::new(RichText::new(text).size(10.5).color(color)) // 字段/参数 egui
            .fill(fill) // 调用方法 fill
            .stroke(Stroke::new( // 调用方法 stroke
                1.0_f32, // 执行语句
                if active { // 条件判断
                    theme::accent() // 字段/参数 theme
                } else { // 否则分支
                    theme::border() // 字段/参数 theme
                }, // 结束代码块
            )) // 执行语句
            .rounding(Rounding::same(12.0)) // 调用方法 rounding
            .min_size(Vec2::new(0.0, 24.0)), // 调用方法 min_size
    ) // 结束代码块
} // 结束代码块
