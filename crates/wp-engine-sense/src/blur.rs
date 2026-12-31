//! 离开时虚化壁纸：真的把当前桌面壁纸换成一张模糊版本。
//!
//! 实现是「降采样 → 放大」的方框模糊近似，纯 CPU、无新依赖；结果写进配置目录，
//! 离开时设为壁纸，人回来再还原原图。因为要读写图片，全部在后台线程执行。

use wp_engine_wallpaper::wallpaper::Fit; // 引入模块 wp_engine_wallpaper::wallpaper::Fit
use image::{imageops, RgbaImage}; // 引入模块 image::
use std::path::{Path, PathBuf}; // 引入模块 std::path::

fn blurred_path() -> PathBuf { // 定义函数 blurred_path
    wp_domain::config::config_dir().join("sense-blur.png") // 字段/参数 wp_domain
} // 结束代码块

/// 生成模糊图（缩到 1/N 再插值放大，等价于大半径方框模糊）。
pub fn make_blurred(src: &Path, out: &Path, factor: u32) -> Result<(), String> { // 定义公开函数 make_blurred
    let img = wp_engine_wallpaper::wallpaper::thumbs::decode_image(src) // 绑定变量 img
        .map_err(|e| format!("读取壁纸失败：{e}"))?; // 错误处理与转换
    let rgba: RgbaImage = img.to_rgba8(); // 绑定变量 rgba
    let (iw, ih) = rgba.dimensions(); // 解构绑定变量
    let (w, h) = blur_output_size(iw, ih); // 解构绑定变量
    if w < 4 || h < 4 { // 条件判断
        return Err("壁纸尺寸过小，跳过虚化".to_string()); // 返回结果
    } // 结束代码块
    let rgba = if (w, h) == (iw, ih) { // 绑定变量 rgba
        rgba // 执行语句
    } else { // 否则分支
        imageops::resize(&rgba, w, h, imageops::FilterType::Triangle) // 字段/参数 imageops
    }; // 结束代码块
    let (w, h) = rgba.dimensions(); // 解构绑定变量
    let f = factor.clamp(2, 64); // 绑定变量 f
    let (sw, sh) = ((w / f).max(1), (h / f).max(1)); // 解构绑定变量
    let small = imageops::resize(&rgba, sw, sh, imageops::FilterType::Triangle); // 绑定变量 small
    // 再模糊一次，避免放大后的块状边缘。
    let small = imageops::blur(&small, (f as f32 / 3.0).max(1.0)); // 绑定变量 small
    let big = imageops::resize(&small, w, h, imageops::FilterType::Triangle); // 绑定变量 big
    if let Some(dir) = out.parent() { // 模式匹配条件分支
        let _ = std::fs::create_dir_all(dir); // 绑定变量 _
    } // 结束代码块
    big.save(out).map_err(|e| format!("写入模糊图失败：{e}"))?; // 错误向上传播
    Ok(()) // 返回成功结果
} // 结束代码块

/// 模糊图本身会被大幅降采样，输出无需维持 8K 原尺寸；限制到 2560 像素
/// 可显著降低老机器的内存峰值与写盘/再次设为壁纸的开销。
fn blur_output_size(w: u32, h: u32) -> (u32, u32) { // 定义函数 blur_output_size
    const MAX_SIDE: u32 = 2560; // 定义常量 MAX_SIDE
    let longest = w.max(h); // 绑定变量 longest
    if longest <= MAX_SIDE { // 条件判断
        return (w.max(1), h.max(1)); // 返回结果
    } // 结束代码块
    let scale = MAX_SIDE as f64 / longest as f64; // 绑定变量 scale
    ( // 开始代码块
        ((w as f64 * scale).round() as u32).max(1), // 执行语句
        ((h as f64 * scale).round() as u32).max(1), // 执行语句
    ) // 结束代码块
} // 结束代码块

/// 后台虚化：生成 + 设为壁纸。返回 `Ok(原壁纸路径)`，用于还原。
pub fn apply_async(src: PathBuf) -> std::sync::mpsc::Receiver<Result<PathBuf, String>> { // 定义公开函数 apply_async
    let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
    std::thread::spawn(move || { // 字段/参数 std
        wp_infra_platform::platform::enter_background_thread(); // 字段/参数 wp_infra_platform
        let out = blurred_path(); // 绑定变量 out
        let res = make_blurred(&src, &out, 14).and_then(|()| { // 绑定变量 res
            wp_engine_wallpaper::wallpaper::set_wallpaper(&out, Fit::Fill)?; // 字段/参数 wp_engine_wallpaper
            Ok(src.clone()) // 返回成功结果
        }); // 结束代码块
        let _ = tx.send(res); // 绑定变量 _
    }); // 结束代码块
    rx // 执行语句
} // 结束代码块

/// 还原原壁纸（同样在后台）。
pub fn restore_async(src: PathBuf) -> std::sync::mpsc::Receiver<Result<(), String>> { // 定义公开函数 restore_async
    let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
    std::thread::spawn(move || { // 字段/参数 std
        wp_infra_platform::platform::enter_background_thread(); // 字段/参数 wp_infra_platform
        let res = if src.is_file() { // 绑定变量 res
            wp_engine_wallpaper::wallpaper::set_wallpaper(&src, Fit::Fill) // 字段/参数 wp_engine_wallpaper
        } else { // 否则分支
            Err(format!("原壁纸已不存在：{}", src.display())) // 返回错误结果
        }; // 结束代码块
        let _ = tx.send(res); // 绑定变量 _
    }); // 结束代码块
    rx // 执行语句
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn blurs_a_synthetic_image() { // 定义函数 blurs_a_synthetic_image
        let dir = std::env::temp_dir().join(format!("wp_blur_{}", std::process::id())); // 绑定变量 dir
        std::fs::create_dir_all(&dir).unwrap(); // 字段/参数 std
        let src = dir.join("in.png"); // 绑定变量 src
        let out = dir.join("out.png"); // 绑定变量 out
        let mut img = RgbaImage::new(64, 64); // 声明可变变量 img
        for (x, y, px) in img.enumerate_pixels_mut() { // 遍历循环
            *px = if (x / 8 + y / 8) % 2 == 0 { // 赋值 *px
                image::Rgba([255, 255, 255, 255]) // 字段/参数 image
            } else { // 否则分支
                image::Rgba([0, 0, 0, 255]) // 字段/参数 image
            }; // 结束代码块
        } // 结束代码块
        img.save(&src).unwrap(); // 执行语句
        make_blurred(&src, &out, 6).expect("blur"); // 调用 make_blurred
        let a = image::open(&src).unwrap().to_rgba8(); // 绑定变量 a
        let b = image::open(&out).unwrap().to_rgba8(); // 绑定变量 b
        assert_eq!(a.dimensions(), b.dimensions(), "尺寸必须保持"); // 断言校验结果
        // 模糊后相邻像素差应显著变小（原来的硬边被抹平）。
        let contrast = |im: &RgbaImage| { // 绑定变量 contrast
            let (w, h) = im.dimensions(); // 解构绑定变量
            let mut sum = 0i64; // 声明可变变量 sum
            for y in 0..h { // 遍历循环
                for x in 1..w { // 遍历循环
                    let p = im.get_pixel(x, y)[0] as i64; // 绑定变量 p
                    let q = im.get_pixel(x - 1, y)[0] as i64; // 绑定变量 q
                    sum += (p - q).abs(); // 执行语句
                } // 结束代码块
            } // 结束代码块
            sum // 执行语句
        }; // 结束代码块
        assert!(contrast(&b) < contrast(&a), "模糊后对比度必须下降"); // 断言校验结果
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn large_blur_output_is_downscaled() { // 定义函数 large_blur_output_is_downscaled
        assert_eq!(blur_output_size(64, 64), (64, 64)); // 断言校验结果
        assert_eq!(blur_output_size(7680, 4320), (2560, 1440)); // 断言校验结果
        assert_eq!(blur_output_size(4320, 7680), (1440, 2560)); // 断言校验结果
    } // 结束代码块
} // 结束代码块
