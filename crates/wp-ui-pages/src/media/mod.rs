//! 音乐 / 视频页面的共享上下文与播放控制条。
//!
//! 页面只负责画 UI 与产出 `MediaAction`；播放器实例、线程和磁盘 IO 都在
//! `App` 里，这样切换一级菜单不会打断正在播放的媒体。

pub mod library; // 声明子模块 library
pub mod music; // 声明子模块 music
pub mod video; // 声明子模块 video

use wp_domain::contracts::media::{self, Kind, Library, State}; // 引入模块 wp_domain::contracts::media::
use wp_domain::config::MediaCfg; // 引入模块 wp_domain::config::MediaCfg
use wp_ui_kit::kit as ui_kit; // 引入模块 wp_ui_kit::kit as ui_kit
use wp_ui_kit::theme; // 引入模块 wp_ui_kit::theme
use eframe::egui; // 引入模块 eframe::egui
use egui::{Color32, RichText, Rounding, Stroke, Vec2}; // 引入模块 egui::

/// 页面请求 `App` 执行的动作。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub enum MediaAction { // 定义枚举 MediaAction
    PickFolder(Kind), // 调用 PickFolder
    RemoveFolder(Kind, usize), // 调用 RemoveFolder
    Rescan(Kind), // 调用 Rescan
    Play(Kind, u64), // 调用 Play
    Toggle, // 构造或分支 Toggle
    Next, // 构造或分支 Next
    Prev, // 构造或分支 Prev
    Seek(f64), // 调用 Seek
    Volume(Kind, f64), // 调用 Volume
    Mute(Kind), // 调用 Mute
    Stop, // 构造或分支 Stop
    Save, // 构造或分支 Save
    OpenMedia(Kind, u64), // 调用 OpenMedia
    Reveal(Kind, u64), // 调用 Reveal
    /// 视频：在独立窗口里全屏播放。
    Fullscreen, // 构造或分支 Fullscreen
} // 结束代码块

/// 页面共享上下文。
pub struct MediaCtx<'a> { // 定义结构体 MediaCtx
    pub kind: Kind, // 字段/参数 kind
    pub cfg: &'a mut MediaCfg, // 字段/参数 cfg
    pub lib: &'a Library, // 字段/参数 lib
    pub state: &'a State, // 字段/参数 state
    pub selected: Option<u64>, // 字段/参数 selected
    pub playing_id: Option<u64>, // 字段/参数 playing_id
    pub actions: &'a mut Vec<MediaAction>, // 字段/参数 actions
    pub compact: bool, // 字段/参数 compact
    pub scanning: bool, // 字段/参数 scanning
    pub mpv_ready: bool, // 字段/参数 mpv_ready
    pub error: Option<String>, // 字段/参数 error
    /// 当前音乐来源（显示在当前歌曲下方；视频页不使用）。
    pub source: &'a str, // 字段/参数 source
} // 结束代码块

/// 顶部标题 + 目录工具条。
pub fn header(ctx: &mut MediaCtx, ui: &mut egui::Ui) { // 定义公开函数 header
    let (title, subtitle) = match ctx.kind { // 解构绑定变量
        Kind::Audio => ("音乐", "本地音乐库 · 后台播放 · 不打断壁纸"), // 匹配分支处理
        Kind::Video => ("视频", "本地视频库 · 独立播放窗口 · 支持全屏"), // 匹配分支处理
    }; // 结束代码块
    ui_kit::page_title(ui, title, subtitle); // 字段/参数 ui_kit
    ui.add_space(12.0); // 执行语句

    let dirs: Vec<std::path::PathBuf> = dirs_for(ctx).to_vec(); // 绑定变量 dirs
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        if ctx.compact { // 条件判断
            // 窄屏：标题与动作分两行，按钮左对齐换行，避免「添加文件夹」
            // 被右对齐布局挤出卡片。
            ui.horizontal_wrapped(|ui| { // 执行语句
                ui_kit::card_title(ui, "媒体文件夹"); // 字段/参数 ui_kit
                if ctx.scanning { // 条件判断
                    ui_kit::badge(ui, "扫描中…", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else { // 否则分支
                    let n = ctx.lib.tracks(ctx.kind).len(); // 绑定变量 n
                    ui_kit::badge( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        &format!("{n} 个文件"), // 执行语句
                        theme::extreme(), // 字段/参数 theme
                        theme::subtext(), // 字段/参数 theme
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(6.0); // 执行语句
            ui.horizontal_wrapped(|ui| { // 执行语句
                if ui_kit::small_button(ui, "＋ 添加文件夹").clicked() { // 条件判断
                    ctx.actions.push(MediaAction::PickFolder(ctx.kind)); // 执行语句
                } // 结束代码块
                if ui_kit::small_button(ui, "重新扫描").clicked() { // 条件判断
                    ctx.actions.push(MediaAction::Rescan(ctx.kind)); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        } else { // 否则分支
            ui.horizontal_wrapped(|ui| { // 执行语句
                ui_kit::card_title(ui, "媒体文件夹"); // 字段/参数 ui_kit
                if ctx.scanning { // 条件判断
                    ui_kit::badge(ui, "扫描中…", theme::amber_soft(), theme::amber()); // 字段/参数 ui_kit
                } else { // 否则分支
                    let n = ctx.lib.tracks(ctx.kind).len(); // 绑定变量 n
                    ui_kit::badge( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        &format!("{n} 个文件"), // 执行语句
                        theme::extreme(), // 字段/参数 theme
                        theme::subtext(), // 字段/参数 theme
                    ); // 执行语句
                } // 结束代码块
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                    if ui_kit::small_button(ui, "重新扫描").clicked() { // 条件判断
                        ctx.actions.push(MediaAction::Rescan(ctx.kind)); // 执行语句
                    } // 结束代码块
                    if ui_kit::small_button(ui, "＋ 添加文件夹").clicked() { // 条件判断
                        ctx.actions.push(MediaAction::PickFolder(ctx.kind)); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        } // 结束代码块
        ui.add_space(6.0); // 执行语句
        if dirs.is_empty() { // 条件判断
            // 以可用宽度为上限显式换行：`ui.label` 的默认 wrap 在卡片里
            // 会按父级宽度计算，窄屏时最后一行仍可能越过右边界。
            let w = ui.available_width(); // 绑定变量 w
            ui.scope(|ui| { // 执行语句
                ui.set_max_width(w); // 执行语句
                ui.add( // 执行语句
                    egui::Label::new( // 字段/参数 egui
                        RichText::new( // 执行语句
                            "还没有选择目录。添加一个包含音乐或视频的文件夹，程序会扫描其子目录。", // 执行语句
                        ) // 结束代码块
                        .size(10.5) // 调用方法 size
                        .color(theme::subtext()), // 调用方法 color
                    ) // 结束代码块
                    .wrap(), // 调用方法 wrap
                ); // 执行语句
            }); // 结束代码块
        } else { // 否则分支
            let mut remove = None; // 声明可变变量 remove
            for (i, d) in dirs.iter().enumerate() { // 遍历循环
                ui.horizontal(|ui| { // 执行语句
                    let full = media::dirs_label(std::slice::from_ref(d)); // 绑定变量 full
                    let path_w = (ui.available_width() - 58.0).max(48.0); // 绑定变量 path_w
                    let resp = ui // 绑定变量 resp
                        .scope(|ui| { // 调用方法 scope
                            ui.set_max_width(path_w); // 执行语句
                            ui.add( // 执行语句
                                egui::Label::new( // 字段/参数 egui
                                    RichText::new(full.as_str()) // 执行语句
                                        .size(10.5) // 调用方法 size
                                        .color(theme::subtext()), // 调用方法 color
                                ) // 结束代码块
                                .truncate() // 调用方法 truncate
                                .selectable(false), // 调用方法 selectable
                            ) // 结束代码块
                        }) // 结束代码块
                        .inner; // 调用方法 inner
                    let _ = resp.on_hover_text(&full); // 绑定变量 _
                    if ui_kit::small_button(ui, "移除").clicked() { // 条件判断
                        remove = Some(i); // 赋值 remove
                    } // 结束代码块
                }); // 结束代码块
            } // 结束代码块
            if let Some(i) = remove { // 模式匹配条件分支
                ctx.actions.push(MediaAction::RemoveFolder(ctx.kind, i)); // 执行语句
            } // 结束代码块
        } // 结束代码块
        if let Some(e) = ctx.error.as_deref() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(e).size(10.5).color(theme::danger())); // 执行语句
        } // 结束代码块
        if !ctx.mpv_ready { // 条件判断
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("未找到 mpv：首次播放时 Windows 会按需下载；其他平台请先安装 mpv。") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::amber()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn dirs_for<'a>(ctx: &'a MediaCtx) -> &'a [std::path::PathBuf] { // 定义函数 dirs_for
    match ctx.kind { // 模式匹配分支
        Kind::Audio => &ctx.cfg.music_dirs, // 匹配分支处理
        Kind::Video => &ctx.cfg.video_dirs, // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 播放控制条。返回时页面继续画列表。
pub fn player(ctx: &mut MediaCtx, ui: &mut egui::Ui) { // 定义公开函数 player
    let st = ctx.state; // 绑定变量 st
    let has = st.has_media(); // 绑定变量 has
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            let (badge, fill, color) = if !has { // 解构绑定变量
                ("待播放", theme::extreme(), theme::faint()) // 执行语句
            } else if st.paused { // 否则若满足条件
                ("已暂停", theme::amber_soft(), theme::amber()) // 执行语句
            } else { // 否则分支
                ("正在播放", theme::mint_soft(), theme::mint()) // 执行语句
            }; // 结束代码块
            ui_kit::badge(ui, badge, fill, color); // 字段/参数 ui_kit
            ui.add_space(4.0); // 执行语句
            ui.vertical(|ui| { // 执行语句
                let display_title = if st.online { // 绑定变量 display_title
                    st.title.clone() // 执行语句
                } else if let Some(path) = st.path.as_deref() { // 否则若满足条件
                    media::short_name(path) // 字段/参数 media
                } else { // 否则分支
                    "选择列表中的文件开始播放".to_string() // 执行语句
                }; // 结束代码块
                ui.label( // 执行语句
                    RichText::new(display_title) // 执行语句
                        .size(13.0) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                if ctx.kind == Kind::Audio { // 条件判断
                    ui.label( // 执行语句
                        RichText::new(format!("音乐来源：{}", ctx.source)) // 执行语句
                            .size(9.5) // 调用方法 size
                            .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                if ui_kit::small_button(ui, "停止").clicked() { // 条件判断
                    ctx.actions.push(MediaAction::Stop); // 执行语句
                } // 结束代码块
                if ctx.kind == Kind::Video && has && ui_kit::small_button(ui, "全屏").clicked() { // 条件判断
                    ctx.actions.push(MediaAction::Fullscreen); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(10.0); // 执行语句
        let progress = st.progress(); // 绑定变量 progress
        // 进度条两端各留 1px，避免抗锯齿与圆角在窄屏上贴边溢出。
        let bar_w = (ui.available_width() - 2.0).max(40.0); // 绑定变量 bar_w
        let (rect, resp) = // 解构绑定变量
            ui.allocate_exact_size(Vec2::new(bar_w, 18.0), egui::Sense::click_and_drag()); // 执行语句
        if (resp.dragged() || resp.clicked()) && st.duration > 0.0 { // 条件判断
            if let Some(pos) = resp.interact_pointer_pos() { // 模式匹配条件分支
                let f = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0); // 绑定变量 f
                ctx.actions.push(MediaAction::Seek(f as f64 * st.duration)); // 执行语句
            } // 结束代码块
        } // 结束代码块
        ui.painter() // 执行语句
            .rect_filled(rect, Rounding::same(3.0), theme::extreme()); // 调用方法 rect_filled
        let filled = // 绑定变量 filled
            egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * progress, rect.height())); // 字段/参数 egui
        ui.painter() // 执行语句
            .rect_filled(filled, Rounding::same(3.0), theme::accent()); // 调用方法 rect_filled
        ui.painter().circle_filled( // 执行语句
            egui::pos2(rect.left() + rect.width() * progress, rect.center().y), // 字段/参数 egui
            6.0, // 执行语句
            theme::card(), // 字段/参数 theme
        ); // 执行语句
        ui.painter().circle_stroke( // 执行语句
            egui::pos2(rect.left() + rect.width() * progress, rect.center().y), // 字段/参数 egui
            6.0, // 执行语句
            Stroke::new(2.0_f32, theme::accent()), // 执行语句
        ); // 执行语句
        let time_text = format!( // 绑定变量 time_text
            "{} / {}", // 执行语句
            media::format_time(st.time), // 字段/参数 media
            media::format_time(st.duration) // 字段/参数 media
        ); // 执行语句
        if ctx.compact { // 条件判断
            // 窄屏：时间单独一行，音量另起一行并让滑杆吃掉剩余宽度，
            // 避免滑杆与「静音」按钮被推到卡片外。
            ui.label(RichText::new(&time_text).size(10.0).color(theme::subtext())); // 执行语句
            ui.add_space(2.0); // 执行语句
            ui.horizontal(|ui| { // 执行语句
                if ui_kit::small_button(ui, if st.muted { "静音中" } else { "静音" }).clicked() // 条件判断
                { // 开始代码块
                    ctx.actions.push(MediaAction::Mute(ctx.kind)); // 执行语句
                } // 结束代码块
                let mut vol = st.volume as f32; // 声明可变变量 vol
                let slider_w = (ui.available_width() - 44.0).max(60.0); // 绑定变量 slider_w
                if ui // 条件判断
                    .add_sized( // 调用方法 add_sized
                        egui::vec2(slider_w, 18.0), // 字段/参数 egui
                        egui::Slider::new(&mut vol, 0.0..=130.0) // 字段/参数 egui
                            .show_value(false) // 调用方法 show_value
                            .trailing_fill(true), // 调用方法 trailing_fill
                    ) // 结束代码块
                    .changed() // 调用方法 changed
                { // 开始代码块
                    ctx.actions.push(MediaAction::Volume(ctx.kind, vol as f64)); // 执行语句
                } // 结束代码块
                ui.label( // 执行语句
                    RichText::new(format!("{:.0}%", st.volume)) // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        } else { // 否则分支
            ui.horizontal(|ui| { // 执行语句
                ui.label(RichText::new(&time_text).size(10.0).color(theme::subtext())); // 执行语句
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new(format!("{:.0}%", st.volume)) // 执行语句
                            .size(10.0) // 调用方法 size
                            .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                    let mut vol = st.volume as f32; // 声明可变变量 vol
                    if ui // 条件判断
                        .add( // 调用方法 add
                            egui::Slider::new(&mut vol, 0.0..=130.0) // 字段/参数 egui
                                .show_value(false) // 调用方法 show_value
                                .trailing_fill(true), // 调用方法 trailing_fill
                        ) // 结束代码块
                        .changed() // 调用方法 changed
                    { // 开始代码块
                        ctx.actions.push(MediaAction::Volume(ctx.kind, vol as f64)); // 执行语句
                    } // 结束代码块
                    if ui_kit::small_button(ui, if st.muted { "静音中" } else { "静音" }).clicked() // 条件判断
                    { // 开始代码块
                        ctx.actions.push(MediaAction::Mute(ctx.kind)); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        } // 结束代码块
        ui.add_space(6.0); // 执行语句
        let play_label = if !has || st.paused { // 绑定变量 play_label
            "▶ 播放" // 执行语句
        } else { // 否则分支
            "⏸ 暂停" // 执行语句
        }; // 结束代码块
        if ctx.compact { // 条件判断
            ui.horizontal_wrapped(|ui| { // 执行语句
                if ui_kit::small_button(ui, "⏮ 上一首").clicked() { // 条件判断
                    ctx.actions.push(MediaAction::Prev); // 执行语句
                } // 结束代码块
                if ui_kit::primary_button(ui, play_label, false).clicked() { // 条件判断
                    ctx.actions.push(MediaAction::Toggle); // 执行语句
                } // 结束代码块
                if ui_kit::small_button(ui, "⏭ 下一首").clicked() { // 条件判断
                    ctx.actions.push(MediaAction::Next); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            let mut repeat = ctx.cfg.repeat_for(ctx.kind); // 声明可变变量 repeat
            if ui.checkbox(&mut repeat, "列表循环").changed() { // 条件判断
                ctx.cfg.set_repeat_for(ctx.kind, repeat); // 执行语句
                ctx.actions.push(MediaAction::Save); // 执行语句
            } // 结束代码块
        } else { // 否则分支
            ui.horizontal(|ui| { // 执行语句
                if ui_kit::small_button(ui, "⏮ 上一首").clicked() { // 条件判断
                    ctx.actions.push(MediaAction::Prev); // 执行语句
                } // 结束代码块
                if ui_kit::primary_button(ui, play_label, false).clicked() { // 条件判断
                    ctx.actions.push(MediaAction::Toggle); // 执行语句
                } // 结束代码块
                if ui_kit::small_button(ui, "⏭ 下一首").clicked() { // 条件判断
                    ctx.actions.push(MediaAction::Next); // 执行语句
                } // 结束代码块
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                    let mut repeat = ctx.cfg.repeat_for(ctx.kind); // 声明可变变量 repeat
                    if ui.checkbox(&mut repeat, "列表循环").changed() { // 条件判断
                        ctx.cfg.set_repeat_for(ctx.kind, repeat); // 执行语句
                        ctx.actions.push(MediaAction::Save); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

/// 媒体列表。返回点击的文件 id。
pub fn list(ctx: &mut MediaCtx, ui: &mut egui::Ui) { // 定义公开函数 list
    let tracks = ctx.lib.tracks(ctx.kind); // 绑定变量 tracks
    if tracks.is_empty() { // 条件判断
        let hint = match ctx.kind { // 绑定变量 hint
            Kind::Audio => "选择音乐文件夹后，这里会列出 MP3 / FLAC / WAV 等音频。", // 匹配分支处理
            Kind::Video => "选择视频文件夹后，这里会列出 MP4 / MKV / MOV 等视频。", // 匹配分支处理
        }; // 结束代码块
        ui_kit::notice_card(ui, theme::accent(), "媒体库为空", hint, None); // 字段/参数 ui_kit
        return; // 返回结果
    } // 结束代码块
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal(|ui| { // 执行语句
            ui_kit::card_title(ui, "媒体库"); // 字段/参数 ui_kit
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                ui.label( // 执行语句
                    RichText::new(format!("{} 项", tracks.len())) // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(4.0); // 执行语句
        let row_h = if ctx.compact { 46.0 } else { 40.0 }; // 绑定变量 row_h
        let mut shown = 0; // 声明可变变量 shown
        for t in tracks { // 遍历循环
            if shown >= 600 { // 条件判断
                ui.label( // 执行语句
                    RichText::new("列表较长，仅显示前 600 项；可用搜索进一步筛选。") // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
                break; // 跳出循环
            } // 结束代码块
            shown += 1; // 执行语句
            let playing = ctx.playing_id == Some(t.id); // 绑定变量 playing
            let selected = ctx.selected == Some(t.id); // 绑定变量 selected
            let (rect, resp) = ui // 解构绑定变量
                .allocate_exact_size(Vec2::new(ui.available_width(), row_h), egui::Sense::click()); // 调用方法 allocate_exact_size
            if selected || playing { // 条件判断
                ui.painter() // 执行语句
                    .rect_filled(rect, Rounding::same(8.0), theme::accent_soft()); // 调用方法 rect_filled
            } else if resp.hovered() { // 否则若满足条件
                ui.painter() // 执行语句
                    .rect_filled(rect, Rounding::same(8.0), theme::extreme()); // 调用方法 rect_filled
            } // 结束代码块
            let icon = match (ctx.kind, playing) { // 绑定变量 icon
                (Kind::Audio, true) => "▶", // 匹配分支处理
                (Kind::Audio, false) => "♪", // 匹配分支处理
                (Kind::Video, true) => "▶", // 匹配分支处理
                (Kind::Video, false) => "🎬", // 匹配分支处理
            }; // 结束代码块
            ui.painter().text( // 执行语句
                egui::pos2(rect.left() + 16.0, rect.center().y), // 字段/参数 egui
                egui::Align2::CENTER_CENTER, // 字段/参数 egui
                icon, // 传入或列举 icon
                egui::FontId::proportional(13.0), // 字段/参数 egui
                if playing { // 条件判断
                    theme::accent() // 字段/参数 theme
                } else { // 否则分支
                    theme::subtext() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
            ui.painter().text( // 执行语句
                egui::pos2(rect.left() + 34.0, rect.center().y - 6.0), // 字段/参数 egui
                egui::Align2::LEFT_CENTER, // 字段/参数 egui
                &t.title, // 执行语句
                egui::FontId::proportional(12.0), // 字段/参数 egui
                theme::text(), // 字段/参数 theme
            ); // 执行语句
            ui.painter().text( // 执行语句
                egui::pos2(rect.left() + 34.0, rect.center().y + 8.0), // 字段/参数 egui
                egui::Align2::LEFT_CENTER, // 字段/参数 egui
                &format!("{} · {}", t.folder, human_size(t.bytes)), // 执行语句
                egui::FontId::proportional(9.5), // 字段/参数 egui
                theme::faint(), // 字段/参数 theme
            ); // 执行语句
            if resp.hovered() { // 条件判断
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
            } // 结束代码块
            if resp.clicked() { // 条件判断
                ctx.selected = Some(t.id); // 赋值 ctx.selected
                ctx.actions.push(MediaAction::Play(ctx.kind, t.id)); // 执行语句
            } // 结束代码块
            if resp.double_clicked() { // 条件判断
                ctx.actions.push(MediaAction::OpenMedia(ctx.kind, t.id)); // 执行语句
            } // 结束代码块
            if resp.secondary_clicked() { // 条件判断
                ctx.actions.push(MediaAction::Reveal(ctx.kind, t.id)); // 执行语句
            } // 结束代码块
            ui.add_space(2.0); // 执行语句
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

pub fn human_size(bytes: u64) -> String { // 定义公开函数 human_size
    let mb = bytes as f64 / (1024.0 * 1024.0); // 绑定变量 mb
    if mb >= 1024.0 { // 条件判断
        format!("{:.1} GB", mb / 1024.0) // 格式化字符串
    } else if mb >= 1.0 { // 否则若满足条件
        format!("{mb:.1} MB") // 格式化字符串
    } else { // 否则分支
        format!("{:.0} KB", bytes as f64 / 1024.0) // 格式化字符串
    } // 结束代码块
} // 结束代码块

/// 统一的「空 / 错误」色调，避免两个页面各写一份。
pub fn tone_error() -> Color32 { // 定义公开函数 tone_error
    theme::danger() // 字段/参数 theme
} // 结束代码块
