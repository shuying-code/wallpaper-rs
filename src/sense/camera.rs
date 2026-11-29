//! 摄像头采集、在场检测、按需身份验证与录入线程。
//!
//! 采集和推理都在后台线程完成；逐帧只跑 YuNet，SFace 仅在应用请求时执行一次。
//! UI 只消费最新一帧结果，不阻塞 egui。

use crate::config::SenseCfg;
use crate::sense::face::{self, FaceEngine, FaceStore};
use image::{Rgb, RgbImage};
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{
    CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType, Resolution,
};
use nokhwa::Camera;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{mpsc, Arc, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const ANALYSIS_MS: u64 = 180;
const ENROLL_SAMPLES: usize = 5;
const ENROLL_TIMEOUT: Duration = Duration::from_secs(25);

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
    /// 逐帧在场检测结果（不包含身份比对）。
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
    },
    Enrolled {
        name: String,
        embeddings: Vec<Vec<f32>>,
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
    Stop,
}

struct EnrollState {
    name: String,
    samples: Vec<Vec<f32>>,
    started: Instant,
}

/// 采集线程句柄。
pub struct CameraWorker {
    pub device: String,
    pub format: String,
    cmds: Sender<CamCommand>,
    rx: Receiver<CamMsg>,
    running: Arc<AtomicBool>,
    threshold_bits: Arc<AtomicU32>,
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
        let threshold_bits = Arc::new(AtomicU32::new(cfg.threshold.to_bits()));
        let verify_pending = Arc::new(AtomicBool::new(false));
        let run = running.clone();
        let threshold = threshold_bits.clone();
        let verify = verify_pending.clone();
        let cfg = cfg.clone();
        let device_name = device.clone();
        let join = std::thread::Builder::new()
            .name("wallpaper-sense-camera".to_string())
            .spawn(move || {
                worker_loop(
                    run,
                    threshold,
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
            threshold_bits,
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

    pub fn set_threshold(&self, threshold: f32) {
        self.threshold_bits
            .store(threshold.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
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

fn worker_loop(
    running: Arc<AtomicBool>,
    threshold: Arc<AtomicU32>,
    verify_pending: Arc<AtomicBool>,
    cfg: SenseCfg,
    index: CameraIndex,
    device: String,
    gallery: Arc<RwLock<FaceStore>>,
    cmds: Receiver<CamCommand>,
    tx: Sender<CamMsg>,
) {
    let mut engine = match FaceEngine::load_detector_only() {
        Ok(e) => e,
        Err(e) => {
            let _ = tx.send(CamMsg::Failed(e));
            return;
        }
    };
    // 模型已缓存时在打开摄像头前预加载，避免首次定时验证/录入时卡住出帧。
    if crate::sense::model::ready() {
        if let Err(e) = engine.ensure_recognizer() {
            let _ = tx.send(CamMsg::Status(format!(
                "人脸识别模型加载失败：{e}；在场检测仍可用"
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
    let mut last_emit = Instant::now();
    let mut last_stranger_snapshot = Instant::now() - Duration::from_secs(60);
    let mut model_missing_sent = false;

    while running.load(Ordering::SeqCst) {
        while let Ok(cmd) = cmds.try_recv() {
            match cmd {
                CamCommand::Enroll(name) => {
                    let name = name.trim().to_string();
                    if !engine.has_recognizer() {
                        if let Err(e) = engine.ensure_recognizer() {
                            let _ = tx.send(CamMsg::ModelMissing(e));
                            let _ = tx.send(CamMsg::EnrollFailed {
                                name,
                                error: "人脸识别模型尚未就绪，请先下载或导入离线模型".to_string(),
                            });
                            continue;
                        }
                    }
                    model_missing_sent = false;
                    enroll = Some(EnrollState {
                        name: name.clone(),
                        samples: Vec::new(),
                        started: Instant::now(),
                    });
                    let _ = tx.send(CamMsg::EnrollProgress {
                        name,
                        samples: 0,
                        needed: ENROLL_SAMPLES,
                    });
                }
                CamCommand::CancelEnroll => {
                    if let Some(e) = enroll.take() {
                        let _ = tx.send(CamMsg::EnrollFailed {
                            name: e.name,
                            error: "已取消录入".to_string(),
                        });
                    }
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
                error: "录入超时：请正对摄像头，并保证画面中只有一人".to_string(),
            });
        }

        let now = Instant::now();
        if now < next_analysis {
            std::thread::sleep(Duration::from_millis(15));
            continue;
        }
        next_analysis = now + Duration::from_millis(ANALYSIS_MS);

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
        let mut detection = None;
        let mut verification = None;
        let mut verify_attempt = false;
        let mut enrolled_now = None;
        if let Some(state) = enroll.as_mut() {
            if faces.len() == 1 {
                let f = &faces[0];
                let bw = (f.bbox.2 - f.bbox.0) * w as f32;
                let bh = (f.bbox.3 - f.bbox.1) * h as f32;
                if f.score >= 0.82 && bw >= 76.0 && bh >= 76.0 {
                    if let Ok((emb, thumb)) = engine.embed(&frame, f) {
                        state.samples.push(emb);
                        let _ = tx.send(CamMsg::EnrollProgress {
                            name: state.name.clone(),
                            samples: state.samples.len(),
                            needed: ENROLL_SAMPLES,
                        });
                        if state.samples.len() >= ENROLL_SAMPLES {
                            let done = enroll.take().unwrap();
                            match face::average_embeddings(&done.samples) {
                                Ok(avg) => {
                                    let mut embeddings = done.samples.clone();
                                    embeddings.push(avg);
                                    enrolled_now =
                                        Some((done.name.clone(), embeddings, thumb));
                                }
                                Err(e) => {
                                    let _ = tx.send(CamMsg::EnrollFailed {
                                        name: done.name,
                                        error: e,
                                    });
                                }
                            }
                        }
                    }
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
                bbox: faces[0].bbox,
                detection_score: faces[0].score,
                face_count: 1,
            });
        } else if faces.is_empty() {
            // 定时验证到点但画面里没人：只记录一次已完成尝试，不伪造结果。
            verify_attempt = verify_requested;
        } else {
            let f = &faces[0];
            let store = gallery.read().unwrap_or_else(|e| e.into_inner());
            if store.faces.is_empty() {
                // 尚未录入任何档案时只做在场检测，不跑特征推理，也不允许解锁。
                detection = Some(Detection {
                    name: "未录入人脸".to_string(),
                    similarity: 0.0,
                    authorized: true,
                    enrolled: false,
                    verified: false,
                    bbox: f.bbox,
                    detection_score: f.score,
                    face_count: faces.len(),
                });
                verify_attempt = verify_requested;
            } else {
                // 每一帧只做 YuNet 在场检测；身份比对只在应用请求时执行一次。
                detection = Some(Detection {
                    name: "待验证人脸".to_string(),
                    similarity: 0.0,
                    authorized: true,
                    enrolled: false,
                    verified: false,
                    bbox: f.bbox,
                    detection_score: f.score,
                    face_count: faces.len(),
                });
                if verify_requested {
                    verify_attempt = true;
                    if !engine.has_recognizer() {
                        if let Err(e) = engine.ensure_recognizer() {
                            if !model_missing_sent {
                                model_missing_sent = true;
                                let _ = tx.send(CamMsg::ModelMissing(e));
                            }
                        } else {
                            model_missing_sent = false;
                        }
                    }
                    if engine.has_recognizer() {
                        let mut best: Option<Detection> = None;
                        for f in faces.iter().take(3) {
                            let Ok((emb, _)) = engine.embed(&frame, f) else {
                                continue;
                            };
                            let candidate = store.best_candidate(&emb);
                            let (name, similarity, authorized, enrolled) = match candidate {
                                Some(c) => {
                                    let threshold =
                                        f32::from_bits(threshold.load(Ordering::Relaxed));
                                    let ok = c.similarity >= threshold;
                                    (
                                        if ok { c.name } else { "陌生人".to_string() },
                                        c.similarity,
                                        ok,
                                        ok,
                                    )
                                }
                                None => ("陌生人".to_string(), 0.0, false, false),
                            };
                            let item = Detection {
                                name,
                                similarity,
                                authorized,
                                enrolled,
                                verified: true,
                                bbox: f.bbox,
                                detection_score: f.score,
                                face_count: faces.len(),
                            };
                            let replace = best
                                .as_ref()
                                .map(|b| {
                                    (!b.authorized && item.authorized)
                                        || (b.authorized == item.authorized
                                            && item.similarity > b.similarity)
                                })
                                .unwrap_or(true);
                            if replace {
                                best = Some(item);
                            }
                        }
                        if let Some(d) = best.as_ref() {
                            if !d.authorized
                                && cfg.stranger_snapshot
                                && last_stranger_snapshot.elapsed() > Duration::from_secs(30)
                            {
                                last_stranger_snapshot = Instant::now();
                                let _ = save_stranger_snapshot(&frame);
                            }
                        }
                        verification = best;
                    }
                }
            }
        }

        let elapsed = started.elapsed();
        let since_emit = last_emit.elapsed().as_secs_f32().max(0.001);
        last_emit = Instant::now();
        let update = CamUpdate {
            width: w,
            height: h,
            rgb: Arc::new(frame.into_raw()),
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
    let dir = crate::config::config_dir().join("faces").join("strangers");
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

    #[test]
    #[ignore = "requires a physical webcam"]
    fn camera_live_frame_smoke() {
        let gallery = Arc::new(RwLock::new(FaceStore::default()));
        let worker = CameraWorker::start(&SenseCfg::default(), gallery)
            .expect("camera thread should start");
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            assert!(Instant::now() < deadline, "timed out waiting for camera frame");
            match worker.poll() {
                Some(CamMsg::Frame(frame)) => {
                    assert!(frame.width >= 320);
                    assert!(frame.height >= 240);
                    assert_eq!(frame.rgb.len(), frame.width as usize * frame.height as usize * 3);
                    break;
                }
                Some(CamMsg::Failed(error)) => panic!("camera failed: {error}"),
                Some(_) => {}
                None => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }
}
