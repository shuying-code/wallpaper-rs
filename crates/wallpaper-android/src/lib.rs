//! Android entry point (`cdylib` named `wallpaper_rs`).
//!
//! `cargo-apk` builds this crate as `libwallpaper_rs.so` (matching
//! `AndroidManifest-service.xml`'s `android.app.lib_name = "wallpaper_rs"`).

#[cfg(target_os = "android")]
mod android_jni;

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    android_jni::install(app.clone());
    if let Some(dir) = app.internal_data_path() {
        wp_domain::paths::set_custom_data_dir(dir);
    }
    wp_domain::android_bridge::install(wp_domain::android_bridge::AndroidBridge {
        request_media_permissions: android_jni::request_media_permissions,
        clear_boot_notification: android_jni::clear_boot_notification,
        set_autostart: android_jni::set_autostart,
        is_autostart_enabled: android_jni::is_autostart_enabled,
        system_insets: android_jni::system_insets,
        set_wallpaper: android_jni::set_wallpaper,
        set_dynamic_wallpaper: android_jni::set_dynamic_wallpaper,
        extract_video_poster: android_jni::extract_video_poster,
    });
    let mut native = wallpaper_app::native_options();
    native.event_loop_builder = Some(Box::new(move |builder| {
        builder.with_android_app(app);
    }));
    if let Err(e) = eframe::run_native(
        "wallpaper-rs",
        native,
        Box::new(|cc| Ok(Box::new(wallpaper_app::application::App::new(cc)))),
    ) {
        log::error!("eframe run_native failed: {e}");
    }
}
