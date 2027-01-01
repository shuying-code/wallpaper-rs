//! wallpaper-rs 桌面端应用入口 (`rlib` + `[[bin]] wallpaper-rs`)。

// Windows release builds are GUI apps: don't spawn a black console window.（中文说明：构建、启动子任务）
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")] // 包级条件属性设置

use wallpaper_app::{application, instances, native_options}; // 引入模块 wallpaper_app::
use wp_domain::config; // 引入模块 wp_domain::config
use wp_engine_wallpaper::wallpaper; // 引入模块 wp_engine_wallpaper::wallpaper

fn main() -> eframe::Result<()> { // 定义函数 main
    let args: Vec<String> = std::env::args().collect(); // 绑定变量 args

    #[cfg(feature = "live")] // 条件编译属性
    if let Some(code) = wp_engine_live::handle_internal_args(&args) { // 模式匹配条件分支
        std::process::exit(code); // 字段/参数 std
    } // 结束代码块

    #[cfg(feature = "remote")] // 条件编译属性
    if let Some(code) = wp_engine_remote::handle_internal_args(&args) { // 模式匹配条件分支
        std::process::exit(code); // 字段/参数 std
    } // 结束代码块

    if let Some((action, rest)) = wp_infra_platform::platform::elevate::pending_helper_call(&args) { // 模式匹配条件分支
        std::process::exit(wp_infra_platform::platform::elevate::run_helper_action( // 字段/参数 std
            &action, // 执行语句
            &rest, // 执行语句
            instances::terminate_instance, // 字段/参数 instances
            |p| wallpaper::set_lock_screen(p).map_err(|e| e.to_string()), // 执行语句
        )); // 执行语句
    } // 结束代码块

    if args.iter().any(|a| a == "--selftest") { // 条件判断
        std::process::exit(selftest()); // 字段/参数 std
    } // 结束代码块
    if args.iter().any(|a| a == "--version" || a == "-V") { // 条件判断
        println!("wallpaper-rs {}", env!("CARGO_PKG_VERSION")); // 输出控制台信息
        return Ok(()); // 返回结果
    } // 结束代码块
    if args.iter().any(|a| a == "--getwp") { // 条件判断
        match wallpaper::current_wallpaper() { // 模式匹配分支
            Some(p) => println!("{}", p.display()), // 构造有值选项
            None => println!("(unknown)"), // 匹配分支处理
        } // 结束代码块
        return Ok(()); // 返回结果
    } // 结束代码块
    if args.iter().any(|a| a == "--managers") { // 条件判断
        let m = wallpaper::conflicting_wallpaper_managers(); // 绑定变量 m
        if m.is_empty() { // 条件判断
            println!("none"); // 输出控制台信息
        } else { // 否则分支
            for x in m { // 遍历循环
                println!("{x}"); // 输出控制台信息
            } // 结束代码块
        } // 结束代码块
        return Ok(()); // 返回结果
    } // 结束代码块
    if let Some(pos) = args.iter().position(|a| a == "--apply") { // 模式匹配条件分支
        if let Some(p) = args.get(pos + 1) { // 模式匹配条件分支
            match wallpaper::set_wallpaper(std::path::Path::new(p), wallpaper::Fit::Fill) { // 模式匹配分支
                Ok(_) => println!("APPLY OK"), // 返回成功结果
                Err(e) => println!("APPLY ERR: {e}"), // 返回错误结果
            } // 结束代码块
            println!("READBACK: {:?}", wallpaper::current_wallpaper()); // 输出控制台信息
            return Ok(()); // 返回结果
        } // 结束代码块
    } // 结束代码块
    if let Some(pos) = args.iter().position(|a| a == "--shots") { // 模式匹配条件分支
        if let Some(dir) = args.get(pos + 1) { // 模式匹配条件分支
            std::env::set_var("WP_SHOT_DIR", dir); // 字段/参数 std
        } else { // 否则分支
            eprintln!("--shots requires an output directory"); // 输出控制台信息
            std::process::exit(2); // 字段/参数 std
        } // 结束代码块
    } // 结束代码块

    if let Some(pid) = wp_infra_platform::platform::elevate::pending_relaunch_pid(&args) { // 模式匹配条件分支
        wp_infra_platform::platform::elevate::wait_for_relaunch_handoff(pid); // 字段/参数 wp_infra_platform
    } // 结束代码块

    if std::env::var_os("WP_SHOT_DIR").is_none() { // 条件判断
        let show_existing = !wp_infra_platform::platform::autostart::started_from_autostart(); // 绑定变量 show_existing
        if !instances::claim_single_instance(env!("CARGO_PKG_VERSION"), show_existing) { // 条件判断
            return Ok(()); // 返回结果
        } // 结束代码块
    } // 结束代码块

    // Wire cross-crate hooks (tray quit + diagnostic breadcrumbs) before starting UI.（中文说明）
    wp_infra_platform::platform::tray::set_quit_handler(instances::terminate_other_instances); // 字段/参数 wp_infra_platform
    #[cfg(feature = "peripherals")] // 条件编译属性
    wp_domain::diag::set_note_hook(wp_engine_peripherals::report::note); // 字段/参数 wp_domain

    let native = native_options(); // 绑定变量 native
    eframe::run_native( // 字段/参数 eframe
        "wallpaper-rs", // 执行语句
        native, // 传入或列举 native
        Box::new(|cc| Ok(Box::new(application::App::new(cc)))), // 执行语句
    ) // 结束代码块
} // 结束代码块

fn selftest() -> i32 { // 定义函数 selftest
    let mut ok = true; // 声明可变变量 ok
    let cfg = config::Config::default(); // 绑定变量 cfg
    match serde_json::to_string(&cfg) { // 模式匹配分支
        Ok(s) => match serde_json::from_str::<config::Config>(&s) { // 返回成功结果
            Ok(_) => println!("[PASS] config serialize + roundtrip"), // 返回成功结果
            Err(_) => { // 返回错误结果
                println!("[FAIL] config roundtrip"); // 输出控制台信息
                ok = false; // 赋值 ok
            } // 结束代码块
        }, // 结束代码块
        Err(_) => { // 返回错误结果
            println!("[FAIL] config serialize"); // 输出控制台信息
            ok = false; // 赋值 ok
        } // 结束代码块
    } // 结束代码块
    if image::guess_format(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]).is_ok() { // 条件判断
        println!("[PASS] image decoder available"); // 输出控制台信息
    } else { // 否则分支
        println!("[FAIL] image decoder"); // 输出控制台信息
        ok = false; // 赋值 ok
    } // 结束代码块
    println!("[INFO] config dir: {}", config::config_dir().display()); // 输出控制台信息
    println!("[INFO] platform: {}", std::env::consts::OS); // 输出控制台信息
    let (pw, ph) = wallpaper::primary_resolution(); // 解构绑定变量
    println!( // 输出控制台信息
        "[INFO] monitors: {} primary: {}x{}", // 执行语句
        wallpaper::monitor_count(), // 字段/参数 wallpaper
        pw, // 传入或列举 pw
        ph // 执行语句
    ); // 执行语句
    if ok { 0 } else { 1 } // 条件判断
} // 结束代码块
