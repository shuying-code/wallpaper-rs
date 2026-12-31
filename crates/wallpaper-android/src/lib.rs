//! Android entry point (`cdylib` named `wallpaper_rs`).（中文说明）
//!
//! `cargo-apk` builds this crate as `libwallpaper_rs.so` (matching（中文说明：构建）
//! `AndroidManifest-service.xml`'s `android.app.lib_name = "wallpaper_rs"`).（中文说明：服务）

#[cfg(target_os = "android")] // 条件编译属性
mod android_jni; // 声明子模块 android_jni

#[cfg(target_os = "android")] // 条件编译属性
#[no_mangle] // 保持原始导出符号名
pub fn android_main(app: winit::platform::android::activity::AndroidApp) { // 定义公开函数 android_main
    use winit::platform::android::EventLoopBuilderExtAndroid; // 引入模块 winit::platform::android::EventLoopBu...

    android_logger::init_once( // 字段/参数 android_logger
        android_logger::Config::default().with_max_level(log::LevelFilter::Info), // 字段/参数 android_logger
    ); // 执行语句
    android_jni::install(app.clone()); // 字段/参数 android_jni
    if let Some(dir) = app.internal_data_path() { // 模式匹配条件分支
        wp_domain::paths::set_custom_data_dir(dir); // 字段/参数 wp_domain
    } // 结束代码块
    wp_domain::android_bridge::install(wp_domain::android_bridge::AndroidBridge { // 字段/参数 wp_domain
        request_media_permissions: android_jni::request_media_permissions, // 字段/参数 request_media_permissions
        clear_boot_notification: android_jni::clear_boot_notification, // 字段/参数 clear_boot_notification
        set_autostart: android_jni::set_autostart, // 字段/参数 set_autostart
        is_autostart_enabled: android_jni::is_autostart_enabled, // 字段/参数 is_autostart_enabled
        system_insets: android_jni::system_insets, // 字段/参数 system_insets
        set_wallpaper: android_jni::set_wallpaper, // 字段/参数 set_wallpaper
        set_dynamic_wallpaper: android_jni::set_dynamic_wallpaper, // 字段/参数 set_dynamic_wallpaper
        extract_video_poster: android_jni::extract_video_poster, // 字段/参数 extract_video_poster
    }); // 结束代码块
    let mut native = wallpaper_app::native_options(); // 声明可变变量 native
    native.event_loop_builder = Some(Box::new(move |builder| { // 赋值 native.event_loop_bui...
        builder.with_android_app(app); // 执行语句
    })); // 执行语句
    if let Err(e) = eframe::run_native( // 模式匹配条件分支
        "wallpaper-rs", // 执行语句
        native, // 传入或列举 native
        Box::new(|cc| Ok(Box::new(wallpaper_app::application::App::new(cc)))), // 执行语句
    ) { // 执行语句
        log::error!("eframe run_native failed: {e}"); // 字段/参数 log
    } // 结束代码块
} // 结束代码块
