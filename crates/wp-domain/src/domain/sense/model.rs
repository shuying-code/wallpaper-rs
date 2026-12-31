//! 人脸识别模型的本地缓存、下载与离线导入。
//!
//! 轻量发行版只内嵌 0.2 MB 的 YuNet 检测模型；128 维 SFace（约 37 MB）与
//! 512 维 ArcFace（约 249 MB）在软件启动后后台下载到
//! `%APPDATA%\wallpaper-rs\models`，并做 SHA-256 固定校验。没有网络时可导入
//! 官方离线模型包。两套模型分别缓存、互不覆盖，同时参与识别；一次录入会在
//! 同一帧上生成两套特征，因此不需要换模型后重新录入。

use crate::config::mirrors::GITHUB_PROXIES; // 引入模块 crate::config::mirrors::GITHUB_PROXIES
use serde::{Deserialize, Serialize}; // 引入模块 serde::
use sha2::{Digest, Sha256}; // 引入模块 sha2::
use std::io::{Read, Write}; // 引入模块 std::io::
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::atomic::{AtomicBool, Ordering}; // 引入模块 std::sync::atomic::
use std::sync::mpsc::{self, Receiver}; // 引入模块 std::sync::mpsc::
use std::sync::Arc; // 引入模块 std::sync::Arc
use std::time::{Duration, Instant}; // 引入模块 std::time::

/// 可选的本地人脸特征模型。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)] // 派生常用特征实现
pub enum FaceModelKind { // 定义枚举 FaceModelKind
    /// OpenCV Zoo SFace：128 维，体积小、速度快，默认选项。
    #[default] // 标记默认枚举分支
    #[serde(rename = "sface_128")] // 序列化/反序列化属性
    Sface128, // 构造或分支 Sface128
    /// ONNX Model Zoo ArcFace LResNet100E-IR：512 维，精度更高、体积更大。
    #[serde(rename = "arcface_512")] // 序列化/反序列化属性
    ArcFace512, // 构造或分支 ArcFace512
} // 结束代码块

impl FaceModelKind { // 实现方法或特征
    pub const ALL: [Self; 2] = [Self::Sface128, Self::ArcFace512]; // 定义常量 ALL

    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            Self::Sface128 => "SFace 128 维", // 匹配分支处理
            Self::ArcFace512 => "ArcFace 512 维", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn short_label(self) -> &'static str { // 定义公开函数 short_label
        match self { // 模式匹配分支
            Self::Sface128 => "轻量", // 匹配分支处理
            Self::ArcFace512 => "高精度", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn description(self) -> &'static str { // 定义公开函数 description
        match self { // 模式匹配分支
            Self::Sface128 => "约 37 MB，占用低；日常光照和正脸足够", // 匹配分支处理
            Self::ArcFace512 => "约 249 MB，侧脸 / 远距离 / 暗光更稳；首次识别约多 0.1 秒", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn file_name(self) -> &'static str { // 定义公开函数 file_name
        match self { // 模式匹配分支
            Self::Sface128 => "face_recognition_sface_2021dec.onnx", // 匹配分支处理
            Self::ArcFace512 => "arcfaceresnet100-8.onnx", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn size(self) -> u64 { // 定义公开函数 size
        match self { // 模式匹配分支
            Self::Sface128 => 38_696_353, // 匹配分支处理
            Self::ArcFace512 => 261_036_388, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn sha256(self) -> &'static str { // 定义公开函数 sha256
        match self { // 模式匹配分支
            Self::Sface128 => "0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79", // 匹配分支处理
            Self::ArcFace512 => "f3a6bc281e72f88862f5748b53be3d76b3b48f8f1ab1f4a537941bdc4e1b01da", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn embed_dim(self) -> usize { // 定义公开函数 embed_dim
        match self { // 模式匹配分支
            Self::Sface128 => 128, // 匹配分支处理
            Self::ArcFace512 => 512, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn approx_mb(self) -> f64 { // 定义公开函数 approx_mb
        self.size() as f64 / 1_048_576.0 // 调用 size
    } // 结束代码块

    pub fn license(self) -> &'static str { // 定义公开函数 license
        match self { // 模式匹配分支
            Self::Sface128 => "Apache-2.0 · OpenCV Zoo", // 匹配分支处理
            Self::ArcFace512 => "Apache-2.0 · ONNX Model Zoo", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 默认相似度阈值。SFace 的 0.45 与 ArcFace 的 0.36 来自各自模型的
    /// 分数分布，不能互换；切换模型时 UI 会使用对应阈值。
    pub fn default_threshold(self) -> f32 { // 定义公开函数 default_threshold
        match self { // 模式匹配分支
            Self::Sface128 => 0.45, // 匹配分支处理
            Self::ArcFace512 => 0.36, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn threshold_range(self) -> (f32, f32) { // 定义公开函数 threshold_range
        match self { // 模式匹配分支
            Self::Sface128 => (0.30, 0.80), // 匹配分支处理
            Self::ArcFace512 => (0.20, 0.65), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    fn env_path(self) -> Option<PathBuf> { // 定义函数 env_path
        let names: &[&str] = match self { // 绑定变量 names
            Self::Sface128 => &["WP_FACE_MODEL_PATH"], // 匹配分支处理
            Self::ArcFace512 => &["WP_ARCFACE_MODEL_PATH", "WP_FACE_MODEL_PATH_512"], // 匹配分支处理
        }; // 结束代码块
        names // 执行语句
            .iter() // 调用方法 iter
            .filter_map(|name| std::env::var_os(name)) // 调用方法 filter_map
            .map(PathBuf::from) // 映射转换值
            .find(|path| valid_size(self, path)) // 调用方法 find
    } // 结束代码块
} // 结束代码块

const SFACE_URL: &str = "https://media.githubusercontent.com/media/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_URL
const SFACE_RAW_URL: &str = "https://raw.githubusercontent.com/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_RAW_URL
const SFACE_GITMIRROR_URL: &str = "https://raw.gitmirror.com/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_GITMIRROR_URL
const SFACE_JSDELIVR_URL: &str = "https://cdn.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_JSDELIVR_URL
const SFACE_JSDELIVR_FASTLY_URL: &str = "https://fastly.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_JSDELIVR_FASTLY_URL
const SFACE_JSDELIVR_GCORE_URL: &str = "https://gcore.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_JSDELIVR_GCORE_URL
const SFACE_JSDELIVR_TESTING_URL: &str = "https://testingcf.jsdelivr.net/gh/opencv/opencv_zoo@main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_JSDELIVR_TESTING_URL
const SFACE_HF_MIRROR_URL: &str = "https://hf-mirror.com/opencv/face_recognition_sface/resolve/3d7082438a6e4551e840c9b2bb60b71e8da4b524/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_HF_MIRROR_URL
const SFACE_HF_URL: &str = "https://huggingface.co/opencv/face_recognition_sface/resolve/3d7082438a6e4551e840c9b2bb60b71e8da4b524/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_HF_URL
const SFACE_GITHACK_URL: &str = "https://raw.githack.com/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_GITHACK_URL
const SFACE_STATICALLY_URL: &str = "https://cdn.statically.io/gh/opencv/opencv_zoo/main/models/face_recognition_sface/face_recognition_sface_2021dec.onnx"; // 定义常量 SFACE_STATICALLY_URL

const ARCFACE_HF_MIRROR_URL: &str = "https://hf-mirror.com/onnxmodelzoo/arcfaceresnet100-8/resolve/36326aa66a9d9bd72def50e9324a1028658b05d8/arcfaceresnet100-8.onnx"; // 定义常量 ARCFACE_HF_MIRROR_URL
const ARCFACE_HF_URL: &str = "https://huggingface.co/onnxmodelzoo/arcfaceresnet100-8/resolve/36326aa66a9d9bd72def50e9324a1028658b05d8/arcfaceresnet100-8.onnx"; // 定义常量 ARCFACE_HF_URL
const ARCFACE_GITHUB_MEDIA_URL: &str = "https://media.githubusercontent.com/media/onnx/models/main/validated/vision/body_analysis/arcface/model/arcfaceresnet100-8.onnx"; // 定义常量 ARCFACE_GITHUB_MEDIA_URL
const ARCFACE_GITHUB_RAW_URL: &str = "https://raw.githubusercontent.com/onnx/models/main/validated/vision/body_analysis/arcface/model/arcfaceresnet100-8.onnx"; // 定义常量 ARCFACE_GITHUB_RAW_URL
const ARCFACE_GITHUB_URL: &str = "https://github.com/onnx/models/raw/main/validated/vision/body_analysis/arcface/model/arcfaceresnet100-8.onnx"; // 定义常量 ARCFACE_GITHUB_URL

const PROBE_BYTES: u64 = 1024 * 1024; // 定义常量 PROBE_BYTES

/// 下载线程回传的消息。
#[derive(Clone, Debug)] // 派生常用特征实现
pub enum DownloadMsg { // 定义枚举 DownloadMsg
    Progress { done: u64, total: u64 }, // 构造或分支 Progress
    Done(PathBuf), // 调用 Done
    Failed(String), // 调用 Failed
} // 结束代码块

pub fn dir() -> PathBuf { // 定义公开函数 dir
    crate::config::config_dir().join("models") // 字段/参数 crate
} // 结束代码块

pub fn path(kind: FaceModelKind) -> PathBuf { // 定义公开函数 path
    dir().join(kind.file_name()) // 调用 dir
} // 结束代码块

#[cfg(debug_assertions)] // 条件编译属性
fn dev_path(kind: FaceModelKind) -> PathBuf { // 定义函数 dev_path
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") // 执行语句
        .join("assets") // 调用方法 join
        .join("models") // 调用方法 join
        .join(kind.file_name()) // 调用方法 join
} // 结束代码块

/// 实际可用模型：环境变量覆盖 > 本地缓存 > 源码仓库内置副本（仅开发时）。
pub fn resolve(kind: FaceModelKind) -> Option<PathBuf> { // 定义公开函数 resolve
    if let Some(path) = kind.env_path() { // 模式匹配条件分支
        return Some(path); // 返回结果
    } // 结束代码块
    let cache = path(kind); // 绑定变量 cache
    if valid_size(kind, &cache) { // 条件判断
        return Some(cache); // 返回结果
    } // 结束代码块
    #[cfg(debug_assertions)] // 条件编译属性
    { // 开始代码块
        let dev = dev_path(kind); // 绑定变量 dev
        if valid_size(kind, &dev) { // 条件判断
            return Some(dev); // 返回结果
        } // 结束代码块
    } // 结束代码块
    None // 空选项值
} // 结束代码块

pub fn ready(kind: FaceModelKind) -> bool { // 定义公开函数 ready
    resolve(kind).is_some() // 调用 resolve
} // 结束代码块

pub fn ready_all() -> bool { // 定义公开函数 ready_all
    FaceModelKind::ALL.into_iter().all(ready) // 执行语句
} // 结束代码块

pub fn missing() -> Vec<FaceModelKind> { // 定义公开函数 missing
    FaceModelKind::ALL // 执行语句
        .into_iter() // 调用方法 into_iter
        .filter(|kind| !ready(*kind)) // 按条件过滤
        .collect() // 收集为集合
} // 结束代码块

fn valid_size(kind: FaceModelKind, p: &Path) -> bool { // 定义函数 valid_size
    std::fs::metadata(p) // 字段/参数 std
        .map(|m| m.is_file() && m.len() == kind.size()) // 映射转换值
        .unwrap_or(false) // 调用方法 unwrap_or
} // 结束代码块

pub fn sha256_file(p: &Path) -> Result<String, String> { // 定义公开函数 sha256_file
    let mut file = std::fs::File::open(p).map_err(|e| format!("打开模型失败：{e}"))?; // 声明可变变量 file
    let mut hasher = Sha256::new(); // 声明可变变量 hasher
    let mut buf = [0u8; 64 * 1024]; // 声明可变变量 buf
    loop { // 持续循环
        let n = file // 绑定变量 n
            .read(&mut buf) // 调用方法 read
            .map_err(|e| format!("读取模型失败：{e}"))?; // 错误处理与转换
        if n == 0 { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        hasher.update(&buf[..n]); // 执行语句
    } // 结束代码块
    Ok(format!("{:x}", hasher.finalize())) // 返回成功结果
} // 结束代码块

/// 校验并安装离线模型文件，返回缓存路径。
pub fn install_from(kind: FaceModelKind, src: &Path) -> Result<PathBuf, String> { // 定义公开函数 install_from
    if !src.is_file() { // 条件判断
        return Err("选择的模型文件不存在".to_string()); // 返回结果
    } // 结束代码块
    let hash = sha256_file(src)?; // 绑定变量 hash
    if !hash.eq_ignore_ascii_case(kind.sha256()) { // 条件判断
        return Err(format!( // 返回结果
            "{} 校验失败：SHA-256 不匹配（得到 {hash}）。请使用对应型号的官方离线模型包", // 执行语句
            kind.label() // 执行语句
        )); // 执行语句
    } // 结束代码块
    std::fs::create_dir_all(dir()).map_err(|e| format!("创建模型目录失败：{e}"))?; // 字段/参数 std
    let dst = path(kind); // 绑定变量 dst
    if same_file(src, &dst) { // 条件判断
        return Ok(dst); // 返回结果
    } // 结束代码块
    let part = dst.with_extension("onnx.part"); // 绑定变量 part
    std::fs::copy(src, &part).map_err(|e| format!("复制模型失败：{e}"))?; // 字段/参数 std
    if dst.exists() { // 条件判断
        std::fs::remove_file(&dst).map_err(|e| format!("替换旧模型失败：{e}"))?; // 字段/参数 std
    } // 结束代码块
    std::fs::rename(&part, &dst).map_err(|e| format!("安装模型失败：{e}"))?; // 字段/参数 std
    Ok(dst) // 返回成功结果
} // 结束代码块

fn same_file(a: &Path, b: &Path) -> bool { // 定义函数 same_file
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) { // 模式匹配分支
        (Ok(a), Ok(b)) => a == b, // 匹配分支处理
        _ => false, // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 后台下载指定模型；UI 通过 channel 读取进度。
///
/// `cancel` 用于总开关关闭时立即终止下载线程，避免关闭智能感知后仍在
/// 后台占用网络与磁盘。
pub fn start_download(kind: FaceModelKind, cancel: Arc<AtomicBool>) -> Receiver<DownloadMsg> { // 定义公开函数 start_download
    let (tx, rx) = mpsc::channel(); // 解构绑定变量
    std::thread::Builder::new() // 字段/参数 std
        .name(format!("wallpaper-sense-model-{}", kind.file_name())) // 调用方法 name
        .spawn(move || { // 调用方法 spawn
            if cancel.load(Ordering::SeqCst) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            if let Some(existing) = resolve(kind) { // 模式匹配条件分支
                let _ = tx.send(DownloadMsg::Done(existing)); // 绑定变量 _
                return; // 返回结果
            } // 结束代码块
            let result = download(kind, &cancel, |done, total| { // 绑定变量 result
                if !cancel.load(Ordering::SeqCst) { // 条件判断
                    let _ = tx.send(DownloadMsg::Progress { done, total }); // 绑定变量 _
                } // 结束代码块
            }); // 结束代码块
            if cancel.load(Ordering::SeqCst) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            match result { // 模式匹配分支
                Ok(p) => { // 返回成功结果
                    let _ = tx.send(DownloadMsg::Done(p)); // 绑定变量 _
                } // 结束代码块
                Err(e) => { // 返回错误结果
                    let _ = tx.send(DownloadMsg::Failed(e)); // 绑定变量 _
                } // 结束代码块
            } // 结束代码块
        }) // 结束代码块
        .ok(); // 调用方法 ok
    rx // 执行语句
} // 结束代码块

fn builtin_urls(kind: FaceModelKind) -> Vec<String> { // 定义函数 builtin_urls
    let mut urls = match kind { // 声明可变变量 urls
        FaceModelKind::Sface128 => vec![ // 匹配分支处理
            SFACE_HF_MIRROR_URL.to_string(), // 执行语句
            SFACE_HF_URL.to_string(), // 执行语句
            SFACE_GITMIRROR_URL.to_string(), // 执行语句
            SFACE_JSDELIVR_URL.to_string(), // 执行语句
            SFACE_JSDELIVR_FASTLY_URL.to_string(), // 执行语句
            SFACE_JSDELIVR_GCORE_URL.to_string(), // 执行语句
            SFACE_JSDELIVR_TESTING_URL.to_string(), // 执行语句
            SFACE_GITHACK_URL.to_string(), // 执行语句
            SFACE_STATICALLY_URL.to_string(), // 执行语句
            SFACE_URL.to_string(), // 执行语句
            SFACE_RAW_URL.to_string(), // 执行语句
        ], // 结束代码块
        FaceModelKind::ArcFace512 => vec![ // 匹配分支处理
            ARCFACE_HF_MIRROR_URL.to_string(), // 执行语句
            ARCFACE_HF_URL.to_string(), // 执行语句
            ARCFACE_GITHUB_MEDIA_URL.to_string(), // 执行语句
            ARCFACE_GITHUB_RAW_URL.to_string(), // 执行语句
            ARCFACE_GITHUB_URL.to_string(), // 执行语句
        ], // 结束代码块
    }; // 结束代码块
    let sources: &[&str] = match kind { // 绑定变量 sources
        FaceModelKind::Sface128 => &[SFACE_RAW_URL, SFACE_URL], // 匹配分支处理
        FaceModelKind::ArcFace512 => &[ARCFACE_GITHUB_MEDIA_URL, ARCFACE_GITHUB_RAW_URL], // 匹配分支处理
    }; // 结束代码块
    for prefix in GITHUB_PROXIES { // 遍历循环
        for source in sources { // 遍历循环
            push_unique(&mut urls, format!("{prefix}{source}")); // 调用 push_unique
        } // 结束代码块
    } // 结束代码块
    urls // 执行语句
} // 结束代码块

fn push_unique(urls: &mut Vec<String>, url: String) { // 定义函数 push_unique
    if !urls.iter().any(|existing| existing == &url) { // 条件判断
        urls.push(url); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 候选下载地址：环境变量自定义地址优先，其次是国内镜像与官方直连。
pub fn candidate_urls(kind: FaceModelKind) -> Vec<String> { // 定义公开函数 candidate_urls
    let mut urls = Vec::new(); // 声明可变变量 urls
    let custom: &[&str] = match kind { // 绑定变量 custom
        FaceModelKind::Sface128 => &["WP_FACE_MODEL_URLS", "WP_FACE_MODEL_URL"], // 匹配分支处理
        FaceModelKind::ArcFace512 => &[ // 匹配分支处理
            "WP_ARCFACE_MODEL_URLS", // 执行语句
            "WP_ARCFACE_MODEL_URL", // 执行语句
            "WP_FACE_MODEL_URLS", // 执行语句
            "WP_FACE_MODEL_URL", // 执行语句
        ], // 结束代码块
    }; // 结束代码块
    for name in custom { // 遍历循环
        if let Ok(list) = std::env::var(name) { // 模式匹配条件分支
            for url in list.split([',', ';', '\n', '\r', ' ', '\t']) { // 遍历循环
                let url = url.trim(); // 绑定变量 url
                if !url.is_empty() { // 条件判断
                    push_unique(&mut urls, url.to_string()); // 调用 push_unique
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    for url in builtin_urls(kind) { // 遍历循环
        push_unique(&mut urls, url); // 调用 push_unique
    } // 结束代码块
    urls // 执行语句
} // 结束代码块

/// 探测单个渠道：读取 1 MB 的 Range，返回实际耗时。镜像返回错误页、大小不符
/// 或迟迟无响应时会返回 `None`。
fn probe_speed(kind: FaceModelKind, url: &str) -> Option<Duration> { // 定义函数 probe_speed
    let agent = ureq::AgentBuilder::new() // 绑定变量 agent
        .user_agent(concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION"))) // 调用方法 user_agent
        .timeout_connect(Duration::from_secs(6)) // 调用方法 timeout_connect
        .timeout_read(Duration::from_secs(8)) // 调用方法 timeout_read
        .timeout(Duration::from_secs(14)) // 调用方法 timeout
        .build(); // 调用方法 build
    let started = Instant::now(); // 绑定变量 started
    let resp = agent // 绑定变量 resp
        .get(url) // 调用方法 get
        .set("Range", &format!("bytes=0-{}", PROBE_BYTES - 1)) // 调用方法 set
        .set("Accept", "application/octet-stream") // 调用方法 set
        .call() // 调用方法 call
        .ok()?; // 调用方法 ok
    if !matches!(resp.status(), 200 | 206) { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    if resp // 条件判断
        .header("Content-Type") // 调用方法 header
        .is_some_and(|v| v.to_ascii_lowercase().contains("text/html")) // 调用方法 is_some_and
    { // 开始代码块
        return None; // 返回结果
    } // 结束代码块
    if let Some(range) = resp.header("Content-Range") { // 模式匹配条件分支
        let total = range.rsplit('/').next()?.trim().parse::<u64>().ok()?; // 绑定变量 total
        if total != kind.size() { // 条件判断
            return None; // 返回结果
        } // 结束代码块
    } else if resp.status() == 200 { // 否则若满足条件
        if let Some(total) = resp // 模式匹配条件分支
            .header("Content-Length") // 调用方法 header
            .and_then(|v| v.parse::<u64>().ok()) // 映射转换值
        { // 开始代码块
            if total != kind.size() { // 条件判断
                return None; // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    let mut sample = Vec::with_capacity(PROBE_BYTES as usize); // 声明可变变量 sample
    resp.into_reader() // 执行语句
        .take(PROBE_BYTES) // 调用方法 take
        .read_to_end(&mut sample) // 调用方法 read_to_end
        .ok()?; // 调用方法 ok
    if sample.len() < 4096 || sample.first().is_some_and(|b| matches!(b, b'<' | b'{')) { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    Some(started.elapsed()) // 构造有值选项
} // 结束代码块

/// 并发测速所有候选渠道，按“最快 → 最慢”排序；不可用渠道仍保留在末尾作为兜底。
fn order_by_speed(kind: FaceModelKind, urls: Vec<String>) -> Vec<String> { // 定义函数 order_by_speed
    if urls.len() <= 1 { // 条件判断
        return urls; // 返回结果
    } // 结束代码块
    let (tx, rx) = mpsc::channel(); // 解构绑定变量
    for (index, url) in urls.iter().enumerate() { // 遍历循环
        let url = url.clone(); // 绑定变量 url
        let tx = tx.clone(); // 绑定变量 tx
        std::thread::spawn(move || { // 字段/参数 std
            let _ = tx.send((index, probe_speed(kind, &url))); // 绑定变量 _
        }); // 结束代码块
    } // 结束代码块
    drop(tx); // 调用 drop
    let mut available = Vec::new(); // 声明可变变量 available
    let mut unavailable = Vec::new(); // 声明可变变量 unavailable
    for (index, duration) in rx { // 遍历循环
        match duration { // 模式匹配分支
            Some(duration) => available.push((index, duration)), // 构造有值选项
            None => unavailable.push(index), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
    available.sort_by_key(|(_, duration)| *duration); // 执行语句
    let mut ordered: Vec<String> = available // 声明可变变量 ordered
        .into_iter() // 调用方法 into_iter
        .map(|(index, _)| urls[index].clone()) // 映射转换值
        .collect(); // 收集为集合
    unavailable.sort_unstable(); // 执行语句
    ordered.extend(unavailable.into_iter().map(|index| urls[index].clone())); // 执行语句
    ordered // 执行语句
} // 结束代码块

fn download( // 定义函数 download
    kind: FaceModelKind, // 字段/参数 kind
    cancel: &AtomicBool, // 字段/参数 cancel
    mut progress: impl FnMut(u64, u64), // 执行语句
) -> Result<PathBuf, String> { // 执行语句
    if cancel.load(Ordering::SeqCst) { // 条件判断
        return Err("已取消".to_string()); // 返回结果
    } // 结束代码块
    std::fs::create_dir_all(dir()).map_err(|e| format!("创建模型目录失败：{e}"))?; // 字段/参数 std
    let candidates = candidate_urls(kind); // 绑定变量 candidates
    if candidates.is_empty() { // 条件判断
        return Err("没有可用的人脸模型下载地址；请使用离线模型包".to_string()); // 返回结果
    } // 结束代码块
    let ordered = order_by_speed(kind, candidates); // 绑定变量 ordered
    let mut errors = Vec::new(); // 声明可变变量 errors
    for (index, url) in ordered.iter().enumerate() { // 遍历循环
        if cancel.load(Ordering::SeqCst) { // 条件判断
            return Err("已取消".to_string()); // 返回结果
        } // 结束代码块
        progress(0, kind.size()); // 调用 progress
        match download_one(kind, url, cancel, &mut progress) { // 模式匹配分支
            Ok(path) => return Ok(path), // 返回成功结果
            Err(error) => errors.push(format!("渠道 {}：{error}", index + 1)), // 返回错误结果
        } // 结束代码块
    } // 结束代码块
    Err(format!( // 返回错误结果
        "已尝试 {} 个下载渠道均失败。最近错误：{}。可改用离线模型包", // 执行语句
        ordered.len(), // 执行语句
        errors // 执行语句
            .last() // 调用方法 last
            .cloned() // 调用方法 cloned
            .unwrap_or_else(|| "未知错误".to_string()) // 调用方法 unwrap_or_else
    )) // 执行语句
} // 结束代码块

fn download_one( // 定义函数 download_one
    kind: FaceModelKind, // 字段/参数 kind
    url: &str, // 字段/参数 url
    cancel: &AtomicBool, // 字段/参数 cancel
    progress: &mut impl FnMut(u64, u64), // 字段/参数 progress
) -> Result<PathBuf, String> { // 执行语句
    if cancel.load(Ordering::SeqCst) { // 条件判断
        return Err("已取消".to_string()); // 返回结果
    } // 结束代码块
    // ArcFace 约 249 MB，慢速网络下 3 分钟总超时会反复误杀；给足 30 分钟，
    // 同时保留下面的 80 KB/s 低速度切换，避免真的卡在坏渠道上。
    let total_timeout = match kind { // 绑定变量 total_timeout
        FaceModelKind::Sface128 => Duration::from_secs(180), // 匹配分支处理
        FaceModelKind::ArcFace512 => Duration::from_secs(1800), // 匹配分支处理
    }; // 结束代码块
    let agent = ureq::AgentBuilder::new() // 绑定变量 agent
        .user_agent(concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION"))) // 调用方法 user_agent
        .timeout_connect(Duration::from_secs(20)) // 调用方法 timeout_connect
        .timeout_read(Duration::from_secs(30)) // 调用方法 timeout_read
        .timeout(total_timeout) // 调用方法 timeout
        .build(); // 调用方法 build
    let resp = agent // 绑定变量 resp
        .get(url) // 调用方法 get
        .set("Accept", "application/octet-stream") // 调用方法 set
        .call() // 调用方法 call
        .map_err(|e| format!("下载失败：{e}"))?; // 错误处理与转换
    let total = resp // 绑定变量 total
        .header("Content-Length") // 调用方法 header
        .and_then(|value| value.parse::<u64>().ok()) // 映射转换值
        .unwrap_or(kind.size()); // 调用方法 unwrap_or
    if total != kind.size() { // 条件判断
        return Err(format!( // 返回结果
            "文件大小异常（{total} 字节，预期 {}）", // 执行语句
            kind.size() // 执行语句
        )); // 执行语句
    } // 结束代码块
    let dst = path(kind); // 绑定变量 dst
    let part = dst.with_extension("onnx.part"); // 绑定变量 part
    let mut reader = resp.into_reader(); // 声明可变变量 reader
    let mut file = std::fs::File::create(&part).map_err(|e| format!("创建临时模型失败：{e}"))?; // 声明可变变量 file
    let mut hasher = Sha256::new(); // 声明可变变量 hasher
    let mut buf = [0u8; 64 * 1024]; // 声明可变变量 buf
    let mut done = 0u64; // 声明可变变量 done
    let started = Instant::now(); // 绑定变量 started
    loop { // 持续循环
        if cancel.load(Ordering::SeqCst) { // 条件判断
            drop(file); // 调用 drop
            let _ = std::fs::remove_file(&part); // 绑定变量 _
            return Err("已取消".to_string()); // 返回结果
        } // 结束代码块
        let read = reader // 绑定变量 read
            .read(&mut buf) // 调用方法 read
            .map_err(|e| format!("下载中断：{e}"))?; // 错误处理与转换
        if read == 0 { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        file.write_all(&buf[..read]) // 执行语句
            .map_err(|e| format!("写入模型失败：{e}"))?; // 错误处理与转换
        hasher.update(&buf[..read]); // 执行语句
        done += read as u64; // 执行语句
        progress(done, total); // 调用 progress
        let elapsed = started.elapsed(); // 绑定变量 elapsed
        if elapsed >= Duration::from_secs(10) && done as f64 / elapsed.as_secs_f64() < 80.0 * 1024.0 // 条件判断
        { // 开始代码块
            let _ = std::fs::remove_file(&part); // 绑定变量 _
            return Err("持续速度低于 80 KB/s，已切换下一渠道".to_string()); // 返回结果
        } // 结束代码块
    } // 结束代码块
    file.flush().map_err(|e| format!("写入模型失败：{e}"))?; // 错误向上传播
    drop(file); // 调用 drop
    if done != kind.size() { // 条件判断
        let _ = std::fs::remove_file(&part); // 绑定变量 _
        return Err(format!("下载不完整（{done}/{} 字节）", kind.size())); // 返回结果
    } // 结束代码块
    let got = format!("{:x}", hasher.finalize()); // 绑定变量 got
    if !got.eq_ignore_ascii_case(kind.sha256()) { // 条件判断
        let _ = std::fs::remove_file(&part); // 绑定变量 _
        return Err("SHA-256 与官方模型不一致，已丢弃".to_string()); // 返回结果
    } // 结束代码块
    if dst.exists() { // 条件判断
        std::fs::remove_file(&dst).map_err(|e| format!("替换旧模型失败：{e}"))?; // 字段/参数 std
    } // 结束代码块
    std::fs::rename(&part, &dst).map_err(|e| format!("安装模型失败：{e}"))?; // 字段/参数 std
    Ok(dst) // 返回成功结果
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn pinned_hash_matches_bundled_official_model() { // 定义函数 pinned_hash_matches_bundled_official_model
        let p = dev_path(FaceModelKind::Sface128); // 绑定变量 p
        if !p.is_file() { // 条件判断
            eprintln!("skip: {} not present", p.display()); // 输出控制台信息
            return; // 返回结果
        } // 结束代码块
        let hash = sha256_file(&p).expect("hash"); // 绑定变量 hash
        assert_eq!(hash, FaceModelKind::Sface128.sha256()); // 断言校验结果
        assert_eq!( // 断言校验结果
            std::fs::metadata(&p).unwrap().len(), // 字段/参数 std
            FaceModelKind::Sface128.size() // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn install_rejects_wrong_hash_before_writing_cache() { // 定义函数 install_rejects_wrong_hash_before_writing_cache
        let dir = std::env::temp_dir().join(format!( // 绑定变量 dir
            "wp_face_model_bad_{}_{}", // 执行语句
            std::process::id(), // 字段/参数 std
            std::time::SystemTime::now() // 字段/参数 std
                .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
                .unwrap() // 提取结果值
                .as_millis() // 调用方法 as_millis
        )); // 执行语句
        std::fs::create_dir_all(&dir).unwrap(); // 字段/参数 std
        let p = dir.join("bad.onnx"); // 绑定变量 p
        std::fs::write(&p, b"not a model").unwrap(); // 字段/参数 std
        let err = install_from(FaceModelKind::Sface128, &p).unwrap_err(); // 绑定变量 err
        assert!(err.contains("SHA-256")); // 断言校验结果
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn candidate_pool_contains_many_domestic_mirrors() { // 定义函数 candidate_pool_contains_many_domestic_mirrors
        let urls = builtin_urls(FaceModelKind::Sface128); // 绑定变量 urls
        assert!(urls.len() >= 30, "only {} candidates", urls.len()); // 断言校验结果
        assert!(urls.iter().any(|url| url.contains("hf-mirror.com"))); // 断言校验结果
        assert!(urls.iter().any(|url| url.contains("raw.gitmirror.com"))); // 断言校验结果
        assert!(urls.iter().any(|url| url.contains("ghfast.top"))); // 断言校验结果
        assert!(urls.iter().any(|url| url.contains("gh-proxy.com"))); // 断言校验结果
        assert!(urls.iter().any(|url| url.contains("github.moeyy.xyz"))); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn arcface_descriptor_is_512d_and_uses_domestic_mirror() { // 定义函数 arcface_descriptor_is_512d_and_uses_domestic_mirror
        let kind = FaceModelKind::ArcFace512; // 绑定变量 kind
        assert_eq!(kind.embed_dim(), 512); // 断言校验结果
        assert_eq!(kind.size(), 261_036_388); // 断言校验结果
        assert_eq!(kind.sha256().len(), 64); // 断言校验结果
        assert!((kind.default_threshold() - 0.36).abs() < 1e-6); // 断言校验结果
        let urls = builtin_urls(kind); // 绑定变量 urls
        assert!(urls.iter().any(|url| url.contains("hf-mirror.com"))); // 断言校验结果
        assert!(urls.iter().any(|url| url.contains("huggingface.co"))); // 断言校验结果
        assert!(urls // 断言校验结果
            .iter() // 调用方法 iter
            .any(|url| url.contains("arcfaceresnet100-8.onnx"))); // 调用方法 any
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn model_files_do_not_collide() { // 定义函数 model_files_do_not_collide
        assert_ne!( // 断言校验结果
            path(FaceModelKind::Sface128), // 调用 path
            path(FaceModelKind::ArcFace512) // 调用 path
        ); // 执行语句
        assert_ne!( // 断言校验结果
            FaceModelKind::Sface128.embed_dim(), // 执行语句
            FaceModelKind::ArcFace512.embed_dim() // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "probes all SFace model mirrors over the network"] // 默认忽略此测试
    fn probe_model_mirrors_and_print_fastest() { // 定义函数 probe_model_mirrors_and_print_fastest
        let kind = FaceModelKind::Sface128; // 绑定变量 kind
        let ordered = order_by_speed(kind, builtin_urls(kind)); // 绑定变量 ordered
        for (index, url) in ordered.iter().take(5).enumerate() { // 遍历循环
            eprintln!("#{index} {:?}: {}", probe_speed(kind, url), url); // 输出控制台信息
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "downloads ~37 MB from the upstream OpenCV Zoo"] // 默认忽略此测试
    fn download_official_model_and_verify_pin() { // 定义函数 download_official_model_and_verify_pin
        let kind = FaceModelKind::Sface128; // 绑定变量 kind
        let p = download(kind, &AtomicBool::new(false), |_, _| {}).expect("download"); // 绑定变量 p
        assert!(valid_size(kind, &p)); // 断言校验结果
        assert_eq!(sha256_file(&p).unwrap(), kind.sha256()); // 断言校验结果
    } // 结束代码块
} // 结束代码块
