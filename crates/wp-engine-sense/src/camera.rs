//! 摄像头采集、在场检测、多脸巡检与录入线程。
//!
//! 采集和推理都在后台线程完成；YuNet 负责逐帧在场检测，SFace / ArcFace
//! 用于定时验证和约每秒一次的多脸巡检。
//! UI 只消费最新一帧结果，不阻塞 egui。

use crate::face::{ // 引入模块 crate::face::
    self, bbox_px, estimate_pose, pose_hint, pose_matches, region_sharpness, FaceDetection, // 执行语句
    FaceEngine, FacePose, FaceStore, PoseEstimate, // 构造或分支 FaceEngine
}; // 结束代码块
use wp_domain::domain::sense::model::FaceModelKind; // 引入模块 wp_domain::domain::sense::model::Face...
use wp_domain::config::SenseCfg; // 引入模块 wp_domain::config::SenseCfg
use image::{Rgb, RgbImage}; // 引入模块 image::
use nokhwa::pixel_format::RgbFormat; // 引入模块 nokhwa::pixel_format::RgbFormat
use nokhwa::utils::{ // 引入模块 nokhwa::utils::
    CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType, Resolution, // 构造或分支 CameraFormat
}; // 结束代码块
use nokhwa::Camera; // 引入模块 nokhwa::Camera
use std::collections::{HashMap, VecDeque}; // 引入模块 std::collections::
use std::path::PathBuf; // 引入模块 std::path::PathBuf
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering}; // 引入模块 std::sync::atomic::
use std::sync::mpsc::{Receiver, Sender}; // 引入模块 std::sync::mpsc::
use std::sync::{mpsc, Arc, RwLock}; // 引入模块 std::sync::
use std::thread::JoinHandle; // 引入模块 std::thread::JoinHandle
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH}; // 引入模块 std::time::

/// 分析节奏按场景自适应：无人时低频巡检，有人时保证交互，录入 / 验证时更快。
/// 固定 180ms（约 5.5 fps）会让老机器在没人看镜头时也持续满负荷解码和推理。
const ANALYSIS_IDLE_MS: u64 = 450; // 定义常量 ANALYSIS_IDLE_MS
const ANALYSIS_FACE_MS: u64 = 220; // 定义常量 ANALYSIS_FACE_MS
const ANALYSIS_VERIFY_MS: u64 = 150; // 定义常量 ANALYSIS_VERIFY_MS
const ANALYSIS_ENROLL_MS: u64 = 100; // 定义常量 ANALYSIS_ENROLL_MS
/// 多维度录入顺序：正面 → 左右侧脸 → 抬头 / 低头。
pub const ENROLL_POSES: [FacePose; 5] = [ // 定义常量 ENROLL_POSES
    FacePose::Front, // 执行语句
    FacePose::Left, // 执行语句
    FacePose::Right, // 执行语句
    FacePose::Up, // 执行语句
    FacePose::Down, // 执行语句
]; // 执行语句
const ENROLL_TIMEOUT: Duration = Duration::from_secs(60); // 定义常量 ENROLL_TIMEOUT
const ENROLL_CAPTURE_GAP: Duration = Duration::from_millis(600); // 定义常量 ENROLL_CAPTURE_GAP
const ENROLL_MIN_FACE_PX: f32 = 84.0; // 定义常量 ENROLL_MIN_FACE_PX
const ENROLL_MIN_SCORE: f32 = 0.82; // 定义常量 ENROLL_MIN_SCORE
const ENROLL_MIN_SHARPNESS: f32 = 12.0; // 定义常量 ENROLL_MIN_SHARPNESS

/// 解锁状态下多脸巡检间隔。比定时验证更快，没有已录入本人时，陌生人出现后约 2–3 秒内锁定。
const MATCH_MIN_FACE_PX: f32 = 46.0; // 定义常量 MATCH_MIN_FACE_PX
const UNLOCK_MIN_FACE_PX: f32 = 56.0; // 定义常量 UNLOCK_MIN_FACE_PX
const MATCH_MIN_SCORE: f32 = 0.78; // 定义常量 MATCH_MIN_SCORE
/// 融合结果至少要有一帧达到这个质量分才允许授权，避免连续模糊帧误解锁。
const MATCH_MIN_QUALITY: f32 = 0.30; // 定义常量 MATCH_MIN_QUALITY
const STRANGER_STREAK_WITH_KNOWN: u32 = 3; // 定义常量 STRANGER_STREAK_WITH_KNOWN
const STRANGER_STREAK_ALONE: u32 = 9; // 定义常量 STRANGER_STREAK_ALONE
/// 至少跨两帧命中同一姓名才允许用于解锁 / 定时验证；单帧高分只做界面提示。
const FUSION_MIN_SAMPLES: usize = 2; // 定义常量 FUSION_MIN_SAMPLES

/// 不同模型的速度与内存差异较大，分别调整巡检密度和融合窗口。
fn identity_scan_interval(kind: FaceModelKind) -> Duration { // 定义函数 identity_scan_interval
    match kind { // 模式匹配分支
        FaceModelKind::Sface128 => Duration::from_millis(800), // 匹配分支处理
        FaceModelKind::ArcFace512 => Duration::from_millis(900), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn fusion_window(kind: FaceModelKind) -> Duration { // 定义函数 fusion_window
    match kind { // 模式匹配分支
        FaceModelKind::Sface128 => Duration::from_secs(3), // 匹配分支处理
        FaceModelKind::ArcFace512 => Duration::from_secs(4), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn faces_per_scan(models: &[FaceModelKind]) -> usize { // 定义函数 faces_per_scan
    // 单帧最多处理 4 张足够大的人脸，避免多人画面把 CPU 推理量放大数倍。
    if models.contains(&FaceModelKind::ArcFace512) { // 条件判断
        3 // 执行语句
    } else { // 否则分支
        4 // 执行语句
    } // 结束代码块
} // 结束代码块

/// 一帧识别结果。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct Detection { // 定义结构体 Detection
    /// 命中档案的名字；未命中时为「陌生人」，人脸库为空时为「未录入人脸」。
    pub name: String, // 字段/参数 name
    pub similarity: f32, // 字段/参数 similarity
    pub authorized: bool, // 字段/参数 authorized
    /// 是否命中本地已录入档案；仅在场检测时为 `false`。
    pub enrolled: bool, // 字段/参数 enrolled
    /// 是否来自一次真正的身份验证；逐帧在场检测为 `false`。
    pub verified: bool, // 字段/参数 verified
    /// 是否确认画面中存在未授权人脸，且画面里没有已录入本人。用于陌生人锁屏，
    /// 避免把“暂时没认出来”的本人误判成陌生人。
    pub intruder: bool, // 字段/参数 intruder
    pub known_faces: usize, // 字段/参数 known_faces
    pub unknown_faces: usize, // 字段/参数 unknown_faces
    /// 本帧是否已经做过身份巡检；`false` 表示只有 YuNet 在场检测。
    pub scanned: bool, // 字段/参数 scanned
    /// 相对画面的归一化框 `(x1, y1, x2, y2)`。
    pub bbox: (f32, f32, f32, f32), // 字段/参数 bbox
    pub detection_score: f32, // 字段/参数 detection_score
    pub face_count: usize, // 字段/参数 face_count
} // 结束代码块

/// 实时画面与识别结果。
#[derive(Clone)] // 派生常用特征实现
pub struct CamUpdate { // 定义结构体 CamUpdate
    pub width: u32, // 字段/参数 width
    pub height: u32, // 字段/参数 height
    pub rgb: Arc<Vec<u8>>, // 字段/参数 rgb
    /// 本帧推理实际使用的计算后端（DirectML GPU / CPU）。
    pub compute_backend: String, // 字段/参数 compute_backend
    /// 逐帧在场检测结果；身份巡检帧会附带已授权 / 未授权人数。
    pub detection: Option<Detection>, // 字段/参数 detection
    /// 本次定时验证的结果；只有 `verify_attempt` 为真的帧才可能有值。
    pub verification: Option<Detection>, // 字段/参数 verification
    /// 这一帧是否执行了一次定时身份验证（即使没有检测到人脸也为真）。
    pub verify_attempt: bool, // 字段/参数 verify_attempt
    pub latency_ms: u32, // 字段/参数 latency_ms
    pub fps: f32, // 字段/参数 fps
} // 结束代码块

/// 采集线程回传的消息。
pub enum CamMsg { // 定义枚举 CamMsg
    Frame(Box<CamUpdate>), // 调用 Frame
    EnrollProgress { // 构造或分支 EnrollProgress
        name: String, // 字段/参数 name
        samples: usize, // 字段/参数 samples
        needed: usize, // 字段/参数 needed
        pose: FacePose, // 字段/参数 pose
        hint: String, // 字段/参数 hint
    }, // 结束代码块
    Enrolled { // 构造或分支 Enrolled
        name: String, // 字段/参数 name
        /// 同一个录入会话生成的模型特征：`[(模型, 每个角度的特征 + 平均特征)]`。
        embeddings: Vec<(FaceModelKind, Vec<Vec<f32>>)>, // 字段/参数 embeddings
        thumbnail: RgbImage, // 字段/参数 thumbnail
    }, // 结束代码块
    EnrollFailed { // 构造或分支 EnrollFailed
        name: String, // 字段/参数 name
        error: String, // 字段/参数 error
    }, // 结束代码块
    /// 人脸识别模型尚未下载；在场检测仍可继续。
    ModelMissing(String), // 调用 ModelMissing
    Failed(String), // 调用 Failed
    Status(String), // 调用 Status
} // 结束代码块

enum CamCommand { // 定义枚举 CamCommand
    Enroll(String), // 调用 Enroll
    CancelEnroll, // 构造或分支 CancelEnroll
    ResetTracking, // 构造或分支 ResetTracking
    Stop, // 构造或分支 Stop
} // 结束代码块

struct EnrollState { // 定义结构体 EnrollState
    name: String, // 字段/参数 name
    /// 每次姿态采集只保留一帧；这一帧同时提供给 128 / 512 两套模型。
    samples: Vec<Vec<(FaceModelKind, Vec<f32>)>>, // 字段/参数 samples
    started: Instant, // 字段/参数 started
    step: usize, // 字段/参数 step
    last_capture: Option<Instant>, // 字段/参数 last_capture
    front_pose: Option<PoseEstimate>, // 字段/参数 front_pose
    best_thumb: Option<(f32, RgbImage)>, // 字段/参数 best_thumb
} // 结束代码块

/// 采集线程句柄。
pub struct CameraWorker { // 定义结构体 CameraWorker
    pub device: String, // 字段/参数 device
    pub format: String, // 字段/参数 format
    cmds: Sender<CamCommand>, // 字段/参数 cmds
    rx: Receiver<CamMsg>, // 字段/参数 rx
    running: Arc<AtomicBool>, // 字段/参数 running
    threshold_sface_bits: Arc<AtomicU32>, // 字段/参数 threshold_sface_bits
    threshold_arcface_bits: Arc<AtomicU32>, // 字段/参数 threshold_arcface_bits
    verify_pending: Arc<AtomicBool>, // 字段/参数 verify_pending
    join: Option<JoinHandle<()>>, // 字段/参数 join
} // 结束代码块

impl CameraWorker { // 实现方法或特征
    /// 启动后台采集。设备 / 模型错误会通过 `CamMsg::Failed` 回传，
    /// 这样 UI 不会在启动阶段被摄像头驱动阻塞。
    pub fn start(cfg: &SenseCfg, gallery: Arc<RwLock<FaceStore>>) -> Result<Self, String> { // 定义公开函数 start
        let cameras = face::list_cameras(); // 绑定变量 cameras
        if cameras.is_empty() { // 条件判断
            return Err("未发现可用摄像头；请检查系统隐私授权与设备连接".to_string()); // 返回结果
        } // 结束代码块
        let (camera_index, device) = resolve_camera(&cfg.camera_id, &cameras)?; // 解构绑定变量
        let (cmd_tx, cmd_rx) = mpsc::channel(); // 解构绑定变量
        let (msg_tx, msg_rx) = mpsc::channel(); // 解构绑定变量
        let running = Arc::new(AtomicBool::new(true)); // 绑定变量 running
        let threshold_sface_bits = Arc::new(AtomicU32::new(cfg.threshold.to_bits())); // 绑定变量 threshold_sface_bits
        let threshold_arcface_bits = Arc::new(AtomicU32::new(cfg.threshold_arcface.to_bits())); // 绑定变量 threshold_arcface_bits
        let verify_pending = Arc::new(AtomicBool::new(false)); // 绑定变量 verify_pending
        let run = running.clone(); // 绑定变量 run
        let threshold_sface = threshold_sface_bits.clone(); // 绑定变量 threshold_sface
        let threshold_arcface = threshold_arcface_bits.clone(); // 绑定变量 threshold_arcface
        let verify = verify_pending.clone(); // 绑定变量 verify
        let cfg = cfg.clone(); // 绑定变量 cfg
        let device_name = device.clone(); // 绑定变量 device_name
        let join = std::thread::Builder::new() // 绑定变量 join
            .name("wallpaper-sense-camera".to_string()) // 调用方法 name
            .spawn(move || { // 调用方法 spawn
                wp_infra_platform::platform::enter_background_thread(); // 字段/参数 wp_infra_platform
                worker_loop( // 调用 worker_loop
                    run, // 传入或列举 run
                    threshold_sface, // 传入或列举 threshold_sface
                    threshold_arcface, // 传入或列举 threshold_arcface
                    verify, // 传入或列举 verify
                    cfg, // 传入或列举 cfg
                    camera_index, // 传入或列举 camera_index
                    device, // 传入或列举 device
                    gallery, // 传入或列举 gallery
                    cmd_rx, // 传入或列举 cmd_rx
                    msg_tx, // 传入或列举 msg_tx
                ); // 执行语句
            }) // 结束代码块
            .map_err(|e| format!("启动摄像头线程失败：{e}"))?; // 错误处理与转换
        Ok(Self { // 返回成功结果
            device: device_name, // 字段/参数 device
            format: String::new(), // 字段/参数 format
            cmds: cmd_tx, // 字段/参数 cmds
            rx: msg_rx, // 字段/参数 rx
            running, // 传入或列举 running
            threshold_sface_bits, // 传入或列举 threshold_sface_bits
            threshold_arcface_bits, // 传入或列举 threshold_arcface_bits
            verify_pending, // 传入或列举 verify_pending
            join: Some(join), // 字段/参数 join
        }) // 结束代码块
    } // 结束代码块

    pub fn poll(&self) -> Option<CamMsg> { // 定义公开函数 poll
        self.rx.try_recv().ok() // 执行语句
    } // 结束代码块

    pub fn begin_enroll(&self, name: impl Into<String>) -> bool { // 定义公开函数 begin_enroll
        self.cmds.send(CamCommand::Enroll(name.into())).is_ok() // 执行语句
    } // 结束代码块

    pub fn cancel_enroll(&self) -> bool { // 定义公开函数 cancel_enroll
        self.cmds.send(CamCommand::CancelEnroll).is_ok() // 执行语句
    } // 结束代码块

    /// 清空跨帧融合缓存。进入锁屏 / 手动切换身份时调用，避免把锁屏前的
    /// 旧画面误当成当前解锁依据。
    pub fn reset_tracking(&self) { // 定义公开函数 reset_tracking
        let _ = self.cmds.send(CamCommand::ResetTracking); // 绑定变量 _
    } // 结束代码块

    pub fn set_thresholds(&self, sface: f32, arcface: f32) { // 定义公开函数 set_thresholds
        self.threshold_sface_bits // 执行语句
            .store(sface.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed); // 调用方法 store
        self.threshold_arcface_bits // 执行语句
            .store(arcface.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed); // 调用方法 store
    } // 结束代码块

    /// 请求在下一次分析帧执行一次身份验证。摄像头线程会把请求合并为一次。
    pub fn verify_once(&self) { // 定义公开函数 verify_once
        self.verify_pending.store(true, Ordering::SeqCst); // 执行语句
    } // 结束代码块

    pub fn stop(&self) { // 定义公开函数 stop
        self.running.store(false, Ordering::SeqCst); // 执行语句
        let _ = self.cmds.send(CamCommand::Stop); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

impl Drop for CameraWorker { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        self.stop(); // 调用 stop
        if let Some(join) = self.join.take() { // 模式匹配条件分支
            // 摄像头驱动偶尔会卡在 frame()。最多等 1.5 秒，不阻塞退出。
            let deadline = Instant::now() + Duration::from_millis(1500); // 绑定变量 deadline
            while !join.is_finished() && Instant::now() < deadline { // 条件循环
                std::thread::sleep(Duration::from_millis(20)); // 字段/参数 std
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn resolve_camera( // 定义函数 resolve_camera
    id: &str, // 字段/参数 id
    cameras: &[face::CameraChoice], // 字段/参数 cameras
) -> Result<(CameraIndex, String), String> { // 执行语句
    let id = id.trim(); // 绑定变量 id
    let chosen = if id.is_empty() || id.eq_ignore_ascii_case("auto") { // 绑定变量 chosen
        cameras.first() // 执行语句
    } else if let Ok(n) = id.parse::<u32>() { // 否则若满足条件
        cameras // 执行语句
            .iter() // 调用方法 iter
            .find(|c| c.id == n.to_string()) // 调用方法 find
            .or_else(|| cameras.get(n as usize)) // 调用方法 or_else
    } else { // 否则分支
        cameras.iter().find(|c| c.name == id) // 执行语句
    }; // 结束代码块
    let chosen = chosen.ok_or_else(|| format!("找不到摄像头「{id}」"))?; // 绑定变量 chosen
    Ok(( // 返回成功结果
        CameraIndex::Index(chosen.id.parse().unwrap_or(0)), // 执行语句
        chosen.name.clone(), // 执行语句
    )) // 执行语句
} // 结束代码块

fn open_camera(index: CameraIndex) -> Result<(Camera, CameraFormat), String> { // 定义函数 open_camera
    let attempts = [ // 绑定变量 attempts
        CameraFormat::new(Resolution::new(1280, 720), FrameFormat::MJPEG, 30), // 执行语句
        CameraFormat::new(Resolution::new(1280, 720), FrameFormat::MJPEG, 15), // 执行语句
        CameraFormat::new(Resolution::new(960, 540), FrameFormat::MJPEG, 30), // 执行语句
        CameraFormat::new(Resolution::new(640, 480), FrameFormat::MJPEG, 30), // 执行语句
        CameraFormat::new(Resolution::new(640, 480), FrameFormat::YUYV, 30), // 执行语句
        CameraFormat::new(Resolution::new(640, 480), FrameFormat::MJPEG, 15), // 执行语句
    ]; // 执行语句
    let mut last = String::new(); // 声明可变变量 last
    for fmt in attempts { // 遍历循环
        let requested = RequestedFormat::new::<RgbFormat>(RequestedFormatType::Closest(fmt)); // 绑定变量 requested
        match Camera::new(index.clone(), requested) { // 模式匹配分支
            Ok(mut cam) => { // 返回成功结果
                if let Err(e) = cam.open_stream() { // 模式匹配条件分支
                    last = format!("打开视频流失败：{e}"); // 赋值 last
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let actual = cam.camera_format(); // 绑定变量 actual
                return Ok((cam, actual)); // 返回结果
            } // 结束代码块
            Err(e) => last = format!("{e}"), // 返回错误结果
        } // 结束代码块
    } // 结束代码块
    Err(format!( // 返回错误结果
        "无法打开摄像头（可能被其他程序占用或未授权）：{last}" // 执行语句
    )) // 执行语句
} // 结束代码块

/// 一次多脸身份巡检的汇总结果。
#[derive(Clone, Debug, Default)] // 派生常用特征实现
struct ScanSummary { // 定义结构体 ScanSummary
    known: usize, // 字段/参数 known
    unknown: usize, // 字段/参数 unknown
    /// 同一姓名在融合窗口内至少命中两帧，才允许用于解锁或定时验证。
    stable_known: bool, // 字段/参数 stable_known
    name: String, // 字段/参数 name
    similarity: f32, // 字段/参数 similarity
    bbox: (f32, f32, f32, f32), // 字段/参数 bbox
    score: f32, // 字段/参数 score
    best_known_px: f32, // 字段/参数 best_known_px
} // 结束代码块

#[derive(Clone, Debug)] // 派生常用特征实现
struct KnownObs { // 定义结构体 KnownObs
    name: String, // 字段/参数 name
    model: FaceModelKind, // 字段/参数 model
    similarity: f32, // 字段/参数 similarity
    /// 由人脸尺寸、检测分和拉普拉斯清晰度合成的 0–1 质量分。
    quality: f32, // 字段/参数 quality
    min_px: f32, // 字段/参数 min_px
    bbox: (f32, f32, f32, f32), // 字段/参数 bbox
    score: f32, // 字段/参数 score
} // 结束代码块

#[derive(Clone, Debug)] // 派生常用特征实现
struct UnknownObs { // 定义结构体 UnknownObs
    similarity: f32, // 字段/参数 similarity
    min_px: f32, // 字段/参数 min_px
    bbox: (f32, f32, f32, f32), // 字段/参数 bbox
    score: f32, // 字段/参数 score
} // 结束代码块

/// 单帧比对结果。跨帧融合只使用这些轻量记录，不重复保存图像或特征。
#[derive(Clone, Debug, Default)] // 派生常用特征实现
struct ScanFrame { // 定义结构体 ScanFrame
    known: Vec<KnownObs>, // 字段/参数 known
    unknown: Vec<UnknownObs>, // 字段/参数 unknown
    largest_bbox: (f32, f32, f32, f32), // 字段/参数 largest_bbox
    largest_score: f32, // 字段/参数 largest_score
} // 结束代码块

struct FusionFrame { // 定义结构体 FusionFrame
    at: Instant, // 字段/参数 at
    frame: ScanFrame, // 字段/参数 frame
} // 结束代码块

#[derive(Clone)] // 派生常用特征实现
struct FusedCandidate<'a> { // 定义结构体 FusedCandidate
    name: String, // 字段/参数 name
    similarity: f32, // 字段/参数 similarity
    obs: &'a KnownObs, // 字段/参数 obs
    frames: usize, // 字段/参数 frames
} // 结束代码块

/// 多帧融合：同一姓名在最近窗口内多次命中才判定为稳定身份。
///
/// 单帧最高分容易被侧脸、运动模糊或瞬时误匹配拉高；这里改为对最近多帧的
/// 相似度取稳健均值（最多 3 帧，丢掉最差一帧），并要求至少两帧命中。
struct TemporalFusion { // 定义结构体 TemporalFusion
    window: Duration, // 字段/参数 window
    frames: VecDeque<FusionFrame>, // 字段/参数 frames
} // 结束代码块

impl TemporalFusion { // 实现方法或特征
    fn new(window: Duration) -> Self { // 定义函数 new
        Self { // 构造或分支 Self
            window, // 传入或列举 window
            frames: VecDeque::new(), // 字段/参数 frames
        } // 结束代码块
    } // 结束代码块

    fn clear(&mut self) { // 定义函数 clear
        self.frames.clear(); // 执行语句
    } // 结束代码块

    fn ingest(&mut self, now: Instant, frame: ScanFrame) { // 定义函数 ingest
        self.frames.push_back(FusionFrame { at: now, frame }); // 执行语句
        while self // 条件循环
            .frames // 调用方法 frames
            .front() // 调用方法 front
            .is_some_and(|item| now.saturating_duration_since(item.at) > self.window) // 调用方法 is_some_and
        { // 开始代码块
            self.frames.pop_front(); // 执行语句
        } // 结束代码块
    } // 结束代码块

    /// 测试便捷入口：两个模型使用同一阈值。
    #[cfg(test)] // 仅测试环境编译
    fn summary(&self, threshold: f32) -> Option<ScanSummary> { // 定义函数 summary
        self.summary_for(threshold, threshold) // 调用 summary_for
    } // 结束代码块

    fn summary_for(&self, sface_threshold: f32, arcface_threshold: f32) -> Option<ScanSummary> { // 定义函数 summary_for
        if self.frames.is_empty() { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        let mut by_name: HashMap<(&str, FaceModelKind), Vec<(usize, &KnownObs)>> = HashMap::new(); // 声明可变变量 by_name
        let mut unknown_obs: Vec<&UnknownObs> = Vec::new(); // 声明可变变量 unknown_obs
        let mut unknown_frames = 0usize; // 声明可变变量 unknown_frames
        for (frame_index, item) in self.frames.iter().enumerate() { // 遍历循环
            if !item.frame.unknown.is_empty() { // 条件判断
                unknown_frames += 1; // 执行语句
            } // 结束代码块
            for obs in &item.frame.known { // 遍历循环
                by_name // 执行语句
                    .entry((obs.name.as_str(), obs.model)) // 调用方法 entry
                    .or_default() // 调用方法 or_default
                    .push((frame_index, obs)); // 追加元素
            } // 结束代码块
            unknown_obs.extend(item.frame.unknown.iter()); // 执行语句
        } // 结束代码块

        let mut confirmed: Option<FusedCandidate> = None; // 声明可变变量 confirmed
        let mut provisional: Option<FusedCandidate> = None; // 声明可变变量 provisional
        for ((name, model), obs) in by_name { // 遍历循环
            // 同一帧里同名脸只取最高分，避免重复检测把单帧“刷”成多帧证据。
            let mut per_frame: HashMap<usize, (f32, f32)> = HashMap::new(); // 声明可变变量 per_frame
            for (frame_index, item) in &obs { // 遍历循环
                let quality = item.quality.clamp(0.0, 1.0); // 绑定变量 quality
                per_frame // 执行语句
                    .entry(*frame_index) // 调用方法 entry
                    .and_modify(|best| { // 调用方法 and_modify
                        if item.similarity > best.0 // 条件判断
                            || (item.similarity == best.0 && quality > best.1) // 执行语句
                        { // 开始代码块
                            *best = (item.similarity, quality); // 赋值 *best
                        } // 结束代码块
                    }) // 结束代码块
                    .or_insert((item.similarity, quality)); // 调用方法 or_insert
            } // 结束代码块
            let samples: Vec<(f32, f32)> = per_frame.values().copied().collect(); // 绑定变量 samples
            let fused = robust_similarity(&samples); // 绑定变量 fused
            let best_quality = samples // 绑定变量 best_quality
                .iter() // 调用方法 iter
                .map(|(_, quality)| *quality) // 映射转换值
                .fold(0.0f32, f32::max); // 调用方法 fold
            let representative = obs // 绑定变量 representative
                .iter() // 调用方法 iter
                .max_by(|(_, a), (_, b)| { // 调用方法 max_by
                    a.quality // 执行语句
                        .total_cmp(&b.quality) // 调用方法 total_cmp
                        .then_with(|| a.similarity.total_cmp(&b.similarity)) // 调用方法 then_with
                }) // 结束代码块
                .map(|(_, obs)| *obs)?; // 映射转换值
            let frame_samples = per_frame.len(); // 绑定变量 frame_samples
            let candidate = FusedCandidate { // 绑定变量 candidate
                name: name.to_string(), // 字段/参数 name
                similarity: fused, // 字段/参数 similarity
                obs: representative, // 字段/参数 obs
                frames: frame_samples, // 字段/参数 frames
            }; // 结束代码块
            let threshold = match model { // 绑定变量 threshold
                FaceModelKind::Sface128 => sface_threshold, // 匹配分支处理
                FaceModelKind::ArcFace512 => arcface_threshold, // 匹配分支处理
            }; // 结束代码块
            if frame_samples >= FUSION_MIN_SAMPLES // 条件判断
                && fused >= threshold // 执行语句
                && best_quality >= MATCH_MIN_QUALITY // 执行语句
            { // 开始代码块
                let better = confirmed // 绑定变量 better
                    .as_ref() // 调用方法 as_ref
                    .map(|best| fused > best.similarity) // 映射转换值
                    .unwrap_or(true); // 调用方法 unwrap_or
                if better { // 条件判断
                    confirmed = Some(candidate.clone()); // 赋值 confirmed
                } // 结束代码块
            } // 结束代码块
            let better = provisional // 绑定变量 better
                .as_ref() // 调用方法 as_ref
                .map(|best| fused > best.similarity) // 映射转换值
                .unwrap_or(true); // 调用方法 unwrap_or
            if better { // 条件判断
                provisional = Some(candidate); // 赋值 provisional
            } // 结束代码块
        } // 结束代码块

        let stable_unknown = unknown_frames >= FUSION_MIN_SAMPLES; // 绑定变量 stable_unknown
        let best_unknown = unknown_obs // 绑定变量 best_unknown
            .iter() // 调用方法 iter
            .max_by(|a, b| { // 调用方法 max_by
                a.similarity // 执行语句
                    .partial_cmp(&b.similarity) // 调用方法 partial_cmp
                    .unwrap_or(std::cmp::Ordering::Equal) // 调用方法 unwrap_or
            }) // 结束代码块
            .copied(); // 调用方法 copied

        if confirmed.is_none() && !stable_unknown && provisional.is_none() { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        let mut summary = ScanSummary::default(); // 声明可变变量 summary
        if let Some(candidate) = confirmed { // 模式匹配条件分支
            summary.known = 1; // 赋值 summary.known
            summary.stable_known = candidate.frames >= FUSION_MIN_SAMPLES; // 赋值 summary.stable_known
            summary.name = candidate.name; // 赋值 summary.name
            summary.similarity = candidate.similarity; // 赋值 summary.similarity
            summary.bbox = candidate.obs.bbox; // 赋值 summary.bbox
            summary.score = candidate.obs.score; // 赋值 summary.score
            summary.best_known_px = candidate.obs.min_px; // 赋值 summary.best_known_px
        } else if let Some(candidate) = provisional { // 否则若满足条件
            summary.known = 1; // 赋值 summary.known
            // 只做到“看起来像”，但融合分数没到阈值或样本不足：界面可显示姓名，
            // 绝不能用于解锁 / 定时验证。
            summary.stable_known = false; // 赋值 summary.stable_known
            summary.name = candidate.name; // 赋值 summary.name
            summary.similarity = candidate.similarity; // 赋值 summary.similarity
            summary.bbox = candidate.obs.bbox; // 赋值 summary.bbox
            summary.score = candidate.obs.score; // 赋值 summary.score
            summary.best_known_px = candidate.obs.min_px; // 赋值 summary.best_known_px
        } // 结束代码块
        if stable_unknown { // 条件判断
            summary.unknown = 1; // 赋值 summary.unknown
            if let Some(obs) = best_unknown { // 模式匹配条件分支
                if summary.known == 0 || obs.similarity > summary.similarity { // 条件判断
                    summary.similarity = obs.similarity; // 赋值 summary.similarity
                    summary.bbox = obs.bbox; // 赋值 summary.bbox
                    summary.score = obs.score; // 赋值 summary.score
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if summary.known == 0 && summary.unknown == 0 { // 条件判断
            let largest = self.frames.iter().max_by(|a, b| { // 绑定变量 largest
                area(b.frame.largest_bbox) // 调用 area
                    .partial_cmp(&area(a.frame.largest_bbox)) // 调用方法 partial_cmp
                    .unwrap_or(std::cmp::Ordering::Equal) // 调用方法 unwrap_or
            })?; // 错误向上传播
            summary.bbox = largest.frame.largest_bbox; // 赋值 summary.bbox
            summary.score = largest.frame.largest_score; // 赋值 summary.score
        } // 结束代码块
        Some(summary) // 构造有值选项
    } // 结束代码块
} // 结束代码块

fn area(bbox: (f32, f32, f32, f32)) -> f32 { // 定义函数 area
    (bbox.2 - bbox.0).max(0.0) * (bbox.3 - bbox.1).max(0.0) // 执行语句
} // 结束代码块

/// 由人脸尺寸、检测分和清晰度合成质量分，供融合时降权模糊 / 过小的帧。
fn face_quality(min_px: f32, detection_score: f32, sharpness: f32) -> f32 { // 定义函数 face_quality
    let size = ((min_px - MATCH_MIN_FACE_PX) / (UNLOCK_MIN_FACE_PX * 2.0 - MATCH_MIN_FACE_PX)) // 绑定变量 size
        .clamp(0.0, 1.0); // 调用方法 clamp
    let sharp = (sharpness / 24.0).clamp(0.0, 1.0); // 绑定变量 sharp
    let detect = ((detection_score - MATCH_MIN_SCORE) / (1.0 - MATCH_MIN_SCORE)).clamp(0.0, 1.0); // 绑定变量 detect
    (size * 0.50 + sharp * 0.30 + detect * 0.20).clamp(0.0, 1.0) // 执行语句
} // 结束代码块

/// 多帧相似度：只看最近 3 帧；3 帧时丢掉最差一帧，避免单帧模糊拖累，
/// 2 帧时按质量加权平均。质量权重下限保证不会因一帧质量分为 0 而除零。
fn robust_similarity(samples: &[(f32, f32)]) -> f32 { // 定义函数 robust_similarity
    let mut sorted: Vec<(f32, f32)> = samples // 声明可变变量 sorted
        .iter() // 调用方法 iter
        .copied() // 调用方法 copied
        .filter(|(similarity, _)| similarity.is_finite()) // 按条件过滤
        .collect(); // 收集为集合
    if sorted.is_empty() { // 条件判断
        return 0.0; // 返回结果
    } // 结束代码块
    sorted.sort_by(|a, b| b.0.total_cmp(&a.0)); // 执行语句
    sorted.truncate(3); // 执行语句
    if sorted.len() >= 3 { // 条件判断
        sorted.pop(); // 执行语句
    } // 结束代码块
    let (weighted, total_weight) = sorted.iter().fold((0.0f32, 0.0f32), |acc, (sim, quality)| { // 解构绑定变量
        let weight = quality.clamp(0.05, 1.0); // 绑定变量 weight
        (acc.0 + sim * weight, acc.1 + weight) // 执行语句
    }); // 结束代码块
    weighted / total_weight.max(0.05) // 执行语句
} // 结束代码块

/// 对画面中最大的若干张脸同时做 128 / 512 比对。
///
/// 只有足够大且检测分足够高的人脸才参与比对，避免海报、远处路人或运动模糊
/// 把“陌生人计数”抬高。命中任意已录入档案算 known；低于阈值算 unknown。
fn scan_identity( // 定义函数 scan_identity
    engine: &mut FaceEngine, // 字段/参数 engine
    store: &FaceStore, // 字段/参数 store
    frame: &RgbImage, // 字段/参数 frame
    faces: &[FaceDetection], // 字段/参数 faces
    models: &[FaceModelKind], // 字段/参数 models
    sface_threshold: f32, // 字段/参数 sface_threshold
    arcface_threshold: f32, // 字段/参数 arcface_threshold
) -> ScanFrame { // 执行语句
    let (fw, fh) = frame.dimensions(); // 解构绑定变量
    let mut out = ScanFrame::default(); // 声明可变变量 out
    let mut ranked: Vec<&FaceDetection> = faces.iter().collect(); // 声明可变变量 ranked
    ranked.sort_by(|a, b| { // 执行语句
        area(b.bbox) // 调用 area
            .partial_cmp(&area(a.bbox)) // 调用方法 partial_cmp
            .unwrap_or(std::cmp::Ordering::Equal) // 调用方法 unwrap_or
    }); // 结束代码块
    let mut unknown_candidates: Vec<UnknownObs> = Vec::new(); // 声明可变变量 unknown_candidates
    let mut best_known_px = 0.0f32; // 声明可变变量 best_known_px

    for face in ranked.into_iter().take(faces_per_scan(models)) { // 遍历循环
        let (x1, y1, x2, y2) = bbox_px(face.bbox, fw, fh); // 解构绑定变量
        let w = (x2 - x1).max(0.0); // 绑定变量 w
        let h = (y2 - y1).max(0.0); // 绑定变量 h
        let face_area = w * h; // 绑定变量 face_area
        if face_area > area(out.largest_bbox) { // 条件判断
            out.largest_bbox = face.bbox; // 赋值 out.largest_bbox
            out.largest_score = face.score; // 赋值 out.largest_score
        } // 结束代码块
        let min_px = w.min(h); // 绑定变量 min_px
        if min_px < MATCH_MIN_FACE_PX || face.score < MATCH_MIN_SCORE { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let Ok((embeddings, _)) = engine.embed_models(frame, face, models) else { // 绑定变量 Ok
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        let quality = face_quality(min_px, face.score, region_sharpness(frame, face.bbox)); // 绑定变量 quality
        let mut best_known: Option<(String, FaceModelKind, f32, f32)> = None; // 声明可变变量 best_known
        let mut best_unknown = f32::NEG_INFINITY; // 声明可变变量 best_unknown
        for (model, embedding) in embeddings { // 遍历循环
            let threshold = match model { // 绑定变量 threshold
                FaceModelKind::Sface128 => sface_threshold, // 匹配分支处理
                FaceModelKind::ArcFace512 => arcface_threshold, // 匹配分支处理
            }; // 结束代码块
            let Some(candidate) = store.best_candidate(&embedding, model) else { // 绑定变量 Some
                best_unknown = best_unknown.max(0.0); // 赋值 best_unknown
                continue; // 跳过本轮继续循环
            }; // 结束代码块
            if candidate.similarity >= threshold { // 条件判断
                // 两个模型分数分布不同，用超出各自阈值的余量比较，避免把
                // ArcFace 的较低绝对值误判为不如 SFace。
                let confidence = (candidate.similarity - threshold) / (1.0 - threshold).max(0.01); // 绑定变量 confidence
                if best_known // 条件判断
                    .as_ref() // 调用方法 as_ref
                    .map(|(_, _, _, best)| confidence > *best) // 映射转换值
                    .unwrap_or(true) // 调用方法 unwrap_or
                { // 开始代码块
                    best_known = Some((candidate.name, model, candidate.similarity, confidence)); // 赋值 best_known
                } // 结束代码块
            } else { // 否则分支
                best_unknown = best_unknown.max(candidate.similarity); // 赋值 best_unknown
            } // 结束代码块
        } // 结束代码块
        if let Some((name, model, similarity, _)) = best_known { // 模式匹配条件分支
            best_known_px = best_known_px.max(min_px); // 赋值 best_known_px
            out.known.push(KnownObs { // 执行语句
                name, // 传入或列举 name
                model, // 传入或列举 model
                similarity, // 传入或列举 similarity
                quality, // 传入或列举 quality
                min_px, // 传入或列举 min_px
                bbox: face.bbox, // 字段/参数 bbox
                score: face.score, // 字段/参数 score
            }); // 结束代码块
        } else { // 否则分支
            unknown_candidates.push(UnknownObs { // 执行语句
                similarity: best_unknown.max(0.0), // 字段/参数 similarity
                min_px, // 传入或列举 min_px
                bbox: face.bbox, // 字段/参数 bbox
                score: face.score, // 字段/参数 score
            }); // 结束代码块
        } // 结束代码块
    } // 结束代码块
    // 已识别到本人时，背景里的小脸（海报、电视、远处路人）不当作闯入者；
    // 真正坐到旁边的人脸尺寸通常与本人接近。
    let min_unknown_px = if best_known_px > 0.0 { // 绑定变量 min_unknown_px
        (best_known_px * 0.50).max(MATCH_MIN_FACE_PX) // 执行语句
    } else { // 否则分支
        0.0 // 执行语句
    }; // 结束代码块
    out.unknown = unknown_candidates // 赋值 out.unknown
        .into_iter() // 调用方法 into_iter
        .filter(|obs| obs.min_px >= min_unknown_px) // 按条件过滤
        .collect(); // 收集为集合
    out // 执行语句
} // 结束代码块

/// 由巡检结果生成逐帧在场检测。`confirmed` 为真时才会触发陌生人锁屏；
/// 未确认的未授权脸只作为提示，仍视为“有人在场”，避免转头就锁。
fn presence_detection( // 定义函数 presence_detection
    face_count: usize, // 字段/参数 face_count
    summary: Option<&ScanSummary>, // 字段/参数 summary
    confirmed_intruder: bool, // 字段/参数 confirmed_intruder
    fallback_bbox: (f32, f32, f32, f32), // 字段/参数 fallback_bbox
    fallback_score: f32, // 字段/参数 fallback_score
) -> Detection { // 执行语句
    let Some(scan) = summary else { // 绑定变量 Some
        return Detection { // 返回结果
            name: "待验证人脸".to_string(), // 字段/参数 name
            similarity: 0.0, // 字段/参数 similarity
            authorized: true, // 字段/参数 authorized
            enrolled: false, // 字段/参数 enrolled
            verified: false, // 字段/参数 verified
            intruder: false, // 字段/参数 intruder
            known_faces: 0, // 字段/参数 known_faces
            unknown_faces: 0, // 字段/参数 unknown_faces
            scanned: false, // 字段/参数 scanned
            bbox: fallback_bbox, // 字段/参数 bbox
            detection_score: fallback_score, // 字段/参数 detection_score
            face_count, // 传入或列举 face_count
        }; // 结束代码块
    }; // 结束代码块
    // 已录入本人出现在画面里时，旁边的未授权人脸仍然显示，但不再触发
    // 陌生人锁屏；只有画面里没有授权本人时，未授权脸才会成为闯入者。
    let intruder = confirmed_intruder && scan.unknown > 0 && scan.known == 0; // 绑定变量 intruder
    let name = if intruder { // 绑定变量 name
        "陌生人".to_string() // 执行语句
    } else if scan.known > 0 { // 否则若满足条件
        scan.name.clone() // 执行语句
    } else if scan.unknown > 0 { // 否则若满足条件
        "未匹配人脸".to_string() // 执行语句
    } else { // 否则分支
        "待验证人脸".to_string() // 执行语句
    }; // 结束代码块
    Detection { // 构造或分支 Detection
        name, // 传入或列举 name
        similarity: scan.similarity, // 字段/参数 similarity
        authorized: !intruder, // 字段/参数 authorized
        enrolled: scan.known > 0, // 字段/参数 enrolled
        verified: false, // 字段/参数 verified
        intruder, // 传入或列举 intruder
        known_faces: scan.known, // 字段/参数 known_faces
        unknown_faces: scan.unknown, // 字段/参数 unknown_faces
        scanned: true, // 字段/参数 scanned
        bbox: if scan.known > 0 || scan.unknown > 0 { // 字段/参数 bbox
            scan.bbox // 执行语句
        } else { // 否则分支
            fallback_bbox // 执行语句
        }, // 结束代码块
        detection_score: if scan.known > 0 || scan.unknown > 0 { // 字段/参数 detection_score
            scan.score // 执行语句
        } else { // 否则分支
            fallback_score // 执行语句
        }, // 结束代码块
        face_count, // 传入或列举 face_count
    } // 结束代码块
} // 结束代码块

/// 定时验证结果。只要画面里命中已录入本人且主脸尺寸合格即可解锁；
/// 其他未授权人脸不会阻止本人解锁，主脸太小仍不授予解锁资格。
fn verification_detection( // 定义函数 verification_detection
    face_count: usize, // 字段/参数 face_count
    summary: &ScanSummary, // 字段/参数 summary
    intruder: bool, // 字段/参数 intruder
) -> Option<Detection> { // 执行语句
    if summary.known == 0 && summary.unknown == 0 { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    // 只有单帧命中时先不给出“验证结论”，等后续帧确认；否则一次瞬时误匹配
    // 就会触发解锁，或反过来把正常转头记成一次失败。
    if !summary.stable_known && summary.unknown == 0 { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let unlockable = // 绑定变量 unlockable
        summary.known > 0 && summary.stable_known && summary.best_known_px >= UNLOCK_MIN_FACE_PX; // 执行语句
    let verified = // 绑定变量 verified
        summary.unknown > 0 || (summary.known > 0 && summary.best_known_px >= UNLOCK_MIN_FACE_PX); // 执行语句
    let name = if unlockable { // 绑定变量 name
        summary.name.clone() // 执行语句
    } else if summary.known > 0 { // 否则若满足条件
        "人脸太小，请靠近摄像头".to_string() // 执行语句
    } else if intruder || summary.known > 0 { // 否则若满足条件
        "陌生人".to_string() // 执行语句
    } else { // 否则分支
        "未匹配人脸".to_string() // 执行语句
    }; // 结束代码块
    Some(Detection { // 构造有值选项
        name, // 传入或列举 name
        similarity: summary.similarity, // 字段/参数 similarity
        authorized: unlockable, // 字段/参数 authorized
        enrolled: unlockable, // 字段/参数 enrolled
        verified, // 传入或列举 verified
        intruder: intruder && !unlockable, // 字段/参数 intruder
        known_faces: summary.known, // 字段/参数 known_faces
        unknown_faces: summary.unknown, // 字段/参数 unknown_faces
        scanned: true, // 字段/参数 scanned
        bbox: summary.bbox, // 字段/参数 bbox
        detection_score: summary.score, // 字段/参数 detection_score
        face_count, // 传入或列举 face_count
    }) // 结束代码块
} // 结束代码块

/// 闯入者确认所需连续巡检次数。
///
/// 画面里有已录入本人时用较短阈值，便于本人离开后确认旁边的人；
/// 单人短暂未匹配（转头、逆光、距离变化）必须连续更久，避免误锁本人。
fn stranger_streak_needed(scan: &ScanSummary) -> u32 { // 定义函数 stranger_streak_needed
    if scan.known > 0 && scan.unknown > 0 { // 条件判断
        STRANGER_STREAK_WITH_KNOWN // 执行语句
    } else { // 否则分支
        STRANGER_STREAK_ALONE // 执行语句
    } // 结束代码块
} // 结束代码块

fn stranger_confirmed(scan: &ScanSummary, streak: u32) -> bool { // 定义函数 stranger_confirmed
    scan.unknown > 0 && streak >= stranger_streak_needed(scan) // 执行语句
} // 结束代码块

fn worker_loop( // 定义函数 worker_loop
    running: Arc<AtomicBool>, // 字段/参数 running
    threshold_sface: Arc<AtomicU32>, // 字段/参数 threshold_sface
    threshold_arcface: Arc<AtomicU32>, // 字段/参数 threshold_arcface
    verify_pending: Arc<AtomicBool>, // 字段/参数 verify_pending
    cfg: SenseCfg, // 字段/参数 cfg
    index: CameraIndex, // 字段/参数 index
    device: String, // 字段/参数 device
    gallery: Arc<RwLock<FaceStore>>, // 字段/参数 gallery
    cmds: Receiver<CamCommand>, // 字段/参数 cmds
    tx: Sender<CamMsg>, // 字段/参数 tx
) { // 执行语句
    let model = cfg.face_model; // 绑定变量 model
    let mut engine = match FaceEngine::load_detector_only(model) { // 声明可变变量 engine
        Ok(e) => e, // 返回成功结果
        Err(e) => { // 返回错误结果
            let _ = tx.send(CamMsg::Failed(e)); // 绑定变量 _
            return; // 返回结果
        } // 结束代码块
    }; // 结束代码块
    // 模型已缓存时在打开摄像头前同时预加载 128 / 512，避免首次录入或
    // 定时验证时临时建会话导致短暂停帧。
    match engine.ensure_recognizers() { // 模式匹配分支
        Ok(models) => { // 返回成功结果
            let labels: Vec<&str> = models.iter().map(|kind| kind.label()).collect(); // 绑定变量 labels
            let _ = tx.send(CamMsg::Status(format!( // 绑定变量 _
                "人脸特征模型已加载：{}（同时参与识别）", // 执行语句
                labels.join(" + ") // 执行语句
            ))); // 执行语句
        } // 结束代码块
        Err(e) => { // 返回错误结果
            let _ = tx.send(CamMsg::Status(format!( // 绑定变量 _
                "人脸识别模型暂不可用：{e}；在场检测仍可用" // 执行语句
            ))); // 执行语句
        } // 结束代码块
    } // 结束代码块
    let (mut camera, format) = match open_camera(index) { // 解构绑定变量
        Ok(v) => v, // 返回成功结果
        Err(e) => { // 返回错误结果
            let _ = tx.send(CamMsg::Failed(e)); // 绑定变量 _
            return; // 返回结果
        } // 结束代码块
    }; // 结束代码块
    let _ = tx.send(CamMsg::Status(format!( // 绑定变量 _
        "摄像头已连接：{device} · {}×{} · {} fps", // 执行语句
        format.width(), // 执行语句
        format.height(), // 执行语句
        format.frame_rate() // 执行语句
    ))); // 执行语句

    let mut enroll: Option<EnrollState> = None; // 声明可变变量 enroll
    let mut next_analysis = Instant::now(); // 声明可变变量 next_analysis
    let mut next_identity_scan = Instant::now(); // 声明可变变量 next_identity_scan
    let mut last_emit = Instant::now(); // 声明可变变量 last_emit
    let mut last_stranger_snapshot = Instant::now() - Duration::from_secs(60); // 声明可变变量 last_stranger_snapshot
    let mut model_missing_sent = false; // 声明可变变量 model_missing_sent
    let mut next_model_retry = Instant::now(); // 声明可变变量 next_model_retry
    let mut unknown_streak = 0u32; // 声明可变变量 unknown_streak
    let mut last_scan: Option<ScanSummary> = None; // 声明可变变量 last_scan
    let mut fusion = TemporalFusion::new(fusion_window(model)); // 声明可变变量 fusion
    let mut verify_started: Option<Instant> = None; // 声明可变变量 verify_started

    while running.load(Ordering::SeqCst) { // 条件循环
        while let Ok(cmd) = cmds.try_recv() { // 模式匹配循环
            match cmd { // 模式匹配分支
                CamCommand::Enroll(name) => { // 匹配分支处理
                    let name = name.trim().to_string(); // 绑定变量 name
                    let ready = engine.ready_models(); // 绑定变量 ready
                    if ready.len() < FaceModelKind::ALL.len() { // 条件判断
                        if let Err(e) = engine.ensure_recognizers() { // 模式匹配条件分支
                            let _ = tx.send(CamMsg::ModelMissing(e)); // 绑定变量 _
                            let _ = tx.send(CamMsg::EnrollFailed { // 绑定变量 _
                                name, // 传入或列举 name
                                error: // 执行语句
                                    "128 维与 512 维模型尚未全部就绪，请等待自动下载完成或手动下载" // 执行语句
                                        .to_string(), // 类型/字符串转换
                            }); // 结束代码块
                            continue; // 跳过本轮继续循环
                        } // 结束代码块
                        if engine.ready_models().len() < FaceModelKind::ALL.len() { // 条件判断
                            let _ = tx.send(CamMsg::EnrollFailed { // 绑定变量 _
                                name, // 传入或列举 name
                                error: // 执行语句
                                    "128 维与 512 维模型尚未全部就绪，请等待自动下载完成或手动下载" // 执行语句
                                        .to_string(), // 类型/字符串转换
                            }); // 结束代码块
                            continue; // 跳过本轮继续循环
                        } // 结束代码块
                    } // 结束代码块
                    model_missing_sent = false; // 赋值 model_missing_sent
                    verify_started = None; // 赋值 verify_started
                    last_scan = None; // 赋值 last_scan
                    unknown_streak = 0; // 赋值 unknown_streak
                    fusion.clear(); // 执行语句
                    enroll = Some(EnrollState { // 赋值 enroll
                        name: name.clone(), // 字段/参数 name
                        samples: Vec::new(), // 字段/参数 samples
                        started: Instant::now(), // 字段/参数 started
                        step: 0, // 字段/参数 step
                        last_capture: None, // 字段/参数 last_capture
                        front_pose: None, // 字段/参数 front_pose
                        best_thumb: None, // 字段/参数 best_thumb
                    }); // 结束代码块
                    let _ = tx.send(CamMsg::EnrollProgress { // 绑定变量 _
                        name, // 传入或列举 name
                        samples: 0, // 字段/参数 samples
                        needed: ENROLL_POSES.len(), // 字段/参数 needed
                        pose: ENROLL_POSES[0], // 字段/参数 pose
                        hint: ENROLL_POSES[0].instruction().to_string(), // 字段/参数 hint
                    }); // 结束代码块
                } // 结束代码块
                CamCommand::CancelEnroll => { // 匹配分支处理
                    if let Some(e) = enroll.take() { // 模式匹配条件分支
                        verify_started = None; // 赋值 verify_started
                        last_scan = None; // 赋值 last_scan
                        unknown_streak = 0; // 赋值 unknown_streak
                        fusion.clear(); // 执行语句
                        let _ = tx.send(CamMsg::EnrollFailed { // 绑定变量 _
                            name: e.name, // 字段/参数 name
                            error: "已取消录入".to_string(), // 字段/参数 error
                        }); // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                CamCommand::ResetTracking => { // 匹配分支处理
                    verify_started = None; // 赋值 verify_started
                    last_scan = None; // 赋值 last_scan
                    unknown_streak = 0; // 赋值 unknown_streak
                    fusion.clear(); // 执行语句
                } // 结束代码块
                CamCommand::Stop => running.store(false, Ordering::SeqCst), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        if !running.load(Ordering::SeqCst) { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        if enroll // 条件判断
            .as_ref() // 调用方法 as_ref
            .map(|e| e.started.elapsed() > ENROLL_TIMEOUT) // 映射转换值
            .unwrap_or(false) // 调用方法 unwrap_or
        { // 开始代码块
            let e = enroll.take().unwrap(); // 绑定变量 e
            let _ = tx.send(CamMsg::EnrollFailed { // 绑定变量 _
                name: e.name, // 字段/参数 name
                error: "录入超时：请按提示依次完成正面、左右侧脸、抬头和低头，并保证画面中只有一人" // 字段/参数 error
                    .to_string(), // 类型/字符串转换
            }); // 结束代码块
        } // 结束代码块

        let now = Instant::now(); // 绑定变量 now
        if now < next_analysis { // 条件判断
            // 用 100ms 的短等待兼顾命令响应，避免原来 15ms 空转轮询。
            let wait = next_analysis // 绑定变量 wait
                .saturating_duration_since(now) // 调用方法 saturating_duration_since
                .min(Duration::from_millis(100)); // 调用方法 min
            std::thread::sleep(wait); // 字段/参数 std
            continue; // 跳过本轮继续循环
        } // 结束代码块

        let started = Instant::now(); // 绑定变量 started
        let buffer = match camera.frame() { // 绑定变量 buffer
            Ok(b) => b, // 返回成功结果
            Err(e) => { // 返回错误结果
                let _ = tx.send(CamMsg::Failed(format!( // 绑定变量 _
                    "读取摄像头画面失败：{e}；请检查设备连接或隐私权限" // 执行语句
                ))); // 执行语句
                break; // 跳出循环
            } // 结束代码块
        }; // 结束代码块
        let frame = match buffer.decode_image::<RgbFormat>() { // 绑定变量 frame
            Ok(f) => f, // 返回成功结果
            Err(e) => { // 返回错误结果
                let _ = tx.send(CamMsg::Failed(format!("解码摄像头画面失败：{e}"))); // 绑定变量 _
                break; // 跳出循环
            } // 结束代码块
        }; // 结束代码块
        let (w, h) = frame.dimensions(); // 解构绑定变量
        let faces = match engine.detect(&frame) { // 绑定变量 faces
            Ok(v) => v, // 返回成功结果
            Err(e) => { // 返回错误结果
                let _ = tx.send(CamMsg::Failed(e)); // 绑定变量 _
                break; // 跳出循环
            } // 结束代码块
        }; // 结束代码块

        let verify_requested = verify_pending.swap(false, Ordering::SeqCst); // 绑定变量 verify_requested
        if verify_requested && verify_started.is_none() { // 条件判断
            verify_started = Some(now); // 赋值 verify_started
        } // 结束代码块
        let verifying = verify_started.is_some(); // 绑定变量 verifying
        let mut detection = None; // 声明可变变量 detection
        let mut verification = None; // 声明可变变量 verification
        let mut verify_attempt = false; // 声明可变变量 verify_attempt
        let mut enrolled_now = None; // 声明可变变量 enrolled_now
        let store_empty = gallery // 绑定变量 store_empty
            .read() // 调用方法 read
            .map(|g| engine.ready_models().iter().all(|kind| !g.has_model(*kind))) // 映射转换值
            .unwrap_or(true); // 调用方法 unwrap_or

        // 录入：每个姿态只采一帧，这一帧同时生成 128 / 512 两套特征。
        let mut enroll_done = false; // 声明可变变量 enroll_done
        if let Some(state) = enroll.as_mut() { // 模式匹配条件分支
            let target = ENROLL_POSES[state.step.min(ENROLL_POSES.len() - 1)]; // 绑定变量 target
            let mut hint = String::new(); // 声明可变变量 hint
            if faces.len() > 1 { // 条件判断
                hint = "画面中只能有一人；请让其他人暂时离开镜头".to_string(); // 赋值 hint
            } else if faces.is_empty() { // 否则若满足条件
                hint = "请正对摄像头，让整张脸进入画面".to_string(); // 赋值 hint
            } else { // 否则分支
                let f = &faces[0]; // 绑定变量 f
                let (x1, y1, x2, y2) = bbox_px(f.bbox, w, h); // 解构绑定变量
                let bw = (x2 - x1).max(0.0); // 绑定变量 bw
                let bh = (y2 - y1).max(0.0); // 绑定变量 bh
                let min_px = bw.min(bh); // 绑定变量 min_px
                if f.score < ENROLL_MIN_SCORE { // 条件判断
                    hint = "光线不足或角度过大；请面向光源、正对镜头".to_string(); // 赋值 hint
                } else if min_px < ENROLL_MIN_FACE_PX { // 否则若满足条件
                    hint = format!("请靠近摄像头（人脸至少占画面 {ENROLL_MIN_FACE_PX:.0} 像素）"); // 赋值 hint
                } else if engine.ready_models().len() < FaceModelKind::ALL.len() { // 否则若满足条件
                    hint = "128 维与 512 维模型正在准备，请稍候…".to_string(); // 赋值 hint
                } else { // 否则分支
                    let pose = estimate_pose(f); // 绑定变量 pose
                    if !pose_matches(target, pose, state.front_pose) { // 条件判断
                        hint = pose_hint(target, pose, state.front_pose); // 赋值 hint
                    } else if state // 否则若满足条件
                        .last_capture // 调用方法 last_capture
                        .map(|t| t.elapsed() < ENROLL_CAPTURE_GAP) // 映射转换值
                        .unwrap_or(false) // 调用方法 unwrap_or
                    { // 开始代码块
                        hint = "保持这个角度，马上采样…".to_string(); // 赋值 hint
                    } else if region_sharpness(&frame, f.bbox) < ENROLL_MIN_SHARPNESS { // 否则若满足条件
                        hint = "画面有点模糊，请保持不动再试".to_string(); // 赋值 hint
                    } else if let Ok((embeddings, thumb)) = engine.embed_all(&frame, f) { // 否则若满足条件
                        if embeddings.len() < FaceModelKind::ALL.len() { // 条件判断
                            hint = "双模型特征未全部就绪，请稍候再试".to_string(); // 赋值 hint
                        } else if embeddings.iter().any(|(model, embedding)| { // 否则若满足条件
                            state.samples.iter().any(|sample| { // 执行语句
                                sample // 执行语句
                                    .iter() // 调用方法 iter
                                    .find(|(sample_model, _)| sample_model == model) // 调用方法 find
                                    .map(|(_, previous)| face::cosine(previous, embedding) > 0.999) // 映射转换值
                                    .unwrap_or(false) // 调用方法 unwrap_or
                            }) // 结束代码块
                        }) { // 执行语句
                            hint = "角度变化太小，请再转动一点".to_string(); // 赋值 hint
                        } else { // 否则分支
                            let sharp = region_sharpness(&frame, f.bbox); // 绑定变量 sharp
                            state.samples.push(embeddings); // 执行语句
                            state.last_capture = Some(now); // 赋值 state.last_capture
                            if target == FacePose::Front { // 条件判断
                                state.front_pose = Some(pose); // 赋值 state.front_pose
                            } // 结束代码块
                            if target == FacePose::Front || state.best_thumb.is_none() { // 条件判断
                                state.best_thumb = Some((sharp, thumb)); // 赋值 state.best_thumb
                            } // 结束代码块
                            state.step += 1; // 执行语句
                            if state.step >= ENROLL_POSES.len() { // 条件判断
                                enroll_done = true; // 赋值 enroll_done
                            } else { // 否则分支
                                let next = ENROLL_POSES[state.step]; // 绑定变量 next
                                hint = format!( // 赋值 hint
                                    "已记录{}，接下来：{}", // 执行语句
                                    target.label(), // 执行语句
                                    next.instruction() // 执行语句
                                ); // 执行语句
                            } // 结束代码块
                        } // 结束代码块
                    } else { // 否则分支
                        hint = "人脸特征提取失败，请调整角度后重试".to_string(); // 赋值 hint
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            if !enroll_done { // 条件判断
                let progress_pose = ENROLL_POSES[state.step.min(ENROLL_POSES.len() - 1)]; // 绑定变量 progress_pose
                let _ = tx.send(CamMsg::EnrollProgress { // 绑定变量 _
                    name: state.name.clone(), // 字段/参数 name
                    samples: state.samples.len(), // 字段/参数 samples
                    needed: ENROLL_POSES.len(), // 字段/参数 needed
                    pose: progress_pose, // 字段/参数 pose
                    hint, // 传入或列举 hint
                }); // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if enroll_done { // 条件判断
            if let Some(done) = enroll.take() { // 模式匹配条件分支
                let mut by_model = Vec::new(); // 声明可变变量 by_model
                let mut error = None; // 声明可变变量 error
                for kind in FaceModelKind::ALL { // 遍历循环
                    let samples: Vec<Vec<f32>> = done // 绑定变量 samples
                        .samples // 调用方法 samples
                        .iter() // 调用方法 iter
                        .filter_map(|sample| { // 调用方法 filter_map
                            sample // 执行语句
                                .iter() // 调用方法 iter
                                .find(|(model, _)| *model == kind) // 调用方法 find
                                .map(|(_, embedding)| embedding.clone()) // 映射转换值
                        }) // 结束代码块
                        .collect(); // 收集为集合
                    if samples.len() != ENROLL_POSES.len() { // 条件判断
                        error = Some(format!( // 赋值 error
                            "{} 录入样本不完整（{} / {}）", // 执行语句
                            kind.label(), // 执行语句
                            samples.len(), // 执行语句
                            ENROLL_POSES.len() // 执行语句
                        )); // 执行语句
                        break; // 跳出循环
                    } // 结束代码块
                    match face::average_embeddings(&samples, kind.embed_dim()) { // 模式匹配分支
                        Ok(avg) => { // 返回成功结果
                            let mut embeddings = samples; // 声明可变变量 embeddings
                            embeddings.push(avg); // 执行语句
                            by_model.push((kind, embeddings)); // 执行语句
                        } // 结束代码块
                        Err(e) => { // 返回错误结果
                            error = Some(format!("{}：{e}", kind.label())); // 赋值 error
                            break; // 跳出循环
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                if let Some(error) = error { // 模式匹配条件分支
                    let _ = tx.send(CamMsg::EnrollFailed { // 绑定变量 _
                        name: done.name, // 字段/参数 name
                        error, // 传入或列举 error
                    }); // 结束代码块
                } else { // 否则分支
                    let thumbnail = done // 绑定变量 thumbnail
                        .best_thumb // 调用方法 best_thumb
                        .map(|(_, thumb)| thumb) // 映射转换值
                        .unwrap_or_else(placeholder_thumb); // 调用方法 unwrap_or_else
                    enrolled_now = Some((done.name.clone(), by_model, thumbnail)); // 赋值 enrolled_now
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        if let Some((name, embeddings, thumbnail)) = enrolled_now { // 模式匹配条件分支
            let _ = tx.send(CamMsg::Enrolled { // 绑定变量 _
                name: name.clone(), // 字段/参数 name
                embeddings, // 传入或列举 embeddings
                thumbnail, // 传入或列举 thumbnail
            }); // 结束代码块
            detection = Some(Detection { // 赋值 detection
                name, // 传入或列举 name
                similarity: 1.0, // 字段/参数 similarity
                authorized: true, // 字段/参数 authorized
                enrolled: true, // 字段/参数 enrolled
                verified: true, // 字段/参数 verified
                intruder: false, // 字段/参数 intruder
                known_faces: 1, // 字段/参数 known_faces
                unknown_faces: 0, // 字段/参数 unknown_faces
                scanned: true, // 字段/参数 scanned
                bbox: faces[0].bbox, // 字段/参数 bbox
                detection_score: faces[0].score, // 字段/参数 detection_score
                face_count: 1, // 字段/参数 face_count
            }); // 结束代码块
            if verify_started.take().is_some() { // 条件判断
                verify_attempt = true; // 赋值 verify_attempt
            } // 结束代码块
            last_scan = None; // 赋值 last_scan
            unknown_streak = 0; // 赋值 unknown_streak
            fusion.clear(); // 执行语句
            next_identity_scan = Instant::now() + identity_scan_interval(model); // 赋值 next_identity_scan
        } else if faces.is_empty() { // 否则若满足条件
            // 定时验证到点但画面里没人：保留会话到超时，给下一帧检测机会。
            last_scan = None; // 赋值 last_scan
            unknown_streak = 0; // 赋值 unknown_streak
            fusion.clear(); // 执行语句
            next_identity_scan = now; // 赋值 next_identity_scan
        } else { // 否则分支
            let f = &faces[0]; // 绑定变量 f
            if store_empty { // 条件判断
                // 尚未录入任何档案时只做在场检测，不跑特征推理，也不允许解锁。
                detection = Some(Detection { // 赋值 detection
                    name: "未录入人脸".to_string(), // 字段/参数 name
                    similarity: 0.0, // 字段/参数 similarity
                    authorized: true, // 字段/参数 authorized
                    enrolled: false, // 字段/参数 enrolled
                    verified: false, // 字段/参数 verified
                    intruder: false, // 字段/参数 intruder
                    known_faces: 0, // 字段/参数 known_faces
                    unknown_faces: 0, // 字段/参数 unknown_faces
                    scanned: false, // 字段/参数 scanned
                    bbox: f.bbox, // 字段/参数 bbox
                    detection_score: f.score, // 字段/参数 detection_score
                    face_count: faces.len(), // 字段/参数 face_count
                }); // 结束代码块
                if verify_started.take().is_some() { // 条件判断
                    verify_attempt = true; // 赋值 verify_attempt
                } // 结束代码块
                last_scan = None; // 赋值 last_scan
                unknown_streak = 0; // 赋值 unknown_streak
                fusion.clear(); // 执行语句
                next_identity_scan = now; // 赋值 next_identity_scan
            } else { // 否则分支
                let mut scan_now = verify_requested || now >= next_identity_scan; // 声明可变变量 scan_now
                if enroll.is_some() { // 条件判断
                    scan_now = false; // 赋值 scan_now
                } // 结束代码块
                if scan_now { // 条件判断
                    if !engine.has_recognizer() // 条件判断
                        && FaceModelKind::ALL // 执行语句
                            .iter() // 调用方法 iter
                            .any(|kind| wp_domain::domain::sense::model::ready(*kind)) // 调用方法 any
                        && now >= next_model_retry // 执行语句
                    { // 开始代码块
                        if let Err(e) = engine.ensure_recognizers() { // 模式匹配条件分支
                            next_model_retry = now + Duration::from_secs(10); // 赋值 next_model_retry
                            if !model_missing_sent { // 条件判断
                                model_missing_sent = true; // 赋值 model_missing_sent
                                let _ = tx.send(CamMsg::ModelMissing(e)); // 绑定变量 _
                            } // 结束代码块
                        } else { // 否则分支
                            model_missing_sent = false; // 赋值 model_missing_sent
                        } // 结束代码块
                    } // 结束代码块
                    if engine.has_recognizer() { // 条件判断
                        let sface_threshold = // 绑定变量 sface_threshold
                            f32::from_bits(threshold_sface.load(Ordering::Relaxed)); // 字段/参数 f32
                        let arcface_threshold = // 绑定变量 arcface_threshold
                            f32::from_bits(threshold_arcface.load(Ordering::Relaxed)); // 字段/参数 f32
                        let frame_scan = { // 绑定变量 frame_scan
                            let store = gallery.read().unwrap_or_else(|e| e.into_inner()); // 绑定变量 store
                            let scan_models: Vec<FaceModelKind> = if verifying { // 绑定变量 scan_models
                                // 定时验证 / 解锁必须使用全部可用模型，保持原有双模型判定。
                                engine.ready_models() // 执行语句
                            } else { // 否则分支
                                // 日常陌生人巡检优先只跑轻量 SFace；但旧档案可能只有
                                // ArcFace 特征，此时必须改用有档案的模型，避免把本人
                                // 误判成陌生人。两个模型都有档案时仍优先 SFace。
                                FaceModelKind::ALL // 执行语句
                                    .into_iter() // 调用方法 into_iter
                                    .find(|kind| { // 调用方法 find
                                        engine.has_recognizer_for(*kind) && store.has_model(*kind) // 执行语句
                                    }) // 结束代码块
                                    .map(|kind| vec![kind]) // 映射转换值
                                    .unwrap_or_else(|| { // 调用方法 unwrap_or_else
                                        engine.ready_models().into_iter().take(1).collect() // 执行语句
                                    }) // 结束代码块
                            }; // 结束代码块
                            scan_identity( // 调用 scan_identity
                                &mut engine, // 执行语句
                                &store, // 执行语句
                                &frame, // 执行语句
                                &faces, // 执行语句
                                &scan_models, // 执行语句
                                sface_threshold, // 传入或列举 sface_threshold
                                arcface_threshold, // 传入或列举 arcface_threshold
                            ) // 结束代码块
                        }; // 结束代码块
                        fusion.ingest(now, frame_scan); // 执行语句
                        if let Some(summary) = // 模式匹配条件分支
                            fusion.summary_for(sface_threshold, arcface_threshold) // 执行语句
                        { // 开始代码块
                            if summary.unknown > 0 { // 条件判断
                                unknown_streak = unknown_streak.saturating_add(1); // 赋值 unknown_streak
                            } else { // 否则分支
                                unknown_streak = 0; // 赋值 unknown_streak
                            } // 结束代码块
                            let confirmed = stranger_confirmed(&summary, unknown_streak); // 绑定变量 confirmed
                            detection = Some(presence_detection( // 赋值 detection
                                faces.len(), // 执行语句
                                Some(&summary), // 构造有值选项
                                confirmed, // 传入或列举 confirmed
                                f.bbox, // 执行语句
                                f.score, // 执行语句
                            )); // 执行语句
                            if verifying { // 条件判断
                                let intruder = summary.unknown > 0 && summary.known > 0; // 绑定变量 intruder
                                if let Some(result) = // 模式匹配条件分支
                                    verification_detection(faces.len(), &summary, intruder) // 调用 verification_detection
                                { // 开始代码块
                                    // 人脸太近/太远这类“还不能下结论”的结果继续等后续帧，
                                    // 只在明确通过、明确有闯入者或确认失败时结束本轮。
                                    if result.authorized || result.verified { // 条件判断
                                        verification = Some(result); // 赋值 verification
                                        verify_attempt = true; // 赋值 verify_attempt
                                        verify_started = None; // 赋值 verify_started
                                    } // 结束代码块
                                } // 结束代码块
                                if summary.unknown > 0 // 条件判断
                                    && cfg.stranger_snapshot // 执行语句
                                    && last_stranger_snapshot.elapsed() > Duration::from_secs(30) // 执行语句
                                { // 开始代码块
                                    last_stranger_snapshot = Instant::now(); // 赋值 last_stranger_snapshot
                                    let _ = save_stranger_snapshot(&frame); // 绑定变量 _
                                } // 结束代码块
                            } // 结束代码块
                            last_scan = Some(summary); // 赋值 last_scan
                        } else { // 否则分支
                            detection = Some(presence_detection( // 赋值 detection
                                faces.len(), // 执行语句
                                None, // 空选项值
                                false, // 布尔常量值
                                f.bbox, // 执行语句
                                f.score, // 执行语句
                            )); // 执行语句
                        } // 结束代码块
                        next_identity_scan = now + identity_scan_interval(model); // 赋值 next_identity_scan
                    } else { // 否则分支
                        detection = Some(presence_detection( // 赋值 detection
                            faces.len(), // 执行语句
                            None, // 空选项值
                            false, // 布尔常量值
                            f.bbox, // 执行语句
                            f.score, // 执行语句
                        )); // 执行语句
                        next_identity_scan = now + Duration::from_secs(5); // 赋值 next_identity_scan
                    } // 结束代码块
                } else { // 否则分支
                    let confirmed = last_scan // 绑定变量 confirmed
                        .as_ref() // 调用方法 as_ref
                        .map(|s| stranger_confirmed(s, unknown_streak)) // 映射转换值
                        .unwrap_or(false); // 调用方法 unwrap_or
                    detection = Some(presence_detection( // 赋值 detection
                        faces.len(), // 执行语句
                        last_scan.as_ref(), // 执行语句
                        confirmed, // 传入或列举 confirmed
                        f.bbox, // 执行语句
                        f.score, // 执行语句
                    )); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        // 多帧融合拿不到稳定结果时，要在窗口结束后明确结束本次验证；
        // 否则 UI 会一直停在“等待验证”，下一次定时验证也可能被吞掉。
        // 超时只表示“本轮没有可用结论”，不伪造比对失败。
        let verify_timed_out = verify_started.is_some_and(|started| { // 绑定变量 verify_timed_out
            started.elapsed() > fusion_window(model) + Duration::from_millis(400) // 执行语句
        }); // 结束代码块
        if verify_timed_out { // 条件判断
            verify_started = None; // 赋值 verify_started
            verification = None; // 赋值 verification
            verify_attempt = true; // 赋值 verify_attempt
        } // 结束代码块

        let analysis_gap_ms = if enroll.is_some() { // 绑定变量 analysis_gap_ms
            ANALYSIS_ENROLL_MS // 执行语句
        } else if verify_started.is_some() { // 否则若满足条件
            ANALYSIS_VERIFY_MS // 执行语句
        } else if faces.is_empty() { // 否则若满足条件
            ANALYSIS_IDLE_MS // 执行语句
        } else { // 否则分支
            ANALYSIS_FACE_MS // 执行语句
        }; // 结束代码块
        next_analysis = Instant::now() + Duration::from_millis(analysis_gap_ms); // 赋值 next_analysis

        let elapsed = started.elapsed(); // 绑定变量 elapsed
        let since_emit = last_emit.elapsed().as_secs_f32().max(0.001); // 绑定变量 since_emit
        last_emit = Instant::now(); // 赋值 last_emit
        let update = CamUpdate { // 绑定变量 update
            width: w, // 字段/参数 width
            height: h, // 字段/参数 height
            rgb: Arc::new(frame.into_raw()), // 字段/参数 rgb
            compute_backend: engine.backend_summary(), // 字段/参数 compute_backend
            detection, // 传入或列举 detection
            verification, // 传入或列举 verification
            verify_attempt, // 传入或列举 verify_attempt
            latency_ms: elapsed.as_millis().min(u32::MAX as u128) as u32, // 字段/参数 latency_ms
            fps: 1.0 / since_emit, // 字段/参数 fps
        }; // 结束代码块
        let _ = tx.send(CamMsg::Frame(Box::new(update))); // 绑定变量 _
    } // 结束代码块
    let _ = camera.stop_stream(); // 绑定变量 _
} // 结束代码块

fn save_stranger_snapshot(frame: &RgbImage) -> Result<(), String> { // 定义函数 save_stranger_snapshot
    let dir = wp_domain::config::config_dir() // 绑定变量 dir
        .join("faces") // 调用方法 join
        .join("strangers"); // 调用方法 join
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?; // 字段/参数 std
    let ms = SystemTime::now() // 绑定变量 ms
        .duration_since(UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_millis()) // 映射转换值
        .unwrap_or(0); // 调用方法 unwrap_or
    let path: PathBuf = dir.join(format!("{ms}.jpg")); // 绑定变量 path
    frame.save(&path).map_err(|e| e.to_string()) // 执行语句
} // 结束代码块

/// 供设置页显示摄像头可选项。
pub fn list_devices() -> Vec<face::CameraChoice> { // 定义公开函数 list_devices
    face::list_cameras() // 字段/参数 face
} // 结束代码块

/// 用于 UI 占位头像的纯色缩略图。
pub fn placeholder_thumb() -> RgbImage { // 定义公开函数 placeholder_thumb
    RgbImage::from_pixel(112, 112, Rgb([36, 40, 52])) // 执行语句
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn resolve_auto_and_missing_device() { // 定义函数 resolve_auto_and_missing_device
        let choices = vec![face::CameraChoice { // 绑定变量 choices
            id: "0".into(), // 字段/参数 id
            name: "USB CAMERA".into(), // 字段/参数 name
        }]; // 执行语句
        let (idx, name) = resolve_camera("auto", &choices).unwrap(); // 解构绑定变量
        assert_eq!(idx, CameraIndex::Index(0)); // 断言校验结果
        assert_eq!(name, "USB CAMERA"); // 断言校验结果
        assert!(resolve_camera("9", &choices).is_err()); // 断言校验结果
    } // 结束代码块

    fn scan(known: usize, unknown: usize, known_px: f32) -> ScanSummary { // 定义函数 scan
        ScanSummary { // 构造或分支 ScanSummary
            known, // 传入或列举 known
            unknown, // 传入或列举 unknown
            stable_known: known > 0, // 字段/参数 stable_known
            name: "本人".into(), // 字段/参数 name
            similarity: 0.72, // 字段/参数 similarity
            bbox: (0.2, 0.2, 0.6, 0.7), // 字段/参数 bbox
            score: 0.9, // 字段/参数 score
            best_known_px: known_px, // 字段/参数 best_known_px
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn pending_unknown_face_does_not_report_intruder() { // 定义函数 pending_unknown_face_does_not_report_intruder
        let d = presence_detection( // 绑定变量 d
            2, // 执行语句
            Some(&scan(1, 1, 120.0)), // 构造有值选项
            false, // 布尔常量值
            (0.0, 0.0, 1.0, 1.0), // 执行语句
            0.9, // 执行语句
        ); // 执行语句
        assert!(!d.intruder); // 断言校验结果
        assert!(d.authorized); // 断言校验结果
        assert_eq!(d.unknown_faces, 1); // 断言校验结果
        assert_eq!(d.known_faces, 1); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn owner_plus_stranger_confirms_quickly() { // 定义函数 owner_plus_stranger_confirms_quickly
        let mixed = scan(1, 1, 120.0); // 绑定变量 mixed
        assert!(!stranger_confirmed(&mixed, 2)); // 断言校验结果
        assert!(stranger_confirmed(&mixed, 3)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn unrecognized_owner_alone_needs_longer_confirmation() { // 定义函数 unrecognized_owner_alone_needs_longer_confirmation
        let unknown_only = scan(0, 1, 0.0); // 绑定变量 unknown_only
        assert!(!stranger_confirmed(&unknown_only, 3)); // 断言校验结果
        assert!(!stranger_confirmed(&unknown_only, 8)); // 断言校验结果
        assert!(stranger_confirmed(&unknown_only, 9)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn known_faces_without_unknown_never_confirm_intruder() { // 定义函数 known_faces_without_unknown_never_confirm_intruder
        assert!(!stranger_confirmed(&scan(2, 0, 120.0), 20)); // 断言校验结果
    } // 结束代码块

    fn obs(similarity: f32) -> KnownObs { // 定义函数 obs
        obs_q(similarity, 1.0) // 调用 obs_q
    } // 结束代码块

    fn obs_q(similarity: f32, quality: f32) -> KnownObs { // 定义函数 obs_q
        KnownObs { // 构造或分支 KnownObs
            name: "本人".into(), // 字段/参数 name
            model: FaceModelKind::Sface128, // 字段/参数 model
            similarity, // 传入或列举 similarity
            quality, // 传入或列举 quality
            min_px: 120.0, // 字段/参数 min_px
            bbox: (0.2, 0.2, 0.6, 0.7), // 字段/参数 bbox
            score: 0.9, // 字段/参数 score
        } // 结束代码块
    } // 结束代码块

    fn obs_model(similarity: f32, model: FaceModelKind) -> KnownObs { // 定义函数 obs_model
        KnownObs { // 构造或分支 KnownObs
            name: "本人".into(), // 字段/参数 name
            model, // 传入或列举 model
            similarity, // 传入或列举 similarity
            quality: 1.0, // 字段/参数 quality
            min_px: 120.0, // 字段/参数 min_px
            bbox: (0.2, 0.2, 0.6, 0.7), // 字段/参数 bbox
            score: 0.9, // 字段/参数 score
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn dual_models_use_independent_thresholds() { // 定义函数 dual_models_use_independent_thresholds
        let now = Instant::now(); // 绑定变量 now
        let mut fusion = TemporalFusion::new(Duration::from_secs(4)); // 声明可变变量 fusion
        for offset in [0, 900] { // 遍历循环
            fusion.ingest( // 执行语句
                now + Duration::from_millis(offset), // 执行语句
                ScanFrame { // 构造或分支 ScanFrame
                    known: vec![ // 字段/参数 known
                        obs_model(0.40, FaceModelKind::Sface128), // 调用 obs_model
                        obs_model(0.40, FaceModelKind::ArcFace512), // 调用 obs_model
                    ], // 结束代码块
                    ..Default::default() // 链式调用
                }, // 结束代码块
            ); // 执行语句
        } // 结束代码块
        // SFace 的 0.45 阈值未通过，ArcFace 的 0.36 阈值通过；不能用同一个阈值
        // 把 ArcFace 的有效命中误判成陌生人。
        let summary = fusion.summary_for(0.45, 0.36).expect("ArcFace candidate"); // 绑定变量 summary
        assert!(summary.stable_known); // 断言校验结果
        assert_eq!(summary.name, "本人"); // 断言校验结果
        assert!((summary.similarity - 0.40).abs() < 1e-6); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn single_frame_never_authorizes() { // 定义函数 single_frame_never_authorizes
        let now = Instant::now(); // 绑定变量 now
        let mut fusion = TemporalFusion::new(Duration::from_secs(3)); // 声明可变变量 fusion
        fusion.ingest( // 执行语句
            now, // 传入或列举 now
            ScanFrame { // 构造或分支 ScanFrame
                known: vec![obs(0.75)], // 字段/参数 known
                ..Default::default() // 链式调用
            }, // 结束代码块
        ); // 执行语句
        let summary = fusion.summary(0.45).expect("provisional"); // 绑定变量 summary
        assert_eq!(summary.known, 1); // 断言校验结果
        assert!(!summary.stable_known); // 断言校验结果
        assert!( // 断言校验结果
            verification_detection(1, &summary, false).is_none(), // 调用 verification_detection
            "a single frame must not authorize" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn duplicate_observations_in_one_frame_do_not_count_as_two_frames() { // 定义函数 duplicate_observations_in_one_frame_do_not_count_as_two_frames
        let now = Instant::now(); // 绑定变量 now
        let mut fusion = TemporalFusion::new(Duration::from_secs(3)); // 声明可变变量 fusion
        fusion.ingest( // 执行语句
            now, // 传入或列举 now
            ScanFrame { // 构造或分支 ScanFrame
                known: vec![obs(0.80), obs(0.79)], // 字段/参数 known
                ..Default::default() // 链式调用
            }, // 结束代码块
        ); // 执行语句
        let summary = fusion.summary(0.45).expect("provisional"); // 绑定变量 summary
        assert!(!summary.stable_known); // 断言校验结果
        assert!(verification_detection(1, &summary, false).is_none()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn fusion_uses_mean_not_single_peak() { // 定义函数 fusion_uses_mean_not_single_peak
        let now = Instant::now(); // 绑定变量 now
        let mut fusion = TemporalFusion::new(Duration::from_secs(3)); // 声明可变变量 fusion
        fusion.ingest( // 执行语句
            now, // 传入或列举 now
            ScanFrame { // 构造或分支 ScanFrame
                known: vec![obs(0.90)], // 字段/参数 known
                ..Default::default() // 链式调用
            }, // 结束代码块
        ); // 执行语句
        fusion.ingest( // 执行语句
            now + Duration::from_millis(800), // 执行语句
            ScanFrame { // 构造或分支 ScanFrame
                known: vec![obs(0.40)], // 字段/参数 known
                ..Default::default() // 链式调用
            }, // 结束代码块
        ); // 执行语句
        let summary = fusion.summary(0.70).expect("provisional"); // 绑定变量 summary
        assert!((summary.similarity - 0.65).abs() < 1e-6); // 断言校验结果
        assert!(!summary.stable_known); // 断言校验结果
        assert!( // 断言校验结果
            verification_detection(1, &summary, false).is_none(), // 调用 verification_detection
            "one lucky high frame must not override the other frame" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn robust_similarity_keeps_only_three_recent_scores() { // 定义函数 robust_similarity_keeps_only_three_recent_scores
        let samples = [(0.90, 1.0), (0.88, 1.0), (0.86, 1.0), (0.10, 1.0)]; // 绑定变量 samples
        assert!((robust_similarity(&samples) - 0.89).abs() < 1e-6); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn low_quality_frame_is_downweighted() { // 定义函数 low_quality_frame_is_downweighted
        let fused = robust_similarity(&[(0.90, 0.10), (0.50, 1.0)]); // 绑定变量 fused
        assert!((fused - 0.536).abs() < 0.001); // 断言校验结果
        assert!(fused < 0.70, "a blurry high score must not dominate fusion"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn blurry_frames_cannot_authorize() { // 定义函数 blurry_frames_cannot_authorize
        let now = Instant::now(); // 绑定变量 now
        let mut fusion = TemporalFusion::new(Duration::from_secs(3)); // 声明可变变量 fusion
        for offset in [0, 800] { // 遍历循环
            fusion.ingest( // 执行语句
                now + Duration::from_millis(offset), // 执行语句
                ScanFrame { // 构造或分支 ScanFrame
                    known: vec![obs_q(0.80, 0.10)], // 字段/参数 known
                    ..Default::default() // 链式调用
                }, // 结束代码块
            ); // 执行语句
        } // 结束代码块
        let summary = fusion.summary(0.45).expect("provisional"); // 绑定变量 summary
        assert!(!summary.stable_known); // 断言校验结果
        assert!(verification_detection(1, &summary, false).is_none()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn two_consistent_frames_authorize() { // 定义函数 two_consistent_frames_authorize
        let now = Instant::now(); // 绑定变量 now
        let mut fusion = TemporalFusion::new(Duration::from_secs(3)); // 声明可变变量 fusion
        fusion.ingest( // 执行语句
            now, // 传入或列举 now
            ScanFrame { // 构造或分支 ScanFrame
                known: vec![obs(0.70)], // 字段/参数 known
                ..Default::default() // 链式调用
            }, // 结束代码块
        ); // 执行语句
        fusion.ingest( // 执行语句
            now + Duration::from_millis(800), // 执行语句
            ScanFrame { // 构造或分支 ScanFrame
                known: vec![obs(0.66)], // 字段/参数 known
                ..Default::default() // 链式调用
            }, // 结束代码块
        ); // 执行语句
        let summary = fusion.summary(0.45).expect("confirmed"); // 绑定变量 summary
        assert!(summary.stable_known); // 断言校验结果
        let d = verification_detection(1, &summary, false).expect("verified"); // 绑定变量 d
        assert!(d.authorized); // 断言校验结果
        assert!(d.enrolled); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn owner_presence_wins_over_confirmed_stranger() { // 定义函数 owner_presence_wins_over_confirmed_stranger
        let d = presence_detection(2, Some(&scan(1, 1, 120.0)), true, (0.0, 0.0, 1.0, 1.0), 0.9); // 绑定变量 d
        assert!(!d.intruder); // 断言校验结果
        assert!(d.authorized); // 断言校验结果
        assert_eq!(d.name, "本人"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn unknown_alone_still_reports_intruder() { // 定义函数 unknown_alone_still_reports_intruder
        let d = presence_detection(1, Some(&scan(0, 1, 0.0)), true, (0.0, 0.0, 1.0, 1.0), 0.9); // 绑定变量 d
        assert!(d.intruder); // 断言校验结果
        assert!(!d.authorized); // 断言校验结果
        assert_eq!(d.name, "陌生人"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn verification_unlocks_owner_with_second_unknown_face() { // 定义函数 verification_unlocks_owner_with_second_unknown_face
        let d = verification_detection(2, &scan(1, 1, 120.0), true).expect("result"); // 绑定变量 d
        assert!(d.authorized); // 断言校验结果
        assert!(d.enrolled); // 断言校验结果
        assert!(d.verified); // 断言校验结果
        assert!(!d.intruder); // 断言校验结果
        assert_eq!(d.name, "本人"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn verification_refuses_small_primary_face() { // 定义函数 verification_refuses_small_primary_face
        let d = verification_detection(1, &scan(1, 0, 40.0), false).expect("result"); // 绑定变量 d
        assert!(!d.authorized); // 断言校验结果
        assert!(!d.enrolled); // 断言校验结果
        assert!(!d.intruder); // 断言校验结果
        assert!(!d.verified); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "requires a physical webcam"] // 默认忽略此测试
    fn camera_live_frame_smoke() { // 定义函数 camera_live_frame_smoke
        let gallery = Arc::new(RwLock::new(FaceStore::default())); // 绑定变量 gallery
        let worker = // 绑定变量 worker
            CameraWorker::start(&SenseCfg::default(), gallery).expect("camera thread should start"); // 执行语句
        let deadline = Instant::now() + Duration::from_secs(30); // 绑定变量 deadline
        loop { // 持续循环
            assert!( // 断言校验结果
                Instant::now() < deadline, // 执行语句
                "timed out waiting for camera frame" // 执行语句
            ); // 执行语句
            match worker.poll() { // 模式匹配分支
                Some(CamMsg::Frame(frame)) => { // 构造有值选项
                    assert!(frame.width >= 320); // 断言校验结果
                    assert!(frame.height >= 240); // 断言校验结果
                    assert_eq!( // 断言校验结果
                        frame.rgb.len(), // 执行语句
                        frame.width as usize * frame.height as usize * 3 // 执行语句
                    ); // 执行语句
                    break; // 跳出循环
                } // 结束代码块
                Some(CamMsg::Failed(error)) => panic!("camera failed: {error}"), // 构造有值选项
                Some(_) => {} // 构造有值选项
                None => std::thread::sleep(Duration::from_millis(100)), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
