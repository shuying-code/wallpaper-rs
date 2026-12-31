//! 接口层：desktop egui 界面、主题控件与 Android 入口/JNI 桥接。

#[cfg(target_os = "android")]
pub mod android;
#[cfg(target_os = "android")]
pub mod android_jni;
pub mod ui;
