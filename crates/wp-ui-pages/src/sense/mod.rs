//! 智能感知 / 锁屏策略两页的共享上下文与小部件。

pub mod monitor; // 声明子模块 monitor
pub mod policy; // 声明子模块 policy

use wp_ui_kit::kit as ui_kit; // 引入模块 wp_ui_kit::kit as ui_kit
use wp_ui_kit::theme; // 引入模块 wp_ui_kit::theme
use eframe::egui; // 引入模块 eframe::egui
use egui::{Align, Color32, Id, Layout, Response, RichText, Stroke, Ui, Vec2}; // 引入模块 egui::

/// 两页共用的上下文（只读快照 + 可写配置 + 动作队列）。
pub struct SenseCtx<'a> { // 定义结构体 SenseCtx
    pub view: &'a crate::SenseView, // 字段/参数 view
    pub cfg: &'a mut wp_domain::config::SenseCfg, // 字段/参数 cfg
    pub actions: &'a mut Vec<crate::PageAction>, // 字段/参数 actions
    pub compact: bool, // 字段/参数 compact
} // 结束代码块

/// 「离开判定」分段组的候选秒数，顺序与 UI 一致。
pub const AWAY_STEPS: [u32; 4] = [10, 30, 60, 180]; // 定义常量 AWAY_STEPS

/// 双栏骨架：宽屏左右分栏，窄屏单列堆叠。
///
/// `body` 会被调用两次（先左栏，后右栏）；`right` 为真时画右栏。
/// 之所以传一个闭包而不是两个，是为了让调用方只捕获一次 `&mut SenseCtx`。
pub fn two_col( // 定义公开函数 two_col
    ui: &mut Ui, // 字段/参数 ui
    compact: bool, // 字段/参数 compact
    ratio: f32, // 字段/参数 ratio
    gap: f32, // 字段/参数 gap
    mut body: impl FnMut(&mut Ui, bool), // 执行语句
) -> bool { // 执行语句
    if !compact && ui.available_width() > 980.0 { // 条件判断
        let w = ui.available_width(); // 绑定变量 w
        let left_w = ((w - gap) * ratio).max(260.0); // 绑定变量 left_w
        let right_w = (w - gap - left_w).max(260.0); // 绑定变量 right_w
        ui.horizontal_top(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = gap; // 赋值 ui.spacing_mut().item...
            // `set_width` 是必须的：top_down 子 Ui 否则会收缩到内容宽度，
            // 后续兄弟项就按内容宽排版，整页会塌成一条窄柱。
            ui.allocate_ui_with_layout( // 执行语句
                Vec2::new(left_w, 0.0), // 执行语句
                Layout::top_down(Align::Min), // 执行语句
                |ui| { // 执行语句
                    ui.set_width(left_w); // 执行语句
                    body(ui, false); // 调用 body
                }, // 结束代码块
            ); // 执行语句
            ui.allocate_ui_with_layout( // 执行语句
                Vec2::new(right_w, 0.0), // 执行语句
                Layout::top_down(Align::Min), // 执行语句
                |ui| { // 执行语句
                    ui.set_width(right_w); // 执行语句
                    body(ui, true); // 调用 body
                }, // 结束代码块
            ); // 执行语句
        }); // 结束代码块
        true // 布尔常量值
    } else { // 否则分支
        body(ui, false); // 调用 body
        ui.add_space(12.0); // 执行语句
        body(ui, true); // 调用 body
        false // 布尔常量值
    } // 结束代码块
} // 结束代码块

/// 页头：左标题，右状态胶囊。
pub fn header(ui: &mut Ui, title: &str, subtitle: &str, pill: &str, pill_color: Color32) { // 定义公开函数 header
    ui.horizontal(|ui| { // 执行语句
        ui_kit::page_title(ui, title, subtitle); // 字段/参数 ui_kit
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { // 执行语句
            ui_kit::status_pill(ui, pill, pill_color); // 字段/参数 ui_kit
        }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

/// 页头总开关：打开 / 关闭整个智能感知。实际的后台启停与清理由 App 统一处理。
pub fn master_switch(ui: &mut Ui, ctx: &mut SenseCtx) { // 定义公开函数 master_switch
    let mut on = ctx.cfg.enable; // 声明可变变量 on
    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
        ctx.actions // 执行语句
            .push(crate::PageAction::SetSenseEnabled( // 追加元素
                on, // 传入或列举 on
            )); // 执行语句
    } // 结束代码块
    ui.label( // 执行语句
        RichText::new(if on { // 执行语句
            "总开关已开" // 执行语句
        } else { // 否则分支
            "总开关已关" // 执行语句
        }) // 结束代码块
        .size(9.5) // 调用方法 size
        .color(if on { theme::accent() } else { theme::faint() }), // 调用方法 color
    ); // 执行语句
} // 结束代码块

/// 「左说明 + 右控件」的设置行；控件区宽度随窗口收敛。
pub fn setting_row( // 定义公开函数 setting_row
    ui: &mut Ui, // 字段/参数 ui
    title: &str, // 字段/参数 title
    desc: &str, // 字段/参数 desc
    control_w: f32, // 字段/参数 control_w
    control: impl FnOnce(&mut Ui), // 字段/参数 control
) { // 执行语句
    let total = ui.available_width(); // 绑定变量 total
    let cw = control_w.min(total * 0.62).max(48.0); // 绑定变量 cw
    ui.horizontal_top(|ui| { // 执行语句
        ui.spacing_mut().item_spacing.x = 10.0; // 赋值 ui.spacing_mut().item...
        ui.allocate_ui_with_layout( // 执行语句
            Vec2::new((total - cw - 10.0).max(80.0), 0.0), // 执行语句
            Layout::top_down(Align::Min), // 执行语句
            |ui| { // 执行语句
                ui.set_width((total - cw - 10.0).max(80.0)); // 执行语句
                ui.label( // 执行语句
                    RichText::new(title) // 执行语句
                        .size(11.5) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                if !desc.is_empty() { // 条件判断
                    ui.label(RichText::new(desc).size(9.5).color(theme::faint())); // 执行语句
                } // 结束代码块
            }, // 结束代码块
        ); // 执行语句
        ui.allocate_ui_with_layout( // 执行语句
            Vec2::new(cw, 0.0), // 执行语句
            Layout::right_to_left(Align::Center), // 执行语句
            |ui| { // 执行语句
                ui.set_width(cw); // 执行语句
                control(ui); // 调用 control
            }, // 结束代码块
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

/// 前置开关的一行 KV（用于「隐私与冲突」）。
pub fn switch_row(ui: &mut Ui, on: &mut bool, key: &str, value: &str, value_color: Color32) { // 定义公开函数 switch_row
    ui.horizontal(|ui| { // 执行语句
        ui.spacing_mut().item_spacing.x = 10.0; // 赋值 ui.spacing_mut().item...
        ui_kit::switch(ui, on); // 字段/参数 ui_kit
        let w = ui.available_width(); // 绑定变量 w
        ui.allocate_ui_with_layout( // 执行语句
            Vec2::new(w, 20.0), // 执行语句
            Layout::left_to_right(Align::Center), // 执行语句
            |ui| { // 执行语句
                ui.set_width(w); // 执行语句
                ui_kit::kv_row(ui, key, value, value_color); // 字段/参数 ui_kit
            }, // 结束代码块
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

/// 居中的小标签（`vertical_centered` 里的 `Frame` 会撑满整行）。
pub fn badge_centered(ui: &mut Ui, text: &str, fill: Color32, color: Color32) { // 定义公开函数 badge_centered
    let w = ui // 绑定变量 w
        .painter() // 调用方法 painter
        .layout_no_wrap(text.to_string(), egui::FontId::proportional(10.5), color) // 调用方法 layout_no_wrap
        .size() // 调用方法 size
        .x // 调用方法 x
        + 14.0; // 执行语句
    ui.horizontal(|ui| { // 执行语句
        let pad = ((ui.available_width() - w) / 2.0).max(0.0); // 绑定变量 pad
        ui.add_space(pad); // 执行语句
        ui_kit::badge(ui, text, fill, color); // 字段/参数 ui_kit
    }); // 结束代码块
} // 结束代码块

/// 只读勾选项。
pub fn check_item(ui: &mut Ui, done: bool, text: &str, color: Color32) { // 定义公开函数 check_item
    ui.horizontal(|ui| { // 执行语句
        ui.spacing_mut().item_spacing.x = 7.0; // 赋值 ui.spacing_mut().item...
        // 字体里没有稳定的 ✔ / ○ 字形（缺字形会画成方框），直接自绘。
        let (r, _) = ui.allocate_exact_size(Vec2::splat(11.0), egui::Sense::hover()); // 解构绑定变量
        let c = r.center(); // 绑定变量 c
        if done { // 条件判断
            let p = ui.painter(); // 绑定变量 p
            p.line_segment( // 执行语句
                [ // 开始代码块
                    egui::pos2(c.x - 3.6, c.y + 0.2), // 字段/参数 egui
                    egui::pos2(c.x - 1.0, c.y + 2.7), // 字段/参数 egui
                ], // 结束代码块
                Stroke::new(1.5_f32, color), // 执行语句
            ); // 执行语句
            p.line_segment( // 执行语句
                [ // 开始代码块
                    egui::pos2(c.x - 1.0, c.y + 2.7), // 字段/参数 egui
                    egui::pos2(c.x + 3.8, c.y - 3.0), // 字段/参数 egui
                ], // 结束代码块
                Stroke::new(1.5_f32, color), // 执行语句
            ); // 执行语句
        } else { // 否则分支
            ui.painter() // 执行语句
                .circle_stroke(c, 3.4, Stroke::new(1.1_f32, color)); // 调用方法 circle_stroke
        } // 结束代码块
        ui.label(RichText::new(text).size(10.0).color(if done { // 执行语句
            theme::subtext() // 字段/参数 theme
        } else { // 否则分支
            theme::faint() // 字段/参数 theme
        })); // 执行语句
    }); // 结束代码块
} // 结束代码块

/// 当前无法判定的前置条件：画「—」而不是空心圆，避免被读成「未通过」。
pub fn pending_item(ui: &mut Ui, text: &str) { // 定义公开函数 pending_item
    ui.horizontal(|ui| { // 执行语句
        ui.spacing_mut().item_spacing.x = 7.0; // 赋值 ui.spacing_mut().item...
        ui.label(RichText::new("—").size(10.0).color(theme::faint())); // 执行语句
        ui.label(RichText::new(text).size(10.0).color(theme::faint())); // 执行语句
    }); // 结束代码块
} // 结束代码块

/// 分段组宽度（用于手动右对齐，保持选项从左到右的阅读顺序）。
pub fn segments_width(ui: &Ui, options: &[&str]) -> f32 { // 定义公开函数 segments_width
    let cells: f32 = options // 绑定变量 cells
        .iter() // 调用方法 iter
        .map(|t| { // 映射转换值
            let w = ui // 绑定变量 w
                .painter() // 调用方法 painter
                .layout_no_wrap( // 调用方法 layout_no_wrap
                    (*t).to_string(), // 执行语句
                    egui::FontId::proportional(11.5), // 字段/参数 egui
                    theme::text(), // 字段/参数 theme
                ) // 结束代码块
                .size() // 调用方法 size
                .x // 调用方法 x
                + 20.0; // 执行语句
            w.max(38.0) // 执行语句
        }) // 结束代码块
        .sum(); // 调用方法 sum
    cells + 4.0 + 2.0 * options.len().saturating_sub(1) as f32 // 执行语句
} // 结束代码块

/// 右对齐时使用的固定宽度分段组。
///
/// `setting_row` 的控件区是 `right_to_left`，`ui_kit::segmented` 会沿用该方向
/// 从而把选项倒序；这里开一个 `left_to_right` 子 Ui 保持阅读顺序。
pub fn segmented_right(ui: &mut Ui, options: &[&str], selected: usize) -> Option<usize> { // 定义公开函数 segmented_right
    let w = segments_width(ui, options); // 绑定变量 w
    let avail = ui.available_width(); // 绑定变量 avail
    if avail > w { // 条件判断
        ui.add_space(avail - w); // 执行语句
    } // 结束代码块
    segmented_ltr(ui, options, selected, w) // 调用 segmented_ltr
} // 结束代码块

/// 固定宽度的分段组。
///
/// `ui_kit::segmented` 内部沿用父 Ui 的排版方向：在 `right_to_left` 布局里
/// 选项会被倒序并且溢出右边。这里显式开一个从左到右的子 Ui 固定阅读顺序。
pub fn segmented_ltr(ui: &mut Ui, options: &[&str], selected: usize, width: f32) -> Option<usize> { // 定义公开函数 segmented_ltr
    ui.allocate_ui_with_layout( // 执行语句
        Vec2::new(width, 26.0), // 执行语句
        Layout::left_to_right(Align::Center), // 执行语句
        |ui| { // 执行语句
            ui.set_width(width); // 执行语句
            ui_kit::segmented(ui, options, selected) // 字段/参数 ui_kit
        }, // 结束代码块
    ) // 结束代码块
    .inner // 调用方法 inner
} // 结束代码块

/// 右对齐的分段组（父 Ui 必须是 `top_down` 或 `left_to_right`）。
pub fn right_segmented(ui: &mut Ui, options: &[&str], selected: usize) -> Option<usize> { // 定义公开函数 right_segmented
    let w = segments_width(ui, options); // 绑定变量 w
    ui.add_space((ui.available_width() - w).max(0.0)); // 执行语句
    segmented_ltr(ui, options, selected, w) // 调用 segmented_ltr
} // 结束代码块

/// 记忆型布尔（本地偏好，写进 egui 的 `IdTypeMap`，不落盘）。
pub fn mem_bool(ui: &mut Ui, key: &str, default: bool) -> bool { // 定义公开函数 mem_bool
    ui.data(|d| d.get_temp::<bool>(Id::new(("sense.mem", key)))) // 执行语句
        .unwrap_or(default) // 调用方法 unwrap_or
} // 结束代码块

pub fn set_mem_bool(ui: &mut Ui, key: &str, value: bool) { // 定义公开函数 set_mem_bool
    ui.data_mut(|d| d.insert_temp(Id::new(("sense.mem", key)), value)); // 执行语句
} // 结束代码块

/// 绑定到本地偏好的开关。
pub fn mem_switch(ui: &mut Ui, key: &str, default: bool) -> bool { // 定义公开函数 mem_switch
    let mut on = mem_bool(ui, key, default); // 声明可变变量 on
    ui_kit::switch(ui, &mut on); // 字段/参数 ui_kit
    set_mem_bool(ui, key, on); // 调用 set_mem_bool
    on // 执行语句
} // 结束代码块

/// 闪一下提示（秒），用于「必须保留锁屏」。
pub fn flash(ui: &mut Ui, key: &str, secs: f64) { // 定义公开函数 flash
    let now = ui.input(|i| i.time); // 绑定变量 now
    ui.data_mut(|d| d.insert_temp(Id::new(("sense.flash", key)), now + secs)); // 执行语句
} // 结束代码块

pub fn flashing(ui: &mut Ui, key: &str) -> bool { // 定义公开函数 flashing
    let now = ui.input(|i| i.time); // 绑定变量 now
    ui.data(|d| d.get_temp::<f64>(Id::new(("sense.flash", key)))) // 执行语句
        .map(|t| now < t) // 映射转换值
        .unwrap_or(false) // 调用方法 unwrap_or
} // 结束代码块

/// 在场时长：`52` / `1.2` 这类数字（单位由调用方给 `min`）。
///
/// 不足一分钟给秒数，其余给分钟（带一位小数，避免「52 min」掩盖 52.5）。
pub fn fmt_minutes(d: std::time::Duration) -> String { // 定义公开函数 fmt_minutes
    let s = d.as_secs(); // 绑定变量 s
    if s >= 60 { // 条件判断
        let m = s as f32 / 60.0; // 绑定变量 m
        if (m - m.round()).abs() < 0.05 { // 条件判断
            format!("{}", m.round() as u64) // 格式化字符串
        } else { // 否则分支
            format!("{:.1}", m) // 格式化字符串
        } // 结束代码块
    } else { // 否则分支
        format!("{}", s) // 格式化字符串
    } // 结束代码块
} // 结束代码块

/// 同上，但带单位（`52m` / `18s`），用于一行式文案。
pub fn fmt_duration(d: std::time::Duration) -> String { // 定义公开函数 fmt_duration
    if d.as_secs() >= 60 { // 条件判断
        format!("{}m", fmt_minutes(d)) // 格式化字符串
    } else { // 否则分支
        format!("{}s", d.as_secs()) // 格式化字符串
    } // 结束代码块
} // 结束代码块

/// 「离开判定」秒数 → 分段下标。
pub fn away_index(secs: u32) -> usize { // 定义公开函数 away_index
    AWAY_STEPS // 执行语句
        .iter() // 调用方法 iter
        .enumerate() // 调用方法 enumerate
        .min_by_key(|(_, v)| (**v as i64 - secs as i64).abs()) // 调用方法 min_by_key
        .map(|(i, _)| i) // 映射转换值
        .unwrap_or(1) // 调用方法 unwrap_or
} // 结束代码块

/// 撑满宽度的主按钮。
pub fn wide_primary(ui: &mut Ui, text: &str, danger: bool, width: f32) -> Response { // 定义公开函数 wide_primary
    let fill = if danger { // 绑定变量 fill
        theme::danger() // 字段/参数 theme
    } else { // 否则分支
        theme::accent() // 字段/参数 theme
    }; // 结束代码块
    ui.add( // 执行语句
        egui::Button::new( // 字段/参数 egui
            RichText::new(text) // 执行语句
                .size(11.5) // 调用方法 size
                .strong() // 调用方法 strong
                .color(Color32::WHITE), // 调用方法 color
        ) // 结束代码块
        .fill(fill) // 调用方法 fill
        .rounding(egui::Rounding::same(ui_kit::CTL_R)) // 调用方法 rounding
        .min_size(Vec2::new(width, 30.0)), // 调用方法 min_size
    ) // 结束代码块
} // 结束代码块

/// 撑满宽度的次按钮。
pub fn wide_ghost(ui: &mut Ui, text: &str, width: f32) -> Response { // 定义公开函数 wide_ghost
    ui.add( // 执行语句
        egui::Button::new(RichText::new(text).size(11.5).color(theme::text())) // 字段/参数 egui
            .fill(theme::card()) // 调用方法 fill
            .stroke(Stroke::new(1.0_f32, theme::border2())) // 调用方法 stroke
            .rounding(egui::Rounding::same(ui_kit::CTL_R)) // 调用方法 rounding
            .min_size(Vec2::new(width, 30.0)), // 调用方法 min_size
    ) // 结束代码块
} // 结束代码块
