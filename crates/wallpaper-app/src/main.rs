//! wallpaper-rs 桌面端应用入口 (`rlib` + `[[bin]] wallpaper-rs`)。

// Windows release builds are GUI apps: don't spawn a black console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use wallpaper_app::{application, instances, native_options};
use wp_domain::config;
use wp_engine_wallpaper::wallpaper;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    #[cfg(feature = "live")]
    if let Some(code) = wp_engine_live::handle_internal_args(&args) {
        std::process::exit(code);
    }

    if let Some((action, rest)) = wp_infra_platform::platform::elevate::pending_helper_call(&args) {
        std::process::exit(wp_infra_platform::platform::elevate::run_helper_action(
            &action,
            &rest,
            instances::terminate_instance,
            |p| wallpaper::set_lock_screen(p).map_err(|e| e.to_string()),
        ));
    }

    if args.iter().any(|a| a == "--selftest") {
        std::process::exit(selftest());
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("wallpaper-rs {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|a| a == "--getwp") {
        match wallpaper::current_wallpaper() {
            Some(p) => println!("{}", p.display()),
            None => println!("(unknown)"),
        }
        return Ok(());
    }
    if args.iter().any(|a| a == "--managers") {
        let m = wallpaper::conflicting_wallpaper_managers();
        if m.is_empty() {
            println!("none");
        } else {
            for x in m {
                println!("{x}");
            }
        }
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--apply") {
        if let Some(p) = args.get(pos + 1) {
            match wallpaper::set_wallpaper(std::path::Path::new(p), wallpaper::Fit::Fill) {
                Ok(_) => println!("APPLY OK"),
                Err(e) => println!("APPLY ERR: {e}"),
            }
            println!("READBACK: {:?}", wallpaper::current_wallpaper());
            return Ok(());
        }
    }
    if let Some(pos) = args.iter().position(|a| a == "--shots") {
        if let Some(dir) = args.get(pos + 1) {
            std::env::set_var("WP_SHOT_DIR", dir);
        } else {
            eprintln!("--shots requires an output directory");
            std::process::exit(2);
        }
    }

    if let Some(pid) = wp_infra_platform::platform::elevate::pending_relaunch_pid(&args) {
        wp_infra_platform::platform::elevate::wait_for_relaunch_handoff(pid);
    }

    if std::env::var_os("WP_SHOT_DIR").is_none() {
        let show_existing = !wp_infra_platform::platform::autostart::started_from_autostart();
        if !instances::claim_single_instance(env!("CARGO_PKG_VERSION"), show_existing) {
            return Ok(());
        }
    }

    // Wire cross-crate hooks (tray quit + diagnostic breadcrumbs) before starting UI.
    wp_infra_platform::platform::tray::set_quit_handler(instances::terminate_other_instances);
    #[cfg(feature = "peripherals")]
    wp_domain::diag::set_note_hook(wp_engine_peripherals::report::note);

    let native = native_options();
    eframe::run_native(
        "wallpaper-rs",
        native,
        Box::new(|cc| Ok(Box::new(application::App::new(cc)))),
    )
}

fn selftest() -> i32 {
    let mut ok = true;
    let cfg = config::Config::default();
    match serde_json::to_string(&cfg) {
        Ok(s) => match serde_json::from_str::<config::Config>(&s) {
            Ok(_) => println!("[PASS] config serialize + roundtrip"),
            Err(_) => {
                println!("[FAIL] config roundtrip");
                ok = false;
            }
        },
        Err(_) => {
            println!("[FAIL] config serialize");
            ok = false;
        }
    }
    if image::guess_format(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]).is_ok() {
        println!("[PASS] image decoder available");
    } else {
        println!("[FAIL] image decoder");
        ok = false;
    }
    println!("[INFO] config dir: {}", config::config_dir().display());
    println!("[INFO] platform: {}", std::env::consts::OS);
    let (pw, ph) = wallpaper::primary_resolution();
    println!(
        "[INFO] monitors: {} primary: {}x{}",
        wallpaper::monitor_count(),
        pw,
        ph
    );
    if ok { 0 } else { 1 }
}
