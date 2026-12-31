//! Built-in "screen-size adaptation screenshot" feature.（中文说明：屏幕）
//!
//! Launch with `--shots <dir>` and the app will, for a set of device sizes ×（中文说明：设置）
//! tabs, resize its own window, render the real UI, grab the framebuffer via（中文说明：渲染、缓冲）
//! `egui::ViewportCommand::Screenshot`, save a PNG, then exit. This makes it（中文说明：保存、屏幕）
//! easy to review how the responsive layout looks on phone / tablet / desktop（中文说明：表）
//! without manually resizing the window.（中文说明：窗口）

use eframe::egui; // 引入依赖
use std::path::{Path, PathBuf}; // 引入依赖
use std::sync::Arc; // 引入依赖

/// Frames to let the window finish resizing (and thumbnails/textures settle)（中文说明：帧、窗口）
/// before requesting the screenshot.（中文说明：请求、屏幕）
pub const SETTLE_FRAMES: u32 = 14; // 常量 SETTLE_FRAMES

/// 截图等待帧数：默认 14 帧，可用 `WP_SHOT_SETTLE_FRAMES` 调大以等待网络数据。
pub fn settle_frames() -> u32 { // 定义公开函数 settle_frames
    std::env::var("WP_SHOT_SETTLE_FRAMES") // 字段/参数 std
        .ok() // 调用方法 ok
        .and_then(|v| v.trim().parse::<u32>().ok()) // 映射转换值
        .filter(|v| *v > 0) // 按条件过滤
        .unwrap_or(SETTLE_FRAMES) // 调用方法 unwrap_or
} // 结束代码块

pub struct ShotItem { // 定义结构体 ShotItem
    // 结构体 ShotItem
    pub label: String, // 字段 label
    /// Tab index: 0 Library, 1 Slideshow, 2 Online, 3 Settings, 4 About, 5 Web4k.（中文说明：索引）
    pub tab: usize, // 字段 tab
    pub w: f32,        // 字段 w
    pub h: f32,        // 字段 h
} // 块结束

pub struct Shooter { // 定义结构体 Shooter
    // 结构体 Shooter
    pub dir: PathBuf,         // 字段 dir
    pub items: Vec<ShotItem>, // 字段 items
    pub idx: usize,           // 字段 idx
    /// Frames elapsed since the current item's size was applied.（中文说明：帧）
    pub settle: u32, // 字段 settle
    /// Whether a screenshot request is in flight (waiting for the event).（中文说明：事件、请求）
    pub pending: bool, // 字段 pending
    pub saved: Vec<PathBuf>,  // 字段 saved
} // 块结束

impl Shooter { // 实现方法或特征
    // 实现
    pub fn new(dir: PathBuf) -> Self { // 定义公开函数 new
        // 函数 new
        // 覆盖手机 / 平板 / 常见笔记本（1366×768、1536×864）与桌面尺寸，便于核对
        // 「不同尺寸屏幕」下的自适应布局（笔记本逻辑分辨率可能因缩放而更小）。
        let sizes: [(&str, f32, f32); 7] = [ // 绑定变量 sizes
            ("phone", 390.0, 844.0), // 执行语句
            ("phone-420", 420.0, 900.0), // 执行语句
            ("tablet", 834.0, 1112.0), // 执行语句
            ("desktop-1024", 1024.0, 768.0), // 执行语句
            ("laptop", 1366.0, 768.0), // 执行语句
            ("laptop-hd", 1536.0, 864.0), // 执行语句
            ("desktop", 1440.0, 900.0), // 执行语句
        ]; // 执行语句
        // 顺序与 `app::tab_from_index` 一致：0 感知 1 策略 2 面板 3 设备 4 灯效
        // 5 散热 6 本地库 7 轮播 13 在线壁纸 14 Web4K 11 音乐 12 视频
        // 20 电视直播 22 键盘 23 鼠标，默认（超出范围）为网上壁纸库。
        let tabs: [(&str, usize); 23] = [ // 绑定变量 tabs
            ("sense", 0), // 执行语句
            ("policy", 1), // 执行语句
            ("dashboard", 2), // 执行语句
            ("devices", 3), // 执行语句
            ("lighting", 4), // 执行语句
            ("fan", 5), // 执行语句
            ("library", 6), // 执行语句
            ("slideshow", 7), // 执行语句
            ("online", 13), // 执行语句
            ("web4k", 14), // 执行语句
            ("music", 11), // 执行语句
            ("music-library", 21), // 执行语句
            ("video", 12), // 执行语句
            ("settings", 9), // 执行语句
            ("settings-wallpaper", 15), // 执行语句
            ("settings-music", 16), // 执行语句
            ("settings-video", 17), // 执行语句
            ("settings-hardware", 18), // 执行语句
            ("settings-sense", 19), // 执行语句
            ("about", 10), // 执行语句
            ("live", 20), // 执行语句
            ("keyboard", 22), // 执行语句
            ("mouse", 23), // 执行语句
        ]; // 执行语句
        let mut items = Vec::new(); // 声明可变变量 items
        // 可选过滤：`WP_SHOT_SIZES=desktop,laptop` 只截这些尺寸，便于单独核对
        // 某页而不必跑完整组合（默认全跑）。
        let only = std::env::var("WP_SHOT_SIZES") // 绑定变量 only
            .ok() // 调用方法 ok
            .filter(|s| !s.trim().is_empty()); // 按条件过滤
        // 可选过滤：`WP_SHOT_TABS=music-library,music` 只截这些页面。
        let only_tabs = std::env::var("WP_SHOT_TABS") // 绑定变量 only_tabs
            .ok() // 调用方法 ok
            .filter(|s| !s.trim().is_empty()); // 按条件过滤
        for (sname, w, h) in sizes { // 遍历循环
            // 循环
            if let Some(f) = only.as_deref() { // 模式匹配条件分支
                if !f.split(',').any(|s| s.trim() == sname) { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
            } // 结束代码块
            for (tname, tab) in tabs.iter().copied() { // 遍历循环
                if let Some(f) = only_tabs.as_deref() { // 模式匹配条件分支
                    if !f.split(',').any(|s| s.trim() == tname) { // 条件判断
                        continue; // 跳过本轮继续循环
                    } // 结束代码块
                } // 结束代码块
                // 循环
                items.push(ShotItem { // 执行语句
                    // 语句
                    label: format!("{sname}-{tname}"), // 字段 label
                    tab,                               // 语句
                    w,                                 // 语句
                    h,                                 // 语句
                }); // 语句
            } // 块结束
        } // 块结束
        Self { // 构造或分支 Self
            // 语句
            dir,               // 语句
            items,             // 语句
            idx: 0,            // 字段 idx
            settle: 0,         // 字段 settle
            pending: false,    // 字段 pending
            saved: Vec::new(), // 字段 saved
        } // 块结束
    } // 块结束

    /// Built only when the `WP_SHOT_DIR` env var is set (see `main.rs`).（中文说明：设置）
    pub fn from_env() -> Option<Self> { // 定义公开函数 from_env
        // 函数 from_env
        let dir = std::env::var_os("WP_SHOT_DIR")?; // 变量 dir
        Some(Self::new(PathBuf::from(dir))) // 调用 Some
    } // 块结束

    pub fn current(&self) -> Option<&ShotItem> { // 定义公开函数 current
        // 函数 current
        self.items.get(self.idx) // 语句
    } // 块结束

    pub fn finished(&self) -> bool { // 定义公开函数 finished
        // 函数 finished
        self.idx >= self.items.len() // 语句
    } // 块结束

    /// Save the captured frame as `<label>.png`, advancing to the next item.（中文说明：保存、帧）
    pub fn store(&mut self, image: &egui::ColorImage) -> Option<PathBuf> { // 定义公开函数 store
        // 函数 store
        let item = self.items.get(self.idx)?; // 变量 item
        let path = self.dir.join(format!("{}.png", item.label)); // 变量 path
        let [w, h] = image.size; // 语句
        let mut bytes = Vec::with_capacity(w * h * 4); // 变量 bytes
        for px in &image.pixels { // 遍历循环
            // 循环
            bytes.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]); // 语句
        } // 块结束
        let ok = image::save_buffer( // 绑定变量 ok
            // 变量 ok
            &path,                   // 语句
            &bytes,                  // 语句
            w as u32,                // 语句
            h as u32,                // 语句
            image::ColorType::Rgba8, // 字段 image
        ) // 块结束
        .is_ok(); // 语句
        self.idx += 1; // 语句
        self.settle = 0; // 语句
        self.pending = false; // 语句
        if ok { // 条件判断
            // 条件分支
            self.saved.push(path.clone()); // 语句
            Some(path) // 调用 Some
        } else { // 否则分支
            // 语句
            None // 语句
        } // 块结束
    } // 块结束

    /// Write a small text index of everything that was captured.（中文说明：写入、索引）
    pub fn write_manifest(&self) { // 定义公开函数 write_manifest
        // 函数 write_manifest
        let mut lines = vec!["wallpaper-rs adaptation shots".to_string()]; // 变量 lines
        for it in &self.items { // 遍历循环
            // 循环
            lines.push(format!("{}  {}x{}", it.label, it.w, it.h)); // 语句
        } // 块结束
        let _ = std::fs::write(self.dir.join("shots.txt"), lines.join("\n")); // 变量 _
    } // 块结束
} // 块结束

/// Find a screenshot image among this frame's input events.（中文说明：查找、事件）
pub fn take_screenshot(ctx: &egui::Context) -> Option<Arc<egui::ColorImage>> { // 定义公开函数 take_screenshot
    // 函数 take_screenshot
    ctx.input(|i| { // 执行语句
        // 语句
        i.events.iter().find_map(|e| match e { // 执行语句
            // 语句
            egui::Event::Screenshot { image, .. } => Some(image.clone()), // 匹配分支
            _ => None,                                                    // 匹配分支
        }) // 语句
    }) // 语句
} // 块结束

pub fn ensure_dir(dir: &Path) { // 定义公开函数 ensure_dir
    // 函数 ensure_dir
    let _ = std::fs::create_dir_all(dir); // 变量 _
} // 块结束
