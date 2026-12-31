//! 音乐库页（音乐馆）：多个免费音乐渠道合并成一个列表，封面卡片 / 列表双视图。
//!
//! 页面只负责绘制与产出动作；网络请求、免费过滤与音乐库自己的 mpv 播放
//! 都在 `App` / `crate::application::service::media::musiclib` 中完成。界面不区分歌曲来源，每首歌都提供
//! 「全渠道搜歌」，可以按歌名 / 歌手跨所有渠道寻找其它可播放版本。

use crate::application::service::media;
use crate::application::service::media::musiclib::{MusicLibrary, Provider, Song, ViewMode};
use crate::interfaces::ui::kit as ui_kit;
use crate::interfaces::ui::theme;
use eframe::egui;
use egui::{Color32, RichText, Rounding, Stroke, TextureHandle, Vec2};
use std::collections::HashMap;

/// 「音乐库」页请求 `App` 执行的动作。
#[derive(Clone, Debug, PartialEq)]
pub enum MusicLibraryAction {
    SelectGroup(usize),
    SelectTag(String),
    SetView(ViewMode),
    Refresh,
    /// 页首搜索框内容变化。
    SearchInput(String),
    /// 提交页首搜索。
    SubmitSearch,
    /// 播放当前列表的第 N 首。
    Play(usize),
    /// 对当前列表的第 N 首执行「全渠道搜歌」。
    SearchSong(usize),
    /// 播放全渠道搜索结果中的第 N 首。
    PlaySearch(usize),
    CloseSearch,
    Toggle,
    Prev,
    Next,
    Stop,
    Seek(f64),
    Volume(f64),
    Mute,
}

pub struct LibraryCtx<'a> {
    pub lib: &'a MusicLibrary,
    pub state: &'a media::State,
    pub covers: &'a HashMap<String, Option<TextureHandle>>,
    pub compact: bool,
    pub mpv_ready: bool,
    pub actions: &'a mut Vec<MusicLibraryAction>,
    /// 页面可见卡片需要加载的封面（URL, Referer）。
    pub cover_requests: &'a mut Vec<(String, String)>,
}

/// 画「音乐库」页。
pub fn ui(ctx: &mut LibraryCtx, ui: &mut egui::Ui) {
    hero(ctx, ui);
    if ctx.lib.search.open {
        ui.add_space(12.0);
        search_panel(ctx, ui);
    }
    ui.add_space(12.0);
    now_playing(ctx, ui);
    ui.add_space(12.0);
    categories(ctx, ui);
    ui.add_space(12.0);
    songs(ctx, ui);
}

fn hero(ctx: &mut LibraryCtx, ui: &mut egui::Ui) {
    let height = if ctx.compact { 228.0 } else { 206.0 };
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        egui::Sense::hover(),
    );
    if ui.is_rect_visible(rect) {
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(rect.left_top(), Color32::from_rgb(24, 33, 62));
        mesh.colored_vertex(rect.right_top(), Color32::from_rgb(42, 56, 112));
        mesh.colored_vertex(rect.left_bottom(), Color32::from_rgb(10, 14, 26));
        mesh.colored_vertex(rect.right_bottom(), Color32::from_rgb(16, 22, 40));
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 3, 2);
        ui.painter().add(egui::Shape::mesh(mesh));

        let disc = egui::pos2(rect.right() - 96.0, rect.center().y - 6.0);
        ui.painter().circle_filled(
            disc,
            106.0,
            Color32::from_rgba_unmultiplied(90, 118, 255, 20),
        );
        for radius in [92.0, 74.0, 56.0, 38.0] {
            ui.painter().circle_stroke(
                disc,
                radius,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
            );
        }
        ui.painter().circle_filled(
            disc,
            15.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 58),
        );
        ui.painter()
            .circle_filled(disc, 5.0, Color32::from_rgb(32, 42, 82));
        ui.painter().circle_stroke(
            egui::pos2(rect.left() + 140.0, rect.bottom() + 34.0),
            92.0,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
        );
    }

    let inner = rect.shrink2(Vec2::new(20.0, 15.0));
    let mut hero = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    hero.set_width(inner.width());
    hero.spacing_mut().item_spacing.y = 5.0;
    hero.horizontal_wrapped(|ui| {
        ui_kit::badge(
            ui,
            "全渠道聚合",
            Color32::from_rgba_unmultiplied(86, 112, 255, 220),
            Color32::WHITE,
        );
        ui_kit::badge(
            ui,
            "只收免费完整曲目",
            Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            Color32::from_rgba_unmultiplied(255, 255, 255, 220),
        );
        if !ctx.mpv_ready {
            ui_kit::badge(
                ui,
                "mpv 待准备",
                Color32::from_rgba_unmultiplied(255, 184, 77, 38),
                Color32::from_rgb(255, 198, 112),
            );
        }
        ui.add_space(4.0);
        if ui_kit::hero_button(ui, "刷新").clicked() {
            ctx.actions.push(MusicLibraryAction::Refresh);
        }
    });
    hero.add_space(1.0);
    hero.label(
        RichText::new("音乐馆")
            .size(if ctx.compact { 25.0 } else { 30.0 })
            .strong()
            .color(Color32::WHITE),
    );
    hero.label(
        RichText::new(if ctx.compact {
            "所有渠道合在一起 · 每首歌都能全渠道搜歌"
        } else {
            "所有渠道的免费音乐合在一起 · 不按来源分栏 · 每首歌都可以全渠道搜歌"
        })
        .size(if ctx.compact { 10.0 } else { 11.0 })
        .color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)),
    );
    hero.add_space(5.0);

    let search_width = (hero.available_width() - 100.0).clamp(150.0, 520.0);
    hero.horizontal(|ui| {
        let mut keyword = ctx.lib.search.keyword.clone();
        let response = egui::Frame::none()
            .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 238))
            .rounding(Rounding::same(9.0))
            .inner_margin(egui::Margin::symmetric(10.0, 4.0))
            .show(ui, |ui| {
                ui.visuals_mut().override_text_color = Some(Color32::from_rgb(24, 30, 42));
                ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
                ui.add_sized(
                    [search_width.max(120.0), 22.0],
                    egui::TextEdit::singleline(&mut keyword)
                        .frame(false)
                        .hint_text("搜歌名 / 歌手，全渠道找歌…"),
                )
            })
            .inner;
        if keyword != ctx.lib.search.keyword {
            ctx.actions
                .push(MusicLibraryAction::SearchInput(keyword.clone()));
        }
        if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
            ctx.actions.push(MusicLibraryAction::SubmitSearch);
        }
        if ui_kit::hero_button(ui, "全渠道搜索").clicked() {
            ctx.actions.push(MusicLibraryAction::SubmitSearch);
        }
    });
}

fn now_playing(ctx: &mut LibraryCtx, ui: &mut egui::Ui) {
    let song = ctx.lib.current.clone();
    let st = ctx.state;
    let has = song.is_some() || st.has_media();
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let cover_size = if ctx.compact { 86.0 } else { 112.0 };
            cover_widget(ctx, ui, song.as_ref(), cover_size);
            ui.add_space(14.0);
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - 4.0).max(80.0));
                ui.horizontal_wrapped(|ui| {
                    let (badge, fill, color) = if !has {
                        ("待播放", theme::extreme(), theme::faint())
                    } else if st.paused {
                        ("已暂停", theme::amber_soft(), theme::amber())
                    } else {
                        ("正在播放", theme::mint_soft(), theme::mint())
                    };
                    ui_kit::badge(ui, badge, fill, color);
                    if has {
                        ui_kit::badge(ui, "免费", theme::mint_soft(), theme::mint());
                    }
                    if !ctx.mpv_ready {
                        ui_kit::badge(ui, "播放器准备中", theme::amber_soft(), theme::amber());
                    }
                });
                let title = song
                    .as_ref()
                    .map(|song| song.title.clone())
                    .filter(|title| !title.is_empty())
                    .unwrap_or_else(|| "从下方选一首歌开始".to_string());
                ui.label(
                    RichText::new(title)
                        .size(if ctx.compact { 16.0 } else { 19.0 })
                        .strong()
                        .color(theme::text()),
                );
                let artist = song
                    .as_ref()
                    .map(|song| {
                        if song.artist.is_empty() {
                            "未知歌手".to_string()
                        } else {
                            song.artist.clone()
                        }
                    })
                    .unwrap_or_else(|| {
                        "音乐馆使用独立播放器，与本地音乐播放器互不影响".to_string()
                    });
                ui.label(RichText::new(artist).size(11.0).color(theme::subtext()));
                let extra = song
                    .as_ref()
                    .map(|song| {
                        if song.album.is_empty() {
                            "音乐来源：音乐馆 · 在线免费".to_string()
                        } else {
                            format!("{} · 音乐来源：音乐馆 · 在线免费", song.album)
                        }
                    })
                    .unwrap_or_else(|| "音乐来源：音乐馆 · 在线免费".to_string());
                ui.label(RichText::new(extra).size(9.8).color(theme::faint()));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if !ctx.compact && ui_kit::small_button(ui, "停止").clicked() {
                    ctx.actions.push(MusicLibraryAction::Stop);
                }
            });
        });

        ui.add_space(10.0);
        progress_bar(ui, st, ctx.actions);
        ui.add_space(6.0);
        controls(ctx, ui, has);
        if let Some(error) = ctx.lib.play_error.as_deref() {
            ui.add_space(5.0);
            ui.label(RichText::new(error).size(10.0).color(theme::danger()));
        }
    });
}

fn progress_bar(ui: &mut egui::Ui, st: &media::State, actions: &mut Vec<MusicLibraryAction>) {
    let progress = st.progress();
    let bar_w = (ui.available_width() - 2.0).max(40.0);
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(bar_w, 18.0), egui::Sense::click_and_drag());
    if (resp.dragged() || resp.clicked()) && st.duration > 0.0 {
        if let Some(pos) = resp.interact_pointer_pos() {
            let fraction = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            actions.push(MusicLibraryAction::Seek(fraction as f64 * st.duration));
        }
    }
    ui.painter()
        .rect_filled(rect, Rounding::same(3.0), theme::extreme());
    let filled =
        egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * progress, rect.height()));
    ui.painter()
        .rect_filled(filled, Rounding::same(3.0), theme::accent());
    let knob = egui::pos2(rect.left() + rect.width() * progress, rect.center().y);
    ui.painter().circle_filled(knob, 6.0, theme::card());
    ui.painter()
        .circle_stroke(knob, 6.0, Stroke::new(2.0_f32, theme::accent()));
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "{} / {}",
                media::format_time(st.time),
                media::format_time(st.duration)
            ))
            .size(10.0)
            .color(theme::subtext()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{:.0}%", st.volume))
                    .size(10.0)
                    .color(theme::faint()),
            );
            let mut volume = st.volume as f32;
            if ui
                .add(
                    egui::Slider::new(&mut volume, 0.0..=130.0)
                        .show_value(false)
                        .trailing_fill(true),
                )
                .changed()
            {
                actions.push(MusicLibraryAction::Volume(volume as f64));
            }
            if ui_kit::small_button(ui, if st.muted { "静音中" } else { "静音" }).clicked() {
                actions.push(MusicLibraryAction::Mute);
            }
        });
    });
}

fn controls(ctx: &mut LibraryCtx, ui: &mut egui::Ui, has: bool) {
    let paused = ctx.state.paused;
    ui.horizontal_wrapped(|ui| {
        if ui_kit::small_button(ui, "⏮ 上一首").clicked() {
            ctx.actions.push(MusicLibraryAction::Prev);
        }
        if ui_kit::primary_button(
            ui,
            if !has || paused {
                "▶ 播放"
            } else {
                "⏸ 暂停"
            },
            false,
        )
        .clicked()
        {
            ctx.actions.push(MusicLibraryAction::Toggle);
        }
        if ui_kit::small_button(ui, "⏭ 下一首").clicked() {
            ctx.actions.push(MusicLibraryAction::Next);
        }
        if ctx.compact && ui_kit::small_button(ui, "停止").clicked() {
            ctx.actions.push(MusicLibraryAction::Stop);
        }
    });
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new("音乐馆独立播放器 · 不会出现在「音乐播放器」页")
                .size(9.5)
                .color(theme::faint()),
        )
        .wrap(),
    );
}

fn search_panel(ctx: &mut LibraryCtx, ui: &mut egui::Ui) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui_kit::card_title(ui, "全渠道搜歌");
            if ctx.lib.search.loading {
                ui_kit::badge(ui, "搜索中…", theme::amber_soft(), theme::amber());
            } else {
                ui_kit::badge(
                    ui,
                    &format!("{} 个版本", ctx.lib.search.results.len()),
                    theme::extreme(),
                    theme::subtext(),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui_kit::small_button(ui, "收起").clicked() {
                    ctx.actions.push(MusicLibraryAction::CloseSearch);
                }
                if !ctx.lib.search.keyword.trim().is_empty()
                    && ui_kit::small_button(ui, "重新搜索").clicked()
                {
                    ctx.actions.push(MusicLibraryAction::SubmitSearch);
                }
            });
        });
        let context = if ctx.lib.search.origin_title.is_empty() {
            format!("在所有渠道中搜索「{}」", ctx.lib.search.keyword)
        } else {
            format!(
                "为《{}》在所有渠道中查找可播放版本 · {}",
                ctx.lib.search.origin_title, ctx.lib.search.keyword
            )
        };
        ui.label(RichText::new(context).size(10.0).color(theme::faint()));
        ui.add_space(6.0);

        if ctx.lib.search.loading {
            ui.label(
                RichText::new("正在同时搜索所有可用渠道并筛选免费曲目…")
                    .size(10.5)
                    .color(theme::subtext()),
            );
            return;
        }
        if let Some(error) = ctx.lib.search.error.as_deref() {
            ui_kit::notice_card(ui, theme::danger(), "搜歌失败", error, None);
            return;
        }
        if ctx.lib.search.results.is_empty() {
            ui_kit::notice_card(
                ui,
                theme::accent(),
                "没有找到可播放版本",
                "换一个歌名 / 歌手关键词再试，或直接播放列表中的其它歌曲。",
                None,
            );
            return;
        }
        for index in 0..ctx.lib.search.results.len().min(30) {
            let song = ctx.lib.search.results[index].clone();
            search_result_row(
                ui,
                &song,
                ctx.covers,
                ctx.cover_requests,
                ctx.actions,
                ctx.compact,
                index,
            );
        }
    });
}

fn categories(ctx: &mut LibraryCtx, ui: &mut egui::Ui) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui_kit::card_title(ui, "分类浏览");
            ui_kit::badge(ui, "只显示免费", theme::mint_soft(), theme::mint());
            if ctx.lib.loading_categories || ctx.lib.loading_songs {
                ui_kit::badge(ui, "加载中…", theme::amber_soft(), theme::amber());
            } else if ctx.lib.refining {
                ui_kit::badge(ui, "聚合中…", theme::amber_soft(), theme::amber());
            } else {
                ui_kit::badge(
                    ui,
                    &format!("{} 首", ctx.lib.songs.len()),
                    theme::extreme(),
                    theme::subtext(),
                );
            }
            ui.add_space(4.0);
            let selected = match ctx.lib.view {
                ViewMode::Cards => 0,
                ViewMode::List => 1,
            };
            if let Some(index) = ui_kit::segmented(ui, &["卡片", "列表"], selected) {
                ctx.actions.push(MusicLibraryAction::SetView(if index == 0 {
                    ViewMode::Cards
                } else {
                    ViewMode::List
                }));
            }
        });

        ui.add_space(8.0);
        if ctx.lib.groups.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                for (index, group) in ctx.lib.groups.iter().enumerate() {
                    let active = index == ctx.lib.group;
                    if chip(ui, &group.name, active).clicked() {
                        ctx.actions.push(MusicLibraryAction::SelectGroup(index));
                    }
                }
            });
            ui.add_space(5.0);
        }
        if let Some(group) = ctx.lib.groups.get(ctx.lib.group) {
            ui.horizontal_wrapped(|ui| {
                for tag in &group.tags {
                    let active = tag.id == ctx.lib.tag;
                    if chip(ui, &tag.name, active).clicked() {
                        ctx.actions
                            .push(MusicLibraryAction::SelectTag(tag.id.clone()));
                    }
                }
            });
        }
        if ctx.lib.loading_categories && ctx.lib.groups.len() <= 1 {
            ui.add_space(5.0);
            ui.label(
                RichText::new("正在加载更多分类…")
                    .size(10.0)
                    .color(theme::subtext()),
            );
        } else if let Some(error) = ctx.lib.error.as_deref() {
            if ctx.lib.songs.is_empty() {
                ui.add_space(5.0);
                ui.label(RichText::new(error).size(10.0).color(theme::danger()));
            }
        }
        ui.add_space(5.0);
        ui.label(
            RichText::new(format!(
                "{} · {}",
                ctx.lib.active_tag_name(),
                if ctx.lib.info.is_empty() {
                    "正在聚合所有免费音乐渠道".to_string()
                } else {
                    ctx.lib.info.clone()
                }
            ))
            .size(10.0)
            .color(theme::faint()),
        );
    });
}

fn songs(ctx: &mut LibraryCtx, ui: &mut egui::Ui) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui_kit::card_title(ui, &format!("{} · 全部免费歌曲", ctx.lib.active_tag_name()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ctx.lib.loading_songs {
                    ui_kit::badge(ui, "正在加载…", theme::amber_soft(), theme::amber());
                } else if ctx.lib.refining {
                    ui_kit::badge(ui, "补充详情中…", theme::amber_soft(), theme::amber());
                } else {
                    ui.label(
                        RichText::new(format!("{} 首", ctx.lib.songs.len()))
                            .size(10.0)
                            .color(theme::faint()),
                    );
                }
            });
        });
        ui.add_space(5.0);

        if ctx.lib.loading_songs && ctx.lib.songs.is_empty() {
            ui.add_space(8.0);
            ui.label(
                RichText::new("正在聚合所有渠道，并筛选可免费完整收听的曲目…")
                    .size(10.5)
                    .color(theme::subtext()),
            );
            return;
        }
        if let Some(error) = ctx.lib.error.as_deref() {
            if ctx.lib.songs.is_empty() {
                if ui_kit::notice_card(ui, theme::danger(), "歌曲加载失败", error, Some("重试"))
                {
                    ctx.actions.push(MusicLibraryAction::Refresh);
                }
                return;
            }
        }
        if ctx.lib.songs.is_empty() {
            ui_kit::notice_card(
                ui,
                theme::accent(),
                "这个分类暂时没有免费歌曲",
                "换一个分类或点刷新试试；程序不会展示 VIP / 付费 / 试听曲目。",
                None,
            );
            return;
        }

        match ctx.lib.view {
            ViewMode::Cards => song_grid(ctx, ui),
            ViewMode::List => song_rows(ctx, ui),
        }
    });
}

fn song_grid(ctx: &mut LibraryCtx, ui: &mut egui::Ui) {
    let gap = if ctx.compact { 9.0 } else { 12.0 };
    let min_width = if ctx.compact { 142.0 } else { 162.0 };
    let available = ui.available_width();
    let columns = (((available + gap) / (min_width + gap)).floor() as usize).clamp(2, 7);
    let cell_width = ((available - gap * (columns.saturating_sub(1)) as f32) / columns as f32)
        .floor()
        .max(120.0);
    let total = ctx.lib.songs.len().min(300);
    let mut index = 0usize;
    while index < total {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for _ in 0..columns {
                if index >= total {
                    break;
                }
                let song = ctx.lib.songs[index].clone();
                let playing = ctx
                    .lib
                    .current
                    .as_ref()
                    .is_some_and(|current| current.same_as(&song));
                song_card(
                    ui,
                    &song,
                    ctx.covers,
                    ctx.cover_requests,
                    ctx.actions,
                    cell_width,
                    playing,
                    index,
                );
                index += 1;
            }
        });
        ui.add_space(gap);
    }
    if ctx.lib.songs.len() > total {
        ui.label(
            RichText::new(format!("列表较长，仅显示前 {} 首免费歌曲。", total))
                .size(10.0)
                .color(theme::faint()),
        );
    }
}

fn song_rows(ctx: &mut LibraryCtx, ui: &mut egui::Ui) {
    let total = ctx.lib.songs.len().min(300);
    for index in 0..total {
        let song = ctx.lib.songs[index].clone();
        let playing = ctx
            .lib
            .current
            .as_ref()
            .is_some_and(|current| current.same_as(&song));
        song_row(
            ui,
            &song,
            index,
            ctx.covers,
            ctx.cover_requests,
            ctx.actions,
            ctx.compact,
            playing,
        );
    }
    if ctx.lib.songs.len() > total {
        ui.label(
            RichText::new(format!("列表较长，仅显示前 {} 首免费歌曲。", total))
                .size(10.0)
                .color(theme::faint()),
        );
    }
}

fn song_card(
    ui: &mut egui::Ui,
    song: &Song,
    covers: &HashMap<String, Option<TextureHandle>>,
    cover_requests: &mut Vec<(String, String)>,
    actions: &mut Vec<MusicLibraryAction>,
    width: f32,
    playing: bool,
    index: usize,
) {
    let height = width + 86.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click());
    let pointer = ui.ctx().pointer_hover_pos();
    let hovered = response.hovered();
    ui.painter()
        .rect_filled(rect, Rounding::same(12.0), theme::card());
    ui.painter().rect_stroke(
        rect,
        Rounding::same(12.0),
        Stroke::new(
            if playing || hovered { 1.6_f32 } else { 1.0_f32 },
            if playing || hovered {
                theme::accent()
            } else {
                theme::border()
            },
        ),
    );

    let pad = 8.0;
    let inner = rect.shrink(pad);
    let cover_rect = egui::Rect::from_min_size(inner.min, Vec2::new(inner.width(), inner.width()));
    if ui.is_rect_visible(cover_rect) {
        request_cover(song, covers, cover_requests);
    }
    paint_cover(ui, cover_rect, song, covers);
    if playing {
        let badge = egui::Rect::from_min_size(
            cover_rect.left_top() + Vec2::new(7.0, 7.0),
            Vec2::new(48.0, 20.0),
        );
        ui.painter()
            .rect_filled(badge, Rounding::same(8.0), theme::accent());
        ui.painter().text(
            badge.center(),
            egui::Align2::CENTER_CENTER,
            "播放中",
            egui::FontId::proportional(9.5),
            Color32::WHITE,
        );
    }
    if hovered || playing {
        let center = cover_rect.right_bottom() - Vec2::new(18.0, 18.0);
        ui.painter().circle_filled(center, 15.0, theme::accent());
        ui.painter().text(
            center + Vec2::new(1.0, 0.0),
            egui::Align2::CENTER_CENTER,
            "▶",
            egui::FontId::proportional(13.0),
            Color32::WHITE,
        );
    }
    let title = truncate_text(&song.title, if width < 150.0 { 13 } else { 16 });
    ui.painter().text(
        egui::pos2(inner.left(), cover_rect.bottom() + 14.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(11.8),
        theme::text(),
    );
    let subtitle = truncate_text(
        if song.artist.is_empty() {
            "未知歌手"
        } else {
            &song.artist
        },
        if width < 150.0 { 13 } else { 17 },
    );
    ui.painter().text(
        egui::pos2(inner.left(), cover_rect.bottom() + 31.0),
        egui::Align2::LEFT_CENTER,
        subtitle,
        egui::FontId::proportional(9.6),
        theme::faint(),
    );
    ui.painter().text(
        egui::pos2(inner.right(), cover_rect.bottom() + 31.0),
        egui::Align2::RIGHT_CENTER,
        song.duration_text(),
        egui::FontId::proportional(9.2),
        theme::faint(),
    );

    let search_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left(), cover_rect.bottom() + 48.0),
        Vec2::new(78.0, 21.0),
    );
    let search_hovered = hovered
        && pointer
            .map(|pos| search_rect.contains(pos))
            .unwrap_or(false);
    paint_search_pill(ui, search_rect, search_hovered);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        let on_search = response
            .interact_pointer_pos()
            .map(|pos| search_rect.contains(pos))
            .unwrap_or(false);
        if on_search {
            actions.push(MusicLibraryAction::SearchSong(index));
        } else {
            actions.push(MusicLibraryAction::Play(index));
        }
    }
}

fn song_row(
    ui: &mut egui::Ui,
    song: &Song,
    index: usize,
    covers: &HashMap<String, Option<TextureHandle>>,
    cover_requests: &mut Vec<(String, String)>,
    actions: &mut Vec<MusicLibraryAction>,
    compact: bool,
    playing: bool,
) {
    let height = if compact { 62.0 } else { 56.0 };
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        egui::Sense::click(),
    );
    if playing {
        ui.painter()
            .rect_filled(rect, Rounding::same(9.0), theme::accent_soft());
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, Rounding::same(9.0), theme::extreme());
    }
    ui.painter().text(
        egui::pos2(rect.left() + 16.0, rect.center().y),
        egui::Align2::CENTER_CENTER,
        if playing {
            "▶".to_string()
        } else {
            (index + 1).to_string()
        },
        egui::FontId::proportional(10.0),
        if playing {
            theme::accent()
        } else {
            theme::faint()
        },
    );
    let cover_size = if compact { 42.0 } else { 38.0 };
    let cover_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 32.0, rect.center().y - cover_size / 2.0),
        Vec2::splat(cover_size),
    );
    if ui.is_rect_visible(cover_rect) {
        request_cover(song, covers, cover_requests);
    }
    paint_cover(ui, cover_rect, song, covers);

    let search_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 126.0, rect.center().y - 10.0),
        Vec2::new(78.0, 20.0),
    );
    let search_hovered = response.hovered()
        && ui
            .ctx()
            .pointer_hover_pos()
            .map(|pos| search_rect.contains(pos))
            .unwrap_or(false);
    paint_search_pill(ui, search_rect, search_hovered);

    let text_left = cover_rect.right() + 10.0;
    let max_chars = (((search_rect.left() - 10.0 - text_left) / 7.0) as usize).clamp(8, 34);
    ui.painter().text(
        egui::pos2(text_left, rect.center().y - 8.0),
        egui::Align2::LEFT_CENTER,
        truncate_text(&song.title, max_chars),
        egui::FontId::proportional(12.0),
        theme::text(),
    );
    let subtitle = if song.album.is_empty() {
        song.artist.clone()
    } else {
        format!("{} · {}", song.artist, song.album)
    };
    ui.painter().text(
        egui::pos2(text_left, rect.center().y + 9.0),
        egui::Align2::LEFT_CENTER,
        truncate_text(&subtitle, max_chars + 4),
        egui::FontId::proportional(9.6),
        theme::faint(),
    );
    ui.painter().text(
        egui::pos2(rect.right() - 16.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        song.duration_text(),
        egui::FontId::proportional(10.0),
        theme::faint(),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        let on_search = response
            .interact_pointer_pos()
            .map(|pos| search_rect.contains(pos))
            .unwrap_or(false);
        if on_search {
            actions.push(MusicLibraryAction::SearchSong(index));
        } else {
            actions.push(MusicLibraryAction::Play(index));
        }
    }
}

fn search_result_row(
    ui: &mut egui::Ui,
    song: &Song,
    covers: &HashMap<String, Option<TextureHandle>>,
    cover_requests: &mut Vec<(String, String)>,
    actions: &mut Vec<MusicLibraryAction>,
    compact: bool,
    index: usize,
) {
    let height = if compact { 62.0 } else { 56.0 };
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        egui::Sense::click(),
    );
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, Rounding::same(9.0), theme::extreme());
    }
    let cover_size = if compact { 42.0 } else { 38.0 };
    let cover_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 10.0, rect.center().y - cover_size / 2.0),
        Vec2::splat(cover_size),
    );
    if ui.is_rect_visible(cover_rect) {
        request_cover(song, covers, cover_requests);
    }
    paint_cover(ui, cover_rect, song, covers);
    let text_left = cover_rect.right() + 10.0;
    let max_chars = (((rect.right() - 190.0 - text_left) / 7.0) as usize).clamp(8, 40);
    ui.painter().text(
        egui::pos2(text_left, rect.center().y - 8.0),
        egui::Align2::LEFT_CENTER,
        truncate_text(&song.title, max_chars),
        egui::FontId::proportional(12.0),
        theme::text(),
    );
    let subtitle = if song.album.is_empty() {
        song.artist.clone()
    } else {
        format!("{} · {}", song.artist, song.album)
    };
    ui.painter().text(
        egui::pos2(text_left, rect.center().y + 9.0),
        egui::Align2::LEFT_CENTER,
        truncate_text(&subtitle, max_chars + 6),
        egui::FontId::proportional(9.6),
        theme::faint(),
    );
    ui.painter().text(
        egui::pos2(rect.right() - 72.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        song.duration_text(),
        egui::FontId::proportional(9.6),
        theme::faint(),
    );
    let play_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 62.0, rect.center().y - 11.0),
        Vec2::new(52.0, 22.0),
    );
    let hovered_play = response.hovered()
        && ui
            .ctx()
            .pointer_hover_pos()
            .map(|pos| play_rect.contains(pos))
            .unwrap_or(false);
    ui.painter().rect_filled(
        play_rect,
        Rounding::same(11.0),
        if hovered_play {
            theme::accent()
        } else {
            theme::accent_soft()
        },
    );
    ui.painter().text(
        play_rect.center(),
        egui::Align2::CENTER_CENTER,
        "▶ 播放",
        egui::FontId::proportional(9.6),
        if hovered_play {
            Color32::WHITE
        } else {
            theme::accent()
        },
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        actions.push(MusicLibraryAction::PlaySearch(index));
    }
}

fn paint_search_pill(ui: &egui::Ui, rect: egui::Rect, hovered: bool) {
    ui.painter().rect_filled(
        rect,
        Rounding::same(10.0),
        if hovered {
            theme::accent()
        } else {
            theme::accent_soft()
        },
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "全渠道搜歌",
        egui::FontId::proportional(9.2),
        if hovered {
            Color32::WHITE
        } else {
            theme::accent()
        },
    );
}

fn cover_widget(ctx: &mut LibraryCtx, ui: &mut egui::Ui, song: Option<&Song>, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    if let Some(song) = song {
        request_cover(song, ctx.covers, ctx.cover_requests);
    }
    paint_cover(ui, rect, song.unwrap_or(&PLACEHOLDER_SONG), ctx.covers);
}

fn paint_cover(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    song: &Song,
    covers: &HashMap<String, Option<TextureHandle>>,
) {
    let rounding = Rounding::same(10.0);
    let base = theme::accent_deep();
    ui.painter().rect_filled(
        rect,
        rounding,
        Color32::from_rgba_unmultiplied(base.r().max(20), base.g().max(20), base.b().max(20), 230),
    );
    ui.painter().circle_filled(
        rect.center() + Vec2::new(rect.width() * 0.28, -rect.height() * 0.28),
        rect.width() * 0.42,
        Color32::from_rgba_unmultiplied(255, 255, 255, 22),
    );
    let texture = if song.cover.is_empty() {
        None
    } else {
        covers.get(&song.cover).and_then(|value| value.as_ref())
    };
    if let Some(texture) = texture {
        let size = texture.size();
        let uv = cover_uv(size, rect);
        ui.painter().image(texture.id(), rect, uv, Color32::WHITE);
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "♪",
            egui::FontId::proportional((rect.width() * 0.32).clamp(18.0, 34.0)),
            Color32::from_rgba_unmultiplied(255, 255, 255, 190),
        );
    }
    ui.painter()
        .rect_stroke(rect, rounding, Stroke::new(1.0_f32, theme::border()));
}

fn cover_uv(size: [usize; 2], rect: egui::Rect) -> egui::Rect {
    let texture_width = size[0] as f32;
    let texture_height = size[1] as f32;
    if texture_width <= 0.0 || texture_height <= 0.0 {
        return egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    }
    let texture_aspect = texture_width / texture_height;
    let target_aspect = rect.width() / rect.height().max(1.0);
    if texture_aspect > target_aspect {
        let crop = (1.0 - target_aspect / texture_aspect) / 2.0;
        egui::Rect::from_min_max(egui::pos2(crop, 0.0), egui::pos2(1.0 - crop, 1.0))
    } else {
        let crop = (1.0 - texture_aspect / target_aspect) / 2.0;
        egui::Rect::from_min_max(egui::pos2(0.0, crop), egui::pos2(1.0, 1.0 - crop))
    }
}

fn request_cover(
    song: &Song,
    covers: &HashMap<String, Option<TextureHandle>>,
    requests: &mut Vec<(String, String)>,
) {
    if song.cover.is_empty() || covers.contains_key(&song.cover) {
        return;
    }
    if requests.iter().any(|(url, _)| url == &song.cover) {
        return;
    }
    requests.push((
        song.cover.clone(),
        song.provider.cover_referer().to_string(),
    ));
}

fn truncate_text(text: &str, max_chars: usize) -> String {
    let mut chars = text.chars();
    let mut out = String::new();
    for _ in 0..max_chars {
        match chars.next() {
            Some(ch) => out.push(ch),
            None => return out,
        }
    }
    if chars.next().is_some() {
        out.push('…');
    }
    out
}

/// 无歌曲时的占位（只用于绘制空封面）。
static PLACEHOLDER_SONG: Song = Song {
    provider: Provider::Migu,
    id: String::new(),
    song_id: String::new(),
    copyright_id: String::new(),
    title: String::new(),
    artist: String::new(),
    album: String::new(),
    duration: 0,
    cover: String::new(),
    page: String::new(),
};

fn chip(ui: &mut egui::Ui, text: &str, active: bool) -> egui::Response {
    let (fill, color) = if active {
        (theme::accent_soft(), theme::accent())
    } else {
        (theme::extreme(), theme::subtext())
    };
    ui.add(
        egui::Button::new(RichText::new(text).size(10.5).color(color))
            .fill(fill)
            .stroke(Stroke::new(
                1.0_f32,
                if active {
                    theme::accent()
                } else {
                    theme::border()
                },
            ))
            .rounding(Rounding::same(12.0))
            .min_size(Vec2::new(0.0, 24.0)),
    )
}
