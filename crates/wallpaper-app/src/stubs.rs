//! Minimal honest stubs compiled ONLY when optional Cargo features（中文说明：可选）
//! (`sense`, `peripherals`, `live`) are disabled (e.g. `--no-default-features`).（中文说明：禁用）
//! Default desktop builds do not compile any module from this file.（中文说明：构建、默认）

#[cfg(not(feature = "sense"))] // 条件编译属性
pub mod sense_stub { // 声明子模块 sense_stub
    use std::sync::atomic::AtomicBool; // 引入模块 std::sync::atomic::AtomicBool
    use std::sync::mpsc::{self, Receiver}; // 引入模块 std::sync::mpsc::
    use std::sync::Arc; // 引入模块 std::sync::Arc
    use std::time::Instant; // 引入模块 std::time::Instant
    use wp_domain::config::{LockAction, SenseCfg}; // 引入模块 wp_domain::config::
    pub use wp_domain::contracts::sense::{FaceHit, Presence, SenseStatus}; // 引入模块 wp_domain::contracts::sense::
    pub use wp_domain::domain::sense::model::FaceModelKind; // 引入模块 wp_domain::domain::sense::model::Face...
    pub use wp_domain::domain::sense::stats::DailyStats; // 引入模块 wp_domain::domain::sense::stats::Dail...

    pub mod face { // 声明子模块 face
        use std::path::PathBuf; // 引入模块 std::path::PathBuf
        use wp_domain::config::config_dir; // 引入模块 wp_domain::config::config_dir
        pub use wp_domain::contracts::sense::FacePose; // 引入模块 wp_domain::contracts::sense::FacePose
        use wp_domain::domain::sense::model::FaceModelKind; // 引入模块 wp_domain::domain::sense::model::Face...

        #[derive(Clone, Debug, Default)] // 派生常用特征实现
        pub struct FaceProfile { // 定义结构体 FaceProfile
            pub name: String, // 字段/参数 name
            pub embeddings: Vec<Vec<f32>>, // 字段/参数 embeddings
            pub model: FaceModelKind, // 字段/参数 model
            pub thumbnail: Option<String>, // 字段/参数 thumbnail
            pub created_ms: u64, // 字段/参数 created_ms
            pub updated_ms: u64, // 字段/参数 updated_ms
        } // 结束代码块

        #[derive(Clone, Debug, Default)] // 派生常用特征实现
        pub struct FaceStore { // 定义结构体 FaceStore
            pub version: u32, // 字段/参数 version
            pub faces: Vec<FaceProfile>, // 字段/参数 faces
        } // 结束代码块

        impl FaceStore { // 实现方法或特征
            pub fn gallery_path() -> PathBuf { // 定义公开函数 gallery_path
                config_dir().join("faces").join("gallery.json") // 调用 config_dir
            } // 结束代码块
            pub fn face_dir() -> PathBuf { // 定义公开函数 face_dir
                config_dir().join("faces") // 调用 config_dir
            } // 结束代码块
            pub fn load() -> Self { // 定义公开函数 load
                Self::default() // 执行语句
            } // 结束代码块
            pub fn names(&self) -> Vec<String> { // 定义公开函数 names
                Vec::new() // 执行语句
            } // 结束代码块
            pub fn has_model(&self, _model: FaceModelKind) -> bool { // 定义公开函数 has_model
                false // 布尔常量值
            } // 结束代码块
            pub fn faces_for(&self, _model: FaceModelKind) -> Vec<&FaceProfile> { // 定义公开函数 faces_for
                Vec::new() // 执行语句
            } // 结束代码块
            pub fn upsert( // 定义公开函数 upsert
                &mut self, // 执行语句
                _name: &str, // 字段/参数 _name
                _model: FaceModelKind, // 字段/参数 _model
                _embeddings: Vec<Vec<f32>>, // 字段/参数 _embeddings
                _thumbnail: Option<&image::RgbImage>, // 字段/参数 _thumbnail
            ) -> Result<(), String> { // 执行语句
                Ok(()) // 返回成功结果
            } // 结束代码块
            pub fn remove_name(&mut self, _name: &str) -> usize { // 定义公开函数 remove_name
                0 // 执行语句
            } // 结束代码块
            pub fn save(&self) -> Result<(), String> { // 定义公开函数 save
                Ok(()) // 返回成功结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    pub mod blur { // 声明子模块 blur
        use std::path::PathBuf; // 引入模块 std::path::PathBuf
        use std::sync::mpsc::{self, Receiver}; // 引入模块 std::sync::mpsc::
        pub fn apply_async(_src: PathBuf) -> Receiver<Result<PathBuf, String>> { // 定义公开函数 apply_async
            let (tx, rx) = mpsc::channel(); // 解构绑定变量
            let _ = tx.send(Err("当前构建未启用 sense 特性".to_string())); // 绑定变量 _
            rx // 执行语句
        } // 结束代码块
        pub fn restore_async(_src: PathBuf) -> Receiver<Result<(), String>> { // 定义公开函数 restore_async
            let (tx, rx) = mpsc::channel(); // 解构绑定变量
            let _ = tx.send(Ok(())); // 绑定变量 _
            rx // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub mod camera { // 声明子模块 camera
        use super::face::{FacePose, FaceStore}; // 引入模块 super::face::
        use image::RgbImage; // 引入模块 image::RgbImage
        use std::sync::{Arc, RwLock}; // 引入模块 std::sync::
        use wp_domain::config::SenseCfg; // 引入模块 wp_domain::config::SenseCfg
        use wp_domain::domain::sense::model::FaceModelKind; // 引入模块 wp_domain::domain::sense::model::Face...

        pub const ENROLL_POSES: [FacePose; 5] = [ // 定义常量 ENROLL_POSES
            FacePose::Front, // 执行语句
            FacePose::Left, // 执行语句
            FacePose::Right, // 执行语句
            FacePose::Up, // 执行语句
            FacePose::Down, // 执行语句
        ]; // 执行语句

        #[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
        pub struct Detection { // 定义结构体 Detection
            pub name: String, // 字段/参数 name
            pub similarity: f32, // 字段/参数 similarity
            pub authorized: bool, // 字段/参数 authorized
            pub enrolled: bool, // 字段/参数 enrolled
            pub verified: bool, // 字段/参数 verified
            pub intruder: bool, // 字段/参数 intruder
            pub known_faces: usize, // 字段/参数 known_faces
            pub unknown_faces: usize, // 字段/参数 unknown_faces
            pub scanned: bool, // 字段/参数 scanned
            pub bbox: (f32, f32, f32, f32), // 字段/参数 bbox
            pub detection_score: f32, // 字段/参数 detection_score
            pub face_count: usize, // 字段/参数 face_count
        } // 结束代码块

        #[derive(Clone)] // 派生常用特征实现
        pub struct CamUpdate { // 定义结构体 CamUpdate
            pub width: u32, // 字段/参数 width
            pub height: u32, // 字段/参数 height
            pub rgb: Arc<Vec<u8>>, // 字段/参数 rgb
            pub compute_backend: String, // 字段/参数 compute_backend
            pub detection: Option<Detection>, // 字段/参数 detection
            pub verification: Option<Detection>, // 字段/参数 verification
            pub verify_attempt: bool, // 字段/参数 verify_attempt
            pub latency_ms: u32, // 字段/参数 latency_ms
            pub fps: f32, // 字段/参数 fps
        } // 结束代码块

        pub enum CamMsg { // 定义枚举 CamMsg
            Frame(Box<CamUpdate>), // 调用 Frame
            Status(String), // 调用 Status
            ModelMissing(String), // 调用 ModelMissing
            Failed(String), // 调用 Failed
            EnrollProgress { // 构造或分支 EnrollProgress
                name: String, // 字段/参数 name
                samples: usize, // 字段/参数 samples
                needed: usize, // 字段/参数 needed
                pose: FacePose, // 字段/参数 pose
                hint: String, // 字段/参数 hint
            }, // 结束代码块
            Enrolled { // 构造或分支 Enrolled
                name: String, // 字段/参数 name
                embeddings: Vec<(FaceModelKind, Vec<Vec<f32>>)>, // 字段/参数 embeddings
                thumbnail: RgbImage, // 字段/参数 thumbnail
            }, // 结束代码块
            EnrollFailed { // 构造或分支 EnrollFailed
                name: String, // 字段/参数 name
                error: String, // 字段/参数 error
            }, // 结束代码块
        } // 结束代码块

        pub struct CameraWorker { // 定义结构体 CameraWorker
            pub device: String, // 字段/参数 device
        } // 结束代码块

        impl CameraWorker { // 实现方法或特征
            pub fn start(_cfg: &SenseCfg, _gallery: Arc<RwLock<FaceStore>>) -> Result<Self, String> { // 定义公开函数 start
                Err("当前构建未启用 sense 特性".to_string()) // 返回错误结果
            } // 结束代码块
            pub fn poll(&self) -> Option<CamMsg> { // 定义公开函数 poll
                None // 空选项值
            } // 结束代码块
            pub fn begin_enroll(&self, _name: impl Into<String>) -> bool { // 定义公开函数 begin_enroll
                false // 布尔常量值
            } // 结束代码块
            pub fn cancel_enroll(&self) -> bool { // 定义公开函数 cancel_enroll
                false // 布尔常量值
            } // 结束代码块
            pub fn reset_tracking(&self) {} // 定义公开函数 reset_tracking
            pub fn set_thresholds(&self, _sface: f32, _arcface: f32) {} // 定义公开函数 set_thresholds
            pub fn verify_once(&self) {} // 定义公开函数 verify_once
            pub fn stop(&self) {} // 定义公开函数 stop
        } // 结束代码块
    } // 结束代码块

    #[derive(Clone, Debug)] // 派生常用特征实现
    pub enum SenseEvent { // 定义枚举 SenseEvent
        Face(FaceHit), // 调用 Face
        NoFace, // 构造或分支 NoFace
        CameraLost, // 构造或分支 CameraLost
        InputActivity, // 构造或分支 InputActivity
        Tick, // 构造或分支 Tick
        ManualLock, // 构造或分支 ManualLock
        VerificationFailed(u32), // 调用 VerificationFailed
        ManualPresent, // 构造或分支 ManualPresent
    } // 结束代码块

    #[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
    pub enum SenseEffect { // 定义枚举 SenseEffect
        EnterCountdown(u32), // 调用 EnterCountdown
        CancelCountdown, // 构造或分支 CancelCountdown
        Lock, // 构造或分支 Lock
        Unlock, // 构造或分支 Unlock
        BlurWallpaper(bool), // 调用 BlurWallpaper
        Log(String), // 调用 Log
    } // 结束代码块

    #[derive(Clone, Debug, Default)] // 派生常用特征实现
    pub struct SenseEngine; // 定义结构体 SenseEngine

    impl SenseEngine { // 实现方法或特征
        pub fn presence(&self) -> Presence { // 定义公开函数 presence
            Presence::Unknown // 执行语句
        } // 结束代码块
        pub fn step(&mut self, _now: Instant, _ev: &SenseEvent, _cfg: &SenseCfg) -> Vec<SenseEffect> { // 定义公开函数 step
            Vec::new() // 执行语句
        } // 结束代码块
        pub fn status(&self, _now: Instant) -> SenseStatus { // 定义公开函数 status
            SenseStatus::default() // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn foreground_fullscreen() -> bool { // 定义公开函数 foreground_fullscreen
        false // 布尔常量值
    } // 结束代码块
    pub fn prefetch_runtime(_cancel: Arc<AtomicBool>) -> Result<String, String> { // 定义公开函数 prefetch_runtime
        Err("当前构建未启用 sense 特性".to_string()) // 返回错误结果
    } // 结束代码块
    pub fn prefetch_runtime_manual(_cancel: Arc<AtomicBool>) -> Result<String, String> { // 定义公开函数 prefetch_runtime_manual
        Err("当前构建未启用 sense 特性".to_string()) // 返回错误结果
    } // 结束代码块
    pub fn runtime_present() -> bool { // 定义公开函数 runtime_present
        false // 布尔常量值
    } // 结束代码块
    pub fn run_lock_actions(_actions: &[LockAction]) -> Vec<(LockAction, Result<(), String>)> { // 定义公开函数 run_lock_actions
        Vec::new() // 执行语句
    } // 结束代码块
    pub fn wake_screen() -> Result<(), String> { // 定义公开函数 wake_screen
        Err("当前构建未启用 sense 特性".to_string()) // 返回错误结果
    } // 结束代码块
    #[allow(dead_code)] // 忽略指定编译警告
    fn _unused_rx() -> Receiver<()> { // 定义函数 _unused_rx
        let (_tx, rx) = mpsc::channel(); // 解构绑定变量
        rx // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(not(feature = "peripherals"))] // 条件编译属性
pub mod hw_stub { // 声明子模块 hw_stub
    use std::path::PathBuf; // 引入模块 std::path::PathBuf
    use wp_domain::config::{AduGuardCfg, ArmouryCfg, KeyBindingCfg}; // 引入模块 wp_domain::config::
    pub use wp_domain::contracts::hardware::{ // 引入模块 wp_domain::contracts::hardware::
        AduGuardSnapshot, AuraSnapshot, FanSnapshot, SystemSnapshot, // 构造或分支 AduGuardSnapshot
    }; // 结束代码块

    pub struct ArmouryWorker { // 定义结构体 ArmouryWorker
        pub snap_aura: AuraSnapshot, // 字段/参数 snap_aura
        pub snap_fans: FanSnapshot, // 字段/参数 snap_fans
        pub snap_keyboard: keyboard::KeyboardSnapshot, // 字段/参数 snap_keyboard
        pub snap_mouse: mouse::MouseSnapshot, // 字段/参数 snap_mouse
        pub snap_system: SystemSnapshot, // 字段/参数 snap_system
    } // 结束代码块

    impl ArmouryWorker { // 实现方法或特征
        pub fn start(_cfg: ArmouryCfg) -> Self { // 定义公开函数 start
            Self { // 构造或分支 Self
                snap_aura: AuraSnapshot::default(), // 字段/参数 snap_aura
                snap_fans: FanSnapshot::default(), // 字段/参数 snap_fans
                snap_keyboard: keyboard::KeyboardSnapshot::default(), // 字段/参数 snap_keyboard
                snap_mouse: mouse::MouseSnapshot::default(), // 字段/参数 snap_mouse
                snap_system: SystemSnapshot::default(), // 字段/参数 snap_system
            } // 结束代码块
        } // 结束代码块
        pub fn poll(&mut self) {} // 定义公开函数 poll
        pub fn request_refresh(&self) {} // 定义公开函数 request_refresh
        pub fn update_cfg(&self, _cfg: ArmouryCfg) {} // 定义公开函数 update_cfg
        pub fn set_active(&self, _on: bool) {} // 定义公开函数 set_active
        pub fn stop(&self) {} // 定义公开函数 stop
    } // 结束代码块

    pub mod adu_guard { // 声明子模块 adu_guard
        use super::*; // 引入模块 super::*
        pub struct AduGuardWorker; // 定义结构体 AduGuardWorker
        impl AduGuardWorker { // 实现方法或特征
            pub fn start(_cfg: AduGuardCfg, _path: PathBuf) -> Self { // 定义公开函数 start
                Self // 执行语句
            } // 结束代码块
            pub fn snapshot(&self) -> AduGuardSnapshot { // 定义公开函数 snapshot
                AduGuardSnapshot::default() // 执行语句
            } // 结束代码块
            pub fn update_cfg(&self, _cfg: AduGuardCfg) {} // 定义公开函数 update_cfg
            pub fn request_check(&self) {} // 定义公开函数 request_check
            pub fn request_kill(&self, _pid: Option<u32>) {} // 定义公开函数 request_kill
            pub fn clear_history(&self) {} // 定义公开函数 clear_history
            pub fn stop(&self) {} // 定义公开函数 stop
        } // 结束代码块
    } // 结束代码块

    pub mod aura { // 声明子模块 aura
        use std::sync::mpsc::{self, Receiver}; // 引入模块 std::sync::mpsc::
        use wp_domain::config::ArmouryCfg; // 引入模块 wp_domain::config::ArmouryCfg
        pub fn apply_async(_cfg: ArmouryCfg) -> Receiver<Result<(), String>> { // 定义公开函数 apply_async
            let (tx, rx) = mpsc::channel(); // 解构绑定变量
            let _ = tx.send(Err("当前构建未启用 peripherals 特性".to_string())); // 绑定变量 _
            rx // 执行语句
        } // 结束代码块
        pub fn cleanup_stale_files() {} // 定义公开函数 cleanup_stale_files
    } // 结束代码块

    pub mod keyboard { // 声明子模块 keyboard
        use super::*; // 引入模块 super::*
        pub use wp_domain::contracts::hardware::keyboard::*; // 引入模块 wp_domain::contracts::hardware::keybo...
        pub fn apply_lighting(_cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_lighting
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_performance(_cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_performance
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_dot_light(_cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_dot_light
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_macros(_cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_macros
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_keymap( // 定义公开函数 apply_keymap
            _layer: u8, // 字段/参数 _layer
            _index: u16, // 字段/参数 _index
            _binding: &KeyBindingCfg, // 字段/参数 _binding
        ) -> Result<String, String> { // 执行语句
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_factory_reset() -> Result<String, String> { // 定义公开函数 apply_factory_reset
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    pub mod mouse { // 声明子模块 mouse
        use super::*; // 引入模块 super::*
        pub use wp_domain::contracts::hardware::mouse::*; // 引入模块 wp_domain::contracts::hardware::mouse::*
        pub fn apply_dpi(_cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_dpi
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_lighting(_cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_lighting
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_performance(_cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_performance
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_matrix(_cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_matrix
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_profile(_profile: u8) -> Result<String, String> { // 定义公开函数 apply_profile
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_os(_cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_os
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn apply_factory_reset() -> Result<String, String> { // 定义公开函数 apply_factory_reset
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(not(feature = "peripherals"))] // 条件编译属性
pub mod media_stub { // 声明子模块 media_stub
    use std::path::{Path, PathBuf}; // 引入模块 std::path::
    use std::sync::mpsc::{self, Receiver}; // 引入模块 std::sync::mpsc::
    pub use wp_domain::contracts::media::{format_time, Kind, Library, State, Track}; // 引入模块 wp_domain::contracts::media::

    pub struct Mpv { // 定义结构体 Mpv
        pub state: State, // 字段/参数 state
    } // 结束代码块

    impl Mpv { // 实现方法或特征
        pub fn start(_video: bool) -> Result<Self, String> { // 定义公开函数 start
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn play(&mut self, _path: &Path) -> Result<(), String> { // 定义公开函数 play
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn play_url(&mut self, _url: &str, _title: &str, _source: &str) -> Result<(), String> { // 定义公开函数 play_url
            Err("当前构建未启用 peripherals 特性".to_string()) // 返回错误结果
        } // 结束代码块
        pub fn set_source(&mut self, _source: &str) {} // 定义公开函数 set_source
        pub fn toggle_pause(&mut self) -> Result<(), String> { // 定义公开函数 toggle_pause
            Ok(()) // 返回成功结果
        } // 结束代码块
        pub fn set_paused(&mut self, _paused: bool) -> Result<(), String> { // 定义公开函数 set_paused
            Ok(()) // 返回成功结果
        } // 结束代码块
        pub fn seek(&mut self, _seconds: f64) -> Result<(), String> { // 定义公开函数 seek
            Ok(()) // 返回成功结果
        } // 结束代码块
        pub fn set_volume(&mut self, _volume: f64) -> Result<(), String> { // 定义公开函数 set_volume
            Ok(()) // 返回成功结果
        } // 结束代码块
        pub fn toggle_mute(&mut self) -> Result<(), String> { // 定义公开函数 toggle_mute
            Ok(()) // 返回成功结果
        } // 结束代码块
        pub fn set_muted(&mut self, _muted: bool) -> Result<(), String> { // 定义公开函数 set_muted
            Ok(()) // 返回成功结果
        } // 结束代码块
        pub fn stop(&mut self) -> Result<(), String> { // 定义公开函数 stop
            Ok(()) // 返回成功结果
        } // 结束代码块
        pub fn toggle_fullscreen(&mut self) -> Result<(), String> { // 定义公开函数 toggle_fullscreen
            Ok(()) // 返回成功结果
        } // 结束代码块
        pub fn set_fullscreen(&mut self, _fullscreen: bool) -> Result<(), String> { // 定义公开函数 set_fullscreen
            Ok(()) // 返回成功结果
        } // 结束代码块
        pub fn poll(&mut self) {} // 定义公开函数 poll
        pub fn is_running(&mut self) -> bool { // 定义公开函数 is_running
            false // 布尔常量值
        } // 结束代码块
        pub fn take_ended(&mut self) -> bool { // 定义公开函数 take_ended
            false // 布尔常量值
        } // 结束代码块
    } // 结束代码块

    #[derive(Clone, Debug, Default)] // 派生常用特征实现
    pub struct Selection { // 定义结构体 Selection
        pub audio: Option<u64>, // 字段/参数 audio
        pub video: Option<u64>, // 字段/参数 video
    } // 结束代码块

    impl Selection { // 实现方法或特征
        pub fn get(&self, kind: Kind) -> Option<u64> { // 定义公开函数 get
            match kind { // 模式匹配分支
                Kind::Audio => self.audio, // 匹配分支处理
                Kind::Video => self.video, // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        pub fn set(&mut self, kind: Kind, id: Option<u64>) { // 定义公开函数 set
            match kind { // 模式匹配分支
                Kind::Audio => self.audio = id, // 匹配分支处理
                Kind::Video => self.video = id, // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    pub fn available() -> bool { // 定义公开函数 available
        false // 布尔常量值
    } // 结束代码块
    pub fn next_index(_len: usize, _cur: Option<usize>, _step: isize, _repeat: bool) -> Option<usize> { // 定义公开函数 next_index
        None // 空选项值
    } // 结束代码块
    pub fn scan_libraries_async( // 定义公开函数 scan_libraries_async
        _audio_dirs: Vec<PathBuf>, // 字段/参数 _audio_dirs
        _video_dirs: Vec<PathBuf>, // 字段/参数 _video_dirs
    ) -> Receiver<Library> { // 执行语句
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        let _ = tx.send(Library::default()); // 绑定变量 _
        rx // 执行语句
    } // 结束代码块

    pub mod musiclib { // 声明子模块 musiclib
        pub use wp_domain::contracts::media::{ // 引入模块 wp_domain::contracts::media::
            MusicLibraryView, Provider, SearchView, Song, TagGroup, ViewMode, MUSIC_LIBRARY_SOURCE, // 构造或分支 MusicLibraryView
        }; // 结束代码块

        pub enum Event { // 定义枚举 Event
            CategoriesLoaded, // 构造或分支 CategoriesLoaded
            SongsLoaded, // 构造或分支 SongsLoaded
            SearchLoaded { count: usize }, // 构造或分支 SearchLoaded
            SearchFailed { error: String }, // 构造或分支 SearchFailed
            PlayReady { song: Song, url: String }, // 构造或分支 PlayReady
            PlayFailed { song: Song, error: String }, // 构造或分支 PlayFailed
        } // 结束代码块

        #[derive(Default)] // 派生常用特征实现
        pub struct SearchState { // 定义结构体 SearchState
            pub open: bool, // 字段/参数 open
            pub keyword: String, // 字段/参数 keyword
            pub origin_title: String, // 字段/参数 origin_title
            pub results: Vec<Song>, // 字段/参数 results
            pub loading: bool, // 字段/参数 loading
            pub error: Option<String>, // 字段/参数 error
        } // 结束代码块

        #[derive(Default)] // 派生常用特征实现
        pub struct MusicLibrary { // 定义结构体 MusicLibrary
            pub view: ViewMode, // 字段/参数 view
            pub groups: Vec<TagGroup>, // 字段/参数 groups
            pub group: usize, // 字段/参数 group
            pub tag: String, // 字段/参数 tag
            pub songs: Vec<Song>, // 字段/参数 songs
            pub current: Option<Song>, // 字段/参数 current
            pub loading_categories: bool, // 字段/参数 loading_categories
            pub loading_songs: bool, // 字段/参数 loading_songs
            pub refining: bool, // 字段/参数 refining
            pub error: Option<String>, // 字段/参数 error
            pub info: String, // 字段/参数 info
            pub play_error: Option<String>, // 字段/参数 play_error
            pub pending_play: Option<Song>, // 字段/参数 pending_play
            pub search: SearchState, // 字段/参数 search
        } // 结束代码块

        impl MusicLibrary { // 实现方法或特征
            pub fn new() -> Self { // 定义公开函数 new
                Self::default() // 执行语句
            } // 结束代码块
            pub fn as_view(&self) -> MusicLibraryView<'_> { // 定义公开函数 as_view
                MusicLibraryView { // 构造或分支 MusicLibraryView
                    view: self.view, // 字段/参数 view
                    groups: &self.groups, // 字段/参数 groups
                    group: self.group, // 字段/参数 group
                    tag: &self.tag, // 字段/参数 tag
                    songs: &self.songs, // 字段/参数 songs
                    current: self.current.as_ref(), // 字段/参数 current
                    loading_categories: false, // 字段/参数 loading_categories
                    loading_songs: false, // 字段/参数 loading_songs
                    refining: false, // 字段/参数 refining
                    error: self.error.as_deref(), // 字段/参数 error
                    info: &self.info, // 字段/参数 info
                    play_error: self.play_error.as_deref(), // 字段/参数 play_error
                    search: SearchView { // 字段/参数 search
                        open: false, // 字段/参数 open
                        keyword: "", // 字段/参数 keyword
                        origin_title: "", // 字段/参数 origin_title
                        results: &[], // 字段/参数 results
                        loading: false, // 字段/参数 loading
                        error: None, // 字段/参数 error
                    }, // 结束代码块
                } // 结束代码块
            } // 结束代码块
            pub fn active_tag_name(&self) -> String { // 定义公开函数 active_tag_name
                self.groups // 执行语句
                    .iter() // 调用方法 iter
                    .flat_map(|g| g.tags.iter()) // 调用方法 flat_map
                    .find(|t| t.id == self.tag) // 调用方法 find
                    .map(|t| t.name.clone()) // 映射转换值
                    .unwrap_or_else(|| "推荐".to_string()) // 调用方法 unwrap_or_else
            } // 结束代码块
            pub fn ensure_loaded(&mut self) {} // 定义公开函数 ensure_loaded
            pub fn select_group(&mut self, _index: usize) {} // 定义公开函数 select_group
            pub fn select_tag(&mut self, _tag_id: &str) {} // 定义公开函数 select_tag
            pub fn refresh(&mut self) {} // 定义公开函数 refresh
            pub fn song_at(&self, _index: usize) -> Option<Song> { // 定义公开函数 song_at
                None // 空选项值
            } // 结束代码块
            pub fn start_play(&mut self, _song: Song) {} // 定义公开函数 start_play
            pub fn start_search_play(&mut self, _index: usize) -> Option<Song> { // 定义公开函数 start_search_play
                None // 空选项值
            } // 结束代码块
            pub fn search_keyword(&mut self, _keyword: &str) {} // 定义公开函数 search_keyword
            pub fn search_song(&mut self, _song: &Song) {} // 定义公开函数 search_song
            pub fn close_search(&mut self) {} // 定义公开函数 close_search
            pub fn mark_playing(&mut self, _song: Song) {} // 定义公开函数 mark_playing
            pub fn clear_playback(&mut self) {} // 定义公开函数 clear_playback
            pub fn step_target(&self, _step: isize, _repeat: bool) -> Option<Song> { // 定义公开函数 step_target
                None // 空选项值
            } // 结束代码块
            pub fn poll(&mut self) -> Vec<Event> { // 定义公开函数 poll
                Vec::new() // 执行语句
            } // 结束代码块
            pub fn set_search_keyword(&mut self, _keyword: String) {} // 定义公开函数 set_search_keyword
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(not(feature = "live"))] // 条件编译属性
pub mod live_stub { // 声明子模块 live_stub
    pub use wp_domain::contracts::live::{LivePhase, LiveSnapshot}; // 引入模块 wp_domain::contracts::live::
    use wp_domain::domain::live::model::Channel; // 引入模块 wp_domain::domain::live::model::Channel

    #[derive(Default)] // 派生常用特征实现
    pub struct LiveController { // 定义结构体 LiveController
        channels: Vec<Channel>, // 字段/参数 channels
    } // 结束代码块

    impl LiveController { // 实现方法或特征
        pub fn new() -> Self { // 定义公开函数 new
            Self::default() // 执行语句
        } // 结束代码块
        pub fn channels(&self) -> &[Channel] { // 定义公开函数 channels
            &self.channels // 执行语句
        } // 结束代码块
        pub fn channel(&self, _pid: &str) -> Option<&Channel> { // 定义公开函数 channel
            None // 空选项值
        } // 结束代码块
        pub fn snapshot(&self) -> LiveSnapshot { // 定义公开函数 snapshot
            LiveSnapshot::default() // 执行语句
        } // 结束代码块
        pub fn play(&mut self, _pid: &str) {} // 定义公开函数 play
        pub fn switch_channel(&mut self, _pid: &str) {} // 定义公开函数 switch_channel
        pub fn set_quality(&mut self, _def: &str) {} // 定义公开函数 set_quality
        pub fn stop(&mut self) {} // 定义公开函数 stop
        pub fn tick(&mut self) {} // 定义公开函数 tick
        pub fn set_volume(&mut self, _vol: f64) {} // 定义公开函数 set_volume
        pub fn toggle_mute(&mut self) {} // 定义公开函数 toggle_mute
        pub fn toggle_pause(&mut self) {} // 定义公开函数 toggle_pause
        pub fn set_fullscreen(&mut self, _fs: bool) {} // 定义公开函数 set_fullscreen
        pub fn sync_embed_viewport(&mut self, _vp: wp_domain::contracts::live::LiveEmbedViewport) {}
        pub fn is_embedded(&self) -> bool {
            false
        }
    } // 结束代码块
} // 结束代码块

#[cfg(not(feature = "remote"))]
pub mod remote_stub {
    use eframe::egui;
    use std::path::PathBuf;

    #[derive(Clone, Debug, Default)]
    pub struct RemoteSettings {
        pub relay_url: String,
        pub p2p_server: String,
        pub display_name: String,
        pub target_fps: u8,
        pub auto_reconnect: bool,
        pub start_host_on_launch: bool,
        pub keep_share_session: bool,
        pub file_download_dir: String,
        pub file_share_dir: String,
        pub file_receive_quota_gb: u32,
    }

    #[derive(Default)]
    pub struct RemoteController {
        pub settings: RemoteSettings,
        pub share_running: bool,
        pub fullscreen: bool,
    }

    impl RemoteController {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn attach_window(&mut self, _hwnd: isize) {}
        pub fn is_live(&self) -> bool {
            false
        }
        pub fn is_connecting(&self) -> bool {
            false
        }
        pub fn is_busy(&self) -> bool {
            false
        }
        pub fn save_settings(&mut self) {}
        pub fn connect(
            &mut self,
            _code: &str,
            _password: &str,
            _repaint: impl Fn() + Send + Sync + 'static,
        ) -> Result<(), String> {
            Err("当前构建未启用 remote 特性".into())
        }
        pub fn disconnect(&mut self) {}
        pub fn send_file(&mut self, _path: PathBuf) {}
        pub fn start_host(&mut self) {}
        pub fn stop_host(&mut self) {}
        pub fn tick(&mut self, _ctx: &egui::Context) {}
        pub fn shutdown(&mut self) {}
    }
}

#[cfg(not(feature = "peripherals"))] // 条件编译属性
pub mod report_stub { // 声明子模块 report_stub
    use eframe::egui; // 引入模块 eframe::egui
    pub const ISSUES_URL: &str = "https://github.com/shuying-code/wallpaper-rs/issues"; // 定义常量 ISSUES_URL
    pub fn install(_enabled: bool, _token: String) {} // 定义公开函数 install
    pub fn bind_ui(_ctx: egui::Context) {} // 定义公开函数 bind_ui
    pub fn set_ui_idle(_idle: bool) {} // 定义公开函数 set_ui_idle
    pub fn set_ui_visible(_visible: bool) {} // 定义公开函数 set_ui_visible
    pub fn set_main_window(_hwnd: isize) {} // 定义公开函数 set_main_window
    pub fn heartbeat() {} // 定义公开函数 heartbeat
    pub fn reset_heartbeat() {} // 定义公开函数 reset_heartbeat
    pub fn note(_msg: &str) {} // 定义公开函数 note
    pub fn thread_state(_thread: &str, _stage: &str, _active: bool) {} // 定义公开函数 thread_state
    pub fn app_state(_mode: &str, _running: bool, _playlist_len: usize, _current: &std::path::Path) {} // 定义公开函数 app_state
    pub fn set_enabled(_v: bool) {} // 定义公开函数 set_enabled
    pub fn set_scene(_s: &str) {} // 定义公开函数 set_scene
    pub fn report_error(_source: &str, _msg: &str) {} // 定义公开函数 report_error
    pub fn report_manual() {} // 定义公开函数 report_manual
    pub fn report_manual_with_text(_user_text: &str) {} // 定义公开函数 report_manual_with_text
    pub fn log_path() -> std::path::PathBuf { // 定义公开函数 log_path
        wp_domain::config::config_dir().join("logs").join("report.log") // 字段/参数 wp_domain
    } // 结束代码块
    pub fn has_token() -> bool { // 定义公开函数 has_token
        false // 布尔常量值
    } // 结束代码块
} // 结束代码块

pub mod pages_stub { // 声明子模块 pages_stub
    pub use wp_ui_pages::{ // 引入模块 wp_ui_pages::
        EnrollView, FaceCardView, FaceModelStatusView, HardwareView, PageAction, SenseView, // 构造或分支 EnrollView
    }; // 结束代码块

    #[cfg(feature = "peripherals")] // 条件编译属性
    pub use wp_ui_pages::{hardware, media}; // 引入模块 wp_ui_pages::
    #[cfg(feature = "sense")] // 条件编译属性
    pub use wp_ui_pages::sense; // 引入模块 wp_ui_pages::sense
    #[cfg(feature = "live")] // 条件编译属性
    pub use wp_ui_pages::live; // 引入模块 wp_ui_pages::live
    #[cfg(feature = "remote")] // 条件编译属性
    pub use wp_ui_pages::remote; // 引入模块 wp_ui_pages::remote

    #[cfg(not(feature = "peripherals"))] // 条件编译属性
    pub mod hardware { // 声明子模块 hardware
        use super::{HardwareView, PageAction}; // 引入模块 super::
        use eframe::egui; // 引入模块 eframe::egui
        use wp_domain::config::ArmouryCfg; // 引入模块 wp_domain::config::ArmouryCfg
        use wp_domain::tab::Tab; // 引入模块 wp_domain::tab::Tab

        pub struct HwCtx<'a> { // 定义结构体 HwCtx
            pub view: &'a HardwareView, // 字段/参数 view
            pub cfg: &'a mut ArmouryCfg, // 字段/参数 cfg
            pub actions: &'a mut Vec<PageAction>, // 字段/参数 actions
            pub compact: bool, // 字段/参数 compact
            pub applying: bool, // 字段/参数 applying
            pub apply_msg: Option<(bool, String)>, // 字段/参数 apply_msg
            pub keyboard_applying: bool, // 字段/参数 keyboard_applying
            pub keyboard_apply_msg: Option<(bool, String)>, // 字段/参数 keyboard_apply_msg
            pub mouse_applying: bool, // 字段/参数 mouse_applying
            pub mouse_apply_msg: Option<(bool, String)>, // 字段/参数 mouse_apply_msg
        } // 结束代码块

        pub fn mobile_notice(ui: &mut egui::Ui, _tab: Tab) { // 定义公开函数 mobile_notice
            ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
        } // 结束代码块
        pub mod adu_guard { // 声明子模块 adu_guard
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
        pub mod dashboard { // 声明子模块 dashboard
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
        pub mod devices { // 声明子模块 devices
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
        pub mod fan { // 声明子模块 fan
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
        pub mod keyboard { // 声明子模块 keyboard
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
        pub mod lighting { // 声明子模块 lighting
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
        pub mod mouse { // 声明子模块 mouse
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    #[cfg(not(feature = "peripherals"))] // 条件编译属性
    pub mod media { // 声明子模块 media
        use wp_domain::config::MediaCfg; // 引入模块 wp_domain::config::MediaCfg
        use wp_domain::contracts::media::{Kind, Library, State}; // 引入模块 wp_domain::contracts::media::

        #[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
        pub enum MediaAction { // 定义枚举 MediaAction
            PickFolder(Kind), // 调用 PickFolder
            RemoveFolder(Kind, usize), // 调用 RemoveFolder
            Rescan(Kind), // 调用 Rescan
            Play(Kind, u64), // 调用 Play
            Toggle, // 构造或分支 Toggle
            Next, // 构造或分支 Next
            Prev, // 构造或分支 Prev
            Seek(f64), // 调用 Seek
            Volume(Kind, f64), // 调用 Volume
            Mute(Kind), // 调用 Mute
            Stop, // 构造或分支 Stop
            Save, // 构造或分支 Save
            OpenMedia(Kind, u64), // 调用 OpenMedia
            Reveal(Kind, u64), // 调用 Reveal
            Fullscreen, // 构造或分支 Fullscreen
        } // 结束代码块

        pub struct MediaCtx<'a> { // 定义结构体 MediaCtx
            pub kind: Kind, // 字段/参数 kind
            pub cfg: &'a mut MediaCfg, // 字段/参数 cfg
            pub lib: &'a Library, // 字段/参数 lib
            pub state: &'a State, // 字段/参数 state
            pub selected: Option<u64>, // 字段/参数 selected
            pub playing_id: Option<u64>, // 字段/参数 playing_id
            pub actions: &'a mut Vec<MediaAction>, // 字段/参数 actions
            pub compact: bool, // 字段/参数 compact
            pub scanning: bool, // 字段/参数 scanning
            pub mpv_ready: bool, // 字段/参数 mpv_ready
            pub error: Option<String>, // 字段/参数 error
            pub source: &'a str, // 字段/参数 source
        } // 结束代码块

        pub mod music { // 声明子模块 music
            pub fn ui(_ctx: &mut super::MediaCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
        pub mod video { // 声明子模块 video
            pub fn ui(_ctx: &mut super::MediaCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
        pub mod library { // 声明子模块 library
            use eframe::egui; // 引入模块 eframe::egui
            use std::collections::HashMap; // 引入模块 std::collections::HashMap
            use wp_domain::contracts::media::{MusicLibraryView, State, ViewMode}; // 引入模块 wp_domain::contracts::media::

            #[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
            pub enum MusicLibraryAction { // 定义枚举 MusicLibraryAction
                SelectGroup(usize), // 调用 SelectGroup
                SelectTag(String), // 调用 SelectTag
                SetView(ViewMode), // 调用 SetView
                Refresh, // 构造或分支 Refresh
                SearchInput(String), // 调用 SearchInput
                SubmitSearch, // 构造或分支 SubmitSearch
                Play(usize), // 调用 Play
                SearchSong(usize), // 调用 SearchSong
                PlaySearch(usize), // 调用 PlaySearch
                CloseSearch, // 构造或分支 CloseSearch
                Toggle, // 构造或分支 Toggle
                Prev, // 构造或分支 Prev
                Next, // 构造或分支 Next
                Stop, // 构造或分支 Stop
                Seek(f64), // 调用 Seek
                Volume(f64), // 调用 Volume
                Mute, // 构造或分支 Mute
            } // 结束代码块

            pub struct LibraryCtx<'a> { // 定义结构体 LibraryCtx
                pub lib: MusicLibraryView<'a>, // 字段/参数 lib
                pub state: &'a State, // 字段/参数 state
                pub covers: &'a HashMap<String, Option<egui::TextureHandle>>, // 字段/参数 covers
                pub compact: bool, // 字段/参数 compact
                pub mpv_ready: bool, // 字段/参数 mpv_ready
                pub actions: &'a mut Vec<MusicLibraryAction>, // 字段/参数 actions
                pub cover_requests: &'a mut Vec<(String, String)>, // 字段/参数 cover_requests
            } // 结束代码块

            pub fn ui(_ctx: &mut LibraryCtx, ui: &mut egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 peripherals 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    #[cfg(not(feature = "sense"))] // 条件编译属性
    pub mod sense { // 声明子模块 sense
        use super::{PageAction, SenseView}; // 引入模块 super::
        use wp_domain::config::SenseCfg; // 引入模块 wp_domain::config::SenseCfg

        pub struct SenseCtx<'a> { // 定义结构体 SenseCtx
            pub view: &'a SenseView, // 字段/参数 view
            pub cfg: &'a mut SenseCfg, // 字段/参数 cfg
            pub actions: &'a mut Vec<PageAction>, // 字段/参数 actions
            pub compact: bool, // 字段/参数 compact
        } // 结束代码块

        pub mod monitor { // 声明子模块 monitor
            pub fn ui(_ctx: &mut super::SenseCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 sense 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
        pub mod policy { // 声明子模块 policy
            pub fn ui(_ctx: &mut super::SenseCtx, ui: &mut eframe::egui::Ui) { // 定义公开函数 ui
                ui.label("当前构建未启用 sense 特性。"); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    #[cfg(not(feature = "live"))] // 条件编译属性
    pub mod live { // 声明子模块 live
        use eframe::egui; // 引入模块 eframe::egui
        use wp_domain::contracts::live::LiveSnapshot; // 引入模块 wp_domain::contracts::live::LiveSnapshot
        use wp_domain::domain::live::model::Channel; // 引入模块 wp_domain::domain::live::model::Channel

        #[derive(Clone, Debug, Default)] // 派生常用特征实现
        pub struct LiveUiState { // 定义结构体 LiveUiState
            pub filter: usize, // 字段/参数 filter
            pub query: String, // 字段/参数 query
            pub selected_pid: Option<String>, // 字段/参数 selected_pid
        } // 结束代码块

        #[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
        pub enum LiveAction { // 定义枚举 LiveAction
            Play(String), // 调用 Play
            Switch(String), // 调用 Switch
            Quality(String), // 调用 Quality
            Stop, // 构造或分支 Stop
            TogglePause, // 暂停 / 继续播放
            Fullscreen, // 构造或分支 Fullscreen
            Windowed, // 构造或分支 Windowed
            Volume(u32), // 调用 Volume
            ToggleMute, // 构造或分支 ToggleMute
        } // 结束代码块

        pub fn ui( // 定义公开函数 ui
            ui: &mut egui::Ui, // 字段/参数 ui
            _snapshot: &LiveSnapshot, // 字段/参数 _snapshot
            _channels: &[Channel], // 字段/参数 _channels
            _state: &mut LiveUiState, // 字段/参数 _state
            _actions: &mut Vec<LiveAction>, // 字段/参数 _actions
            _compact: bool, // 字段/参数 _compact
        ) -> Option<egui::Rect> { // 执行语句
            ui.label("当前构建未启用 live 特性。"); // 执行语句
            None
        } // 结束代码块
    } // 结束代码块

    #[cfg(not(feature = "remote"))]
    pub mod remote {
        use eframe::egui;

        #[derive(Clone, Debug, Default)]
        pub struct RemoteUiState;

        #[derive(Clone, Debug, PartialEq, Eq)]
        pub enum RemoteAction {
            Connect { code: String, password: String },
            Disconnect,
            ToggleFullscreen,
            PickSendFile,
            PickDownloadDir,
            PickShareDir,
            OpenHostTab,
            OpenSettingsTab,
            RestartElevated,
            CopyText(String),
        }

        pub fn connect_ui(
            ui: &mut egui::Ui,
            _remote: &mut crate::remote_api::RemoteController,
            _state: &mut RemoteUiState,
            _actions: &mut Vec<RemoteAction>,
            _compact: bool,
        ) {
            ui.label("当前构建未启用 remote 特性。");
        }

        pub fn host_ui(
            ui: &mut egui::Ui,
            _remote: &mut crate::remote_api::RemoteController,
            _state: &mut RemoteUiState,
            _actions: &mut Vec<RemoteAction>,
            _compact: bool,
        ) {
            ui.label("当前构建未启用 remote 特性。");
        }

        pub fn settings_ui(
            ui: &mut egui::Ui,
            _remote: &mut crate::remote_api::RemoteController,
            _actions: &mut Vec<RemoteAction>,
        ) {
            ui.label("当前构建未启用 remote 特性。");
        }
    }
} // 结束代码块
