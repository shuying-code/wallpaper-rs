//! 本地人脸检测、对齐与特征库。
//!
//! 推理使用 OpenCV Zoo 的 YuNet（MIT）与 SFace（Apache-2.0），
//! 由纯 Rust 的 `tract-onnx` 执行，不依赖 ONNX Runtime / OpenCV。
//! YuNet 检测模型编译进可执行文件；SFace 特征模型按需下载/导入到本机
//! 配置目录。用户人脸只保存到本机配置目录。

use image::{Rgb, RgbImage};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::Arc;
use tract_onnx::prelude::*;

const YUNET: &[u8] = include_bytes!("../../assets/models/face_detection_yunet_2023mar.onnx");
const DET_SIZE: usize = 640;
const EMBED_SIZE: usize = 128;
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
        crate::config::config_dir().join("faces").join("gallery.json")
    }

    pub fn face_dir() -> PathBuf {
        crate::config::config_dir().join("faces")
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
            !f.name.trim().is_empty()
                && f.embeddings
                    .iter()
                    .any(|e| e.len() == EMBED_SIZE && e.iter().all(|v| v.is_finite()))
        });
        for face in &mut store.faces {
            face.embeddings.retain(|e| {
                e.len() == EMBED_SIZE && e.iter().all(|v| v.is_finite())
            });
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

    pub fn remove(&mut self, name: &str) -> bool {
        let thumbnail = self.get(name).and_then(|f| f.thumbnail.clone());
        let before = self.faces.len();
        self.faces.retain(|f| f.name != name);
        let removed = self.faces.len() != before;
        if removed {
            if let Some(rel) = thumbnail {
                let _ = std::fs::remove_file(Self::face_dir().join(rel));
            }
        }
        removed
    }

    /// 新增或替换一位用户。缩略图写入本地 faces/thumbs。
    pub fn upsert(
        &mut self,
        name: &str,
        embeddings: Vec<Vec<f32>>,
        thumbnail: Option<&RgbImage>,
    ) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("姓名不能为空".to_string());
        }
        let mut embeddings: Vec<Vec<f32>> = embeddings
            .into_iter()
            .filter(|e| e.len() == EMBED_SIZE && e.iter().all(|v| v.is_finite()))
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
            let file = format!("{:016x}.png", stable_hash(name.as_bytes()));
            let path = dir.join(&file);
            img.save(&path)
                .map_err(|e| format!("保存人脸缩略图失败：{e}"))?;
            Some(format!("thumbs/{file}"))
        } else {
            self.get(name).and_then(|f| f.thumbnail.clone())
        };

        let now = unix_ms();
        if let Some(face) = self.faces.iter_mut().find(|f| f.name == name) {
            face.embeddings = embeddings;
            face.thumbnail = thumb_rel;
            face.updated_ms = now;
        } else {
            self.faces.push(FaceProfile {
                name: name.to_string(),
                embeddings,
                thumbnail: thumb_rel,
                created_ms: now,
                updated_ms: now,
            });
        }
        self.save()
    }

    pub fn match_embedding(&self, query: &[f32], threshold: f32) -> Option<FaceMatch> {
        // `best_candidate` 故意传入负无穷，表示“不设阈值”；不要把哨兵值夹成 0，
        // 否则负相似度会被误当成没有候选。
        let threshold = if threshold.is_finite() {
            threshold.clamp(0.0, 1.0)
        } else {
            threshold
        };
        self.faces
            .iter()
            .filter_map(|f| {
                let similarity = f.best_similarity(query);
                similarity
                    .is_finite()
                    .then_some(FaceMatch {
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

    pub fn best_candidate(&self, query: &[f32]) -> Option<FaceMatch> {
        self.match_embedding(query, f32::NEG_INFINITY)
    }
}

/// 推理引擎。只应由单个采集线程持有。
pub struct FaceEngine {
    detector: Arc<TypedRunnableModel>,
    recognizer: Option<Arc<TypedRunnableModel>>,
}

impl FaceEngine {
    /// 只加载 YuNet。没有 SFace 时仍能做在场检测和离开计时。
    pub fn load_detector_only() -> Result<Self, String> {
        let detector = tract_onnx::onnx()
            .model_for_read(&mut &YUNET[..])
            .map_err(|e| format!("加载人脸检测模型失败：{e}"))?
            .into_optimized()
            .map_err(|e| format!("优化人脸检测模型失败：{e}"))?
            .into_runnable()
            .map_err(|e| format!("准备人脸检测模型失败：{e}"))?;
        Ok(Self {
            detector,
            recognizer: None,
        })
    }

    pub fn load() -> Result<Self, String> {
        let mut engine = Self::load_detector_only()?;
        engine.ensure_recognizer()?;
        Ok(engine)
    }

    pub fn has_recognizer(&self) -> bool {
        self.recognizer.is_some()
    }

    /// 从本地缓存加载 SFace。模型不存在时返回可读错误，不触发网络请求。
    pub fn ensure_recognizer(&mut self) -> Result<(), String> {
        if self.recognizer.is_some() {
            return Ok(());
        }
        let path = crate::sense::model::resolve().ok_or_else(|| {
            format!(
                "人脸识别模型尚未下载（约 {:.0} MB）",
                crate::sense::model::SIZE as f64 / 1_048_576.0
            )
        })?;
        let bytes =
            std::fs::read(&path).map_err(|e| format!("读取人脸特征模型失败：{e}"))?;
        let recognizer = tract_onnx::onnx()
            .model_for_read(&mut &bytes[..])
            .map_err(|e| format!("加载人脸特征模型失败：{e}"))?
            .into_optimized()
            .map_err(|e| format!("优化人脸特征模型失败：{e}"))?
            .into_runnable()
            .map_err(|e| format!("准备人脸特征模型失败：{e}"))?;
        self.recognizer = Some(recognizer);
        Ok(())
    }

    /// 检测画面中的所有人脸，按置信度降序，最多返回 10 张。
    pub fn detect(&self, frame: &RgbImage) -> Result<Vec<FaceDetection>, String> {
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
        let tensor =
            Tensor::from_shape(&[1, 3, DET_SIZE, DET_SIZE], &input).map_err(|e| e.to_string())?;
        let outputs = self
            .detector
            .run(tvec!(tensor.into()))
            .map_err(|e| format!("人脸检测推理失败：{e}"))?;
        if outputs.len() < 12 {
            return Err("人脸检测模型输出不完整".to_string());
        }

        let mut raw = Vec::new();
        for (level, stride) in DET_STRIDES.iter().copied().enumerate() {
            let cols = DET_SIZE / stride;
            let rows = DET_SIZE / stride;
            let cls = tensor_slice(&outputs[level])?;
            let obj = tensor_slice(&outputs[level + 3])?;
            let bbox = tensor_slice(&outputs[level + 6])?;
            let kps = tensor_slice(&outputs[level + 9])?;
            for r in 0..rows {
                for c in 0..cols {
                    let idx = r * cols + c;
                    let cls_score = cls.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                    let obj_score = obj.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                    let score = (cls_score * obj_score).sqrt();
                    if score < 0.75 {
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
                        landmarks[k][0] =
                            ((kps[idx * 10 + k * 2] + c as f32) * stride as f32 - pad_x as f32)
                                / scale;
                        landmarks[k][1] =
                            ((kps[idx * 10 + k * 2 + 1] + r as f32) * stride as f32
                                - pad_y as f32)
                                / scale;
                    }
                    raw.push(FaceDetection {
                        bbox: (x1 / fw as f32, y1 / fh as f32, x2 / fw as f32, y2 / fh as f32),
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

    /// 用 5 个关键点做人脸对齐，再提取 128 维归一化特征。
    pub fn embed(
        &self,
        frame: &RgbImage,
        detection: &FaceDetection,
    ) -> Result<(Vec<f32>, RgbImage), String> {
        let aligned = align(frame, &detection.landmarks);
        let mut data = vec![0f32; 3 * ALIGN_SIZE * ALIGN_SIZE];
        for (i, pixel) in aligned.pixels().enumerate() {
            data[i] = pixel[0] as f32;
            data[ALIGN_SIZE * ALIGN_SIZE + i] = pixel[1] as f32;
            data[2 * ALIGN_SIZE * ALIGN_SIZE + i] = pixel[2] as f32;
        }
        let tensor = Tensor::from_shape(&[1, 3, ALIGN_SIZE, ALIGN_SIZE], &data)
            .map_err(|e| e.to_string())?;
        let recognizer = self
            .recognizer
            .as_ref()
            .ok_or("人脸识别模型尚未下载，无法提取特征")?;
        let outputs = recognizer
            .run(tvec!(tensor.into()))
            .map_err(|e| format!("人脸特征推理失败：{e}"))?;
        let values = tensor_slice(outputs.first().ok_or("人脸特征模型无输出")?)?;
        let mut embedding = values;
        if embedding.len() != EMBED_SIZE {
            return Err(format!("人脸特征维度异常：{}", embedding.len()));
        }
        normalize(&mut embedding);
        Ok((embedding, aligned))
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
pub fn average_embeddings(samples: &[Vec<f32>]) -> Result<Vec<f32>, String> {
    let valid: Vec<&Vec<f32>> = samples
        .iter()
        .filter(|e| e.len() == EMBED_SIZE && e.iter().all(|v| v.is_finite()))
        .collect();
    if valid.is_empty() {
        return Err("没有有效的人脸样本".to_string());
    }
    let mut avg = vec![0f32; EMBED_SIZE];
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

fn tensor_slice(t: &TValue) -> Result<Vec<f32>, String> {
    let view = t
        .to_plain_array_view::<f32>()
        .map_err(|e| format!("读取模型输出失败：{e}"))?;
    view.as_slice()
        .map(<[f32]>::to_vec)
        .ok_or_else(|| "模型输出不是连续内存".to_string())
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
pub fn embed_size() -> usize {
    EMBED_SIZE
}

static FACE_ENGINE: OnceLock<Result<(), String>> = OnceLock::new();

/// 做一次最小自检，供“重新检测”按钮快速反馈模型是否可用。
pub fn selftest() -> Result<(), String> {
    FACE_ENGINE
        .get_or_init(|| {
            let engine = FaceEngine::load()?;
            let img = RgbImage::from_pixel(8, 8, Rgb([0, 0, 0]));
            let _ = engine.detect(&img)?;
            Ok(())
        })
        .clone()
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

    #[test]
    fn store_matches_and_saves_roundtrip() {
        let dir = std::env::temp_dir().join(format!("wp_face_store_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("gallery.json");
        let mut store = FaceStore::default();
        let mut emb = vec![0f32; EMBED_SIZE];
        emb[0] = 1.0;
        let img = RgbImage::from_pixel(112, 112, Rgb([120, 100, 90]));
        // 缩略图固定写到真实配置目录，避免测试改变用户配置库；这里只测 JSON。
        store.faces.push(FaceProfile {
            name: "测试用户".into(),
            embeddings: vec![emb.clone()],
            thumbnail: None,
            created_ms: 1,
            updated_ms: 1,
        });
        store.save_to(&path).unwrap();
        let back = FaceStore::load_from(&path);
        let hit = back.match_embedding(&emb, 0.5).expect("same face");
        assert_eq!(hit.name, "测试用户");
        assert!(hit.similarity > 0.99);
        let _ = img;
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn average_normalizes() {
        let mut a = vec![0.0; EMBED_SIZE];
        let mut b = vec![0.0; EMBED_SIZE];
        a[0] = 2.0;
        b[0] = 1.0;
        let avg = average_embeddings(&[a, b]).unwrap();
        assert!((avg[0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn embedded_models_load_and_run() {
        let engine = FaceEngine::load().expect("embedded YuNet + SFace should load");
        let blank = RgbImage::from_pixel(64, 48, Rgb([24, 24, 24]));
        assert!(engine.detect(&blank).unwrap().is_empty());
    }

    #[test]
    #[ignore = "set WP_FACE_TEST_IMAGE to a photo containing one frontal face"]
    fn external_face_image_smoke() {
        let path = std::env::var("WP_FACE_TEST_IMAGE").expect("WP_FACE_TEST_IMAGE");
        let img = image::open(&path)
            .expect("open test image")
            .to_rgb8();
        let engine = FaceEngine::load().expect("models load");
        let faces = engine.detect(&img).expect("detect");
        assert!(!faces.is_empty(), "no face detected in {path}");
        let (embedding, thumb) = engine.embed(&img, &faces[0]).expect("embed");
        assert_eq!(embedding.len(), EMBED_SIZE);
        assert_eq!(thumb.dimensions(), (ALIGN_SIZE as u32, ALIGN_SIZE as u32));
    }
}
