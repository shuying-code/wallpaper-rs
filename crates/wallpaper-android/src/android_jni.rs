//! Android JNI bridge.（中文说明）
//!
//! The desktop build never compiles this module. It exists only for the（中文说明：构建）
//! `cdylib` Android entry point (`src/app/android.rs`) and provides the two things（中文说明）
//! the pure-Rust/egui UI cannot do by itself on Android:
//!
//! * **Window (system-bar) insets** — so the header is not hidden under the（中文说明：头部、窗口）
//!   status bar and the bottom navigation is not covered by the on-screen（中文说明：屏幕）
//!   navigation / gesture bar (the "底部导航被虚拟导航栏挡住" problem).
//! * **Setting the system wallpaper** (home / lock screen) through（中文说明：加锁、屏幕）
//!   `android.app.WallpaperManager`, using the `SET_WALLPAPER` permission the（中文说明）
//!   APK already declares.（中文说明）
//!
//! Everything is best-effort: if a JNI call fails we return an error string（中文说明：返回、错误）
//! (shown in the status bar) instead of panicking, so the UI keeps working.（中文说明：保持、恐慌断言）

use std::sync::Mutex; // 引入模块 std::sync::Mutex

use jni::objects::{JClass, JObject}; // 引入模块 jni::objects::
use jni::{jni_sig, jni_str, sys, Env, JValue, JavaVM}; // 引入模块 jni::
use winit::platform::android::activity::AndroidApp; // 引入模块 winit::platform::android::activity::A...

/// The `AndroidApp` handle, installed once from `android_main`.（中文说明）
static APP: Mutex<Option<AndroidApp>> = Mutex::new(None); // 定义静态变量 APP

/// Remember the `AndroidApp` so UI callbacks (which run on another thread) can（中文说明：运行、线程）
/// reach the Java VM and the current Activity.（中文说明）
pub fn install(app: AndroidApp) { // 定义公开函数 install
    if let Ok(mut g) = APP.lock() { // 模式匹配条件分支
        *g = Some(app); // 赋值 *g
    } // 结束代码块
} // 结束代码块

fn app_snapshot() -> Option<AndroidApp> { // 定义函数 app_snapshot
    APP.lock().ok().and_then(|g| g.clone()) // 执行语句
} // 结束代码块

/// 应用私有、可写的内部数据目录（通常是 `/data/user/0/<pkg>/files`）。
///
/// Android 进程没有桌面意义上的 `HOME` / `XDG_CONFIG_HOME`，若沿用桌面的
/// 目录约定，配置、缩略图缓存与原图下载会写到不可写路径并全部失败。这里用
/// Activity 提供的真实私有目录，保证 [`wp_domain::config::config_dir`] 可写。
pub fn internal_data_dir() -> Option<std::path::PathBuf> { // 定义公开函数 internal_data_dir
    app_snapshot().and_then(|app| app.internal_data_path()) // 调用 app_snapshot
} // 结束代码块

/// Ask for the media permissions needed by the local video/image scanner.（中文说明：视频）
///
/// `READ_EXTERNAL_STORAGE` is the relevant grant on Android 12 and older;（中文说明）
/// Android 13 replaced it with the per-type `READ_MEDIA_*` permissions. The（中文说明）
/// request is idempotent: when access is already granted Android returns（中文说明：请求）
/// immediately without showing another dialog.（中文说明）
pub fn request_media_permissions() -> Result<(), String> { // 定义公开函数 request_media_permissions
    with_env(|env, app| -> jni::errors::Result<()> { // 调用 with_env
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as sys::jobject) }; // 绑定变量 activity
        let sdk = env // 绑定变量 sdk
            .get_static_field( // 调用方法 get_static_field
                jni_str!("android/os/Build$VERSION"), // 执行语句
                jni_str!("SDK_INT"), // 执行语句
                jni_sig!("I"), // 执行语句
            )? // 错误向上传播
            .i()?; // 调用方法 i
        let mut permissions: Vec<&str> = if sdk >= 33 { // 声明可变变量 permissions
            vec![ // 执行语句
                "android.permission.READ_MEDIA_IMAGES", // 执行语句
                "android.permission.READ_MEDIA_VIDEO", // 执行语句
            ] // 结束代码块
        } else { // 否则分支
            vec!["android.permission.READ_EXTERNAL_STORAGE"] // 执行语句
        }; // 结束代码块
        if sdk >= 33 { // 条件判断
            // BootReceiver falls back to a notification when Android refuses a（中文说明）
            // background Activity launch.（中文说明）
            permissions.push("android.permission.POST_NOTIFICATIONS"); // 执行语句
        } // 结束代码块
        let array = env.new_object_array( // 绑定变量 array
            permissions.len() as i32, // 执行语句
            jni_str!("java/lang/String"), // 执行语句
            JObject::null(), // 执行语句
        )?; // 错误向上传播
        for (index, permission) in permissions.iter().enumerate() { // 遍历循环
            let value = env.new_string(permission)?; // 绑定变量 value
            array.set_element(env, index, &value)?; // 错误向上传播
        } // 结束代码块
        env.call_method( // 执行语句
            &activity, // 执行语句
            jni_str!("requestPermissions"), // 执行语句
            jni_sig!("([Ljava/lang/String;I)V"), // 执行语句
            &[JValue::Object(&array), JValue::Int(0x5750)], // 执行语句
        )?; // 错误向上传播
        Ok(()) // 返回成功结果
    }) // 结束代码块
} // 结束代码块

/// Dismiss the fallback notification posted by `BootReceiver` after a boot.（中文说明：回退）
pub fn clear_boot_notification() -> Result<(), String> { // 定义公开函数 clear_boot_notification
    with_env(|env, app| -> jni::errors::Result<()> { // 调用 with_env
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as sys::jobject) }; // 绑定变量 activity
        let receiver = load_app_class(env, &activity, "com.shuying.wallpaperrs.BootReceiver")?; // 绑定变量 receiver
        env.call_static_method( // 执行语句
            &receiver, // 执行语句
            jni_str!("clearBootNotification"), // 执行语句
            jni_sig!("(Landroid/content/Context;)V"), // 执行语句
            &[JValue::Object(&activity)], // 执行语句
        )?; // 错误向上传播
        Ok(()) // 返回成功结果
    }) // 结束代码块
    .map_err(|error| format!("清除 Android 开机自启通知失败：{error}")) // 错误处理与转换
} // 结束代码块

/// Persist the boot-autostart switch in the same `SharedPreferences` file read（中文说明：启动、文件）
/// by `BootReceiver`.（中文说明）
pub fn set_autostart(enable: bool) -> Result<(), String> { // 定义公开函数 set_autostart
    with_env(move |env, app| -> jni::errors::Result<()> { // 调用 with_env
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as sys::jobject) }; // 绑定变量 activity
        let settings = load_app_class(env, &activity, "com.shuying.wallpaperrs.AutostartSettings")?; // 绑定变量 settings
        env.call_static_method( // 执行语句
            &settings, // 执行语句
            jni_str!("setEnabled"), // 执行语句
            jni_sig!("(Landroid/content/Context;Z)V"), // 执行语句
            &[JValue::Object(&activity), JValue::Bool(enable)], // 执行语句
        )?; // 错误向上传播
        Ok(()) // 返回成功结果
    }) // 结束代码块
    .map_err(|error| format!("设置 Android 开机自启失败：{error}")) // 错误处理与转换
} // 结束代码块

/// Read back the persisted boot-autostart switch.（中文说明：读取、启动）
pub fn is_autostart_enabled() -> Result<bool, String> { // 定义公开函数 is_autostart_enabled
    with_env(|env, app| -> jni::errors::Result<bool> { // 调用 with_env
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as sys::jobject) }; // 绑定变量 activity
        let settings = load_app_class(env, &activity, "com.shuying.wallpaperrs.AutostartSettings")?; // 绑定变量 settings
        env.call_static_method( // 执行语句
            &settings, // 执行语句
            jni_str!("isEnabled"), // 执行语句
            jni_sig!("(Landroid/content/Context;)Z"), // 执行语句
            &[JValue::Object(&activity)], // 执行语句
        )? // 错误向上传播
        .z() // 调用方法 z
    }) // 结束代码块
    .map_err(|error| format!("读取 Android 开机自启设置失败：{error}")) // 错误处理与转换
} // 结束代码块

/// Resolve an application class through the Activity's class loader.（中文说明：解析）
///
/// `Env::find_class` called from a Rust-attached thread uses the system class（中文说明：读取、线程）
/// loader, which cannot see classes in the APK. This was the reason the（中文说明）
/// autostart switch failed on a real Android 12 device.（中文说明：启动、失败）
fn load_app_class<'local>( // 定义函数 load_app_class
    env: &mut Env<'local>, // 字段/参数 env
    activity: &JObject<'local>, // 字段/参数 activity
    name: &str, // 字段/参数 name
) -> jni::errors::Result<JClass<'local>> { // 执行语句
    let loader = env // 绑定变量 loader
        .call_method( // 调用方法 call_method
            activity, // 传入或列举 activity
            jni_str!("getClassLoader"), // 执行语句
            jni_sig!("()Ljava/lang/ClassLoader;"), // 执行语句
            &[], // 执行语句
        )? // 错误向上传播
        .l()?; // 调用方法 l
    let name = env.new_string(name)?; // 绑定变量 name
    let class = env // 绑定变量 class
        .call_method( // 调用方法 call_method
            &loader, // 执行语句
            jni_str!("loadClass"), // 执行语句
            jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"), // 执行语句
            &[JValue::Object(&name)], // 执行语句
        )? // 错误向上传播
        .l()?; // 调用方法 l
    env.cast_local::<JClass>(class) // 执行语句
} // 结束代码块

/// Run `f` on the current thread with an attached JNI environment.（中文说明：读取、运行）
fn with_env<T, F>(f: F) -> Result<T, String> // 定义函数 with_env
where // 泛型约束条件
    F: for<'a> FnOnce(&mut Env<'a>, &AndroidApp) -> jni::errors::Result<T>, // 执行语句
{ // 开始代码块
    let app = app_snapshot().ok_or_else(|| "Android 运行环境尚未初始化".to_string())?; // 绑定变量 app
    // SAFETY: `vm_as_ptr` returns the process-wide JavaVM, valid for the life（中文说明：返回、安全说明：）
    // of the app.（中文说明）
    let jvm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut sys::JavaVM) }; // 绑定变量 jvm
    jvm.attach_current_thread(|env| f(env, &app)) // 执行语句
        .map_err(|e| format!("JNI 调用失败：{e}")) // 错误处理与转换
} // 结束代码块

/// System-bar insets in **physical pixels** as `(top, bottom)`.（中文说明：设置、像素）
///
/// `top` is the status-bar height, `bottom` the navigation / gesture bar（中文说明）
/// height. Returns `None` when unavailable (the caller then keeps the last（中文说明：返回、保持）
/// known value / zero padding).（中文说明）
pub fn system_insets() -> Option<(f32, f32)> { // 定义公开函数 system_insets
    with_env(|env, app| -> jni::errors::Result<(f32, f32)> { // 调用 with_env
        // SAFETY: `activity_as_ptr` is a global reference kept alive by（中文说明：安全说明：）
        // android-activity for the whole app lifetime.（中文说明）
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as sys::jobject) }; // 绑定变量 activity

        let window = env // 绑定变量 window
            .call_method( // 调用方法 call_method
                &activity, // 执行语句
                jni_str!("getWindow"), // 执行语句
                jni_sig!("()Landroid/view/Window;"), // 执行语句
                &[], // 执行语句
            )? // 错误向上传播
            .l()?; // 调用方法 l
        let decor = env // 绑定变量 decor
            .call_method( // 调用方法 call_method
                &window, // 执行语句
                jni_str!("getDecorView"), // 执行语句
                jni_sig!("()Landroid/view/View;"), // 执行语句
                &[], // 执行语句
            )? // 错误向上传播
            .l()?; // 调用方法 l
        let insets = env // 绑定变量 insets
            .call_method( // 调用方法 call_method
                &decor, // 执行语句
                jni_str!("getRootWindowInsets"), // 执行语句
                jni_sig!("()Landroid/view/WindowInsets;"), // 执行语句
                &[], // 执行语句
            )? // 错误向上传播
            .l()?; // 调用方法 l
        if insets.as_raw().is_null() { // 条件判断
            return Ok((0.0, 0.0)); // 返回结果
        } // 结束代码块

        let sdk = env // 绑定变量 sdk
            .get_static_field( // 调用方法 get_static_field
                jni_str!("android/os/Build$VERSION"), // 执行语句
                jni_str!("SDK_INT"), // 执行语句
                jni_sig!("I"), // 执行语句
            )? // 错误向上传播
            .i()?; // 调用方法 i

        let (top, bottom) = if sdk >= 30 { // 解构绑定变量
            // WindowInsets.Type.systemBars() == statusBars | navigationBars |（中文说明：窗口）
            // captionBar == 0x7.（中文说明）
            let bars = env // 绑定变量 bars
                .call_method( // 调用方法 call_method
                    &insets, // 执行语句
                    jni_str!("getInsets"), // 执行语句
                    jni_sig!("(I)Landroid/graphics/Insets;"), // 执行语句
                    &[JValue::Int(0x7)], // 执行语句
                )? // 错误向上传播
                .l()?; // 调用方法 l
            let t = env.get_field(&bars, jni_str!("top"), jni_sig!("I"))?.i()?; // 绑定变量 t
            let b = env // 绑定变量 b
                .get_field(&bars, jni_str!("bottom"), jni_sig!("I"))? // 调用方法 get_field
                .i()?; // 调用方法 i
            (t, b) // 执行语句
        } else { // 否则分支
            let t = env // 绑定变量 t
                .call_method( // 调用方法 call_method
                    &insets, // 执行语句
                    jni_str!("getSystemWindowInsetTop"), // 执行语句
                    jni_sig!("()I"), // 执行语句
                    &[], // 执行语句
                )? // 错误向上传播
                .i()?; // 调用方法 i
            let b = env // 绑定变量 b
                .call_method( // 调用方法 call_method
                    &insets, // 执行语句
                    jni_str!("getSystemWindowInsetBottom"), // 执行语句
                    jni_sig!("()I"), // 执行语句
                    &[], // 执行语句
                )? // 错误向上传播
                .i()?; // 调用方法 i
            (t, b) // 执行语句
        }; // 结束代码块
        Ok((top.max(0) as f32, bottom.max(0) as f32)) // 返回成功结果
    }) // 结束代码块
    .ok() // 调用方法 ok
} // 结束代码块

/// `WallpaperManager.FLAG_SYSTEM`（中文说明）
const FLAG_SYSTEM: i32 = 1; // 定义常量 FLAG_SYSTEM
/// `WallpaperManager.FLAG_LOCK`（中文说明）
const FLAG_LOCK: i32 = 2; // 定义常量 FLAG_LOCK

/// Set the system wallpaper from a readable image file.（中文说明：设置、文件）
///
/// `lock` selects the lock screen instead of the home screen. `fit` is ignored（中文说明：加锁、屏幕）
/// on Android (the system applies its own crop / zoom).（中文说明：应用）
pub fn set_wallpaper(path: &std::path::Path, lock: bool) -> Result<(), String> { // 定义公开函数 set_wallpaper
    if !path.is_file() { // 条件判断
        return Err(format!("壁纸文件不存在：{}", path.display())); // 返回结果
    } // 结束代码块
    let path = path.to_string_lossy().to_string(); // 绑定变量 path
    with_env(move |env, app| -> jni::errors::Result<Result<(), String>> { // 调用 with_env
        // SAFETY: as above — a global reference valid for the app lifetime.（中文说明：安全说明：）
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as sys::jobject) }; // 绑定变量 activity

        // (WallpaperManager) activity.getSystemService(Context.WALLPAPER_SERVICE)（中文说明：服务）
        let service = env.new_string("wallpaper")?; // 绑定变量 service
        let wm = env // 绑定变量 wm
            .call_method( // 调用方法 call_method
                &activity, // 执行语句
                jni_str!("getSystemService"), // 执行语句
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"), // 执行语句
                &[JValue::Object(&service)], // 执行语句
            )? // 错误向上传播
            .l()?; // 调用方法 l
        if wm.as_raw().is_null() { // 条件判断
            return Ok(Err("Android 系统未提供 WallpaperManager".to_string())); // 返回结果
        } // 结束代码块

        // InputStream in = new FileInputStream(path)（中文说明：文件、路径）
        let jpath = env.new_string(&path)?; // 绑定变量 jpath
        let stream = env.new_object( // 绑定变量 stream
            jni_str!("java/io/FileInputStream"), // 执行语句
            jni_sig!("(Ljava/lang/String;)V"), // 执行语句
            &[JValue::Object(&jpath)], // 执行语句
        )?; // 错误向上传播

        // wm.setStream(in, null, true, which)（中文说明）
        let null = JObject::null(); // 绑定变量 null
        let which = if lock { FLAG_LOCK } else { FLAG_SYSTEM }; // 绑定变量 which
        env.call_method( // 执行语句
            &wm, // 执行语句
            jni_str!("setStream"), // 执行语句
            jni_sig!("(Ljava/io/InputStream;Landroid/graphics/Rect;ZI)I"), // 执行语句
            &[ // 执行语句
                JValue::Object(&stream), // 执行语句
                JValue::Object(&null), // 执行语句
                JValue::Bool(true), // 执行语句
                JValue::Int(which), // 执行语句
            ], // 结束代码块
        )?; // 错误向上传播
        Ok(Ok(())) // 返回成功结果
    }) // 结束代码块
    .map_err(|e| format!("设置壁纸失败：{e}")) // 错误处理与转换
    .and_then(|r| r) // 映射转换值
} // 结束代码块

/// Set a video as the live wallpaper.（中文说明：设置、视频）
///
/// Android has **no** `WallpaperManager.setVideoWallpaper`-style API: live（中文说明：视频）
/// wallpapers are provided by a `WallpaperService` (`VideoWallpaperService` in（中文说明：服务、视频）
/// this APK) and applying one always goes through the system preview where the（中文说明）
/// user taps “设为壁纸”. So we:
///
/// 1. copy the video to the stable app-private path（中文说明：复制、视频）
///    `files/live-wallpaper/current-video` that the service reads;（中文说明：服务、视频）
/// 2. launch `android.service.wallpaper.CHANGE_LIVE_WALLPAPER` targeting our（中文说明：服务）
///    bundled `com.shuying.wallpaperrs.VideoWallpaperService`.（中文说明：服务、视频）
///
/// The service watches the file mtime, so setting another video later simply（中文说明：服务、视频）
/// replaces the file and the running wallpaper picks it up.（中文说明：文件）
pub fn set_dynamic_wallpaper(path: &std::path::Path) -> Result<(), String> { // 定义公开函数 set_dynamic_wallpaper
    if !path.is_file() { // 条件判断
        return Err(format!("动态壁纸视频不存在：{}", path.display())); // 返回结果
    } // 结束代码块
    let source_dir = internal_data_dir() // 绑定变量 source_dir
        .map(|dir| dir.join("live-wallpaper")) // 映射转换值
        .ok_or_else(|| "Android 运行环境尚未初始化".to_string())?; // 错误处理与转换
    std::fs::create_dir_all(&source_dir).map_err(|e| format!("创建动态壁纸目录失败：{e}"))?; // 字段/参数 std
    let dest = source_dir.join("current-video"); // 绑定变量 dest
    // 先写临时文件再改名：壁纸服务可能正在播放旧文件，原子替换避免读到
    // 「写了一半」的内容（服务随后按 mtime 检测并重载新视频）。
    let tmp = source_dir.join("current-video.new"); // 绑定变量 tmp
    std::fs::copy(path, &tmp).map_err(|e| format!("复制动态壁纸失败：{e}"))?; // 字段/参数 std
    if let Err(e) = std::fs::rename(&tmp, &dest) { // 模式匹配条件分支
        let _ = std::fs::remove_file(&tmp); // 绑定变量 _
        return Err(format!("更新动态壁纸文件失败：{e}")); // 返回结果
    } // 结束代码块

    with_env(move |env, app| -> jni::errors::Result<Result<(), String>> { // 调用 with_env
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as sys::jobject) }; // 绑定变量 activity
        // Intent intent = new Intent("android.service.wallpaper.CHANGE_LIVE_WALLPAPER");（中文说明：服务）
        let action = env.new_string("android.service.wallpaper.CHANGE_LIVE_WALLPAPER")?; // 绑定变量 action
        let intent = env.new_object( // 绑定变量 intent
            jni_str!("android/content/Intent"), // 执行语句
            jni_sig!("(Ljava/lang/String;)V"), // 执行语句
            &[JValue::Object(&action)], // 执行语句
        )?; // 错误向上传播
        // ComponentName component = new ComponentName(（中文说明）
        //         activity.getPackageName(), "com.shuying.wallpaperrs.VideoWallpaperService");（中文说明：服务、视频）
        let package_name = env // 绑定变量 package_name
            .call_method( // 调用方法 call_method
                &activity, // 执行语句
                jni_str!("getPackageName"), // 执行语句
                jni_sig!("()Ljava/lang/String;"), // 执行语句
                &[], // 执行语句
            )? // 错误向上传播
            .l()?; // 调用方法 l
        let service_name = env.new_string("com.shuying.wallpaperrs.VideoWallpaperService")?; // 绑定变量 service_name
        let component = env.new_object( // 绑定变量 component
            jni_str!("android/content/ComponentName"), // 执行语句
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"), // 执行语句
            &[JValue::Object(&package_name), JValue::Object(&service_name)], // 执行语句
        )?; // 错误向上传播
        // intent.putExtra("android.service.wallpaper.extra.LIVE_WALLPAPER_COMPONENT", component)（中文说明：服务）
        // The framework reads this extra with getParcelableExtra(), so it must be a（中文说明：读取、帧）
        // ComponentName. Passing a String makes the system live-wallpaper picker fail.（中文说明）
        let extra_key = // 绑定变量 extra_key
            env.new_string("android.service.wallpaper.extra.LIVE_WALLPAPER_COMPONENT")?; // 错误向上传播
        env.call_method( // 执行语句
            &intent, // 执行语句
            jni_str!("putExtra"), // 执行语句
            jni_sig!("(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;"), // 执行语句
            &[JValue::Object(&extra_key), JValue::Object(&component)], // 执行语句
        )?; // 错误向上传播
        // activity.startActivity(intent)：打开系统壁纸预览，用户点「设为壁纸」生效。
        env.call_method( // 执行语句
            &activity, // 执行语句
            jni_str!("startActivity"), // 执行语句
            jni_sig!("(Landroid/content/Intent;)V"), // 执行语句
            &[JValue::Object(&intent)], // 执行语句
        )?; // 错误向上传播
        Ok(Ok(())) // 返回成功结果
    }) // 结束代码块
    .map_err(|e| format!("设置动态壁纸失败：{e}")) // 错误处理与转换
    .and_then(|r| r) // 映射转换值
} // 结束代码块

/// Extract one frame of a video as a PNG poster (used for the lock screen and（中文说明：提取、加锁）
/// video thumbnails), via the system `MediaMetadataRetriever` — no mpv needed（中文说明：视频）
/// on Android.（中文说明）
///
/// Tries a frame at 1s (`OPTION_CLOSEST_SYNC`, the cheapest decode), then the（中文说明：帧）
/// first sync frame, then `OPTION_CLOSEST` at 1s; applies the rotation（中文说明：应用、同步）
/// metadata so portrait videos come out upright; compresses to PNG through（中文说明：视频、端口）
/// `Bitmap.compress(CompressFormat.PNG, …)`.（中文说明）
pub fn extract_video_poster(video: &std::path::Path, out: &std::path::Path) -> Result<(), String> { // 定义公开函数 extract_video_poster
    if !video.is_file() { // 条件判断
        return Err(format!("视频文件不存在：{}", video.display())); // 返回结果
    } // 结束代码块
    if let Some(dir) = out.parent() { // 模式匹配条件分支
        std::fs::create_dir_all(dir).map_err(|e| format!("创建海报目录失败：{e}"))?; // 字段/参数 std
    } // 结束代码块
    let _ = std::fs::remove_file(out); // 绑定变量 _
    let cleanup = out.to_path_buf(); // 绑定变量 cleanup
    let video = video.to_string_lossy().to_string(); // 绑定变量 video
    let out = out.to_string_lossy().to_string(); // 绑定变量 out

    let result = with_env(move |env, _app| -> jni::errors::Result<Result<(), String>> { // 绑定变量 result
        // MediaMetadataRetriever retriever = new MediaMetadataRetriever();（中文说明）
        let retriever = env.new_object( // 绑定变量 retriever
            jni_str!("android/media/MediaMetadataRetriever"), // 执行语句
            jni_sig!("()V"), // 执行语句
            &[], // 执行语句
        )?; // 错误向上传播
        // retriever.setDataSource(video);（中文说明：视频）
        let jvideo = env.new_string(&video)?; // 绑定变量 jvideo
        env.call_method( // 执行语句
            &retriever, // 执行语句
            jni_str!("setDataSource"), // 执行语句
            jni_sig!("(Ljava/lang/String;)V"), // 执行语句
            &[JValue::Object(&jvideo)], // 执行语句
        )?; // 错误向上传播

        // Bitmap bmp = retriever.getFrameAtTime(timeUs, option)（中文说明：映射、帧）
        // OPTION_CLOSEST_SYNC = 1（只解关键帧，最省），OPTION_CLOSEST = 2（时间精确）。
        let mut bmp = JObject::null(); // 声明可变变量 bmp
        for (time_us, option) in [(1_000_000_i64, 1_i32), (0, 1), (1_000_000, 2)] { // 遍历循环
            let frame = env // 绑定变量 frame
                .call_method( // 调用方法 call_method
                    &retriever, // 执行语句
                    jni_str!("getFrameAtTime"), // 执行语句
                    jni_sig!("(JI)Landroid/graphics/Bitmap;"), // 执行语句
                    &[JValue::Long(time_us), JValue::Int(option)], // 执行语句
                )? // 错误向上传播
                .l()?; // 调用方法 l
            if !frame.as_raw().is_null() { // 条件判断
                bmp = frame; // 赋值 bmp
                break; // 跳出循环
            } // 结束代码块
        } // 结束代码块
        if bmp.as_raw().is_null() { // 条件判断
            let _ = env.call_method(&retriever, jni_str!("release"), jni_sig!("()V"), &[]); // 绑定变量 _
            return Ok(Err("视频截帧失败：系统解码器未返回任何帧".to_string())); // 返回结果
        } // 结束代码块

        // 竖拍视频：按 METADATA_KEY_VIDEO_ROTATION(24) 旋转，避免海报横躺。
        // （借 `Integer.parseInt` 解析元数据字符串，省去 JNI 字符串转换。）
        let rotation: f32 = env // 绑定变量 rotation
            .call_method( // 调用方法 call_method
                &retriever, // 执行语句
                jni_str!("extractMetadata"), // 执行语句
                jni_sig!("(I)Ljava/lang/String;"), // 执行语句
                &[JValue::Int(24)], // 执行语句
            ) // 结束代码块
            .ok() // 调用方法 ok
            .and_then(|v| v.l().ok()) // 映射转换值
            .filter(|s| !s.as_raw().is_null()) // 按条件过滤
            .and_then(|s| { // 映射转换值
                env.call_static_method( // 执行语句
                    jni_str!("java/lang/Integer"), // 执行语句
                    jni_str!("parseInt"), // 执行语句
                    jni_sig!("(Ljava/lang/String;)I"), // 执行语句
                    &[JValue::Object(&s)], // 执行语句
                ) // 结束代码块
                .ok() // 调用方法 ok
                .and_then(|v| v.i().ok()) // 映射转换值
                .map(|d| d as f32) // 映射转换值
            }) // 结束代码块
            .unwrap_or(0.0); // 调用方法 unwrap_or
        if rotation == 90.0 || rotation == 270.0 { // 条件判断
            // Matrix matrix = new Matrix(); matrix.postRotate(rotation);（中文说明）
            let matrix = env.new_object( // 绑定变量 matrix
                jni_str!("android/graphics/Matrix"), // 执行语句
                jni_sig!("()V"), // 执行语句
                &[], // 执行语句
            )?; // 错误向上传播
            env.call_method( // 执行语句
                &matrix, // 执行语句
                jni_str!("postRotate"), // 执行语句
                jni_sig!("(F)V"), // 执行语句
                &[JValue::Float(rotation)], // 执行语句
            )?; // 错误向上传播
            let w = env // 绑定变量 w
                .call_method(&bmp, jni_str!("getWidth"), jni_sig!("()I"), &[])? // 调用方法 call_method
                .i()?; // 调用方法 i
            let h = env // 绑定变量 h
                .call_method(&bmp, jni_str!("getHeight"), jni_sig!("()I"), &[])? // 调用方法 call_method
                .i()?; // 调用方法 i
            // Bitmap.createBitmap(bmp, 0, 0, w, h, matrix, true)（中文说明）
            let rotated = env // 绑定变量 rotated
                .call_static_method( // 调用方法 call_static_method
                    jni_str!("android/graphics/Bitmap"), // 执行语句
                    jni_str!("createBitmap"), // 执行语句
                    jni_sig!( // 执行语句
                        "(Landroid/graphics/Bitmap;IIIILandroid/graphics/Matrix;Z)Landroid/graphics/Bitmap;" // 执行语句
                    ), // 结束代码块
                    &[ // 执行语句
                        JValue::Object(&bmp), // 执行语句
                        JValue::Int(0), // 执行语句
                        JValue::Int(0), // 执行语句
                        JValue::Int(w), // 执行语句
                        JValue::Int(h), // 执行语句
                        JValue::Object(&matrix), // 执行语句
                        JValue::Bool(true), // 执行语句
                    ], // 结束代码块
                )? // 错误向上传播
                .l()?; // 调用方法 l
            if !rotated.as_raw().is_null() { // 条件判断
                bmp = rotated; // 赋值 bmp
            } // 结束代码块
        } // 结束代码块

        // FileOutputStream fos = new FileOutputStream(out);（中文说明：文件）
        let jout = env.new_string(&out)?; // 绑定变量 jout
        let fos = env.new_object( // 绑定变量 fos
            jni_str!("java/io/FileOutputStream"), // 执行语句
            jni_sig!("(Ljava/lang/String;)V"), // 执行语句
            &[JValue::Object(&jout)], // 执行语句
        )?; // 错误向上传播
        // bmp.compress(Bitmap.CompressFormat.PNG, 100, fos)（中文说明）
        let png = env // 绑定变量 png
            .get_static_field( // 调用方法 get_static_field
                jni_str!("android/graphics/Bitmap$CompressFormat"), // 执行语句
                jni_str!("PNG"), // 执行语句
                jni_sig!("Landroid/graphics/Bitmap$CompressFormat;"), // 执行语句
            )? // 错误向上传播
            .l()?; // 调用方法 l
        let ok = env // 绑定变量 ok
            .call_method( // 调用方法 call_method
                &bmp, // 执行语句
                jni_str!("compress"), // 执行语句
                jni_sig!("(Landroid/graphics/Bitmap$CompressFormat;ILjava/io/OutputStream;)Z"), // 执行语句
                &[JValue::Object(&png), JValue::Int(100), JValue::Object(&fos)], // 执行语句
            )? // 错误向上传播
            .z()?; // 调用方法 z
        env.call_method(&fos, jni_str!("flush"), jni_sig!("()V"), &[])?; // 错误向上传播
        env.call_method(&fos, jni_str!("close"), jni_sig!("()V"), &[])?; // 错误向上传播
        let _ = env.call_method(&retriever, jni_str!("release"), jni_sig!("()V"), &[]); // 绑定变量 _

        if ok { // 条件判断
            Ok(Ok(())) // 返回成功结果
        } else { // 否则分支
            Ok(Err("视频截帧失败：PNG 写入失败".to_string())) // 返回成功结果
        } // 结束代码块
    }) // 结束代码块
    .map_err(|e| format!("视频截帧失败：{e}")) // 错误处理与转换
    .and_then(|r| r); // 映射转换值
    if result.is_err() { // 条件判断
        let _ = std::fs::remove_file(&cleanup); // 绑定变量 _
    } // 结束代码块
    result // 执行语句
} // 结束代码块
