//! Bounded background full-disk scan for image files.（中文说明：文件）
//!
//! Scans all fixed drive roots (Windows) while skipping well-known system /（中文说明：窗口）
//! cache directories, collecting up to a cap of images. Results are sent back（中文说明：缓存）
//! over a channel so the UI stays responsive.（中文说明：通道）

use std::path::{Path, PathBuf}; // 引入依赖
use std::sync::mpsc::{channel, Receiver}; // 引入依赖

const FILE_CAP: usize = 3000; // 常量 FILE_CAP
const VISIT_CAP: u64 = 600_000; // 常量 VISIT_CAP
const MIN_BYTES: u64 = 20_000; // 常量 MIN_BYTES
const MAX_DEPTH: usize = 64; // 定义常量 MAX_DEPTH

const SKIP_DIRS: &[&str] = &[ // 定义常量 SKIP_DIRS
    // 常量 SKIP_DIRS
    "windows",                   // 语句
    "program files",             // 语句
    "program files (x86)",       // 语句
    "programdata",               // 语句
    "$recycle.bin",              // 语句
    "system volume information", // 语句
    "node_modules",              // 语句
    ".git",                      // 语句
    "appdata",                   // 语句
    "windows.old",               // 语句
    "recovery",                  // 语句
    "$windows.~bt",              // 语句
    "$windows.~ws",              // 语句
    "config.msi",                // 语句
]; // 语句

/// Start a background scan. When `wallpaper_only` is true, only wallpaper-grade（中文说明：启动）
/// images (see [`crate::wallpaper::thumbs::wallpaper_suitable`]) are returned.（中文说明：表）
pub fn start(wallpaper_only: bool) -> Receiver<Vec<PathBuf>> { // 定义公开函数 start
    // 函数 start
    let (tx, rx) = channel(); // 调用 let
    std::thread::spawn(move || { // 字段/参数 std
        // 调用 spawn
        wp_infra_platform::platform::enter_background_thread(); // 字段/参数 wp_infra_platform
        let mut found: Vec<PathBuf> = Vec::new(); // 变量 found
        let mut visited: u64 = 0; // 变量 visited
        for root in roots() { // 遍历循环
            // 循环
            if found.len() >= FILE_CAP || visited > VISIT_CAP { // 条件判断
                // 条件分支
                break; // 语句
            } // 块结束
            walk(&root, &mut found, &mut visited, 0); // 调用 walk
        } // 块结束
        found.sort(); // 语句
        found.dedup(); // 语句
        if wallpaper_only { // 条件判断
            // 条件分支
            // 视频（动态壁纸）无法用图片头判断尺寸，直接保留。
            found.retain(|p| { // 执行语句
                // 调用 retain
                crate::wallpaper::thumbs::is_video_file(p) // 字段/参数 crate
                    || crate::wallpaper::thumbs::is_wallpaper_file(p) // 执行语句
                // 语句
            }); // 语句
        } // 块结束
        let _ = tx.send(found); // 变量 _
    }); // 语句
    rx // 语句
} // 块结束

#[cfg(windows)] // 语句
fn roots() -> Vec<PathBuf> { // 定义函数 roots
    // 函数 roots
    let mut v = Vec::new(); // 变量 v
    for d in b'A'..=b'Z' { // 遍历循环
        // 循环
        let p = format!("{}:\\", d as char); // 变量 p
        if Path::new(&p).exists() { // 条件判断
            // 条件分支
            v.push(PathBuf::from(p)); // 语句
        } // 块结束
    } // 块结束
    v // 语句
} // 块结束

#[cfg(target_os = "android")] // 条件编译属性
fn roots() -> Vec<PathBuf> { // 定义函数 roots
    // Android's app sandbox cannot usefully walk `/`: most system directories（中文说明）
    // are unreadable, while traversing them consumes VISIT_CAP before the walker（中文说明）
    // reaches shared storage. Scan the user's shared storage directly so local（中文说明）
    // images and MP4 live wallpapers are actually discovered.（中文说明）
    let shared = std::env::var_os("EXTERNAL_STORAGE") // 绑定变量 shared
        .map(PathBuf::from) // 映射转换值
        .unwrap_or_else(|| PathBuf::from("/sdcard")); // 调用方法 unwrap_or_else
    if shared.is_dir() { // 条件判断
        vec![shared] // 执行语句
    } else { // 否则分支
        vec![PathBuf::from("/sdcard")] // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(all(not(windows), not(target_os = "android")))] // 语句
fn roots() -> Vec<PathBuf> { // 定义函数 roots
    // 函数 roots
    let mut v = vec![PathBuf::from("/")]; // 变量 v
    if let Some(h) = std::env::var_os("HOME") { // 模式匹配条件分支
        // 条件分支
        v.push(PathBuf::from(h)); // 语句
    } // 块结束
    v // 语句
} // 块结束

fn walk(dir: &Path, found: &mut Vec<PathBuf>, visited: &mut u64, depth: usize) { // 定义函数 walk
    // 函数 walk
    if found.len() >= FILE_CAP || *visited > VISIT_CAP || depth > MAX_DEPTH { // 条件判断
        // 条件分支
        return; // 返回
    } // 块结束
    let rd = match std::fs::read_dir(dir) { // 绑定变量 rd
        // 变量 rd
        Ok(r) => r,       // 匹配分支
        Err(_) => return, // 匹配分支
    }; // 块结束
    for e in rd.flatten() { // 遍历循环
        // 循环
        *visited += 1; // 语句
        if *visited > VISIT_CAP || found.len() >= FILE_CAP { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let p = e.path(); // 变量 p
        let Ok(ft) = e.file_type() else { // 绑定变量 Ok
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        // 不跟随符号链接 / 目录联接：它们可能指回上层目录，造成无限递归。
        if ft.is_symlink() { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if ft.is_dir() { // 条件判断
            // 条件分支
            let name = p // 变量 name
                .file_name() // 语句
                .map(|s| s.to_string_lossy().to_ascii_lowercase()) // 语句
                .unwrap_or_default(); // 语句
            if SKIP_DIRS.contains(&name.as_str()) { // 条件判断
                // 条件分支
                continue; // 语句
            } // 块结束
            walk(&p, found, visited, depth + 1); // 调用 walk
        } else if ft.is_file() { // 否则若满足条件
            let Ok(md) = e.metadata() else { // 绑定变量 Ok
                continue; // 跳过本轮继续循环
            }; // 结束代码块
            if md.len() < MIN_BYTES || !is_media(&p) { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            // 条件分支
            found.push(p); // 语句
        } // 块结束
    } // 块结束
} // 块结束

/// 图片或视频（动态壁纸）。视频扩展名见 [`crate::wallpaper::thumbs::is_video_file`]。
fn is_media(p: &Path) -> bool { // 定义函数 is_media
    // 函数 is_media
    if crate::wallpaper::thumbs::is_video_file(p) { // 条件判断
        // 条件分支
        return true; // 返回
    } // 块结束
    match p // 模式匹配分支
        .extension() // 调用方法 extension
        .and_then(|s| s.to_str()) // 映射转换值
        .map(|s| s.to_ascii_lowercase()) // 映射转换值
    { // 开始代码块
        // 分支匹配
        Some(ext) => matches!( // 构造有值选项
            // 匹配分支
            ext.as_str(),                                                     // 语句
            "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif" | "tif" | "tiff"  // 语句
        ), // 语句
        None => false, // 匹配分支
    } // 块结束
} // 块结束

#[cfg(test)] // 语句
mod tests { // 声明子模块 tests
    // 模块 tests
    use super::*; // 引入依赖

    #[test] // 语句
    fn walk_filters_size_extension_and_skip_dirs() { // 定义函数 walk_filters_size_extension_and_skip_dirs
        // 函数 walk_filters_size_extension_and_skip_dirs
        let root = std::env::temp_dir().join("wp_diskscan_test"); // 变量 root
        let _ = std::fs::remove_dir_all(&root); // 变量 _
        let big = vec![0u8; (MIN_BYTES + 1024) as usize]; // 变量 big
        let small = vec![0u8; 512]; // 变量 small

        std::fs::create_dir_all(&root).unwrap(); // 调用 create_dir_all
        std::fs::create_dir_all(root.join("sub")).unwrap(); // 调用 create_dir_all
        std::fs::create_dir_all(root.join("node_modules")).unwrap(); // 调用 create_dir_all
        std::fs::write(root.join("a.png"), &big).unwrap(); // found（字段/参数 std）
        std::fs::write(root.join("tiny.png"), &small).unwrap(); // too small -> skip（字段/参数 std）
        std::fs::write(root.join("notes.txt"), &big).unwrap(); // not image -> skip（字段/参数 std）
        std::fs::write(root.join("sub").join("b.jpg"), &big).unwrap(); // recursive -> found（字段/参数 std）
        std::fs::write(root.join("node_modules").join("c.png"), &big).unwrap(); // skipped dir（字段/参数 std）

        let mut found = Vec::new(); // 变量 found
        let mut visited = 0u64; // 变量 visited
        walk(&root, &mut found, &mut visited, 0); // 调用 walk
        found.sort(); // 语句

        let names: Vec<String> = found // 变量 names
            .iter() // 语句
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string()) // 语句
            .collect(); // 语句
        assert!( // 断言校验结果
            names.contains(&"a.png".to_string()), // 执行语句
            "root image should be found" // 执行语句
        ); // 语句
        assert!( // 断言校验结果
            names.contains(&"b.jpg".to_string()), // 执行语句
            "nested image should be found" // 执行语句
        ); // 语句
        assert!( // 断言校验结果
            !names.contains(&"tiny.png".to_string()), // 执行语句
            "undersized file skipped" // 执行语句
        ); // 语句
        assert!( // 断言校验结果
            !names.contains(&"notes.txt".to_string()), // 执行语句
            "non-image skipped" // 执行语句
        ); // 语句
        assert!( // 断言校验结果
            !names.contains(&"c.png".to_string()), // 执行语句
            "node_modules must be skipped" // 执行语句
        ); // 语句

        let _ = std::fs::remove_dir_all(&root); // 变量 _
    } // 块结束
} // 块结束
