//! 摄像头采集、在场检测、多脸巡检与录入线程。
//!
//! 采集和推理都在后台线程完成；YuNet 负责逐帧在场检测，SFace / ArcFace
//! 用于定时验证和约每秒一次的多脸巡检。
//! UI 只消费最新一帧结果，不阻塞 egui。

use crate::application::service::sense::face::{
    self, bbox_px, estimate_pose, pose_hint, pose_matches, region_sharpness, FaceDetection,
    FaceEngine, FacePose, FaceStore, PoseEstimate,
};
use crate::domain::sense::model::FaceModelKind;
use crate::infrastructure::config::SenseCfg;
use image::{Rgb, RgbImage};
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{
    CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType, Resolution,
};
use nokhwa::Camera;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{mpsc, Arc, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// 分析节奏按场景自适应：无人时低频巡检，有人时保证交互，录入 / 验证时更快。
/// 固定 180ms（约 5.5 fps）会让老机器在没人看镜头时也持续满负荷解码和推理。
const ANALYSIS_IDLE_MS: u64 = 450;
const ANALYSIS_FACE_MS: u64 = 220;
const ANALYSIS_VERIFY_MS: u64 = 150;
const ANALYSIS_ENROLL_MS: u64 = 100;
/// 多维度录入顺序：正面 → 左右侧脸 → 抬头 / 低头。
pub const ENROLL_POSES: [FacePose; 5] = [
    FacePose::Front,
    FacePose::Left,
    FacePose::Right,
    FacePose::Up,
    FacePose::Down,
];
const ENROLL_TIMEOUT: Duration = Duration::from_secs(60);
const ENROLL_CAPTURE_GAP: Duration = Duration::from_millis(600);
const ENROLL_MIN_FACE_PX: f32 = 84.0;
const ENROLL_MIN_SCORE: f32 = 0.82;
const ENROLL_MIN_SHARPNESS: f32 = 12.0;

/// 解锁状态下多脸巡检间隔。比定时验证更快，没有已录入本人时，陌生人出现后约 2–3 秒内锁定。
const MATCH_MIN_FACE_PX: f32 = 46.0;
const UNLOCK_MIN_FACE_PX: f32 = 56.0;
const MATCH_MIN_SCORE: f32 = 0.78;
/// 融合结果至少要有一帧达到这个质量分才允许授权，避免连续模糊帧误解锁。
const MATCH_MIN_QUALITY: f32 = 0.30;
const STRANGER_STREAK_WITH_KNOWN: u32 = 3;
const STRANGER_STREAK_ALONE: u32 = 9;
/// 至少跨两帧命中同一姓名才允许用于解锁 / 定时验证；单帧高分只做界面提示。
const FUSION_MIN_SAMPLES: usize = 2;

/// 不同模型的速度与内存差异较大，分别调整巡检密度和融合窗口。
fn identity_scan_interval(kind: FaceModelKind) -> Duration {
    match kind {
        FaceModelKind::Sface128 => Duration::from_millis(800),
        FaceModelKind::ArcFace512 => Duration::from_millis(900),
    }
}

fn fusion_window(kind: FaceModelKind) -> Duration {
    match kind {
        FaceModelKind::Sface128 => Duration::from_secs(3),
        FaceModelKind::ArcFace512 => Duration::from_secs(4),
    }
}

fn faces_per_scan(models: &[FaceModelKind]) -> usize {
    // 单帧最多处理 4 张足够大的人脸，避免多人画面把 CPU 推理量放大数倍。
    if models.contains(&FaceModelKind::ArcFace512) {
        3
    } else {
        4
    }
}

/// 一帧识别结果。
#[derive(Clone, Debug, PartialEq)]
pub struct Detection {
    /// 命中档案的名字；未命中时为「陌生人」，人脸库为空时为「未录入人脸」。
    pub name: String,
    pub similarity: f32,
    pub authorized: bool,
    /// 是否命中本地已录入档案；仅在场检测时为 `false`。
    pub enrolled: bool,
    /// 是否来自一次真正的身份验证；逐帧在场检测为 `false`。
    pub verified: bool,
    /// 是否确认画面中存在未授权人脸，且画面里没有已录入本人。用于陌生人锁屏，
    /// 避免把“暂时没认出来”的本人误判成陌生人。
    pub intruder: bool,
    pub known_faces: usize,
    pub unknown_faces: usize,
    /// 本帧是否已经做过身份巡检；`false` 表示只有 YuNet 在场检测。
    pub scanned: bool,
    /// 相对画面的归一化框 `(x1, y1, x2, y2)`。
    pub bbox: (f32, f32, f32, f32),
    pub detection_score: f32,
    pub face_count: usize,
}

/// 实时画面与识别结果。
#[derive(Clone)]
pub struct CamUpdate {
    pub width: u32,
    pub height: u32,
    pub rgb: Arc<Vec<u8>>,
    /// 本帧推理实际使用的计算后端（DirectML GPU / CPU）。
    pub compute_backend: String,
    /// 逐帧在场检测结果；身份巡检帧会附带已授权 / 未授权人数。
    pub detection: Option<Detection>,
    /// 本次定时验证的结果；只有 `verify_attempt` 为真的帧才可能有值。
    pub verification: Option<Detection>,
    /// 这一帧是否执行了一次定时身份验证（即使没有检测到人脸也为真）。
    pub verify_attempt: bool,
    pub latency_ms: u32,
    pub fps: f32,
}

/// 采集线程回传的消息。
pub enum CamMsg {
    Frame(Box<CamUpdate>),
    EnrollProgress {
        name: String,
        samples: usize,
        needed: usize,
        pose: FacePose,
        hint: String,
    },
    Enrolled {
        name: String,
        /// 同一个录入会话生成的模型特征：`[(模型, 每个角度的特征 + 平均特征)]`。
        embeddings: Vec<(FaceModelKind, Vec<Vec<f32>>)>,
        thumbnail: RgbImage,
    },
    EnrollFailed {
        name: String,
        error: String,
    },
    /// 人脸识别模型尚未下载；在场检测仍可继续。
    ModelMissing(String),
    Failed(String),
    Status(String),
}

enum CamCommand {
    Enroll(String),
    CancelEnroll,
    ResetTracking,
    Stop,
}

struct EnrollState {
    name: String,
    /// 每次姿态采集只保留一帧；这一帧同时提供给 128 / 512 两套模型。
    samples: Vec<Vec<(FaceModelKind, Vec<f32>)>>,
    started: Instant,
    step: usize,
    last_capture: Option<Instant>,
    front_pose: Option<PoseEstimate>,
    best_thumb: Option<(f32, RgbImage)>,
}

/// 采集线程句柄。
pub struct CameraWorker {
    pub device: String,
    pub format: String,
    cmds: Sender<CamCommand>,
    rx: Receiver<CamMsg>,
    running: Arc<AtomicBool>,
    threshold_sface_bits: Arc<AtomicU32>,
    threshold_arcface_bits: Arc<AtomicU32>,
    verify_pending: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl CameraWorker {
    /// 启动后台采集。设备 / 模型错误会通过 `CamMsg::Failed` 回传，
    /// 这样 UI 不会在启动阶段被摄像头驱动阻塞。
    pub fn start(cfg: &SenseCfg, gallery: Arc<RwLock<FaceStore>>) -> Result<Self, String> {
        let cameras = face::list_cameras();
        if cameras.is_empty() {
            return Err("未发现可用摄像头；请检查系统隐私授权与设备连接".to_string());
        }
        let (camera_index, device) = resolve_camera(&cfg.camera_id, &cameras)?;
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (msg_tx, msg_rx) = mpsc::channel();
        let running = Arc::new(AtomicBool::new(true));
        let threshold_sface_bits = Arc::new(AtomicU32::new(cfg.threshold.to_bits()));
        let threshold_arcface_bits = Arc::new(AtomicU32::new(cfg.threshold_arcface.to_bits()));
        let verify_pending = Arc::new(AtomicBool::new(false));
        let run = running.clone();
        let threshold_sface = threshold_sface_bits.clone();
        let threshold_arcface = threshold_arcface_bits.clone();
        let verify = verify_pending.clone();
        let cfg = cfg.clone();
        let device_name = device.clone();
        let join = std::thread::Builder::new()
            .name("wallpaper-sense-camera".to_string())
            .spawn(move || {
                crate::infrastructure::platform::enter_background_thread();
                worker_loop(
                    run,
                    threshold_sface,
                    threshold_arcface,
                    verify,
                    cfg,
                    camera_index,
                    device,
                    gallery,
                    cmd_rx,
                    msg_tx,
                );
            })
            .map_err(|e| format!("启动摄像头线程失败：{e}"))?;
        Ok(Self {
            device: device_name,
            format: String::new(),
            cmds: cmd_tx,
            rx: msg_rx,
            running,
            threshold_sface_bits,
            threshold_arcface_bits,
            verify_pending,
            join: Some(join),
        })
    }

    pub fn poll(&self) -> Option<CamMsg> {
        self.rx.try_recv().ok()
    }

    pub fn begin_enroll(&self, name: impl Into<String>) -> bool {
        self.cmds.send(CamCommand::Enroll(name.into())).is_ok()
    }

    pub fn cancel_enroll(&self) -> bool {
        self.cmds.send(CamCommand::CancelEnroll).is_ok()
    }

    /// 清空跨帧融合缓存。进入锁屏 / 手动切换身份时调用，避免把锁屏前的
    /// 旧画面误当成当前解锁依据。
    pub fn reset_tracking(&self) {
        let _ = self.cmds.send(CamCommand::ResetTracking);
    }

    pub fn set_thresholds(&self, sface: f32, arcface: f32) {
        self.threshold_sface_bits
            .store(sface.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.threshold_arcface_bits
            .store(arcface.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    /// 请求在下一次分析帧执行一次身份验证。摄像头线程会把请求合并为一次。
    pub fn verify_once(&self) {
        self.verify_pending.store(true, Ordering::SeqCst);
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        let _ = self.cmds.send(CamCommand::Stop);
    }
}

impl Drop for CameraWorker {
    fn drop(&mut self) {
        self.stop();
        if let Some(join) = self.join.take() {
            // 摄像头驱动偶尔会卡在 frame()。最多等 1.5 秒，不阻塞退出。
            let deadline = Instant::now() + Duration::from_millis(1500);
            while !join.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

fn resolve_camera(
    id: &str,
    cameras: &[face::CameraChoice],
) -> Result<(CameraIndex, String), String> {
    let id = id.trim();
    let chosen = if id.is_empty() || id.eq_ignore_ascii_case("auto") {
        cameras.first()
    } else if let Ok(n) = id.parse::<u32>() {
        cameras
            .iter()
            .find(|c| c.id == n.to_string())
            .or_else(|| cameras.get(n as usize))
    } else {
        cameras.iter().find(|c| c.name == id)
    };
    let chosen = chosen.ok_or_else(|| format!("找不到摄像头「{id}」"))?;
    Ok((
        CameraIndex::Index(chosen.id.parse().unwrap_or(0)),
        chosen.name.clone(),
    ))
}

fn open_camera(index: CameraIndex) -> Result<(Camera, CameraFormat), String> {
    let attempts = [
        CameraFormat::new(Resolution::new(1280, 720), FrameFormat::MJPEG, 30),
        CameraFormat::new(Resolution::new(1280, 720), FrameFormat::MJPEG, 15),
        CameraFormat::new(Resolution::new(960, 540), FrameFormat::MJPEG, 30),
        CameraFormat::new(Resolution::new(640, 480), FrameFormat::MJPEG, 30),
        CameraFormat::new(Resolution::new(640, 480), FrameFormat::YUYV, 30),
        CameraFormat::new(Resolution::new(640, 480), FrameFormat::MJPEG, 15),
    ];
    let mut last = String::new();
    for fmt in attempts {
        let requested = RequestedFormat::new::<RgbFormat>(RequestedFormatType::Closest(fmt));
        match Camera::new(index.clone(), requested) {
            Ok(mut cam) => {
                if let Err(e) = cam.open_stream() {
                    last = format!("打开视频流失败：{e}");
                    continue;
                }
                let actual = cam.camera_format();
                return Ok((cam, actual));
            }
            Err(e) => last = format!("{e}"),
        }
    }
    Err(format!(
        "无法打开摄像头（可能被其他程序占用或未授权）：{last}"
    ))
}

/// 一次多脸身份巡检的汇总结果。
#[derive(Clone, Debug, Default)]
struct ScanSummary {
    known: usize,
    unknown: usize,
    /// 同一姓名在融合窗口内至少命中两帧，才允许用于解锁或定时验证。
    stable_known: bool,
    name: String,
    similarity: f32,
    bbox: (f32, f32, f32, f32),
    score: f32,
    best_known_px: f32,
}

#[derive(Clone, Debug)]
struct KnownObs {
    name: String,
    model: FaceModelKind,
    similarity: f32,
    /// 由人脸尺寸、检测分和拉普拉斯清晰度合成的 0–1 质量分。
    quality: f32,
    min_px: f32,
    bbox: (f32, f32, f32, f32),
    score: f32,
}

#[derive(Clone, Debug)]
struct UnknownObs {
    similarity: f32,
    min_px: f32,
    bbox: (f32, f32, f32, f32),
    score: f32,
}

/// 单帧比对结果。跨帧融合只使用这些轻量记录，不重复保存图像或特征。
#[derive(Clone, Debug, Default)]
struct ScanFrame {
    known: Vec<KnownObs>,
    unknown: Vec<UnknownObs>,
    largest_bbox: (f32, f32, f32, f32),
    largest_score: f32,
}

struct FusionFrame {
    at: Instant,
    frame: ScanFrame,
}

#[derive(Clone)]
struct FusedCandidate<'a> {
    name: String,
    similarity: f32,
    obs: &'a KnownObs,
    frames: usize,
}

/// 多帧融合：同一姓名在最近窗口内多次命中才判定为稳定身份。
///
/// 单帧最高分容易被侧脸、运动模糊或瞬时误匹配拉高；这里改为对最近多帧的
/// 相似度取稳健均值（最多 3 帧，丢掉最差一帧），并要求至少两帧命中。
struct TemporalFusion {
    window: Duration,
    frames: VecDeque<FusionFrame>,
}

impl TemporalFusion {
    fn new(window: Duration) -> Self {
        Self {
            window,
            frames: VecDeque::new(),
        }
    }

    fn clear(&mut self) {
        self.frames.clear();
    }

    fn ingest(&mut self, now: Instant, frame: ScanFrame) {
        self.frames.push_back(FusionFrame { at: now, frame });
        while self
            .frames
            .front()
            .is_some_and(|item| now.saturating_duration_since(item.at) > self.window)
        {
            self.frames.pop_front();
        }
    }

    /// 测试便捷入口：两个模型使用同一阈值。
    #[cfg(test)]
    fn summary(&self, threshold: f32) -> Option<ScanSummary> {
        self.summary_for(threshold, threshold)
    }

    fn summary_for(&self, sface_threshold: f32, arcface_threshold: f32) -> Option<ScanSummary> {
        if self.frames.is_empty() {
            return None;
        }
        let mut by_name: HashMap<(&str, FaceModelKind), Vec<(usize, &KnownObs)>> = HashMap::new();
        let mut unknown_obs: Vec<&UnknownObs> = Vec::new();
        let mut unknown_frames = 0usize;
        for (frame_index, item) in self.frames.iter().enumerate() {
            if !item.frame.unknown.is_empty() {
                unknown_frames += 1;
            }
            for obs in &item.frame.known {
                by_name
                    .entry((obs.name.as_str(), obs.model))
                    .or_default()
                    .push((frame_index, obs));
            }
            unknown_obs.extend(item.frame.unknown.iter());
        }

        let mut confirmed: Option<FusedCandidate> = None;
        let mut provisional: Option<FusedCandidate> = None;
        for ((name, model), obs) in by_name {
            // 同一帧里同名脸只取最高分，避免重复检测把单帧“刷”成多帧证据。
            let mut per_frame: HashMap<usize, (f32, f32)> = HashMap::new();
            for (frame_index, item) in &obs {
                let quality = item.quality.clamp(0.0, 1.0);
                per_frame
                    .entry(*frame_index)
                    .and_modify(|best| {
                        if item.similarity > best.0
                            || (item.similarity == best.0 && quality > best.1)
                        {
                            *best = (item.similarity, quality);
                        }
                    })
                    .or_insert((item.similarity, quality));
            }
            let samples: Vec<(f32, f32)> = per_frame.values().copied().collect();
            let fused = robust_similarity(&samples);
            let best_quality = samples
                .iter()
                .map(|(_, quality)| *quality)
                .fold(0.0f32, f32::max);
            let representative = obs
                .iter()
                .max_by(|(_, a), (_, b)| {
                    a.quality
                        .total_cmp(&b.quality)
                        .then_with(|| a.similarity.total_cmp(&b.similarity))
                })
                .map(|(_, obs)| *obs)?;
            let frame_samples = per_frame.len();
            let candidate = FusedCandidate {
                name: name.to_string(),
                similarity: fused,
                obs: representative,
                frames: frame_samples,
            };
            let threshold = match model {
                FaceModelKind::Sface128 => sface_threshold,
                FaceModelKind::ArcFace512 => arcface_threshold,
            };
            if frame_samples >= FUSION_MIN_SAMPLES
                && fused >= threshold
                && best_quality >= MATCH_MIN_QUALITY
            {
                let better = confirmed
                    .as_ref()
                    .map(|best| fused > best.similarity)
                    .unwrap_or(true);
                if better {
                    confirmed = Some(candidate.clone());
                }
            }
            let better = provisional
                .as_ref()
                .map(|best| fused > best.similarity)
                .unwrap_or(true);
            if better {
                provisional = Some(candidate);
            }
        }

        let stable_unknown = unknown_frames >= FUSION_MIN_SAMPLES;
        let best_unknown = unknown_obs
            .iter()
            .max_by(|a, b| {
                a.similarity
                    .partial_cmp(&b.similarity)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .copied();

        if confirmed.is_none() && !stable_unknown && provisional.is_none() {
            return None;
        }
        let mut summary = ScanSummary::default();
        if let Some(candidate) = confirmed {
            summary.known = 1;
            summary.stable_known = candidate.frames >= FUSION_MIN_SAMPLES;
            summary.name = candidate.name;
            summary.similarity = candidate.similarity;
            summary.bbox = candidate.obs.bbox;
            summary.score = candidate.obs.score;
            summary.best_known_px = candidate.obs.min_px;
        } else if let Some(candidate) = provisional {
            summary.known = 1;
            // 只做到“看起来像”，但融合分数没到阈值或样本不足：界面可显示姓名，
            // 绝不能用于解锁 / 定时验证。
            summary.stable_known = false;
            summary.name = candidate.name;
            summary.similarity = candidate.similarity;
            summary.bbox = candidate.obs.bbox;
            summary.score = candidate.obs.score;
            summary.best_known_px = candidate.obs.min_px;
        }
        if stable_unknown {
            summary.unknown = 1;
            if let Some(obs) = best_unknown {
                if summary.known == 0 || obs.similarity > summary.similarity {
                    summary.similarity = obs.similarity;
                    summary.bbox = obs.bbox;
                    summary.score = obs.score;
                }
            }
        }
        if summary.known == 0 && summary.unknown == 0 {
            let largest = self.frames.iter().max_by(|a, b| {
                area(b.frame.largest_bbox)
                    .partial_cmp(&area(a.frame.largest_bbox))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })?;
            summary.bbox = largest.frame.largest_bbox;
            summary.score = largest.frame.largest_score;
        }
        Some(summary)
    }
}

fn area(bbox: (f32, f32, f32, f32)) -> f32 {
    (bbox.2 - bbox.0).max(0.0) * (bbox.3 - bbox.1).max(0.0)
}

/// 由人脸尺寸、检测分和清晰度合成质量分，供融合时降权模糊 / 过小的帧。
fn face_quality(min_px: f32, detection_score: f32, sharpness: f32) -> f32 {
    let size = ((min_px - MATCH_MIN_FACE_PX) / (UNLOCK_MIN_FACE_PX * 2.0 - MATCH_MIN_FACE_PX))
        .clamp(0.0, 1.0);
    let sharp = (sharpness / 24.0).clamp(0.0, 1.0);
    let detect = ((detection_score - MATCH_MIN_SCORE) / (1.0 - MATCH_MIN_SCORE)).clamp(0.0, 1.0);
    (size * 0.50 + sharp * 0.30 + detect * 0.20).clamp(0.0, 1.0)
}

/// 多帧相似度：只看最近 3 帧；3 帧时丢掉最差一帧，避免单帧模糊拖累，
/// 2 帧时按质量加权平均。质量权重下限保证不会因一帧质量分为 0 而除零。
fn robust_similarity(samples: &[(f32, f32)]) -> f32 {
    let mut sorted: Vec<(f32, f32)> = samples
        .iter()
        .copied()
        .filter(|(similarity, _)| similarity.is_finite())
        .collect();
    if sorted.is_empty() {
        return 0.0;
    }
    sorted.sort_by(|a, b| b.0.total_cmp(&a.0));
    sorted.truncate(3);
    if sorted.len() >= 3 {
        sorted.pop();
    }
    let (weighted, total_weight) = sorted.iter().fold((0.0f32, 0.0f32), |acc, (sim, quality)| {
        let weight = quality.clamp(0.05, 1.0);
        (acc.0 + sim * weight, acc.1 + weight)
    });
    weighted / total_weight.max(0.05)
}

/// 对画面中最大的若干张脸同时做 128 / 512 比对。
///
/// 只有足够大且检测分足够高的人脸才参与比对，避免海报、远处路人或运动模糊
/// 把“陌生人计数”抬高。命中任意已录入档案算 known；低于阈值算 unknown。
fn scan_identity(
    engine: &mut FaceEngine,
    store: &FaceStore,
    frame: &RgbImage,
    faces: &[FaceDetection],
    models: &[FaceModelKind],
    sface_threshold: f32,
    arcface_threshold: f32,
) -> ScanFrame {
    let (fw, fh) = frame.dimensions();
    let mut out = ScanFrame::default();
    let mut ranked: Vec<&FaceDetection> = faces.iter().collect();
    ranked.sort_by(|a, b| {
        area(b.bbox)
            .partial_cmp(&area(a.bbox))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut unknown_candidates: Vec<UnknownObs> = Vec::new();
    let mut best_known_px = 0.0f32;

    for face in ranked.into_iter().take(faces_per_scan(models)) {
        let (x1, y1, x2, y2) = bbox_px(face.bbox, fw, fh);
        let w = (x2 - x1).max(0.0);
        let h = (y2 - y1).max(0.0);
        let face_area = w * h;
        if face_area > area(out.largest_bbox) {
            out.largest_bbox = face.bbox;
            out.largest_score = face.score;
        }
        let min_px = w.min(h);
        if min_px < MATCH_MIN_FACE_PX || face.score < MATCH_MIN_SCORE {
            continue;
        }
        let Ok((embeddings, _)) = engine.embed_models(frame, face, models) else {
            continue;
        };
        let quality = face_quality(min_px, face.score, region_sharpness(frame, face.bbox));
        let mut best_known: Option<(String, FaceModelKind, f32, f32)> = None;
        let mut best_unknown = f32::NEG_INFINITY;
        for (model, embedding) in embeddings {
            let threshold = match model {
                FaceModelKind::Sface128 => sface_threshold,
                FaceModelKind::ArcFace512 => arcface_threshold,
            };
            let Some(candidate) = store.best_candidate(&embedding, model) else {
                best_unknown = best_unknown.max(0.0);
                continue;
            };
            if candidate.similarity >= threshold {
                // 两个模型分数分布不同，用超出各自阈值的余量比较，避免把
                // ArcFace 的较低绝对值误判为不如 SFace。
                let confidence = (candidate.similarity - threshold) / (1.0 - threshold).max(0.01);
                if best_known
                    .as_ref()
                    .map(|(_, _, _, best)| confidence > *best)
                    .unwrap_or(true)
                {
                    best_known = Some((candidate.name, model, candidate.similarity, confidence));
                }
            } else {
                best_unknown = best_unknown.max(candidate.similarity);
            }
        }
        if let Some((name, model, similarity, _)) = best_known {
            best_known_px = best_known_px.max(min_px);
            out.known.push(KnownObs {
                name,
                model,
                similarity,
                quality,
                min_px,
                bbox: face.bbox,
                score: face.score,
            });
        } else {
            unknown_candidates.push(UnknownObs {
                similarity: best_unknown.max(0.0),
                min_px,
                bbox: face.bbox,
                score: face.score,
            });
        }
    }
    // 已识别到本人时，背景里的小脸（海报、电视、远处路人）不当作闯入者；
    // 真正坐到旁边的人脸尺寸通常与本人接近。
    let min_unknown_px = if best_known_px > 0.0 {
        (best_known_px * 0.50).max(MATCH_MIN_FACE_PX)
    } else {
        0.0
    };
    out.unknown = unknown_candidates
        .into_iter()
        .filter(|obs| obs.min_px >= min_unknown_px)
        .collect();
    out
}

/// 由巡检结果生成逐帧在场检测。`confirmed` 为真时才会触发陌生人锁屏；
/// 未确认的未授权脸只作为提示，仍视为“有人在场”，避免转头就锁。
fn presence_detection(
    face_count: usize,
    summary: Option<&ScanSummary>,
    confirmed_intruder: bool,
    fallback_bbox: (f32, f32, f32, f32),
    fallback_score: f32,
) -> Detection {
    let Some(scan) = summary else {
        return Detection {
            name: "待验证人脸".to_string(),
            similarity: 0.0,
            authorized: true,
            enrolled: false,
            verified: false,
            intruder: false,
            known_faces: 0,
            unknown_faces: 0,
            scanned: false,
            bbox: fallback_bbox,
            detection_score: fallback_score,
            face_count,
        };
    };
    // 已录入本人出现在画面里时，旁边的未授权人脸仍然显示，但不再触发
    // 陌生人锁屏；只有画面里没有授权本人时，未授权脸才会成为闯入者。
    let intruder = confirmed_intruder && scan.unknown > 0 && scan.known == 0;
    let name = if intruder {
        "陌生人".to_string()
    } else if scan.known > 0 {
        scan.name.clone()
    } else if scan.unknown > 0 {
        "未匹配人脸".to_string()
    } else {
        "待验证人脸".to_string()
    };
    Detection {
        name,
        similarity: scan.similarity,
        authorized: !intruder,
        enrolled: scan.known > 0,
        verified: false,
        intruder,
        known_faces: scan.known,
        unknown_faces: scan.unknown,
        scanned: true,
        bbox: if scan.known > 0 || scan.unknown > 0 {
            scan.bbox
        } else {
            fallback_bbox
        },
        detection_score: if scan.known > 0 || scan.unknown > 0 {
            scan.score
        } else {
            fallback_score
        },
        face_count,
    }
}

/// 定时验证结果。只要画面里命中已录入本人且主脸尺寸合格即可解锁；
/// 其他未授权人脸不会阻止本人解锁，主脸太小仍不授予解锁资格。
fn verification_detection(
    face_count: usize,
    summary: &ScanSummary,
    intruder: bool,
) -> Option<Detection> {
    if summary.known == 0 && summary.unknown == 0 {
        return None;
    }
    // 只有单帧命中时先不给出“验证结论”，等后续帧确认；否则一次瞬时误匹配
    // 就会触发解锁，或反过来把正常转头记成一次失败。
    if !summary.stable_known && summary.unknown == 0 {
        return None;
    }
    let unlockable =
        summary.known > 0 && summary.stable_known && summary.best_known_px >= UNLOCK_MIN_FACE_PX;
    let verified =
        summary.unknown > 0 || (summary.known > 0 && summary.best_known_px >= UNLOCK_MIN_FACE_PX);
    let name = if unlockable {
        summary.name.clone()
    } else if summary.known > 0 {
        "人脸太小，请靠近摄像头".to_string()
    } else if intruder || summary.known > 0 {
        "陌生人".to_string()
    } else {
        "未匹配人脸".to_string()
    };
    Some(Detection {
        name,
        similarity: summary.similarity,
        authorized: unlockable,
        enrolled: unlockable,
        verified,
        intruder: intruder && !unlockable,
        known_faces: summary.known,
        unknown_faces: summary.unknown,
        scanned: true,
        bbox: summary.bbox,
        detection_score: summary.score,
        face_count,
    })
}

/// 闯入者确认所需连续巡检次数。
///
/// 画面里有已录入本人时用较短阈值，便于本人离开后确认旁边的人；
/// 单人短暂未匹配（转头、逆光、距离变化）必须连续更久，避免误锁本人。
fn stranger_streak_needed(scan: &ScanSummary) -> u32 {
    if scan.known > 0 && scan.unknown > 0 {
        STRANGER_STREAK_WITH_KNOWN
    } else {
        STRANGER_STREAK_ALONE
    }
}

fn stranger_confirmed(scan: &ScanSummary, streak: u32) -> bool {
    scan.unknown > 0 && streak >= stranger_streak_needed(scan)
}

fn worker_loop(
    running: Arc<AtomicBool>,
    threshold_sface: Arc<AtomicU32>,
    threshold_arcface: Arc<AtomicU32>,
    verify_pending: Arc<AtomicBool>,
    cfg: SenseCfg,
    index: CameraIndex,
    device: String,
    gallery: Arc<RwLock<FaceStore>>,
    cmds: Receiver<CamCommand>,
    tx: Sender<CamMsg>,
) {
    let model = cfg.face_model;
    let mut engine = match FaceEngine::load_detector_only(model) {
        Ok(e) => e,
        Err(e) => {
            let _ = tx.send(CamMsg::Failed(e));
            return;
        }
    };
    // 模型已缓存时在打开摄像头前同时预加载 128 / 512，避免首次录入或
    // 定时验证时临时建会话导致短暂停帧。
    match engine.ensure_recognizers() {
        Ok(models) => {
            let labels: Vec<&str> = models.iter().map(|kind| kind.label()).collect();
            let _ = tx.send(CamMsg::Status(format!(
                "人脸特征模型已加载：{}（同时参与识别）",
                labels.join(" + ")
            )));
        }
        Err(e) => {
            let _ = tx.send(CamMsg::Status(format!(
                "人脸识别模型暂不可用：{e}；在场检测仍可用"
            )));
        }
    }
    let (mut camera, format) = match open_camera(index) {
        Ok(v) => v,
        Err(e) => {
            let _ = tx.send(CamMsg::Failed(e));
            return;
        }
    };
    let _ = tx.send(CamMsg::Status(format!(
        "摄像头已连接：{device} · {}×{} · {} fps",
        format.width(),
        format.height(),
        format.frame_rate()
    )));

    let mut enroll: Option<EnrollState> = None;
    let mut next_analysis = Instant::now();
    let mut next_identity_scan = Instant::now();
    let mut last_emit = Instant::now();
    let mut last_stranger_snapshot = Instant::now() - Duration::from_secs(60);
    let mut model_missing_sent = false;
    let mut next_model_retry = Instant::now();
    let mut unknown_streak = 0u32;
    let mut last_scan: Option<ScanSummary> = None;
    let mut fusion = TemporalFusion::new(fusion_window(model));
    let mut verify_started: Option<Instant> = None;

    while running.load(Ordering::SeqCst) {
        while let Ok(cmd) = cmds.try_recv() {
            match cmd {
                CamCommand::Enroll(name) => {
                    let name = name.trim().to_string();
                    let ready = engine.ready_models();
                    if ready.len() < FaceModelKind::ALL.len() {
                        if let Err(e) = engine.ensure_recognizers() {
                            let _ = tx.send(CamMsg::ModelMissing(e));
                            let _ = tx.send(CamMsg::EnrollFailed {
                                name,
                                error:
                                    "128 维与 512 维模型尚未全部就绪，请等待自动下载完成或手动下载"
                                        .to_string(),
                            });
                            continue;
                        }
                        if engine.ready_models().len() < FaceModelKind::ALL.len() {
                            let _ = tx.send(CamMsg::EnrollFailed {
                                name,
                                error:
                                    "128 维与 512 维模型尚未全部就绪，请等待自动下载完成或手动下载"
                                        .to_string(),
                            });
                            continue;
                        }
                    }
                    model_missing_sent = false;
                    verify_started = None;
                    last_scan = None;
                    unknown_streak = 0;
                    fusion.clear();
                    enroll = Some(EnrollState {
                        name: name.clone(),
                        samples: Vec::new(),
                        started: Instant::now(),
                        step: 0,
                        last_capture: None,
                        front_pose: None,
                        best_thumb: None,
                    });
                    let _ = tx.send(CamMsg::EnrollProgress {
                        name,
                        samples: 0,
                        needed: ENROLL_POSES.len(),
                        pose: ENROLL_POSES[0],
                        hint: ENROLL_POSES[0].instruction().to_string(),
                    });
                }
                CamCommand::CancelEnroll => {
                    if let Some(e) = enroll.take() {
                        verify_started = None;
                        last_scan = None;
                        unknown_streak = 0;
                        fusion.clear();
                        let _ = tx.send(CamMsg::EnrollFailed {
                            name: e.name,
                            error: "已取消录入".to_string(),
                        });
                    }
                }
                CamCommand::ResetTracking => {
                    verify_started = None;
                    last_scan = None;
                    unknown_streak = 0;
                    fusion.clear();
                }
                CamCommand::Stop => running.store(false, Ordering::SeqCst),
            }
        }
        if !running.load(Ordering::SeqCst) {
            break;
        }
        if enroll
            .as_ref()
            .map(|e| e.started.elapsed() > ENROLL_TIMEOUT)
            .unwrap_or(false)
        {
            let e = enroll.take().unwrap();
            let _ = tx.send(CamMsg::EnrollFailed {
                name: e.name,
                error: "录入超时：请按提示依次完成正面、左右侧脸、抬头和低头，并保证画面中只有一人"
                    .to_string(),
            });
        }

        let now = Instant::now();
        if now < next_analysis {
            // 用 100ms 的短等待兼顾命令响应，避免原来 15ms 空转轮询。
            let wait = next_analysis
                .saturating_duration_since(now)
                .min(Duration::from_millis(100));
            std::thread::sleep(wait);
            continue;
        }

        let started = Instant::now();
        let buffer = match camera.frame() {
            Ok(b) => b,
            Err(e) => {
                let _ = tx.send(CamMsg::Failed(format!(
                    "读取摄像头画面失败：{e}；请检查设备连接或隐私权限"
                )));
                break;
            }
        };
        let frame = match buffer.decode_image::<RgbFormat>() {
            Ok(f) => f,
            Err(e) => {
                let _ = tx.send(CamMsg::Failed(format!("解码摄像头画面失败：{e}")));
                break;
            }
        };
        let (w, h) = frame.dimensions();
        let faces = match engine.detect(&frame) {
            Ok(v) => v,
            Err(e) => {
                let _ = tx.send(CamMsg::Failed(e));
                break;
            }
        };

        let verify_requested = verify_pending.swap(false, Ordering::SeqCst);
        if verify_requested && verify_started.is_none() {
            verify_started = Some(now);
        }
        let verifying = verify_started.is_some();
        let mut detection = None;
        let mut verification = None;
        let mut verify_attempt = false;
        let mut enrolled_now = None;
        let store_empty = gallery
            .read()
            .map(|g| engine.ready_models().iter().all(|kind| !g.has_model(*kind)))
            .unwrap_or(true);

        // 录入：每个姿态只采一帧，这一帧同时生成 128 / 512 两套特征。
        let mut enroll_done = false;
        if let Some(state) = enroll.as_mut() {
            let target = ENROLL_POSES[state.step.min(ENROLL_POSES.len() - 1)];
            let mut hint = String::new();
            if faces.len() > 1 {
                hint = "画面中只能有一人；请让其他人暂时离开镜头".to_string();
            } else if faces.is_empty() {
                hint = "请正对摄像头，让整张脸进入画面".to_string();
            } else {
                let f = &faces[0];
                let (x1, y1, x2, y2) = bbox_px(f.bbox, w, h);
                let bw = (x2 - x1).max(0.0);
                let bh = (y2 - y1).max(0.0);
                let min_px = bw.min(bh);
                if f.score < ENROLL_MIN_SCORE {
                    hint = "光线不足或角度过大；请面向光源、正对镜头".to_string();
                } else if min_px < ENROLL_MIN_FACE_PX {
                    hint = format!("请靠近摄像头（人脸至少占画面 {ENROLL_MIN_FACE_PX:.0} 像素）");
                } else if engine.ready_models().len() < FaceModelKind::ALL.len() {
                    hint = "128 维与 512 维模型正在准备，请稍候…".to_string();
                } else {
                    let pose = estimate_pose(f);
                    if !pose_matches(target, pose, state.front_pose) {
                        hint = pose_hint(target, pose, state.front_pose);
                    } else if state
                        .last_capture
                        .map(|t| t.elapsed() < ENROLL_CAPTURE_GAP)
                        .unwrap_or(false)
                    {
                        hint = "保持这个角度，马上采样…".to_string();
                    } else if region_sharpness(&frame, f.bbox) < ENROLL_MIN_SHARPNESS {
                        hint = "画面有点模糊，请保持不动再试".to_string();
                    } else if let Ok((embeddings, thumb)) = engine.embed_all(&frame, f) {
                        if embeddings.len() < FaceModelKind::ALL.len() {
                            hint = "双模型特征未全部就绪，请稍候再试".to_string();
                        } else if embeddings.iter().any(|(model, embedding)| {
                            state.samples.iter().any(|sample| {
                                sample
                                    .iter()
                                    .find(|(sample_model, _)| sample_model == model)
                                    .map(|(_, previous)| face::cosine(previous, embedding) > 0.999)
                                    .unwrap_or(false)
                            })
                        }) {
                            hint = "角度变化太小，请再转动一点".to_string();
                        } else {
                            let sharp = region_sharpness(&frame, f.bbox);
                            state.samples.push(embeddings);
                            state.last_capture = Some(now);
                            if target == FacePose::Front {
                                state.front_pose = Some(pose);
                            }
                            if target == FacePose::Front || state.best_thumb.is_none() {
                                state.best_thumb = Some((sharp, thumb));
                            }
                            state.step += 1;
                            if state.step >= ENROLL_POSES.len() {
                                enroll_done = true;
                            } else {
                                let next = ENROLL_POSES[state.step];
                                hint = format!(
                                    "已记录{}，接下来：{}",
                                    target.label(),
                                    next.instruction()
                                );
                            }
                        }
                    } else {
                        hint = "人脸特征提取失败，请调整角度后重试".to_string();
                    }
                }
            }
            if !enroll_done {
                let progress_pose = ENROLL_POSES[state.step.min(ENROLL_POSES.len() - 1)];
                let _ = tx.send(CamMsg::EnrollProgress {
                    name: state.name.clone(),
                    samples: state.samples.len(),
                    needed: ENROLL_POSES.len(),
                    pose: progress_pose,
                    hint,
                });
            }
        }
        if enroll_done {
            if let Some(done) = enroll.take() {
                let mut by_model = Vec::new();
                let mut error = None;
                for kind in FaceModelKind::ALL {
                    let samples: Vec<Vec<f32>> = done
                        .samples
                        .iter()
                        .filter_map(|sample| {
                            sample
                                .iter()
                                .find(|(model, _)| *model == kind)
                                .map(|(_, embedding)| embedding.clone())
                        })
                        .collect();
                    if samples.len() != ENROLL_POSES.len() {
                        error = Some(format!(
                            "{} 录入样本不完整（{} / {}）",
                            kind.label(),
                            samples.len(),
                            ENROLL_POSES.len()
                        ));
                        break;
                    }
                    match face::average_embeddings(&samples, kind.embed_dim()) {
                        Ok(avg) => {
                            let mut embeddings = samples;
                            embeddings.push(avg);
                            by_model.push((kind, embeddings));
                        }
                        Err(e) => {
                            error = Some(format!("{}：{e}", kind.label()));
                            break;
                        }
                    }
                }
                if let Some(error) = error {
                    let _ = tx.send(CamMsg::EnrollFailed {
                        name: done.name,
                        error,
                    });
                } else {
                    let thumbnail = done
                        .best_thumb
                        .map(|(_, thumb)| thumb)
                        .unwrap_or_else(placeholder_thumb);
                    enrolled_now = Some((done.name.clone(), by_model, thumbnail));
                }
            }
        }

        if let Some((name, embeddings, thumbnail)) = enrolled_now {
            let _ = tx.send(CamMsg::Enrolled {
                name: name.clone(),
                embeddings,
                thumbnail,
            });
            detection = Some(Detection {
                name,
                similarity: 1.0,
                authorized: true,
                enrolled: true,
                verified: true,
                intruder: false,
                known_faces: 1,
                unknown_faces: 0,
                scanned: true,
                bbox: faces[0].bbox,
                detection_score: faces[0].score,
                face_count: 1,
            });
            if verify_started.take().is_some() {
                verify_attempt = true;
            }
            last_scan = None;
            unknown_streak = 0;
            fusion.clear();
            next_identity_scan = Instant::now() + identity_scan_interval(model);
        } else if faces.is_empty() {
            // 定时验证到点但画面里没人：保留会话到超时，给下一帧检测机会。
            last_scan = None;
            unknown_streak = 0;
            fusion.clear();
            next_identity_scan = now;
        } else {
            let f = &faces[0];
            if store_empty {
                // 尚未录入任何档案时只做在场检测，不跑特征推理，也不允许解锁。
                detection = Some(Detection {
                    name: "未录入人脸".to_string(),
                    similarity: 0.0,
                    authorized: true,
                    enrolled: false,
                    verified: false,
                    intruder: false,
                    known_faces: 0,
                    unknown_faces: 0,
                    scanned: false,
                    bbox: f.bbox,
                    detection_score: f.score,
                    face_count: faces.len(),
                });
                if verify_started.take().is_some() {
                    verify_attempt = true;
                }
                last_scan = None;
                unknown_streak = 0;
                fusion.clear();
                next_identity_scan = now;
            } else {
                let mut scan_now = verify_requested || now >= next_identity_scan;
                if enroll.is_some() {
                    scan_now = false;
                }
                if scan_now {
                    if !engine.has_recognizer()
                        && FaceModelKind::ALL
                            .iter()
                            .any(|kind| crate::domain::sense::model::ready(*kind))
                        && now >= next_model_retry
                    {
                        if let Err(e) = engine.ensure_recognizers() {
                            next_model_retry = now + Duration::from_secs(10);
                            if !model_missing_sent {
                                model_missing_sent = true;
                                let _ = tx.send(CamMsg::ModelMissing(e));
                            }
                        } else {
                            model_missing_sent = false;
                        }
                    }
                    if engine.has_recognizer() {
                        let sface_threshold =
                            f32::from_bits(threshold_sface.load(Ordering::Relaxed));
                        let arcface_threshold =
                            f32::from_bits(threshold_arcface.load(Ordering::Relaxed));
                        let frame_scan = {
                            let store = gallery.read().unwrap_or_else(|e| e.into_inner());
                            let scan_models: Vec<FaceModelKind> = if verifying {
                                // 定时验证 / 解锁必须使用全部可用模型，保持原有双模型判定。
                                engine.ready_models()
                            } else {
                                // 日常陌生人巡检优先只跑轻量 SFace；但旧档案可能只有
                                // ArcFace 特征，此时必须改用有档案的模型，避免把本人
                                // 误判成陌生人。两个模型都有档案时仍优先 SFace。
                                FaceModelKind::ALL
                                    .into_iter()
                                    .find(|kind| {
                                        engine.has_recognizer_for(*kind) && store.has_model(*kind)
                                    })
                                    .map(|kind| vec![kind])
                                    .unwrap_or_else(|| {
                                        engine.ready_models().into_iter().take(1).collect()
                                    })
                            };
                            scan_identity(
                                &mut engine,
                                &store,
                                &frame,
                                &faces,
                                &scan_models,
                                sface_threshold,
                                arcface_threshold,
                            )
                        };
                        fusion.ingest(now, frame_scan);
                        if let Some(summary) =
                            fusion.summary_for(sface_threshold, arcface_threshold)
                        {
                            if summary.unknown > 0 {
                                unknown_streak = unknown_streak.saturating_add(1);
                            } else {
                                unknown_streak = 0;
                            }
                            let confirmed = stranger_confirmed(&summary, unknown_streak);
                            detection = Some(presence_detection(
                                faces.len(),
                                Some(&summary),
                                confirmed,
                                f.bbox,
                                f.score,
                            ));
                            if verifying {
                                let intruder = summary.unknown > 0 && summary.known > 0;
                                if let Some(result) =
                                    verification_detection(faces.len(), &summary, intruder)
                                {
                                    // 人脸太近/太远这类“还不能下结论”的结果继续等后续帧，
                                    // 只在明确通过、明确有闯入者或确认失败时结束本轮。
                                    if result.authorized || result.verified {
                                        verification = Some(result);
                                        verify_attempt = true;
                                        verify_started = None;
                                    }
                                }
                                if summary.unknown > 0
                                    && cfg.stranger_snapshot
                                    && last_stranger_snapshot.elapsed() > Duration::from_secs(30)
                                {
                                    last_stranger_snapshot = Instant::now();
                                    let _ = save_stranger_snapshot(&frame);
                                }
                            }
                            last_scan = Some(summary);
                        } else {
                            detection = Some(presence_detection(
                                faces.len(),
                                None,
                                false,
                                f.bbox,
                                f.score,
                            ));
                        }
                        next_identity_scan = now + identity_scan_interval(model);
                    } else {
                        detection = Some(presence_detection(
                            faces.len(),
                            None,
                            false,
                            f.bbox,
                            f.score,
                        ));
                        next_identity_scan = now + Duration::from_secs(5);
                    }
                } else {
                    let confirmed = last_scan
                        .as_ref()
                        .map(|s| stranger_confirmed(s, unknown_streak))
                        .unwrap_or(false);
                    detection = Some(presence_detection(
                        faces.len(),
                        last_scan.as_ref(),
                        confirmed,
                        f.bbox,
                        f.score,
                    ));
                }
            }
        }

        // 多帧融合拿不到稳定结果时，要在窗口结束后明确结束本次验证；
        // 否则 UI 会一直停在“等待验证”，下一次定时验证也可能被吞掉。
        // 超时只表示“本轮没有可用结论”，不伪造比对失败。
        let verify_timed_out = verify_started.is_some_and(|started| {
            started.elapsed() > fusion_window(model) + Duration::from_millis(400)
        });
        if verify_timed_out {
            verify_started = None;
            verification = None;
            verify_attempt = true;
        }

        let analysis_gap_ms = if enroll.is_some() {
            ANALYSIS_ENROLL_MS
        } else if verify_started.is_some() {
            ANALYSIS_VERIFY_MS
        } else if faces.is_empty() {
            ANALYSIS_IDLE_MS
        } else {
            ANALYSIS_FACE_MS
        };
        next_analysis = Instant::now() + Duration::from_millis(analysis_gap_ms);

        let elapsed = started.elapsed();
        let since_emit = last_emit.elapsed().as_secs_f32().max(0.001);
        last_emit = Instant::now();
        let update = CamUpdate {
            width: w,
            height: h,
            rgb: Arc::new(frame.into_raw()),
            compute_backend: engine.backend_summary(),
            detection,
            verification,
            verify_attempt,
            latency_ms: elapsed.as_millis().min(u32::MAX as u128) as u32,
            fps: 1.0 / since_emit,
        };
        let _ = tx.send(CamMsg::Frame(Box::new(update)));
    }
    let _ = camera.stop_stream();
}

fn save_stranger_snapshot(frame: &RgbImage) -> Result<(), String> {
    let dir = crate::infrastructure::config::config_dir()
        .join("faces")
        .join("strangers");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let path: PathBuf = dir.join(format!("{ms}.jpg"));
    frame.save(&path).map_err(|e| e.to_string())
}

/// 供设置页显示摄像头可选项。
pub fn list_devices() -> Vec<face::CameraChoice> {
    face::list_cameras()
}

/// 用于 UI 占位头像的纯色缩略图。
pub fn placeholder_thumb() -> RgbImage {
    RgbImage::from_pixel(112, 112, Rgb([36, 40, 52]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_auto_and_missing_device() {
        let choices = vec![face::CameraChoice {
            id: "0".into(),
            name: "USB CAMERA".into(),
        }];
        let (idx, name) = resolve_camera("auto", &choices).unwrap();
        assert_eq!(idx, CameraIndex::Index(0));
        assert_eq!(name, "USB CAMERA");
        assert!(resolve_camera("9", &choices).is_err());
    }

    fn scan(known: usize, unknown: usize, known_px: f32) -> ScanSummary {
        ScanSummary {
            known,
            unknown,
            stable_known: known > 0,
            name: "本人".into(),
            similarity: 0.72,
            bbox: (0.2, 0.2, 0.6, 0.7),
            score: 0.9,
            best_known_px: known_px,
        }
    }

    #[test]
    fn pending_unknown_face_does_not_report_intruder() {
        let d = presence_detection(
            2,
            Some(&scan(1, 1, 120.0)),
            false,
            (0.0, 0.0, 1.0, 1.0),
            0.9,
        );
        assert!(!d.intruder);
        assert!(d.authorized);
        assert_eq!(d.unknown_faces, 1);
        assert_eq!(d.known_faces, 1);
    }

    #[test]
    fn owner_plus_stranger_confirms_quickly() {
        let mixed = scan(1, 1, 120.0);
        assert!(!stranger_confirmed(&mixed, 2));
        assert!(stranger_confirmed(&mixed, 3));
    }

    #[test]
    fn unrecognized_owner_alone_needs_longer_confirmation() {
        let unknown_only = scan(0, 1, 0.0);
        assert!(!stranger_confirmed(&unknown_only, 3));
        assert!(!stranger_confirmed(&unknown_only, 8));
        assert!(stranger_confirmed(&unknown_only, 9));
    }

    #[test]
    fn known_faces_without_unknown_never_confirm_intruder() {
        assert!(!stranger_confirmed(&scan(2, 0, 120.0), 20));
    }

    fn obs(similarity: f32) -> KnownObs {
        obs_q(similarity, 1.0)
    }

    fn obs_q(similarity: f32, quality: f32) -> KnownObs {
        KnownObs {
            name: "本人".into(),
            model: FaceModelKind::Sface128,
            similarity,
            quality,
            min_px: 120.0,
            bbox: (0.2, 0.2, 0.6, 0.7),
            score: 0.9,
        }
    }

    fn obs_model(similarity: f32, model: FaceModelKind) -> KnownObs {
        KnownObs {
            name: "本人".into(),
            model,
            similarity,
            quality: 1.0,
            min_px: 120.0,
            bbox: (0.2, 0.2, 0.6, 0.7),
            score: 0.9,
        }
    }

    #[test]
    fn dual_models_use_independent_thresholds() {
        let now = Instant::now();
        let mut fusion = TemporalFusion::new(Duration::from_secs(4));
        for offset in [0, 900] {
            fusion.ingest(
                now + Duration::from_millis(offset),
                ScanFrame {
                    known: vec![
                        obs_model(0.40, FaceModelKind::Sface128),
                        obs_model(0.40, FaceModelKind::ArcFace512),
                    ],
                    ..Default::default()
                },
            );
        }
        // SFace 的 0.45 阈值未通过，ArcFace 的 0.36 阈值通过；不能用同一个阈值
        // 把 ArcFace 的有效命中误判成陌生人。
        let summary = fusion.summary_for(0.45, 0.36).expect("ArcFace candidate");
        assert!(summary.stable_known);
        assert_eq!(summary.name, "本人");
        assert!((summary.similarity - 0.40).abs() < 1e-6);
    }

    #[test]
    fn single_frame_never_authorizes() {
        let now = Instant::now();
        let mut fusion = TemporalFusion::new(Duration::from_secs(3));
        fusion.ingest(
            now,
            ScanFrame {
                known: vec![obs(0.75)],
                ..Default::default()
            },
        );
        let summary = fusion.summary(0.45).expect("provisional");
        assert_eq!(summary.known, 1);
        assert!(!summary.stable_known);
        assert!(
            verification_detection(1, &summary, false).is_none(),
            "a single frame must not authorize"
        );
    }

    #[test]
    fn duplicate_observations_in_one_frame_do_not_count_as_two_frames() {
        let now = Instant::now();
        let mut fusion = TemporalFusion::new(Duration::from_secs(3));
        fusion.ingest(
            now,
            ScanFrame {
                known: vec![obs(0.80), obs(0.79)],
                ..Default::default()
            },
        );
        let summary = fusion.summary(0.45).expect("provisional");
        assert!(!summary.stable_known);
        assert!(verification_detection(1, &summary, false).is_none());
    }

    #[test]
    fn fusion_uses_mean_not_single_peak() {
        let now = Instant::now();
        let mut fusion = TemporalFusion::new(Duration::from_secs(3));
        fusion.ingest(
            now,
            ScanFrame {
                known: vec![obs(0.90)],
                ..Default::default()
            },
        );
        fusion.ingest(
            now + Duration::from_millis(800),
            ScanFrame {
                known: vec![obs(0.40)],
                ..Default::default()
            },
        );
        let summary = fusion.summary(0.70).expect("provisional");
        assert!((summary.similarity - 0.65).abs() < 1e-6);
        assert!(!summary.stable_known);
        assert!(
            verification_detection(1, &summary, false).is_none(),
            "one lucky high frame must not override the other frame"
        );
    }

    #[test]
    fn robust_similarity_keeps_only_three_recent_scores() {
        let samples = [(0.90, 1.0), (0.88, 1.0), (0.86, 1.0), (0.10, 1.0)];
        assert!((robust_similarity(&samples) - 0.89).abs() < 1e-6);
    }

    #[test]
    fn low_quality_frame_is_downweighted() {
        let fused = robust_similarity(&[(0.90, 0.10), (0.50, 1.0)]);
        assert!((fused - 0.536).abs() < 0.001);
        assert!(fused < 0.70, "a blurry high score must not dominate fusion");
    }

    #[test]
    fn blurry_frames_cannot_authorize() {
        let now = Instant::now();
        let mut fusion = TemporalFusion::new(Duration::from_secs(3));
        for offset in [0, 800] {
            fusion.ingest(
                now + Duration::from_millis(offset),
                ScanFrame {
                    known: vec![obs_q(0.80, 0.10)],
                    ..Default::default()
                },
            );
        }
        let summary = fusion.summary(0.45).expect("provisional");
        assert!(!summary.stable_known);
        assert!(verification_detection(1, &summary, false).is_none());
    }

    #[test]
    fn two_consistent_frames_authorize() {
        let now = Instant::now();
        let mut fusion = TemporalFusion::new(Duration::from_secs(3));
        fusion.ingest(
            now,
            ScanFrame {
                known: vec![obs(0.70)],
                ..Default::default()
            },
        );
        fusion.ingest(
            now + Duration::from_millis(800),
            ScanFrame {
                known: vec![obs(0.66)],
                ..Default::default()
            },
        );
        let summary = fusion.summary(0.45).expect("confirmed");
        assert!(summary.stable_known);
        let d = verification_detection(1, &summary, false).expect("verified");
        assert!(d.authorized);
        assert!(d.enrolled);
    }

    #[test]
    fn owner_presence_wins_over_confirmed_stranger() {
        let d = presence_detection(2, Some(&scan(1, 1, 120.0)), true, (0.0, 0.0, 1.0, 1.0), 0.9);
        assert!(!d.intruder);
        assert!(d.authorized);
        assert_eq!(d.name, "本人");
    }

    #[test]
    fn unknown_alone_still_reports_intruder() {
        let d = presence_detection(1, Some(&scan(0, 1, 0.0)), true, (0.0, 0.0, 1.0, 1.0), 0.9);
        assert!(d.intruder);
        assert!(!d.authorized);
        assert_eq!(d.name, "陌生人");
    }

    #[test]
    fn verification_unlocks_owner_with_second_unknown_face() {
        let d = verification_detection(2, &scan(1, 1, 120.0), true).expect("result");
        assert!(d.authorized);
        assert!(d.enrolled);
        assert!(d.verified);
        assert!(!d.intruder);
        assert_eq!(d.name, "本人");
    }

    #[test]
    fn verification_refuses_small_primary_face() {
        let d = verification_detection(1, &scan(1, 0, 40.0), false).expect("result");
        assert!(!d.authorized);
        assert!(!d.enrolled);
        assert!(!d.intruder);
        assert!(!d.verified);
    }

    #[test]
    #[ignore = "requires a physical webcam"]
    fn camera_live_frame_smoke() {
        let gallery = Arc::new(RwLock::new(FaceStore::default()));
        let worker =
            CameraWorker::start(&SenseCfg::default(), gallery).expect("camera thread should start");
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            assert!(
                Instant::now() < deadline,
                "timed out waiting for camera frame"
            );
            match worker.poll() {
                Some(CamMsg::Frame(frame)) => {
                    assert!(frame.width >= 320);
                    assert!(frame.height >= 240);
                    assert_eq!(
                        frame.rgb.len(),
                        frame.width as usize * frame.height as usize * 3
                    );
                    break;
                }
                Some(CamMsg::Failed(error)) => panic!("camera failed: {error}"),
                Some(_) => {}
                None => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }
}
