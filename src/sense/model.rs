//! 人脸识别模型的本地缓存、下载与离线导入。
//!
//! 轻量发行版只内嵌 0.2 MB 的 YuNet 检测模型；128 维 SFace（约 37 MB）与
//! 512 维 ArcFace（约 249 MB）在软件启动后后台下载到
//! `%APPDATA%\wallpaper-rs\models`，并做 SHA-256 固定校验。没有网络时可导入
//! 官方离线模型包。两套模型分别缓存、互不覆盖，同时参与识别；一次录入会在
//! 同一帧上生成两套特征，因此不需要换模型后重新录入。

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use crate::mirrors::GITHUB_PROXIES;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 可选的本地人脸特征模型。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FaceModelKind {
    /// OpenCV Zoo SFace：128 维，体积小、速度快，默认选项。
    #[default]
    #[serde(rename = "sface_128")]
    Sface128,
    /// ONNX Model Zoo ArcFace LResNet100E-IR：512 维，精度更高、体积更大。
    #[serde(rename = "arcface_512")]
    ArcFace512,
}

impl FaceModelKind {
    pub const ALL: [Self; 2] = [Self::Sface128, Self::ArcFace512];

    pub fn label(self) -> &'static str {
        match self {
            Self::Sface128 => "SFace 128 维",
            Self::ArcFace512 => "ArcFace 512 维",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Sface128 => "轻量",
            Self::ArcFace512 => "高精度",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Sface128 => "约 37 MB，占用低；日常光照和正脸足够",
            Self::ArcFace512 => "约 249 MB，侧脸 / 远距离 / 暗光更稳；首次识别约多 0.1 秒",
        }
    }

    pub fn file_name(self) -> &'static str {
        match self {
            Self::Sface128 => "face_recognition_sface_2021dec.onnx",
            Self::ArcFace512 => "arcfaceresnet100-8.onnx",
        }
    }

    pub fn size(self) -> u64 {
        match self {
            Self::Sface128 => 38_696_353,
            Self::ArcFace512 => 261_036_388,
        }
    }

    pub fn sha256(self) -> &'static str {
        match self {
            Self::Sface128 => {
                "0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79"
            }
            Self::ArcFace512 => {
                "f3a6bc281e72f88862f5748b53be3d76b3b48f8f1ab1f4a537941bdc4e1b01da"
            }
        }
    }

    pub fn embed_dim(self) -> usize {
        match self {
            Self::Sface128 => 128,
            Self::ArcFace512 => 512,
        }
    }

    pub fn approx_mb(self) -> f64 {
        self.size() as f64 / 1_048_576.0
    }

    pub fn license(self) -> &'static str {
        match self {
            Self::Sface128 => "Apache-2.0 · OpenCV Zoo",
            Self::ArcFace512 => "Apache-2.0 · ONNX Model Zoo",
        }
    }

    /// 默认相似度阈值。SFace 的 0.45 与 ArcFace 的 0.36 来自各自模型的
    /// 分数分布，不能互换；切换模型时 UI 会使用对应阈值。
    pub fn default_threshold(self) -> f32 {
        match self {
            Self::Sface128 => 0.45,
            Self::ArcFace512 => 0.36,
        }
    }

    pub fn threshold_range(self) -> (f32, f32) {
        match self {
            Self::Sface128 => (0.30, 0.80),
            Self::ArcFace512 => (0.20, 0.65),
        }
    }

    fn env_path(self) -> Option<PathBuf> {
        let names: &[&str] = match self {
            Self::Sface128 => &["WP_FACE_MODEL_PATH"],
            Self::ArcFace512 => &["WP_ARCFACE_MODEL_PATH", "WP_FACE_MODEL_PATH_512"],
        };
        names
            .iter()
            .filter_map(|name| std::env::var_os(name))
            .map(PathBuf::from)
            .find(|path| valid_size(self, path))
    }
}

const SFACE_URL: &str = "https://media.githubusercontent.com/media/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const SFACE_RAW_URL: &str = "https://raw.githubusercontent.com/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const SFACE_GITMIRROR_URL: &str = "https://raw.gitmirror.com/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const SFACE_JSDELIVR_URL: &str = "https://cdn.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const SFACE_JSDELIVR_FASTLY_URL: &str = "https://fastly.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const SFACE_JSDELIVR_GCORE_URL: &str = "https://gcore.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const SFACE_JSDELIVR_TESTING_URL: &str = "https://testingcf.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const SFACE_HF_MIRROR_URL: &str = "https://hf-mirror.com/opencv/face_recognition_sface/resolve/3d7082438a6e4551e840c9b2bb60b71e8da4b524/face_recognition_sface_2021dec.onnx";
const SFACE_HF_URL: &str = "https://huggingface.co/opencv/face_recognition_sface/resolve/3d7082438a6e4551e840c9b2bb60b71e8da4b524/face_recognition_sface_2021dec.onnx";
const SFACE_GITHACK_URL: &str = "https://raw.githack.com/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const SFACE_STATICALLY_URL: &str = "https://cdn.statically.io/gh/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";

const ARCFACE_HF_MIRROR_URL: &str = "https://hf-mirror.com/onnxmodelzoo/arcfaceresnet100-8/resolve/36326aa66a9d9bd72def50e9324a1028658b05d8/arcfaceresnet100-8.onnx";
const ARCFACE_HF_URL: &str = "https://huggingface.co/onnxmodelzoo/arcfaceresnet100-8/resolve/36326aa66a9d9bd72def50e9324a1028658b05d8/arcfaceresnet100-8.onnx";
const ARCFACE_GITHUB_MEDIA_URL: &str = "https://media.githubusercontent.com/media/onnx/models/main/validated/vision/body_analysis/arcface/model/arcfaceresnet100-8.onnx";
const ARCFACE_GITHUB_RAW_URL: &str = "https://raw.githubusercontent.com/onnx/models/main/validated/vision/body_analysis/arcface/model/arcfaceresnet100-8.onnx";
const ARCFACE_GITHUB_URL: &str = "https://github.com/onnx/models/raw/main/validated/vision/body_analysis/arcface/model/arcfaceresnet100-8.onnx";

const PROBE_BYTES: u64 = 1024 * 1024;

/// 下载线程回传的消息。
#[derive(Clone, Debug)]
pub enum DownloadMsg {
    Progress { done: u64, total: u64 },
    Done(PathBuf),
    Failed(String),
}

pub fn dir() -> PathBuf {
    crate::config::config_dir().join("models")
}

pub fn path(kind: FaceModelKind) -> PathBuf {
    dir().join(kind.file_name())
}

#[cfg(debug_assertions)]
fn dev_path(kind: FaceModelKind) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("models")
        .join(kind.file_name())
}

/// 实际可用模型：环境变量覆盖 > 本地缓存 > 源码仓库内置副本（仅开发时）。
pub fn resolve(kind: FaceModelKind) -> Option<PathBuf> {
    if let Some(path) = kind.env_path() {
        return Some(path);
    }
    let cache = path(kind);
    if valid_size(kind, &cache) {
        return Some(cache);
    }
    #[cfg(debug_assertions)]
    {
        let dev = dev_path(kind);
        if valid_size(kind, &dev) {
            return Some(dev);
        }
    }
    None
}

pub fn ready(kind: FaceModelKind) -> bool {
    resolve(kind).is_some()
}

pub fn ready_all() -> bool {
    FaceModelKind::ALL.into_iter().all(ready)
}

pub fn missing() -> Vec<FaceModelKind> {
    FaceModelKind::ALL
        .into_iter()
        .filter(|kind| !ready(*kind))
        .collect()
}

fn valid_size(kind: FaceModelKind, p: &Path) -> bool {
    std::fs::metadata(p)
        .map(|m| m.is_file() && m.len() == kind.size())
        .unwrap_or(false)
}

pub fn sha256_file(p: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(p).map_err(|e| format!("打开模型失败：{e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("读取模型失败：{e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// 校验并安装离线模型文件，返回缓存路径。
pub fn install_from(kind: FaceModelKind, src: &Path) -> Result<PathBuf, String> {
    if !src.is_file() {
        return Err("选择的模型文件不存在".to_string());
    }
    let hash = sha256_file(src)?;
    if !hash.eq_ignore_ascii_case(kind.sha256()) {
        return Err(format!(
            "{} 校验失败：SHA-256 不匹配（得到 {hash}）。请使用对应型号的官方离线模型包",
            kind.label()
        ));
    }
    std::fs::create_dir_all(dir()).map_err(|e| format!("创建模型目录失败：{e}"))?;
    let dst = path(kind);
    if same_file(src, &dst) {
        return Ok(dst);
    }
    let part = dst.with_extension("onnx.part");
    std::fs::copy(src, &part).map_err(|e| format!("复制模型失败：{e}"))?;
    if dst.exists() {
        std::fs::remove_file(&dst).map_err(|e| format!("替换旧模型失败：{e}"))?;
    }
    std::fs::rename(&part, &dst).map_err(|e| format!("安装模型失败：{e}"))?;
    Ok(dst)
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// 后台下载指定模型；UI 通过 channel 读取进度。
///
/// `cancel` 用于总开关关闭时立即终止下载线程，避免关闭智能感知后仍在
/// 后台占用网络与磁盘。
pub fn start_download(kind: FaceModelKind, cancel: Arc<AtomicBool>) -> Receiver<DownloadMsg> {
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name(format!("wallpaper-sense-model-{}", kind.file_name()))
        .spawn(move || {
            if cancel.load(Ordering::SeqCst) {
                return;
            }
            if let Some(existing) = resolve(kind) {
                let _ = tx.send(DownloadMsg::Done(existing));
                return;
            }
            let result = download(kind, &cancel, |done, total| {
                if !cancel.load(Ordering::SeqCst) {
                    let _ = tx.send(DownloadMsg::Progress { done, total });
                }
            });
            if cancel.load(Ordering::SeqCst) {
                return;
            }
            match result {
                Ok(p) => {
                    let _ = tx.send(DownloadMsg::Done(p));
                }
                Err(e) => {
                    let _ = tx.send(DownloadMsg::Failed(e));
                }
            }
        })
        .ok();
    rx
}

fn builtin_urls(kind: FaceModelKind) -> Vec<String> {
    let mut urls = match kind {
        FaceModelKind::Sface128 => vec![
            SFACE_HF_MIRROR_URL.to_string(),
            SFACE_HF_URL.to_string(),
            SFACE_GITMIRROR_URL.to_string(),
            SFACE_JSDELIVR_URL.to_string(),
            SFACE_JSDELIVR_FASTLY_URL.to_string(),
            SFACE_JSDELIVR_GCORE_URL.to_string(),
            SFACE_JSDELIVR_TESTING_URL.to_string(),
            SFACE_GITHACK_URL.to_string(),
            SFACE_STATICALLY_URL.to_string(),
            SFACE_URL.to_string(),
            SFACE_RAW_URL.to_string(),
        ],
        FaceModelKind::ArcFace512 => vec![
            ARCFACE_HF_MIRROR_URL.to_string(),
            ARCFACE_HF_URL.to_string(),
            ARCFACE_GITHUB_MEDIA_URL.to_string(),
            ARCFACE_GITHUB_RAW_URL.to_string(),
            ARCFACE_GITHUB_URL.to_string(),
        ],
    };
    let sources: &[&str] = match kind {
        FaceModelKind::Sface128 => &[SFACE_RAW_URL, SFACE_URL],
        FaceModelKind::ArcFace512 => &[ARCFACE_GITHUB_MEDIA_URL, ARCFACE_GITHUB_RAW_URL],
    };
    for prefix in GITHUB_PROXIES {
        for source in sources {
            push_unique(&mut urls, format!("{prefix}{source}"));
        }
    }
    urls
}

fn push_unique(urls: &mut Vec<String>, url: String) {
    if !urls.iter().any(|existing| existing == &url) {
        urls.push(url);
    }
}

/// 候选下载地址：环境变量自定义地址优先，其次是国内镜像与官方直连。
pub fn candidate_urls(kind: FaceModelKind) -> Vec<String> {
    let mut urls = Vec::new();
    let custom: &[&str] = match kind {
        FaceModelKind::Sface128 => &["WP_FACE_MODEL_URLS", "WP_FACE_MODEL_URL"],
        FaceModelKind::ArcFace512 => &[
            "WP_ARCFACE_MODEL_URLS",
            "WP_ARCFACE_MODEL_URL",
            "WP_FACE_MODEL_URLS",
            "WP_FACE_MODEL_URL",
        ],
    };
    for name in custom {
        if let Ok(list) = std::env::var(name) {
            for url in list.split([',', ';', '\n', '\r', ' ', '\t']) {
                let url = url.trim();
                if !url.is_empty() {
                    push_unique(&mut urls, url.to_string());
                }
            }
        }
    }
    for url in builtin_urls(kind) {
        push_unique(&mut urls, url);
    }
    urls
}

/// 探测单个渠道：读取 1 MB 的 Range，返回实际耗时。镜像返回错误页、大小不符
/// 或迟迟无响应时会返回 `None`。
fn probe_speed(kind: FaceModelKind, url: &str) -> Option<Duration> {
    let agent = ureq::AgentBuilder::new()
        .user_agent(concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Duration::from_secs(6))
        .timeout_read(Duration::from_secs(8))
        .timeout(Duration::from_secs(14))
        .build();
    let started = Instant::now();
    let resp = agent
        .get(url)
        .set("Range", &format!("bytes=0-{}", PROBE_BYTES - 1))
        .set("Accept", "application/octet-stream")
        .call()
        .ok()?;
    if !matches!(resp.status(), 200 | 206) {
        return None;
    }
    if resp
        .header("Content-Type")
        .is_some_and(|v| v.to_ascii_lowercase().contains("text/html"))
    {
        return None;
    }
    if let Some(range) = resp.header("Content-Range") {
        let total = range.rsplit('/').next()?.trim().parse::<u64>().ok()?;
        if total != kind.size() {
            return None;
        }
    } else if resp.status() == 200 {
        if let Some(total) = resp
            .header("Content-Length")
            .and_then(|v| v.parse::<u64>().ok())
        {
            if total != kind.size() {
                return None;
            }
        }
    }
    let mut sample = Vec::with_capacity(PROBE_BYTES as usize);
    resp.into_reader()
        .take(PROBE_BYTES)
        .read_to_end(&mut sample)
        .ok()?;
    if sample.len() < 4096 || sample.first().is_some_and(|b| matches!(b, b'<' | b'{')) {
        return None;
    }
    Some(started.elapsed())
}

/// 并发测速所有候选渠道，按“最快 → 最慢”排序；不可用渠道仍保留在末尾作为兜底。
fn order_by_speed(kind: FaceModelKind, urls: Vec<String>) -> Vec<String> {
    if urls.len() <= 1 {
        return urls;
    }
    let (tx, rx) = mpsc::channel();
    for (index, url) in urls.iter().enumerate() {
        let url = url.clone();
        let tx = tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send((index, probe_speed(kind, &url)));
        });
    }
    drop(tx);
    let mut available = Vec::new();
    let mut unavailable = Vec::new();
    for (index, duration) in rx {
        match duration {
            Some(duration) => available.push((index, duration)),
            None => unavailable.push(index),
        }
    }
    available.sort_by_key(|(_, duration)| *duration);
    let mut ordered: Vec<String> = available
        .into_iter()
        .map(|(index, _)| urls[index].clone())
        .collect();
    unavailable.sort_unstable();
    ordered.extend(unavailable.into_iter().map(|index| urls[index].clone()));
    ordered
}

fn download(
    kind: FaceModelKind,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
    if cancel.load(Ordering::SeqCst) {
        return Err("已取消".to_string());
    }
    std::fs::create_dir_all(dir()).map_err(|e| format!("创建模型目录失败：{e}"))?;
    let candidates = candidate_urls(kind);
    if candidates.is_empty() {
        return Err("没有可用的人脸模型下载地址；请使用离线模型包".to_string());
    }
    let ordered = order_by_speed(kind, candidates);
    let mut errors = Vec::new();
    for (index, url) in ordered.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            return Err("已取消".to_string());
        }
        progress(0, kind.size());
        match download_one(kind, url, cancel, &mut progress) {
            Ok(path) => return Ok(path),
            Err(error) => errors.push(format!("渠道 {}：{error}", index + 1)),
        }
    }
    Err(format!(
        "已尝试 {} 个下载渠道均失败。最近错误：{}。可改用离线模型包",
        ordered.len(),
        errors
            .last()
            .cloned()
            .unwrap_or_else(|| "未知错误".to_string())
    ))
}

fn download_one(
    kind: FaceModelKind,
    url: &str,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
    if cancel.load(Ordering::SeqCst) {
        return Err("已取消".to_string());
    }
    // ArcFace 约 249 MB，慢速网络下 3 分钟总超时会反复误杀；给足 30 分钟，
    // 同时保留下面的 80 KB/s 低速度切换，避免真的卡在坏渠道上。
    let total_timeout = match kind {
        FaceModelKind::Sface128 => Duration::from_secs(180),
        FaceModelKind::ArcFace512 => Duration::from_secs(1800),
    };
    let agent = ureq::AgentBuilder::new()
        .user_agent(concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(30))
        .timeout(total_timeout)
        .build();
    let resp = agent
        .get(url)
        .set("Accept", "application/octet-stream")
        .call()
        .map_err(|e| format!("下载失败：{e}"))?;
    let total = resp
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(kind.size());
    if total != kind.size() {
        return Err(format!(
            "文件大小异常（{total} 字节，预期 {}）",
            kind.size()
        ));
    }
    let dst = path(kind);
    let part = dst.with_extension("onnx.part");
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(&part).map_err(|e| format!("创建临时模型失败：{e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut done = 0u64;
    let started = Instant::now();
    loop {
        if cancel.load(Ordering::SeqCst) {
            drop(file);
            let _ = std::fs::remove_file(&part);
            return Err("已取消".to_string());
        }
        let read = reader
            .read(&mut buf)
            .map_err(|e| format!("下载中断：{e}"))?;
        if read == 0 {
            break;
        }
        file.write_all(&buf[..read])
            .map_err(|e| format!("写入模型失败：{e}"))?;
        hasher.update(&buf[..read]);
        done += read as u64;
        progress(done, total);
        let elapsed = started.elapsed();
        if elapsed >= Duration::from_secs(10)
            && done as f64 / elapsed.as_secs_f64() < 80.0 * 1024.0
        {
            let _ = std::fs::remove_file(&part);
            return Err("持续速度低于 80 KB/s，已切换下一渠道".to_string());
        }
    }
    file.flush().map_err(|e| format!("写入模型失败：{e}"))?;
    drop(file);
    if done != kind.size() {
        let _ = std::fs::remove_file(&part);
        return Err(format!("下载不完整（{done}/{} 字节）", kind.size()));
    }
    let got = format!("{:x}", hasher.finalize());
    if !got.eq_ignore_ascii_case(kind.sha256()) {
        let _ = std::fs::remove_file(&part);
        return Err("SHA-256 与官方模型不一致，已丢弃".to_string());
    }
    if dst.exists() {
        std::fs::remove_file(&dst).map_err(|e| format!("替换旧模型失败：{e}"))?;
    }
    std::fs::rename(&part, &dst).map_err(|e| format!("安装模型失败：{e}"))?;
    Ok(dst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_hash_matches_bundled_official_model() {
        let p = dev_path(FaceModelKind::Sface128);
        if !p.is_file() {
            eprintln!("skip: {} not present", p.display());
            return;
        }
        let hash = sha256_file(&p).expect("hash");
        assert_eq!(hash, FaceModelKind::Sface128.sha256());
        assert_eq!(
            std::fs::metadata(&p).unwrap().len(),
            FaceModelKind::Sface128.size()
        );
    }

    #[test]
    fn install_rejects_wrong_hash_before_writing_cache() {
        let dir = std::env::temp_dir().join(format!(
            "wp_face_model_bad_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("bad.onnx");
        std::fs::write(&p, b"not a model").unwrap();
        let err = install_from(FaceModelKind::Sface128, &p).unwrap_err();
        assert!(err.contains("SHA-256"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn candidate_pool_contains_many_domestic_mirrors() {
        let urls = builtin_urls(FaceModelKind::Sface128);
        assert!(urls.len() >= 30, "only {} candidates", urls.len());
        assert!(urls.iter().any(|url| url.contains("hf-mirror.com")));
        assert!(urls.iter().any(|url| url.contains("raw.gitmirror.com")));
        assert!(urls.iter().any(|url| url.contains("ghfast.top")));
        assert!(urls.iter().any(|url| url.contains("gh-proxy.com")));
        assert!(urls.iter().any(|url| url.contains("github.moeyy.xyz")));
    }

    #[test]
    fn arcface_descriptor_is_512d_and_uses_domestic_mirror() {
        let kind = FaceModelKind::ArcFace512;
        assert_eq!(kind.embed_dim(), 512);
        assert_eq!(kind.size(), 261_036_388);
        assert_eq!(kind.sha256().len(), 64);
        assert!((kind.default_threshold() - 0.36).abs() < 1e-6);
        let urls = builtin_urls(kind);
        assert!(urls.iter().any(|url| url.contains("hf-mirror.com")));
        assert!(urls.iter().any(|url| url.contains("huggingface.co")));
        assert!(urls.iter().any(|url| url.contains("arcfaceresnet100-8.onnx")));
    }

    #[test]
    fn model_files_do_not_collide() {
        assert_ne!(
            path(FaceModelKind::Sface128),
            path(FaceModelKind::ArcFace512)
        );
        assert_ne!(
            FaceModelKind::Sface128.embed_dim(),
            FaceModelKind::ArcFace512.embed_dim()
        );
    }

    #[test]
    #[ignore = "probes all SFace model mirrors over the network"]
    fn probe_model_mirrors_and_print_fastest() {
        let kind = FaceModelKind::Sface128;
        let ordered = order_by_speed(kind, builtin_urls(kind));
        for (index, url) in ordered.iter().take(5).enumerate() {
            eprintln!("#{index} {:?}: {}", probe_speed(kind, url), url);
        }
    }

    #[test]
    #[ignore = "downloads ~37 MB from the upstream OpenCV Zoo"]
    fn download_official_model_and_verify_pin() {
        let kind = FaceModelKind::Sface128;
        let p = download(kind, &AtomicBool::new(false), |_, _| {}).expect("download");
        assert!(valid_size(kind, &p));
        assert_eq!(sha256_file(&p).unwrap(), kind.sha256());
    }
}
