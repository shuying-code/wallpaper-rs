//! Background thumbnail decoding with a simple worker thread + channel queue.（中文说明：读取、线程）

use std::collections::HashSet; // 引入依赖
use std::path::{Path, PathBuf}; // 引入依赖
use std::sync::mpsc::{channel, Receiver, Sender}; // 引入依赖
use std::thread; // 引入依赖

pub const THUMB_MAX: u32 = 340; // 常量 THUMB_MAX
/// 允许解码的最大像素数。8K（7680×4320，约 3300 万像素）仍然支持；
/// 更大的图片通常是拼图 / 恶意解压炸弹，老机器解码时很容易 OOM。
const MAX_DECODE_PIXELS: u64 = 64_000_000; // 定义常量 MAX_DECODE_PIXELS
/// 单张图片解码器允许的最大分配量；image crate 默认也是 512 MiB，
/// 这里收紧到 256 MiB，给 2 GB / 4 GB 内存的老设备留出余量。
const MAX_DECODE_ALLOC: u64 = 256 * 1024 * 1024; // 定义常量 MAX_DECODE_ALLOC
const MAX_DECODE_SIDE: u32 = 32_768; // 定义常量 MAX_DECODE_SIDE

// A "wallpaper-grade" image: at least 1280×720 and landscape-ish (aspect ≥ 1.2).（中文说明）
pub const MIN_WALLPAPER_W: u32 = 1280; // 常量 MIN_WALLPAPER_W
pub const MIN_WALLPAPER_H: u32 = 720; // 常量 MIN_WALLPAPER_H

/// Read only the image header to get (width, height) cheaply (no full decode).（中文说明：读取、获取）
pub fn image_dimensions(path: &Path) -> Option<(u32, u32)> { // 定义公开函数 image_dimensions
    // 函数 image_dimensions
    image::ImageReader::open(path) // 调用 open
        .ok()? // 语句
        .with_guessed_format() // 语句
        .ok()? // 语句
        .into_dimensions() // 语句
        .ok() // 语句
} // 块结束

/// Whether an image of size (w,h) is suitable as a desktop wallpaper.（中文说明：表）
pub fn wallpaper_suitable(w: u32, h: u32) -> bool { // 定义公开函数 wallpaper_suitable
    // 函数 wallpaper_suitable
    w >= MIN_WALLPAPER_W && h >= MIN_WALLPAPER_H && (w as u64) * 10 >= (h as u64) * 12 // 执行语句
    // 语句
} // 块结束

/// Convenience: is this file a wallpaper-grade image (reads only the header)?（中文说明：读取、头部）
pub fn is_wallpaper_file(path: &Path) -> bool { // 定义公开函数 is_wallpaper_file
    // 函数 is_wallpaper_file
    match image_dimensions(path) { // 模式匹配分支
        // 分支匹配
        Some((w, h)) => wallpaper_suitable(w, h), // 匹配分支
        None => false,                            // 匹配分支
    } // 块结束
} // 块结束

/// 是否为视频（动态壁纸）文件。这些文件由 `livewall`（mpv，Windows/macOS/Linux）循环
/// 渲染为桌面壁纸，也可以像静态图片一样加入轮播清单。
///
/// 只按扩展名判定：无需预解码即可在扫描 / 过滤时快速区分静态图与视频。
pub fn is_video_file(path: &Path) -> bool { // 定义公开函数 is_video_file
    // 函数 is_video_file
    match path // 模式匹配分支
        .extension() // 调用方法 extension
        .and_then(|s| s.to_str()) // 映射转换值
        .map(|s| s.to_ascii_lowercase()) // 映射转换值
    { // 开始代码块
        // 分支匹配
        Some(ext) => matches!( // 构造有值选项
            // 匹配分支
            ext.as_str(), // 语句
            "mp4" // 执行语句
                | "webm" // 执行语句
                | "mkv" // 执行语句
                | "mov" // 执行语句
                | "m4v" // 执行语句
                | "avi" // 执行语句
                | "wmv" // 执行语句
                | "flv" // 执行语句
                | "ts" // 执行语句
                | "mpg" // 执行语句
                | "mpeg" // 执行语句
                | "ogv" // 执行语句
                | "3gp"  // 语句
        ), // 语句
        None => false, // 匹配分支
    } // 块结束
} // 块结束

pub struct Thumb { // 定义结构体 Thumb
    // 结构体 Thumb
    pub w: usize,      // 字段 w
    pub h: usize,      // 字段 h
    pub rgba: Vec<u8>, // 字段 rgba
} // 块结束

/// Decode an image file, downscaled so its longest side <= `max`.（中文说明：解码、文件）
pub fn load_image(path: &Path, max: u32) -> Option<Thumb> { // 定义公开函数 load_image
    let img = decode_image(path).ok()?; // 绑定变量 img
    let img = img.thumbnail(max, max); // 变量 img
    let rgba = img.to_rgba8(); // 变量 rgba
    let (w, h) = rgba.dimensions(); // 调用 let
    Some(Thumb { // 构造有值选项
        // 调用 Some
        w: w as usize,         // 字段 w
        h: h as usize,         // 字段 h
        rgba: rgba.into_raw(), // 字段 rgba
    }) // 语句
} // 块结束

/// 带尺寸与分配上限的解码入口；所有大图 / 缩略图都应走这里。
pub fn decode_image(path: &Path) -> Result<image::DynamicImage, String> { // 定义公开函数 decode_image
    let (w, h) = // 解构绑定变量
        image_dimensions(path).ok_or_else(|| format!("无法读取图片尺寸：{}", path.display()))?; // 调用 image_dimensions
    if w == 0 || h == 0 || (w as u64).saturating_mul(h as u64) > MAX_DECODE_PIXELS { // 条件判断
        return Err(format!("图片尺寸 {w}×{h} 超过安全上限，已跳过")); // 返回结果
    } // 结束代码块
    let mut reader = image::ImageReader::open(path) // 声明可变变量 reader
        .map_err(|e| format!("打开图片失败：{e}"))? // 错误处理与转换
        .with_guessed_format() // 调用方法 with_guessed_format
        .map_err(|e| format!("识别图片格式失败：{e}"))?; // 错误处理与转换
    let mut limits = image::Limits::default(); // 声明可变变量 limits
    limits.max_image_width = Some(MAX_DECODE_SIDE); // 赋值 limits.max_image_width
    limits.max_image_height = Some(MAX_DECODE_SIDE); // 赋值 limits.max_image_height
    limits.max_alloc = Some(MAX_DECODE_ALLOC); // 赋值 limits.max_alloc
    reader.limits(limits); // 执行语句
    reader.decode().map_err(|e| format!("解码图片失败：{e}")) // 执行语句
} // 结束代码块

pub struct Thumbnailer { // 定义结构体 Thumbnailer
    // 结构体 Thumbnailer
    tx: Sender<(PathBuf, u64)>,                  // 字段 tx
    rx: Receiver<(PathBuf, u64, Option<Thumb>)>, // 字段 rx
    requested: HashSet<PathBuf>,                 // 字段 requested
    /// Bumped on `reset()`. Results tagged with an older generation are dropped（中文说明）
    /// so thumbnails queued before a folder change / full-disk scan can never（中文说明）
    /// pollute the new list's texture cache.（中文说明：缓存）
    generation: u64, // 字段 generation
} // 块结束

impl Thumbnailer { // 实现方法或特征
    // 实现
    pub fn new() -> Self { // 定义公开函数 new
        // 函数 new
        let (tx, rx_req) = channel::<(PathBuf, u64)>(); // 调用 let
        let (tx_res, rx) = channel::<(PathBuf, u64, Option<Thumb>)>(); // 调用 let
        thread::spawn(move || { // 字段/参数 thread
            // 调用 spawn
            wp_infra_platform::platform::enter_background_thread(); // 字段/参数 wp_infra_platform
            while let Ok((p, gen)) = rx_req.recv() { // 模式匹配循环
                // 循环
                let t = load_image(&p, THUMB_MAX); // 变量 t
                if tx_res.send((p, gen, t)).is_err() { // 条件判断
                    // 条件分支
                    break; // 语句
                } // 块结束
            } // 块结束
        }); // 语句
        Self { // 构造或分支 Self
            // 语句
            tx,                        // 语句
            rx,                        // 语句
            requested: HashSet::new(), // 字段 requested
            generation: 0,             // 字段 generation
        } // 块结束
    } // 块结束

    pub fn request(&mut self, p: &Path) { // 定义公开函数 request
        // 函数 request
        if self.requested.insert(p.to_path_buf()) { // 条件判断
            // 条件分支
            let _ = self.tx.send((p.to_path_buf(), self.generation)); // 变量 _
        } // 块结束
    } // 块结束

    pub fn is_requested(&self, p: &Path) -> bool { // 定义公开函数 is_requested
        // 函数 is_requested
        self.requested.contains(p) // 语句
    } // 块结束

    /// Allow a path to be requested again (used by LRU texture-cache eviction so（中文说明：供调用、缓存）
    /// cards that scroll back into view are re-decoded instead of stuck loading).（中文说明）
    pub fn forget(&mut self, p: &Path) { // 定义公开函数 forget
        // 函数 forget
        self.requested.remove(p); // 语句
    } // 块结束

    pub fn reset(&mut self) { // 定义公开函数 reset
        // 函数 reset
        self.requested.clear(); // 语句
        self.generation = self.generation.wrapping_add(1); // 语句
    } // 块结束

    /// Non-blocking drain of finished thumbnails. Results produced before the（中文说明）
    /// last `reset()` are discarded.（中文说明）
    pub fn poll(&mut self) -> Vec<(PathBuf, Option<Thumb>)> { // 定义公开函数 poll
        // 函数 poll
        let mut v = Vec::new(); // 变量 v
        while let Ok((p, gen, t)) = self.rx.try_recv() { // 模式匹配循环
            // 循环
            if gen == self.generation { // 条件判断
                // 条件分支
                v.push((p, t)); // 语句
            } // 块结束
        } // 块结束
        v // 语句
    } // 块结束
} // 块结束

/// 大图预览的后台解码器（库/轮播「当前壁纸」大图、网上壁纸库详情大图）。
///
/// 解码一张 4K 级 JPEG/PNG 是纯 CPU 重活；之前它在 UI 线程里同步进行，是「点击
/// 浏览时窗口未响应 / 卡顿」的主因。这里放到后台线程串行解码，UI 只负责在结果
/// 就绪后上传纹理。
pub struct Previewer { // 定义结构体 Previewer
    // 结构体 Previewer
    tx: Sender<(PathBuf, u32)>,                  // 字段 tx
    rx: Receiver<(PathBuf, u32, Option<Thumb>)>, // 字段 rx
    requested: HashSet<(PathBuf, u32)>,          // 字段 requested
} // 块结束

impl Previewer { // 实现方法或特征
    // 实现
    pub fn new() -> Self { // 定义公开函数 new
        // 函数 new
        let (tx, rx_req) = channel::<(PathBuf, u32)>(); // 调用 let
        let (tx_res, rx) = channel::<(PathBuf, u32, Option<Thumb>)>(); // 调用 let
        thread::spawn(move || { // 字段/参数 thread
            // 调用 spawn
            wp_infra_platform::platform::enter_background_thread(); // 字段/参数 wp_infra_platform
            while let Ok((p, max)) = rx_req.recv() { // 模式匹配循环
                // 循环
                let t = load_image(&p, max); // 变量 t
                if tx_res.send((p, max, t)).is_err() { // 条件判断
                    // 条件分支
                    break; // 语句
                } // 块结束
            } // 块结束
        }); // 语句
        Self { // 构造或分支 Self
            // 语句
            tx,                        // 语句
            rx,                        // 语句
            requested: HashSet::new(), // 字段 requested
        } // 块结束
    } // 块结束

    /// 请求解码 `p`（最长边 <= `max`）。同一 (路径, 尺寸) 只排队一次。
    pub fn request(&mut self, p: &Path, max: u32) { // 定义公开函数 request
        // 函数 request
        if self.requested.insert((p.to_path_buf(), max)) { // 条件判断
            // 条件分支
            let _ = self.tx.send((p.to_path_buf(), max)); // 变量 _
        } // 块结束
    } // 块结束

    /// 允许同一路径重新排队（例如海报生成后内容有更新）。
    pub fn forget(&mut self, p: &Path, max: u32) { // 定义公开函数 forget
        // 函数 forget
        self.requested.remove(&(p.to_path_buf(), max)); // 语句
    } // 块结束

    /// 非阻塞取出已完成的结果 `(路径, 尺寸, 解码结果)`。
    pub fn poll(&mut self) -> Vec<(PathBuf, u32, Option<Thumb>)> { // 定义公开函数 poll
        // 函数 poll
        let mut v = Vec::new(); // 变量 v
        while let Ok(r) = self.rx.try_recv() { // 模式匹配循环
            // 循环
            v.push(r); // 语句
        } // 块结束
        v // 语句
    } // 块结束
} // 块结束

#[cfg(test)] // 语句
mod tests { // 声明子模块 tests
    // 模块 tests
    use super::*; // 引入依赖

    #[test] // 语句
    fn reset_drops_stale_generation() { // 定义函数 reset_drops_stale_generation
        // 函数 reset_drops_stale_generation
        // Build a thumbnailer, request a path at generation 0, then reset.（中文说明：构建、请求）
        let mut t = Thumbnailer::new(); // 变量 t
                                        // Force a known generation bump without any worker activity.（中文说明）
        t.reset(); // 语句
        assert_eq!(t.generation, 1); // 语句
                                     // A path requested at gen 1 is tracked; forgetting allows re-request.（中文说明：请求、路径）
        let p = Path::new("nonexistent.png"); // 变量 p
        t.request(p); // 语句
        assert!(t.is_requested(p)); // 语句
        t.forget(p); // 语句
        assert!(!t.is_requested(p)); // 语句
    } // 块结束

    #[test] // 语句
    fn wallpaper_suitability_rules() { // 定义函数 wallpaper_suitability_rules
        // 函数 wallpaper_suitability_rules
        assert!(wallpaper_suitable(1920, 1080)); // 语句
        assert!(wallpaper_suitable(3840, 2160)); // 语句
        assert!(wallpaper_suitable(1280, 720)); // 语句
        assert!(!wallpaper_suitable(256, 256)); // icon（断言校验结果）
        assert!(!wallpaper_suitable(800, 1400)); // portrait doc thumb（断言校验结果）
        assert!(!wallpaper_suitable(1024, 768)); // below min width（断言校验结果）
        assert!(!wallpaper_suitable(1080, 1920)); // portrait（断言校验结果）
    } // 块结束

    #[test] // 语句
    fn is_wallpaper_file_by_header() { // 定义函数 is_wallpaper_file_by_header
        // 函数 is_wallpaper_file_by_header
        let dir = std::env::temp_dir().join("wp_suit_test"); // 变量 dir
        std::fs::create_dir_all(&dir).unwrap(); // 调用 create_dir_all
        let big = dir.join("big.png"); // 变量 big
        let small = dir.join("icon.png"); // 变量 small
        image::RgbaImage::new(1920, 1080).save(&big).unwrap(); // 调用 new
        image::RgbaImage::new(64, 64).save(&small).unwrap(); // 调用 new
        assert!(is_wallpaper_file(&big), "1920x1080 should qualify"); // 语句
        assert!(!is_wallpaper_file(&small), "64x64 icon should be filtered"); // 语句
        let _ = std::fs::remove_dir_all(&dir); // 变量 _
    } // 块结束

    #[test] // 语句
    fn video_detected_by_extension() { // 定义函数 video_detected_by_extension
        // 函数 video_detected_by_extension
        assert!(is_video_file(Path::new("a.mp4"))); // 语句
        assert!(is_video_file(Path::new("C:/x/B.MP4"))); // 大小写不敏感
        assert!(is_video_file(Path::new("clip.webm"))); // 语句
        assert!(!is_video_file(Path::new("photo.jpg"))); // 语句
        assert!(!is_video_file(Path::new("noext"))); // 语句
    } // 块结束

    #[test] // 语句
    fn previewer_decodes_off_thread() { // 定义函数 previewer_decodes_off_thread
        // 函数 previewer_decodes_off_thread
        let dir = std::env::temp_dir().join("wp_preview_test"); // 变量 dir
        std::fs::create_dir_all(&dir).unwrap(); // 调用 create_dir_all
        let p = dir.join("p.png"); // 变量 p
        image::RgbaImage::new(64, 48).save(&p).unwrap(); // 调用 new
        let mut pv = Previewer::new(); // 变量 pv
        pv.request(&p, 128); // 调用 request
        let mut got = false; // 变量 got
        for _ in 0..200 { // 遍历循环
            // 循环
            if let Some((path, _max, Some(t))) = pv.poll().into_iter().next() { // 模式匹配条件分支
                // 条件分支
                assert_eq!(path, p); // 语句
                assert!(t.w > 0 && t.h > 0 && t.w <= 128 && t.h <= 128); // 语句
                got = true; // 语句
                break; // 语句
            } // 块结束
            std::thread::sleep(std::time::Duration::from_millis(10)); // 调用 sleep
        } // 块结束
        assert!(got, "previewer should decode the requested image"); // 语句
        let _ = std::fs::remove_dir_all(&dir); // 变量 _
    } // 块结束
} // 块结束
