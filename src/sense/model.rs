//! 人脸识别模型（SFace）的本地缓存、下载与离线导入。
//!
//! 轻量发行版只内嵌 0.2 MB 的 YuNet 检测模型；37 MB 的 SFace 特征模型
//! 在首次使用人脸功能时下载到 `%APPDATA%\wallpaper-rs\models`，并做
//! SHA-256 固定校验。没有网络时可导入官方离线模型包。

use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

pub const FILE_NAME: &str = "face_recognition_sface_2021dec.onnx";
pub const SIZE: u64 = 38_696_353;
pub const SHA256: &str = "0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79";
pub const URL: &str = "https://media.githubusercontent.com/media/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const RAW_URL: &str = "https://raw.githubusercontent.com/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const GITMIRROR_URL: &str = "https://raw.gitmirror.com/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const JSDELIVR_URL: &str = "https://cdn.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const JSDELIVR_FASTLY_URL: &str = "https://fastly.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const JSDELIVR_GCORE_URL: &str = "https://gcore.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const JSDELIVR_TESTING_URL: &str = "https://testingcf.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const HF_MIRROR_URL: &str = "https://hf-mirror.com/opencv/face_recognition_sface/resolve/3d7082438a6e4551e840c9b2bb60b71e8da4b524/face_recognition_sface_2021dec.onnx";
const HF_URL: &str = "https://huggingface.co/opencv/face_recognition_sface/resolve/3d7082438a6e4551e840c9b2bb60b71e8da4b524/face_recognition_sface_2021dec.onnx";
const GITHACK_URL: &str = "https://raw.githack.com/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";
const STATICALLY_URL: &str = "https://cdn.statically.io/gh/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx";

/// 国内常用的 GitHub 加速前缀。这里只提供候选；下载前会并发探测实际速度。
const GH_PROXIES: &[&str] = &[
    "https://ghfast.top/",
    "https://gh-proxy.com/",
    "https://hk.gh-proxy.com/",
    "https://ghproxy.net/",
    "https://mirror.ghproxy.com/",
    "https://gh.llkk.cc/",
    "https://github.moeyy.xyz/",
    "https://gitdl.cn/",
    "https://ghproxy.cc/",
    "https://gh-proxy.net/",
    "https://ghproxy.cn/",
    "https://gh.xxooo.cf/",
    "https://ghp.ci/",
    "https://ghproxy.1888866.xyz/",
];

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

pub fn path() -> PathBuf {
    dir().join(FILE_NAME)
}

#[cfg(debug_assertions)]
fn dev_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("models")
        .join(FILE_NAME)
}

/// 实际可用模型：环境变量覆盖 > 本地缓存 > 源码仓库内置副本（仅开发时）。
pub fn resolve() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("WP_FACE_MODEL_PATH") {
        let p = PathBuf::from(p);
        if valid_size(&p) {
            return Some(p);
        }
    }
    let cache = path();
    if valid_size(&cache) {
        return Some(cache);
    }
    #[cfg(debug_assertions)]
    {
        let dev = dev_path();
        if valid_size(&dev) {
            return Some(dev);
        }
    }
    None
}

pub fn ready() -> bool {
    resolve().is_some()
}

fn valid_size(p: &Path) -> bool {
    std::fs::metadata(p)
        .map(|m| m.is_file() && m.len() == SIZE)
        .unwrap_or(false)
}

pub fn sha256_file(p: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(p).map_err(|e| format!("打开模型失败：{e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| format!("读取模型失败：{e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// 校验并安装离线模型文件，返回缓存路径。
pub fn install_from(src: &Path) -> Result<PathBuf, String> {
    if !src.is_file() {
        return Err("选择的模型文件不存在".to_string());
    }
    let hash = sha256_file(src)?;
    if !hash.eq_ignore_ascii_case(SHA256) {
        return Err(format!(
            "模型校验失败：SHA-256 不匹配（得到 {hash}）。请使用官方离线模型包"
        ));
    }
    std::fs::create_dir_all(dir()).map_err(|e| format!("创建模型目录失败：{e}"))?;
    let dst = path();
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

/// 后台下载 SFace；UI 通过 channel 读取进度。
pub fn start_download() -> Receiver<DownloadMsg> {
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("wallpaper-sense-model".to_string())
        .spawn(move || {
            if let Some(existing) = resolve() {
                let _ = tx.send(DownloadMsg::Done(existing));
                return;
            }
            let result = download(|done, total| {
                let _ = tx.send(DownloadMsg::Progress { done, total });
            });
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

fn builtin_urls() -> Vec<String> {
    let mut urls = vec![
        HF_MIRROR_URL.to_string(),
        HF_URL.to_string(),
        GITMIRROR_URL.to_string(),
        JSDELIVR_URL.to_string(),
        JSDELIVR_FASTLY_URL.to_string(),
        JSDELIVR_GCORE_URL.to_string(),
        JSDELIVR_TESTING_URL.to_string(),
        GITHACK_URL.to_string(),
        STATICALLY_URL.to_string(),
        URL.to_string(),
        RAW_URL.to_string(),
    ];
    for prefix in GH_PROXIES {
        for source in [RAW_URL, URL] {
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
pub fn candidate_urls() -> Vec<String> {
    let mut urls = Vec::new();
    if let Ok(list) = std::env::var("WP_FACE_MODEL_URLS") {
        for url in list.split([',', ';', '\n', '\r', ' ', '\t']) {
            let url = url.trim();
            if !url.is_empty() {
                push_unique(&mut urls, url.to_string());
            }
        }
    }
    if let Ok(url) = std::env::var("WP_FACE_MODEL_URL") {
        let url = url.trim();
        if !url.is_empty() {
            push_unique(&mut urls, url.to_string());
        }
    }
    for url in builtin_urls() {
        push_unique(&mut urls, url);
    }
    urls
}

/// 探测单个渠道：读取 64 KB 的 Range，返回实际耗时。镜像返回错误页、大小不符
/// 或迟迟无响应时会返回 `None`。
fn probe_speed(url: &str) -> Option<Duration> {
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
        if total != SIZE {
            return None;
        }
    } else if resp.status() == 200 {
        if let Some(total) = resp
            .header("Content-Length")
            .and_then(|v| v.parse::<u64>().ok())
        {
            if total != SIZE {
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
fn order_by_speed(urls: Vec<String>) -> Vec<String> {
    if urls.len() <= 1 {
        return urls;
    }
    let (tx, rx) = mpsc::channel();
    for (index, url) in urls.iter().enumerate() {
        let url = url.clone();
        let tx = tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send((index, probe_speed(&url)));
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

fn download(mut progress: impl FnMut(u64, u64)) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir()).map_err(|e| format!("创建模型目录失败：{e}"))?;
    let candidates = candidate_urls();
    if candidates.is_empty() {
        return Err("没有可用的人脸模型下载地址；请使用离线模型包".to_string());
    }
    let ordered = order_by_speed(candidates);
    let mut errors = Vec::new();
    for (index, url) in ordered.iter().enumerate() {
        progress(0, SIZE);
        match download_one(url, &mut progress) {
            Ok(path) => return Ok(path),
            Err(error) => errors.push(format!("渠道 {}：{error}", index + 1)),
        }
    }
    Err(format!(
        "已尝试 {} 个下载渠道均失败。最近错误：{}。可改用离线模型包",
        ordered.len(),
        errors.last().cloned().unwrap_or_else(|| "未知错误".to_string())
    ))
}

fn download_one(url: &str, progress: &mut impl FnMut(u64, u64)) -> Result<PathBuf, String> {
    let agent = ureq::AgentBuilder::new()
        .user_agent(concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(30))
        .timeout(Duration::from_secs(180))
        .build();
    let resp = agent
        .get(url)
        .set("Accept", "application/octet-stream")
        .call()
        .map_err(|e| format!("下载失败：{e}"))?;
    let total = resp
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(SIZE);
    if total != SIZE {
        return Err(format!("文件大小异常（{total} 字节，预期 {SIZE}）"));
    }
    let dst = path();
    let part = dst.with_extension("onnx.part");
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(&part).map_err(|e| format!("创建临时模型失败：{e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut done = 0u64;
    let started = Instant::now();
    loop {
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
    if done != SIZE {
        let _ = std::fs::remove_file(&part);
        return Err(format!("下载不完整（{done}/{SIZE} 字节）"));
    }
    let got = format!("{:x}", hasher.finalize());
    if !got.eq_ignore_ascii_case(SHA256) {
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
        let p = dev_path();
        if !p.is_file() {
            eprintln!("skip: {} not present", p.display());
            return;
        }
        let hash = sha256_file(&p).expect("hash");
        assert_eq!(hash, SHA256);
        assert_eq!(std::fs::metadata(&p).unwrap().len(), SIZE);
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
        let err = install_from(&p).unwrap_err();
        assert!(err.contains("SHA-256"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn candidate_pool_contains_many_domestic_mirrors() {
        let urls = builtin_urls();
        assert!(urls.len() >= 30, "only {} candidates", urls.len());
        assert!(urls.iter().any(|url| url.contains("hf-mirror.com")));
        assert!(urls.iter().any(|url| url.contains("raw.gitmirror.com")));
        assert!(urls.iter().any(|url| url.contains("ghfast.top")));
        assert!(urls.iter().any(|url| url.contains("gh-proxy.com")));
        assert!(urls.iter().any(|url| url.contains("github.moeyy.xyz")));
    }

    #[test]
    #[ignore = "probes all model mirrors over the network"]
    fn probe_model_mirrors_and_print_fastest() {
        let ordered = order_by_speed(builtin_urls());
        for (index, url) in ordered.iter().take(5).enumerate() {
            eprintln!("#{index} {:?}: {}", probe_speed(url), url);
        }
    }

    #[test]
    #[ignore = "downloads ~37 MB from the upstream OpenCV Zoo"]
    fn download_official_model_and_verify_pin() {
        let p = download(|_, _| {}).expect("download");
        assert!(valid_size(&p));
        assert_eq!(sha256_file(&p).unwrap(), SHA256);
    }
}
