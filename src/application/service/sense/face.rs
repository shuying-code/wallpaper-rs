//! 本地人脸检测、对齐与特征库。
//!
//! 推理使用 YuNet（MIT）与 SFace / ArcFace（Apache-2.0）。Windows 优先
//! 走 ONNX Runtime DirectML（NVIDIA / AMD / Intel GPU），不可用时自动
//! 回退到纯 Rust 的 `tract-onnx`；其他平台使用 tract CPU。
//! YuNet 检测模型编译进可执行文件；特征模型按需下载/导入到本机配置目录。
//! 用户人脸只保存到本机配置目录。

use image::{Rgb, RgbImage};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::application::service::sense::infer::{ComputeBackend, InferenceSession};
use crate::domain::sense::model::FaceModelKind;

const YUNET: &[u8] = include_bytes!("../../../../assets/models/face_detection_yunet_2023mar.onnx");
const DET_SIZE: usize = 640;
/// 检测阈值。低于 0.75 会让逆光 / 夜间画面也能进入后续质量筛选；
/// 真正用于身份比对的人脸还会再按尺寸、检测分和清晰度过滤。
const DETECT_SCORE: f32 = 0.68;
const ALIGN_SIZE: usize = 112;
const EMBED_INPUT: [[f32; 2]; 5] = [
    [38.2946, 51.6963],
    [73.5318, 51.5014],
    [56.0252, 71.7366],
    [41.5493, 92.3655],
    [70.7299, 92.2041],
];
const DET_STRIDES: [usize; 3] = [8, 16, 32];

/// 一张检测到的人脸。坐标相对原始画面，范围 0–1。
#[derive(Clone, Debug, PartialEq)]
pub struct FaceDetection {
    pub bbox: (f32, f32, f32, f32),
    pub landmarks: [[f32; 2]; 5],
    pub score: f32,
}

/// 录入时要求用户完成的姿态。多角度样本能显著提升侧脸、低头和不同
/// 光照下的命中率，避免 5 张几乎相同的正脸样本。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FacePose {
    #[default]
    Front,
    Left,
    Right,
    Up,
    Down,
}

impl FacePose {
    pub fn label(self) -> &'static str {
        match self {
            FacePose::Front => "正面",
            FacePose::Left => "左侧",
            FacePose::Right => "右侧",
            FacePose::Up => "稍微抬头",
            FacePose::Down => "稍微低头",
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            FacePose::Front => "请正对摄像头，眼睛看向镜头",
            FacePose::Left => "请把头转向画面左侧，让鼻尖靠近画面左边",
            FacePose::Right => "请把头转向画面右侧，让鼻尖靠近画面右边",
            FacePose::Up => "请稍微抬头，让下巴离镜头远一点",
            FacePose::Down => "请稍微低头，让额头靠近镜头",
        }
    }

    /// 取景画面中的短动作提示，始终以“请”开头，避免用户只看到
    /// 模糊的角度名称却不知道该往哪边动。
    pub fn action(self) -> &'static str {
        match self {
            FacePose::Front => "请正视镜头",
            FacePose::Left => "请把脸转向画面左侧",
            FacePose::Right => "请把脸转向画面右侧",
            FacePose::Up => "请稍微抬头",
            FacePose::Down => "请稍微低头",
        }
    }
}

/// 由 YuNet 的 5 个关键点估算的头部姿态。
///
/// `yaw` 以两眼间距归一化：正脸约为 0，鼻尖偏向画面左 / 右时会变为负 / 正。
/// `pitch` 是鼻尖在“眼睛—嘴角”之间的相对高度，用于和正面基线做差，
/// 避免不同摄像头安装高度造成绝对阈值失效。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PoseEstimate {
    pub yaw: f32,
    pub pitch: f32,
}

/// 根据人脸框和关键点估算头部姿态。
pub fn estimate_pose(face: &FaceDetection) -> PoseEstimate {
    let [right_eye, left_eye, nose, right_mouth, left_mouth] = face.landmarks;
    let eye_mid = (
        (right_eye[0] + left_eye[0]) * 0.5,
        (right_eye[1] + left_eye[1]) * 0.5,
    );
    let mouth_mid = (
        (right_mouth[0] + left_mouth[0]) * 0.5,
        (right_mouth[1] + left_mouth[1]) * 0.5,
    );
    let interocular = ((right_eye[0] - left_eye[0]).powi(2) + (right_eye[1] - left_eye[1]).powi(2))
        .sqrt()
        .max(1.0);
    let eye_mouth = (mouth_mid.1 - eye_mid.1).abs().max(1.0);
    PoseEstimate {
        yaw: (nose[0] - eye_mid.0) / interocular,
        pitch: (nose[1] - eye_mid.1) / eye_mouth,
    }
}

/// 当前姿态是否满足目标步骤。抬头 / 低头以正面样本为基线做相对判断。
pub fn pose_matches(target: FacePose, pose: PoseEstimate, front: Option<PoseEstimate>) -> bool {
    match target {
        FacePose::Front => pose.yaw.abs() <= 0.12,
        FacePose::Left => pose.yaw <= -0.16,
        FacePose::Right => pose.yaw >= 0.16,
        FacePose::Up => front
            .map(|base| pose.pitch <= base.pitch - 0.045)
            .unwrap_or(false),
        FacePose::Down => front
            .map(|base| pose.pitch >= base.pitch + 0.045)
            .unwrap_or(false),
    }
}

/// 给出下一步提示；无法满足目标时告诉用户往哪个方向调整。
pub fn pose_hint(target: FacePose, pose: PoseEstimate, front: Option<PoseEstimate>) -> String {
    match target {
        FacePose::Front => {
            if pose.yaw < -0.12 {
                "请把头稍微向右转回，正对镜头".to_string()
            } else if pose.yaw > 0.12 {
                "请把头稍微向左转回，正对镜头".to_string()
            } else {
                target.instruction().to_string()
            }
        }
        FacePose::Left => {
            if pose.yaw > -0.16 {
                "请继续把脸转向画面左侧".to_string()
            } else {
                target.instruction().to_string()
            }
        }
        FacePose::Right => {
            if pose.yaw < 0.16 {
                "请继续把脸转向画面右侧".to_string()
            } else {
                target.instruction().to_string()
            }
        }
        FacePose::Up => match front {
            None => "先完成正面采样，再做抬头动作".to_string(),
            Some(base) if pose.pitch <= base.pitch - 0.045 => target.instruction().to_string(),
            Some(_) => "请稍微抬头（视线保持看向镜头）".to_string(),
        },
        FacePose::Down => match front {
            None => "先完成正面采样，再低头".to_string(),
            Some(base) if pose.pitch >= base.pitch + 0.045 => target.instruction().to_string(),
            Some(_) => "请稍微低头（视线保持看向镜头）".to_string(),
        },
    }
}

/// 本地特征库中的一次匹配。
#[derive(Clone, Debug, PartialEq)]
pub struct FaceMatch {
    pub name: String,
    pub similarity: f32,
}

/// 一条本地人脸档案。每位用户可保存多张样本，匹配时取最高分。
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FaceProfile {
    pub name: String,
    pub embeddings: Vec<Vec<f32>>,
    /// 该档案由哪种特征模型生成。旧档案没有此字段时按 SFace 处理；
    /// 不同模型的特征空间不可比较，匹配时按模型隔离。
    #[serde(default)]
    pub model: FaceModelKind,
    #[serde(default)]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub created_ms: u64,
    #[serde(default)]
    pub updated_ms: u64,
}

impl FaceProfile {
    pub fn best_similarity(&self, query: &[f32]) -> f32 {
        self.embeddings
            .iter()
            .map(|e| cosine(query, e))
            .fold(f32::NEG_INFINITY, f32::max)
    }
}

/// 本地人脸库。只保存特征向量与小尺寸对齐缩略图，不上传任何数据。
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FaceStore {
    #[serde(default = "store_version")]
    pub version: u32,
    #[serde(default)]
    pub faces: Vec<FaceProfile>,
}

fn store_version() -> u32 {
    1
}

impl Default for FaceStore {
    fn default() -> Self {
        Self {
            version: store_version(),
            faces: Vec::new(),
        }
    }
}

impl FaceStore {
    pub fn gallery_path() -> PathBuf {
        crate::infrastructure::config::config_dir()
            .join("faces")
            .join("gallery.json")
    }

    pub fn face_dir() -> PathBuf {
        crate::infrastructure::config::config_dir().join("faces")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::gallery_path())
    }

    pub fn load_from(path: &Path) -> Self {
        let mut store = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default();
        store.faces.retain(|f| {
            let dim = f.model.embed_dim();
            !f.name.trim().is_empty()
                && f.embeddings
                    .iter()
                    .any(|e| e.len() == dim && e.iter().all(|v| v.is_finite()))
        });
        for face in &mut store.faces {
            let dim = face.model.embed_dim();
            face.embeddings
                .retain(|e| e.len() == dim && e.iter().all(|v| v.is_finite()));
            for e in &mut face.embeddings {
                normalize(e);
            }
        }
        store
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::gallery_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("创建人脸目录失败：{e}"))?;
        }
        let json =
            serde_json::to_string_pretty(self).map_err(|e| format!("序列化人脸库失败：{e}"))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json.as_bytes()).map_err(|e| format!("写入人脸库失败：{e}"))?;
        if std::fs::rename(&tmp, path).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return Err("替换人脸库文件失败".to_string());
        }
        Ok(())
    }

    pub fn names(&self) -> Vec<String> {
        self.faces.iter().map(|f| f.name.clone()).collect()
    }

    pub fn get(&self, name: &str) -> Option<&FaceProfile> {
        self.faces.iter().find(|f| f.name == name)
    }

    pub fn get_for(&self, name: &str, model: FaceModelKind) -> Option<&FaceProfile> {
        self.faces
            .iter()
            .find(|f| f.name == name && f.model == model)
    }

    /// 指定模型可用的档案。两套模型各自匹配，特征空间不会混用。
    pub fn faces_for(&self, model: FaceModelKind) -> Vec<&FaceProfile> {
        self.faces.iter().filter(|f| f.model == model).collect()
    }

    pub fn has_model(&self, model: FaceModelKind) -> bool {
        self.faces.iter().any(|f| f.model == model)
    }

    pub fn remove(&mut self, name: &str, model: FaceModelKind) -> bool {
        let thumbnail = self.get_for(name, model).and_then(|f| f.thumbnail.clone());
        let before = self.faces.len();
        self.faces.retain(|f| !(f.name == name && f.model == model));
        let removed = self.faces.len() != before;
        if removed {
            if let Some(rel) = thumbnail {
                // 同名的另一模型档案可能仍在引用旧版共享缩略图；
                // 只有没有其它档案引用时才删除文件。
                let still_used = self
                    .faces
                    .iter()
                    .any(|f| f.thumbnail.as_deref() == Some(rel.as_str()));
                if !still_used {
                    let _ = std::fs::remove_file(Self::face_dir().join(rel));
                }
            }
        }
        removed
    }

    /// 删除同名用户在两个模型下的全部档案。双模型录入后按「人」删除更符合
    /// 界面语义，避免只删掉其中一套特征后仍能识别。
    pub fn remove_name(&mut self, name: &str) -> usize {
        let thumbnails: Vec<String> = self
            .faces
            .iter()
            .filter(|f| f.name == name)
            .filter_map(|f| f.thumbnail.clone())
            .collect();
        let before = self.faces.len();
        self.faces.retain(|f| f.name != name);
        let removed = before - self.faces.len();
        for rel in thumbnails {
            let still_used = self
                .faces
                .iter()
                .any(|f| f.thumbnail.as_deref() == Some(rel.as_str()));
            if !still_used {
                let _ = std::fs::remove_file(Self::face_dir().join(rel));
            }
        }
        removed
    }

    /// 新增或替换一位用户。缩略图写入本地 faces/thumbs。
    pub fn upsert(
        &mut self,
        name: &str,
        model: FaceModelKind,
        embeddings: Vec<Vec<f32>>,
        thumbnail: Option<&RgbImage>,
    ) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("姓名不能为空".to_string());
        }
        let dim = model.embed_dim();
        let mut embeddings: Vec<Vec<f32>> = embeddings
            .into_iter()
            .filter(|e| e.len() == dim && e.iter().all(|v| v.is_finite()))
            .collect();
        if embeddings.is_empty() {
            return Err("没有有效的特征样本".to_string());
        }
        for e in &mut embeddings {
            normalize(e);
        }
        embeddings.truncate(8);

        let thumb_rel = if let Some(img) = thumbnail {
            let dir = Self::face_dir().join("thumbs");
            std::fs::create_dir_all(&dir).map_err(|e| format!("创建缩略图目录失败：{e}"))?;
            let mut key = name.as_bytes().to_vec();
            key.push(0);
            key.extend_from_slice(model.file_name().as_bytes());
            let file = format!("{:016x}.png", stable_hash(&key));
            let path = dir.join(&file);
            img.save(&path)
                .map_err(|e| format!("保存人脸缩略图失败：{e}"))?;
            Some(format!("thumbs/{file}"))
        } else {
            self.get_for(name, model).and_then(|f| f.thumbnail.clone())
        };

        let now = unix_ms();
        if let Some(face) = self
            .faces
            .iter_mut()
            .find(|f| f.name == name && f.model == model)
        {
            face.embeddings = embeddings;
            face.model = model;
            face.thumbnail = thumb_rel;
            face.updated_ms = now;
        } else {
            self.faces.push(FaceProfile {
                name: name.to_string(),
                embeddings,
                model,
                thumbnail: thumb_rel,
                created_ms: now,
                updated_ms: now,
            });
        }
        self.save()
    }

    pub fn match_embedding(
        &self,
        query: &[f32],
        model: FaceModelKind,
        threshold: f32,
    ) -> Option<FaceMatch> {
        // `best_candidate` 故意传入负无穷，表示“不设阈值”；不要把哨兵值夹成 0，
        // 否则负相似度会被误当成没有候选。
        let threshold = if threshold.is_finite() {
            threshold.clamp(0.0, 1.0)
        } else {
            threshold
        };
        self.faces
            .iter()
            .filter(|f| f.model == model && query.len() == model.embed_dim())
            .filter_map(|f| {
                let similarity = f.best_similarity(query);
                similarity.is_finite().then_some(FaceMatch {
                    name: f.name.clone(),
                    similarity,
                })
            })
            .filter(|m| m.similarity >= threshold)
            .max_by(|a, b| {
                a.similarity
                    .partial_cmp(&b.similarity)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }

    pub fn best_candidate(&self, query: &[f32], model: FaceModelKind) -> Option<FaceMatch> {
        self.match_embedding(query, model, f32::NEG_INFINITY)
    }
}

/// 推理引擎。只应由单个采集线程持有。
pub struct FaceEngine {
    detector: InferenceSession,
    sface: Option<InferenceSession>,
    arcface: Option<InferenceSession>,
    kind: FaceModelKind,
}

impl FaceEngine {
    /// 只加载 YuNet。没有 SFace 时仍能做在场检测和离开计时。
    pub fn load_detector_only(kind: FaceModelKind) -> Result<Self, String> {
        let detector = InferenceSession::from_static(YUNET, "人脸检测模型")?;
        Ok(Self {
            detector,
            sface: None,
            arcface: None,
            kind,
        })
    }

    /// 加载首选模型。保留给旧调用方；实际识别会尽量同时加载两套模型。
    pub fn load(kind: FaceModelKind) -> Result<Self, String> {
        let mut engine = Self::load_detector_only(kind)?;
        engine.ensure_recognizer()?;
        Ok(engine)
    }

    /// 只要任一套特征模型可用就返回 `true`。双模型都下载后会同时参与识别。
    pub fn has_recognizer(&self) -> bool {
        self.sface.is_some() || self.arcface.is_some()
    }

    pub fn has_recognizer_for(&self, kind: FaceModelKind) -> bool {
        match kind {
            FaceModelKind::Sface128 => self.sface.is_some(),
            FaceModelKind::ArcFace512 => self.arcface.is_some(),
        }
    }

    pub fn ready_models(&self) -> Vec<FaceModelKind> {
        FaceModelKind::ALL
            .into_iter()
            .filter(|kind| self.has_recognizer_for(*kind))
            .collect()
    }

    pub fn model_kind(&self) -> FaceModelKind {
        self.kind
    }

    /// 从本地缓存加载首选特征模型。模型不存在时返回可读错误，不触发网络请求。
    pub fn ensure_recognizer(&mut self) -> Result<(), String> {
        self.ensure_recognizer_for(self.kind)
    }

    /// 从本地缓存加载指定特征模型。两个模型独立缓存，互不覆盖。
    pub fn ensure_recognizer_for(&mut self, kind: FaceModelKind) -> Result<(), String> {
        if self.has_recognizer_for(kind) {
            return Ok(());
        }
        let path = crate::domain::sense::model::resolve(kind).ok_or_else(|| {
            format!(
                "{} 模型尚未下载（约 {:.0} MB）",
                kind.label(),
                kind.approx_mb()
            )
        })?;
        let recognizer = InferenceSession::from_file(&path, kind.label())?;
        match kind {
            FaceModelKind::Sface128 => self.sface = Some(recognizer),
            FaceModelKind::ArcFace512 => self.arcface = Some(recognizer),
        }
        Ok(())
    }

    /// 尝试同时加载两套模型；返回已成功的模型。全都不可用时才返回错误。
    pub fn ensure_recognizers(&mut self) -> Result<Vec<FaceModelKind>, String> {
        let mut last_error = String::new();
        for kind in FaceModelKind::ALL {
            if let Err(error) = self.ensure_recognizer_for(kind) {
                last_error = error;
            }
        }
        let ready = self.ready_models();
        if ready.is_empty() {
            Err(if last_error.is_empty() {
                "人脸特征模型均未就绪".to_string()
            } else {
                last_error
            })
        } else {
            Ok(ready)
        }
    }

    /// 当前实际使用的计算后端。检测与特征模型任一回退 CPU 都按 CPU 展示，
    /// 避免把「检测在 GPU、比对却在 CPU」误报成完整 GPU 加速。
    pub fn compute_backend(&self) -> ComputeBackend {
        let recognizers = [self.sface.as_ref(), self.arcface.as_ref()];
        if self.detector.backend() == ComputeBackend::Cpu
            || recognizers
                .into_iter()
                .flatten()
                .any(|r| r.backend() == ComputeBackend::Cpu)
        {
            ComputeBackend::Cpu
        } else {
            self.detector.backend()
        }
    }

    pub fn backend_fallback_reason(&self) -> Option<&str> {
        self.sface
            .as_ref()
            .and_then(InferenceSession::fallback_reason)
            .or_else(|| {
                self.arcface
                    .as_ref()
                    .and_then(InferenceSession::fallback_reason)
            })
            .or_else(|| self.detector.fallback_reason())
    }

    /// 给 UI 的简短说明，例如 `DirectML GPU` 或
    /// `CPU（DirectML 不可用，已自动回退）`。
    pub fn backend_summary(&self) -> String {
        match self.compute_backend() {
            ComputeBackend::DirectMl => "DirectML GPU（NVIDIA / AMD / Intel）".to_string(),
            ComputeBackend::Cpu => {
                if self.backend_fallback_reason().is_some() {
                    "CPU（DirectML 不可用，已自动回退）".to_string()
                } else {
                    "CPU".to_string()
                }
            }
        }
    }

    /// 检测画面中的所有人脸，按置信度降序，最多返回 10 张。
    pub fn detect(&mut self, frame: &RgbImage) -> Result<Vec<FaceDetection>, String> {
        let (fw, fh) = frame.dimensions();
        if fw == 0 || fh == 0 {
            return Ok(Vec::new());
        }
        let scale = (DET_SIZE as f32 / fw as f32).min(DET_SIZE as f32 / fh as f32);
        let nw = (fw as f32 * scale).round().clamp(1.0, DET_SIZE as f32) as usize;
        let nh = (fh as f32 * scale).round().clamp(1.0, DET_SIZE as f32) as usize;
        let pad_x = (DET_SIZE - nw) / 2;
        let pad_y = (DET_SIZE - nh) / 2;

        let mut input = vec![0f32; 3 * DET_SIZE * DET_SIZE];
        for y in 0..nh {
            let sy = ((y as f32 + 0.5) / scale - 0.5).clamp(0.0, fh as f32 - 1.0);
            for x in 0..nw {
                let sx = ((x as f32 + 0.5) / scale - 0.5).clamp(0.0, fw as f32 - 1.0);
                let p = sample_bilinear(frame, sx, sy);
                let dx = pad_x + x;
                let dy = pad_y + y;
                let idx = dy * DET_SIZE + dx;
                // YuNet / OpenCV blobFromImage 默认不交换通道，输入为 BGR。
                input[idx] = p[2] as f32;
                input[DET_SIZE * DET_SIZE + idx] = p[1] as f32;
                input[2 * DET_SIZE * DET_SIZE + idx] = p[0] as f32;
            }
        }
        let outputs = self
            .detector
            .run(&input, [1, 3, DET_SIZE, DET_SIZE])
            .map_err(|e| format!("人脸检测推理失败：{e}"))?;
        if outputs.len() < 12 {
            return Err("人脸检测模型输出不完整".to_string());
        }

        let mut raw = Vec::new();
        for (level, stride) in DET_STRIDES.iter().copied().enumerate() {
            let cols = DET_SIZE / stride;
            let rows = DET_SIZE / stride;
            let cls = &outputs[level];
            let obj = &outputs[level + 3];
            let bbox = &outputs[level + 6];
            let kps = &outputs[level + 9];
            for r in 0..rows {
                for c in 0..cols {
                    let idx = r * cols + c;
                    let cls_score = cls.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                    let obj_score = obj.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                    let score = (cls_score * obj_score).sqrt();
                    if score < DETECT_SCORE {
                        continue;
                    }
                    let b = &bbox[idx * 4..idx * 4 + 4];
                    let cx = (c as f32 + b[0]) * stride as f32;
                    let cy = (r as f32 + b[1]) * stride as f32;
                    let w = b[2].exp() * stride as f32;
                    let h = b[3].exp() * stride as f32;
                    let x1 = ((cx - w / 2.0 - pad_x as f32) / scale).clamp(0.0, fw as f32);
                    let y1 = ((cy - h / 2.0 - pad_y as f32) / scale).clamp(0.0, fh as f32);
                    let x2 = ((cx + w / 2.0 - pad_x as f32) / scale).clamp(0.0, fw as f32);
                    let y2 = ((cy + h / 2.0 - pad_y as f32) / scale).clamp(0.0, fh as f32);
                    if x2 - x1 < 18.0 || y2 - y1 < 18.0 {
                        continue;
                    }
                    let mut landmarks = [[0f32; 2]; 5];
                    for k in 0..5 {
                        landmarks[k][0] = ((kps[idx * 10 + k * 2] + c as f32) * stride as f32
                            - pad_x as f32)
                            / scale;
                        landmarks[k][1] = ((kps[idx * 10 + k * 2 + 1] + r as f32) * stride as f32
                            - pad_y as f32)
                            / scale;
                    }
                    raw.push(FaceDetection {
                        bbox: (
                            x1 / fw as f32,
                            y1 / fh as f32,
                            x2 / fw as f32,
                            y2 / fh as f32,
                        ),
                        landmarks,
                        score,
                    });
                }
            }
        }
        raw.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(nms(raw, 0.3, 10))
    }

    /// 用 5 个关键点做人脸对齐，再提取首选模型维度的归一化特征。
    pub fn embed(
        &mut self,
        frame: &RgbImage,
        detection: &FaceDetection,
    ) -> Result<(Vec<f32>, RgbImage), String> {
        let aligned = align(frame, &detection.landmarks);
        let kind = self.kind;
        let embedding = self.embed_aligned(&aligned, kind)?;
        Ok((embedding, aligned))
    }

    /// 同一张对齐人脸同时提取两套模型特征，供一次录入生成双模型档案。
    pub fn embed_all(
        &mut self,
        frame: &RgbImage,
        detection: &FaceDetection,
    ) -> Result<(Vec<(FaceModelKind, Vec<f32>)>, RgbImage), String> {
        self.embed_models(frame, detection, &FaceModelKind::ALL)
    }

    /// 只提取指定模型的特征。日常巡逻可只跑轻量模型，验证时再传入全部模型。
    pub fn embed_models(
        &mut self,
        frame: &RgbImage,
        detection: &FaceDetection,
        models: &[FaceModelKind],
    ) -> Result<(Vec<(FaceModelKind, Vec<f32>)>, RgbImage), String> {
        let aligned = align(frame, &detection.landmarks);
        let mut embeddings = Vec::new();
        for &kind in models {
            if !self.has_recognizer_for(kind) {
                continue;
            }
            embeddings.push((kind, self.embed_aligned(&aligned, kind)?));
        }
        if embeddings.is_empty() {
            return Err("人脸识别模型尚未下载，无法提取特征".to_string());
        }
        Ok((embeddings, aligned))
    }

    fn embed_aligned(
        &mut self,
        aligned: &RgbImage,
        kind: FaceModelKind,
    ) -> Result<Vec<f32>, String> {
        let mut data = vec![0f32; 3 * ALIGN_SIZE * ALIGN_SIZE];
        for (i, pixel) in aligned.pixels().enumerate() {
            data[i] = pixel[0] as f32;
            data[ALIGN_SIZE * ALIGN_SIZE + i] = pixel[1] as f32;
            data[2 * ALIGN_SIZE * ALIGN_SIZE + i] = pixel[2] as f32;
        }
        let recognizer = match kind {
            FaceModelKind::Sface128 => self.sface.as_mut(),
            FaceModelKind::ArcFace512 => self.arcface.as_mut(),
        }
        .ok_or_else(|| format!("{} 模型尚未下载，无法提取特征", kind.label()))?;
        let outputs = recognizer
            .run(&data, [1, 3, ALIGN_SIZE, ALIGN_SIZE])
            .map_err(|e| format!("{} 人脸特征推理失败：{e}", kind.label()))?;
        let mut embedding = outputs
            .into_iter()
            .next()
            .ok_or_else(|| format!("{} 人脸特征模型无输出", kind.label()))?;
        if embedding.len() != kind.embed_dim() {
            return Err(format!(
                "人脸特征维度异常：{}（{} 应为 {}）",
                embedding.len(),
                kind.label(),
                kind.embed_dim()
            ));
        }
        normalize(&mut embedding);
        Ok(embedding)
    }
}

/// 在小于阈值的距离内合并重复人脸框（IoU）。
pub fn nms(mut faces: Vec<FaceDetection>, iou_threshold: f32, keep: usize) -> Vec<FaceDetection> {
    let mut out = Vec::new();
    while let Some(best) = faces.first().cloned() {
        out.push(best.clone());
        if out.len() >= keep {
            break;
        }
        faces.retain(|f| iou(best.bbox, f.bbox) < iou_threshold);
    }
    out
}

pub fn iou(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> f32 {
    let x1 = a.0.max(b.0);
    let y1 = a.1.max(b.1);
    let x2 = a.2.min(b.2);
    let y2 = a.3.min(b.3);
    let inter = (x2 - x1).max(0.0) * (y2 - y1).max(0.0);
    let area_a = (a.2 - a.0).max(0.0) * (a.3 - a.1).max(0.0);
    let area_b = (b.2 - b.0).max(0.0) * (b.3 - b.1).max(0.0);
    let union = area_a + area_b - inter;
    if union <= f32::EPSILON {
        0.0
    } else {
        inter / union
    }
}

/// 归一化框转像素尺寸。
pub fn bbox_px(bbox: (f32, f32, f32, f32), width: u32, height: u32) -> (f32, f32, f32, f32) {
    (
        bbox.0 * width as f32,
        bbox.1 * height as f32,
        bbox.2 * width as f32,
        bbox.3 * height as f32,
    )
}

/// 原图人脸区域的拉普拉斯方差。数值越低越模糊，用于录入时拒绝运动模糊帧。
pub fn region_sharpness(frame: &RgbImage, bbox: (f32, f32, f32, f32)) -> f32 {
    let (fw, fh) = frame.dimensions();
    if fw < 3 || fh < 3 {
        return 0.0;
    }
    let (mut x1, mut y1, mut x2, mut y2) = bbox_px(bbox, fw, fh);
    let pad_x = (x2 - x1) * 0.08;
    let pad_y = (y2 - y1) * 0.08;
    x1 = (x1 - pad_x).floor().clamp(0.0, fw as f32 - 2.0);
    y1 = (y1 - pad_y).floor().clamp(0.0, fh as f32 - 2.0);
    x2 = (x2 + pad_x).ceil().clamp(x1 + 1.0, fw as f32);
    y2 = (y2 + pad_y).ceil().clamp(y1 + 1.0, fh as f32);
    let w = (x2 - x1) as usize;
    let h = (y2 - y1) as usize;
    if w < 3 || h < 3 {
        return 0.0;
    }
    let mut gray = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let p = frame.get_pixel(x1 as u32 + x as u32, y1 as u32 + y as u32);
            gray[y * w + x] = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
        }
    }
    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    let mut count = 0.0;
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let idx = y * w + x;
            let lap =
                4.0 * gray[idx] - gray[idx - 1] - gray[idx + 1] - gray[idx - w] - gray[idx + w];
            sum += lap;
            sum_sq += lap * lap;
            count += 1.0;
        }
    }
    if count <= 0.0 {
        return 0.0;
    }
    let mean = sum / count;
    (sum_sq / count - mean * mean).max(0.0)
}

/// 余弦相似度。输入会先归一化，空向量按 0 处理。
pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return f32::NEG_INFINITY;
    }
    let mut dot = 0.0;
    let mut na = 0.0;
    let mut nb = 0.0;
    for (x, y) in a.iter().zip(b) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na <= f32::EPSILON || nb <= f32::EPSILON {
        0.0
    } else {
        dot / (na.sqrt() * nb.sqrt())
    }
}

/// 平均多张样本并重新归一化；失败返回错误。
pub fn average_embeddings(samples: &[Vec<f32>], dim: usize) -> Result<Vec<f32>, String> {
    let valid: Vec<&Vec<f32>> = samples
        .iter()
        .filter(|e| e.len() == dim && e.iter().all(|v| v.is_finite()))
        .collect();
    if valid.is_empty() {
        return Err("没有有效的人脸样本".to_string());
    }
    let mut avg = vec![0f32; dim];
    for e in &valid {
        for (i, v) in e.iter().enumerate() {
            avg[i] += *v;
        }
    }
    for v in &mut avg {
        *v /= valid.len() as f32;
    }
    normalize(&mut avg);
    Ok(avg)
}

fn normalize(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > f32::EPSILON {
        for x in v {
            *x /= norm;
        }
    }
}

fn stable_hash(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn sample_bilinear(img: &RgbImage, x: f32, y: f32) -> [u8; 3] {
    let (w, h) = img.dimensions();
    let x = x.clamp(0.0, (w.saturating_sub(1)) as f32);
    let y = y.clamp(0.0, (h.saturating_sub(1)) as f32);
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(w.saturating_sub(1));
    let y1 = (y0 + 1).min(h.saturating_sub(1));
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let p00 = img.get_pixel(x0, y0);
    let p10 = img.get_pixel(x1, y0);
    let p01 = img.get_pixel(x0, y1);
    let p11 = img.get_pixel(x1, y1);
    let mut out = [0u8; 3];
    for c in 0..3 {
        let top = p00[c] as f32 * (1.0 - fx) + p10[c] as f32 * fx;
        let bot = p01[c] as f32 * (1.0 - fx) + p11[c] as f32 * fx;
        out[c] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// 根据 YuNet 的 5 个关键点，把原图变换到 112×112 的 SFace 标准脸。
fn align(src: &RgbImage, src_pts: &[[f32; 2]; 5]) -> RgbImage {
    let mut src_mean = [0f32; 2];
    for p in src_pts {
        src_mean[0] += p[0];
        src_mean[1] += p[1];
    }
    src_mean[0] /= 5.0;
    src_mean[1] /= 5.0;
    let dst_mean = [56.0262, 71.9008];

    let mut a00 = 0f32;
    let mut a01 = 0f32;
    let mut a10 = 0f32;
    let mut a11 = 0f32;
    let mut var = 0f32;
    for (src, dst) in src_pts.iter().zip(EMBED_INPUT.iter()) {
        let sx = src[0] - src_mean[0];
        let sy = src[1] - src_mean[1];
        let dx = dst[0] - dst_mean[0];
        let dy = dst[1] - dst_mean[1];
        a00 += dx * sx;
        a01 += dx * sy;
        a10 += dy * sx;
        a11 += dy * sy;
        var += sx * sx + sy * sy;
    }
    a00 /= 5.0;
    a01 /= 5.0;
    a10 /= 5.0;
    a11 /= 5.0;
    var /= 5.0;

    // 2×2 的最优旋转可由闭式解直接得到，避免引入线性代数依赖。
    let angle = (a10 - a01).atan2(a00 + a11);
    let (sin, cos) = angle.sin_cos();
    let numerator = cos * (a00 + a11) + sin * (a10 - a01);
    let scale = if var > f32::EPSILON {
        (numerator / var).max(0.05)
    } else {
        1.0
    };
    let tx = dst_mean[0] - scale * (cos * src_mean[0] - sin * src_mean[1]);
    let ty = dst_mean[1] - scale * (sin * src_mean[0] + cos * src_mean[1]);

    let mut out = RgbImage::new(ALIGN_SIZE as u32, ALIGN_SIZE as u32);
    for y in 0..ALIGN_SIZE {
        for x in 0..ALIGN_SIZE {
            let dx = x as f32 + 0.5;
            let dy = y as f32 + 0.5;
            let ux = (dx - tx) / scale;
            let uy = (dy - ty) / scale;
            let sx = cos * ux + sin * uy;
            let sy = -sin * ux + cos * uy;
            let p = sample_bilinear(src, sx, sy);
            out.put_pixel(x as u32, y as u32, Rgb(p));
        }
    }
    out
}

/// 摄像头查询结果（UI 用来显示可选项）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CameraChoice {
    pub id: String,
    pub name: String,
}

pub fn list_cameras() -> Vec<CameraChoice> {
    nokhwa::query(nokhwa::utils::ApiBackend::Auto)
        .map(|list| {
            list.into_iter()
                .map(|c| CameraChoice {
                    id: c.index().as_string(),
                    name: c.human_name().to_string(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// 训练/匹配只依赖本地数据；不把模型实例暴露给 UI。
pub fn embed_size(kind: FaceModelKind) -> usize {
    kind.embed_dim()
}

/// 做一次最小自检，供“重新检测”按钮快速反馈模型是否可用。
pub fn selftest(kind: FaceModelKind) -> Result<(), String> {
    let mut engine = FaceEngine::load(kind)?;
    let img = RgbImage::from_pixel(8, 8, Rgb([0, 0, 0]));
    let _ = engine.detect(&img)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn det(x1: f32, y1: f32, x2: f32, y2: f32, score: f32) -> FaceDetection {
        FaceDetection {
            bbox: (x1, y1, x2, y2),
            landmarks: [[0.0; 2]; 5],
            score,
        }
    }

    #[test]
    fn iou_and_nms_keep_best_overlap() {
        let a = det(0.1, 0.1, 0.5, 0.5, 0.95);
        let b = det(0.11, 0.11, 0.49, 0.49, 0.90);
        let c = det(0.7, 0.7, 0.9, 0.9, 0.80);
        assert!(iou(a.bbox, b.bbox) > 0.7);
        let kept = nms(vec![a.clone(), b, c.clone()], 0.3, 10);
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0], a);
        assert_eq!(kept[1], c);
    }

    #[test]
    fn cosine_is_scale_invariant() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![2.0, 4.0, 6.0];
        assert!((cosine(&a, &b) - 1.0).abs() < 1e-6);
        assert!((cosine(&a, &[-1.0, -2.0, -3.0]) + 1.0).abs() < 1e-6);
    }

    fn posed(yaw: f32, pitch: f32) -> FaceDetection {
        // 标准 112×112 五点：眼睛在 y=51，鼻尖在 y=72，嘴角在 y=92。
        let eye_y = 51.0;
        let mouth_y = 92.0;
        let eye_gap = 35.0;
        let nose_y = eye_y + (mouth_y - eye_y) * pitch;
        FaceDetection {
            bbox: (0.2, 0.1, 0.8, 0.9),
            landmarks: [
                [36.0, eye_y],
                [36.0 + eye_gap, eye_y],
                [36.0 + eye_gap * 0.5 + yaw * eye_gap, nose_y],
                [42.0, mouth_y],
                [42.0 + 30.0, mouth_y],
            ],
            score: 0.95,
        }
    }

    #[test]
    fn pose_estimate_tracks_yaw_and_pitch() {
        let front = estimate_pose(&posed(0.0, 0.55));
        assert!(front.yaw.abs() < 1e-6);
        assert!((front.pitch - 0.55).abs() < 1e-6);
        assert!(pose_matches(FacePose::Front, front, None));

        let left = estimate_pose(&posed(-0.30, 0.55));
        let right = estimate_pose(&posed(0.30, 0.55));
        assert!(pose_matches(FacePose::Left, left, Some(front)));
        assert!(!pose_matches(FacePose::Left, right, Some(front)));
        assert!(pose_matches(FacePose::Right, right, Some(front)));

        let up = estimate_pose(&posed(0.0, 0.42));
        let down = estimate_pose(&posed(0.0, 0.70));
        assert!(pose_matches(FacePose::Up, up, Some(front)));
        assert!(!pose_matches(FacePose::Up, down, Some(front)));
        assert!(pose_matches(FacePose::Down, down, Some(front)));
    }

    #[test]
    fn sharpness_drops_for_blurred_region() {
        let mut sharp = RgbImage::new(120, 120);
        for (x, y, px) in sharp.enumerate_pixels_mut() {
            let v = if (x / 6 + y / 6) % 2 == 0 { 240 } else { 30 };
            *px = Rgb([v, v, v]);
        }
        let blurry = image::imageops::blur(&sharp, 5.0);
        let box_ = (0.0, 0.0, 1.0, 1.0);
        assert!(region_sharpness(&sharp, box_) > region_sharpness(&blurry, box_));
    }

    #[test]
    fn store_matches_and_saves_roundtrip() {
        let dir = std::env::temp_dir().join(format!("wp_face_store_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("gallery.json");
        let mut store = FaceStore::default();
        let mut emb = vec![0f32; FaceModelKind::Sface128.embed_dim()];
        emb[0] = 1.0;
        let img = RgbImage::from_pixel(112, 112, Rgb([120, 100, 90]));
        // 缩略图固定写到真实配置目录，避免测试改变用户配置库；这里只测 JSON。
        store.faces.push(FaceProfile {
            name: "测试用户".into(),
            embeddings: vec![emb.clone()],
            model: FaceModelKind::Sface128,
            thumbnail: None,
            created_ms: 1,
            updated_ms: 1,
        });
        store.save_to(&path).unwrap();
        let back = FaceStore::load_from(&path);
        let hit = back
            .match_embedding(&emb, FaceModelKind::Sface128, 0.5)
            .expect("same face");
        assert_eq!(hit.name, "测试用户");
        assert!(hit.similarity > 0.99);
        let _ = img;
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn average_normalizes() {
        let dim = FaceModelKind::Sface128.embed_dim();
        let mut a = vec![0.0; dim];
        let mut b = vec![0.0; dim];
        a[0] = 2.0;
        b[0] = 1.0;
        let avg = average_embeddings(&[a, b], dim).unwrap();
        assert!((avg[0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn profiles_are_isolated_by_model() {
        let mut store = FaceStore::default();
        let mut sface = vec![0.0; FaceModelKind::Sface128.embed_dim()];
        sface[0] = 1.0;
        store.faces.push(FaceProfile {
            name: "旧模型用户".into(),
            embeddings: vec![sface],
            model: FaceModelKind::Sface128,
            thumbnail: None,
            created_ms: 1,
            updated_ms: 1,
        });
        let mut arc = vec![0.0; FaceModelKind::ArcFace512.embed_dim()];
        arc[0] = 1.0;
        assert!(
            store
                .best_candidate(&arc, FaceModelKind::ArcFace512)
                .is_none(),
            "512-d query must not compare with 128-d profiles"
        );
        assert!(!store.has_model(FaceModelKind::ArcFace512));
        assert_eq!(store.faces_for(FaceModelKind::Sface128).len(), 1);
    }

    #[test]
    fn same_name_can_keep_profiles_for_both_models() {
        let mut store = FaceStore::default();
        for model in FaceModelKind::ALL {
            let mut embedding = vec![0.0; model.embed_dim()];
            embedding[0] = 1.0;
            store.faces.push(FaceProfile {
                name: "双模型用户".into(),
                embeddings: vec![embedding],
                model,
                thumbnail: None,
                created_ms: 1,
                updated_ms: 1,
            });
        }
        assert!(store
            .get_for("双模型用户", FaceModelKind::Sface128)
            .is_some());
        assert!(store
            .get_for("双模型用户", FaceModelKind::ArcFace512)
            .is_some());
        assert!(store.remove("双模型用户", FaceModelKind::Sface128));
        assert!(!store.has_model(FaceModelKind::Sface128));
        assert!(store.has_model(FaceModelKind::ArcFace512));
    }

    #[test]
    fn embedded_models_load_and_run() {
        let mut engine =
            FaceEngine::load(FaceModelKind::Sface128).expect("embedded YuNet + SFace should load");
        let blank = RgbImage::from_pixel(64, 48, Rgb([24, 24, 24]));
        assert!(engine.detect(&blank).unwrap().is_empty());
    }

    #[test]
    #[ignore = "set WP_FACE_TEST_IMAGE to a photo containing one frontal face"]
    fn external_face_image_smoke() {
        let path = std::env::var("WP_FACE_TEST_IMAGE").expect("WP_FACE_TEST_IMAGE");
        let img = image::open(&path).expect("open test image").to_rgb8();
        let mut engine = FaceEngine::load(FaceModelKind::Sface128).expect("models load");
        let faces = engine.detect(&img).expect("detect");
        assert!(!faces.is_empty(), "no face detected in {path}");
        println!(
            "detections={} score={:.3} pose={:?} sharpness={:.1}",
            faces.len(),
            faces[0].score,
            estimate_pose(&faces[0]),
            region_sharpness(&img, faces[0].bbox)
        );
        let (embedding, thumb) = engine.embed(&img, &faces[0]).expect("embed");
        assert_eq!(embedding.len(), FaceModelKind::Sface128.embed_dim());
        assert_eq!(thumb.dimensions(), (ALIGN_SIZE as u32, ALIGN_SIZE as u32));
    }
}
