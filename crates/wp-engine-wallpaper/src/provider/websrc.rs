//! 网上壁纸库：统一的多站点客户端。
//!
//! 一个界面同时对接四个真实站点，每个站点都走各自站点真实的 HTTP 接口：
//! - **微软必应每日壁纸**（`bing.ioliu.cn`，JSON API + 反爬挑战令牌）
//! - **彼岸图网 4K**（`pic.netbian.com`，栏目/搜索 + 详情页原图直链）
//! - **MoeWalls**（`moewalls.com`，WordPress 列表 + 详情页下载令牌 -> MP4）
//! - **MotionBGs**（`motionbgs.com`，服务端渲染列表 + 直链下载 MP4）
//!
//! 站点顺序即 `Item::src`（见 `SRC_*` 常量），UI 依赖该顺序。

use crate::wallpaper::thumbs::{self, Thumb}; // 引入模块 crate::wallpaper::thumbs::
pub use wp_domain::config::{ResolutionTag, WebResFilter}; // 引入模块 wp_domain::config::
use std::collections::{HashSet, VecDeque}; // 引入模块 std::collections::
use std::io::{Read, Write}; // 引入模块 std::io::
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::atomic::{AtomicU64, Ordering}; // 引入模块 std::sync::atomic::
use std::sync::mpsc::{channel, Receiver, Sender}; // 引入模块 std::sync::mpsc::
use std::sync::{Arc, Mutex, OnceLock}; // 引入模块 std::sync::
use std::thread; // 引入模块 std::thread
use std::time::Duration; // 引入模块 std::time::Duration
use url::{Host, Url}; // 引入模块 url::

pub const SRC_BING: usize = 0; // 定义常量 SRC_BING
pub const SRC_NETBIAN: usize = 1; // 定义常量 SRC_NETBIAN
pub const SRC_MOEWALLS: usize = 2; // 定义常量 SRC_MOEWALLS
pub const SRC_MOTIONBGS: usize = 3; // 定义常量 SRC_MOTIONBGS

/// 单个网络下载的硬上限：阻止错误页面 / 恶意响应把磁盘写满。
/// 512 MiB 足够容纳 4K 动态壁纸 MP4，又远小于老机器的可用磁盘。
const MAX_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024; // 定义常量 MAX_DOWNLOAD_BYTES
/// 单页 HTML 上限，避免站点异常或恶意响应把整个页面读进内存。
const MAX_PAGE_BYTES: usize = 8 * 1024 * 1024; // 定义常量 MAX_PAGE_BYTES
const MAX_REMOTE_URL_LEN: usize = 8192; // 定义常量 MAX_REMOTE_URL_LEN
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0); // 定义静态变量 TEMP_SEQ

/// 一个分类（或站点栏目）导航项；`path` 为空表示「全部/最新」。
pub struct Category { // 定义结构体 Category
    pub name: &'static str, // 字段/参数 name
    pub path: &'static str, // 字段/参数 path
} // 结束代码块

/// 一个壁纸站点。
pub struct Source { // 定义结构体 Source
    /// 稳定短标识（用于保存目录名）。
    pub key: &'static str, // 字段/参数 key
    /// 中文/英文展示名。
    pub name: &'static str, // 字段/参数 name
    /// 站点域名（展示用）。
    pub host: &'static str, // 字段/参数 host
    /// 请求时携带的 `Referer`（部分站点有防盗链）。
    pub referer: &'static str, // 字段/参数 referer
    /// 站点特点小标签。
    pub tag: &'static str, // 字段/参数 tag
    /// 该站内容是否为动态壁纸（mp4）。
    pub video: bool, // 字段/参数 video
    /// 分类列表。
    pub cats: &'static [Category], // 字段/参数 cats
} // 结束代码块

/// 站点顺序固定，`Item::src` 即此数组下标；**必应排第一**。
pub const SOURCES: &[Source] = &[ // 定义常量 SOURCES
    Source { // 构造或分支 Source
        key: "bing", // 字段/参数 key
        name: "微软必应每日壁纸", // 字段/参数 name
        host: "bing.ioliu.cn", // 字段/参数 host
        referer: "https://bing.ioliu.cn/", // 字段/参数 referer
        tag: "4K 每日更新", // 字段/参数 tag
        video: false, // 字段/参数 video
        cats: crate::provider::bing::CATEGORIES, // 字段/参数 cats
    }, // 结束代码块
    Source { // 构造或分支 Source
        key: "netbian", // 字段/参数 key
        name: "彼岸图网", // 字段/参数 name
        host: "pic.netbian.com", // 字段/参数 host
        referer: "https://pic.netbian.com/", // 字段/参数 referer
        tag: "4K / 8K 高清", // 字段/参数 tag
        video: false, // 字段/参数 video
        cats: crate::provider::netbian::CATEGORIES, // 字段/参数 cats
    }, // 结束代码块
    Source { // 构造或分支 Source
        key: "moewalls", // 字段/参数 key
        name: "MoeWalls", // 字段/参数 name
        host: "moewalls.com", // 字段/参数 host
        referer: "https://moewalls.com/", // 字段/参数 referer
        tag: "动态壁纸 MP4", // 字段/参数 tag
        video: true, // 字段/参数 video
        cats: crate::provider::moewalls::CATEGORIES, // 字段/参数 cats
    }, // 结束代码块
    Source { // 构造或分支 Source
        key: "motionbgs", // 字段/参数 key
        name: "MotionBGs", // 字段/参数 name
        host: "motionbgs.com", // 字段/参数 host
        referer: "https://motionbgs.com/", // 字段/参数 referer
        tag: "动态壁纸 MP4", // 字段/参数 tag
        video: true, // 字段/参数 video
        cats: crate::provider::motionbgs::CATEGORIES, // 字段/参数 cats
    }, // 结束代码块
]; // 执行语句

/// 列表中的一张壁纸（轻量，用于网格展示）。
#[derive(Clone, Debug)] // 派生常用特征实现
pub struct Item { // 定义结构体 Item
    /// 站点内稳定的数字 id（用于预览/缓存键）。
    pub id: u32, // 字段/参数 id
    pub title: String, // 字段/参数 title
    /// 缩略图绝对地址（网格用）。
    pub thumb: String, // 字段/参数 thumb
    /// 详情页绝对地址。
    pub page: String, // 字段/参数 page
    /// 所属站点下标。
    pub src: usize, // 字段/参数 src
    /// 已知的原图（封面 / 4K）直链；未知时由 `full()` 现取。
    pub full_url: Option<String>, // 字段/参数 full_url
    /// 已知的 1080P 静态原图直链。
    pub full_url_1080: Option<String>, // 字段/参数 full_url_1080
    /// 已知的动态壁纸直链（mp4 / 1080P）。
    pub video_url: Option<String>, // 字段/参数 video_url
    /// 已知的 4K 动态壁纸直链（mp4）。
    pub video_url_4k: Option<String>, // 字段/参数 video_url_4k
    /// 该条目是否为动态壁纸（列表阶段即可判定）。
    pub is_video: bool, // 字段/参数 is_video
    /// 该条目的清晰度标记（1080P / 2K / 4K / 双版本 / 未知）。
    pub resolution: ResolutionTag, // 字段/参数 resolution
} // 结束代码块

impl Item { // 实现方法或特征
    /// 跨站点稳定的唯一键：高 32 位是站点下标，低 32 位是站点内 id。
    ///
    /// 汇总查询会把多个站点的条目混在同一个网格里，而不同站点的数字 id
    /// 可能重复；预览 / 原图缓存等按条目索引的状态必须用这个键。
    pub fn uid(&self) -> u64 { // 定义公开函数 uid
        ((self.src as u64) << 32) | self.id as u64 // 执行语句
    } // 结束代码块
} // 结束代码块

/// 一页列表结果。
#[derive(Clone, Debug)] // 派生常用特征实现
pub struct Page { // 定义结构体 Page
    pub items: Vec<Item>, // 字段/参数 items
    /// 当前页（1 基）。
    pub page: u32, // 字段/参数 page
    /// 总页数；0 表示未知（部分站点只提供「下一页」）。
    pub total_pages: u32, // 字段/参数 total_pages
    /// 是否还有下一页。
    pub has_more: bool, // 字段/参数 has_more
    /// 关键词搜索的结果 id（彼岸图网翻页用）；其它站点为 `None`。
    pub search_id: Option<u32>, // 字段/参数 search_id
} // 结束代码块

/// 汇总查询的一页结果：所有可访问站点的条目按站点轮询交错合并。
#[derive(Clone, Debug)] // 派生常用特征实现
pub struct MergedPage { // 定义结构体 MergedPage
    pub items: Vec<Item>, // 字段/参数 items
    pub page: u32, // 字段/参数 page
    pub total_pages: u32, // 字段/参数 total_pages
    pub has_more: bool, // 字段/参数 has_more
    /// 各站点的搜索 id（仅供彼岸图网这类需要结果 id 才能翻页的站点使用）。
    pub search_ids: Vec<Option<u32>>, // 字段/参数 search_ids
    /// 本次请求失败的站点下标。
    pub failed: Vec<usize>, // 字段/参数 failed
} // 结束代码块

/// 一张已下载到本地的原图（+ 可选的动态壁纸直链）。
#[derive(Clone, Debug)] // 派生常用特征实现
pub struct Full { // 定义结构体 Full
    pub id: u32, // 字段/参数 id
    /// 所属站点下标。
    pub src: usize, // 字段/参数 src
    pub title: String, // 字段/参数 title
    /// 原图（封面）直链。
    pub url: String, // 字段/参数 url
    /// 本地缓存文件路径。
    pub path: PathBuf, // 字段/参数 path
    /// 动态壁纸（mp4）直链（按当前清晰度偏好选定）。
    pub video: Option<String>, // 字段/参数 video
    /// 动态壁纸保存时的文件名。
    pub video_name: Option<String>, // 字段/参数 video_name
    /// 清晰度标记。
    pub resolution: ResolutionTag, // 字段/参数 resolution
    /// 4K 静态原图直链（若提供）。
    pub url_4k: Option<String>, // 字段/参数 url_4k
    /// 1080P 静态原图直链（若提供）。
    pub url_1080: Option<String>, // 字段/参数 url_1080
    /// 4K 动态壁纸 MP4 直链（若提供）。
    pub video_4k: Option<String>, // 字段/参数 video_4k
    /// 1080P 动态壁纸 MP4 直链（若提供）。
    pub video_1080: Option<String>, // 字段/参数 video_1080
} // 结束代码块

/// 统一 UA。
pub const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
    (KHTML, like Gecko) Chrome/124.0 Safari/537.36"; // 执行语句

/// 浏览器式 `Accept`：部分站点（含百度 WAF 后的彼岸图网）会按请求头判定是否为脚本。
pub const ACCEPT_HTML: &str = // 定义常量 ACCEPT_HTML
    "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8"; // 执行语句
/// 浏览器式 `Accept-Language`。
pub const ACCEPT_LANG: &str = "zh-CN,zh;q=0.9,en;q=0.8"; // 定义常量 ACCEPT_LANG

/// 全站共享的 HTTP agent。
///
/// 关键：复用**同一个**底层 `ureq::Agent`（克隆共享 Arc 状态），让站点下发的
/// Cookie 在同一会话内持久化、连接池复用。彼岸图网坐落在百度 WAF 之后，首包会
/// 下发 `abymg_id` 等令牌；旧实现每次请求都新建 agent，令牌无法回传，后续请求
/// 常被拦截，表现为「接口访问不通」。共享 agent 后即可稳定浏览。
pub fn agent() -> ureq::Agent { // 定义公开函数 agent
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new(); // 定义静态变量 AGENT
    AGENT // 执行语句
        .get_or_init(|| { // 调用方法 get_or_init
            ureq::AgentBuilder::new() // 字段/参数 ureq
                .timeout_connect(Duration::from_secs(10)) // 调用方法 timeout_connect
                .timeout_read(Duration::from_secs(45)) // 调用方法 timeout_read
                .user_agent(UA) // 调用方法 user_agent
                .build() // 调用方法 build
        }) // 结束代码块
        .clone() // 克隆数据
} // 结束代码块

/// GET 文本（带 Referer 与浏览器式请求头），失败自动重试 3 次（线性退避）。
pub fn get_text(url: &str, referer: &str) -> Result<String, String> { // 定义公开函数 get_text
    validate_remote_url(url)?; // 调用 validate_remote_url
    let mut last = String::new(); // 声明可变变量 last
    for attempt in 0..3u64 { // 遍历循环
        match agent() // 模式匹配分支
            .get(url) // 调用方法 get
            .set("Referer", referer) // 调用方法 set
            .set("Accept", ACCEPT_HTML) // 调用方法 set
            .set("Accept-Language", ACCEPT_LANG) // 调用方法 set
            .call() // 调用方法 call
        { // 开始代码块
            Ok(resp) => { // 返回成功结果
                let mut text = String::new(); // 声明可变变量 text
                let read = resp // 绑定变量 read
                    .into_reader() // 调用方法 into_reader
                    .take(MAX_PAGE_BYTES as u64 + 1) // 调用方法 take
                    .read_to_string(&mut text) // 调用方法 read_to_string
                    .map_err(|e| format!("读取响应失败：{e}"))?; // 错误处理与转换
                if read > MAX_PAGE_BYTES { // 条件判断
                    return Err(format!( // 返回结果
                        "页面超过 {} MiB 上限，已拒绝", // 执行语句
                        MAX_PAGE_BYTES / 1024 / 1024 // 执行语句
                    )); // 执行语句
                } // 结束代码块
                return Ok(text); // 返回结果
            } // 结束代码块
            Err(e) => last = format!("请求失败：{e}"), // 返回错误结果
        } // 结束代码块
        // 短暂退避后重试（0.3s / 0.6s），避免瞬时抖动直接判定失败。
        std::thread::sleep(Duration::from_millis(300 * (attempt + 1))); // 字段/参数 std
    } // 结束代码块
    Err(last) // 返回错误结果
} // 结束代码块

/// 下载任意地址到 `dest`。
///
/// 边读边写临时文件，完成后原子替换目标；这样既不会把整段视频读进内存，
/// 也不会在中断时留下看似完整、实际损坏的半截缓存。
pub fn download_to(url: &str, dest: &Path, referer: &str) -> Result<(), String> { // 定义公开函数 download_to
    validate_remote_url(url)?; // 调用 validate_remote_url
    let resp = agent() // 绑定变量 resp
        .get(url) // 调用方法 get
        .set("Referer", referer) // 调用方法 set
        .set("Accept", "*/*") // 调用方法 set
        .set("Accept-Language", ACCEPT_LANG) // 调用方法 set
        .call() // 调用方法 call
        .map_err(|e| format!("下载失败：{e}"))?; // 错误处理与转换
    if let Some(length) = resp // 模式匹配条件分支
        .header("Content-Length") // 调用方法 header
        .and_then(|value| value.parse::<u64>().ok()) // 映射转换值
    { // 开始代码块
        if length > MAX_DOWNLOAD_BYTES { // 条件判断
            return Err(format!( // 返回结果
                "文件大小 {} MiB 超过上限 {} MiB，已拒绝", // 执行语句
                length / 1024 / 1024, // 执行语句
                MAX_DOWNLOAD_BYTES / 1024 / 1024 // 执行语句
            )); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if let Some(parent) = dest.parent() { // 模式匹配条件分支
        std::fs::create_dir_all(parent).map_err(|e| format!("创建缓存目录失败：{e}"))?; // 字段/参数 std
    } // 结束代码块
    let part = temporary_part_path(dest); // 绑定变量 part
    let result = (|| -> Result<(), String> { // 绑定变量 result
        let mut reader = resp.into_reader(); // 声明可变变量 reader
        let mut file = // 声明可变变量 file
            std::fs::File::create(&part).map_err(|e| format!("创建缓存临时文件失败：{e}"))?; // 字段/参数 std
        let mut buf = [0u8; 64 * 1024]; // 声明可变变量 buf
        let mut total: u64 = 0; // 声明可变变量 total
        loop { // 持续循环
            let n = reader // 绑定变量 n
                .read(&mut buf) // 调用方法 read
                .map_err(|e| format!("下载中断：{e}"))?; // 错误处理与转换
            if n == 0 { // 条件判断
                break; // 跳出循环
            } // 结束代码块
            total = total.saturating_add(n as u64); // 赋值 total
            if total > MAX_DOWNLOAD_BYTES { // 条件判断
                return Err(format!( // 返回结果
                    "下载超过 {} MiB 上限，已中止", // 执行语句
                    MAX_DOWNLOAD_BYTES / 1024 / 1024 // 执行语句
                )); // 执行语句
            } // 结束代码块
            file.write_all(&buf[..n]) // 执行语句
                .map_err(|e| format!("写入缓存失败：{e}"))?; // 错误处理与转换
        } // 结束代码块
        file.flush().map_err(|e| format!("刷新缓存失败：{e}"))?; // 错误向上传播
        if total < 1024 { // 条件判断
            return Err("下载内容过小，可能被拦截".to_string()); // 返回结果
        } // 结束代码块
        drop(file); // 调用 drop
        commit_part(&part, dest) // 调用 commit_part
    })(); // 执行语句
    if result.is_err() { // 条件判断
        let _ = std::fs::remove_file(&part); // 绑定变量 _
    } // 结束代码块
    result // 执行语句
} // 结束代码块

/// 把同目录临时文件替换为目标；Windows 上目标存在时先删除再改名。
fn commit_part(part: &Path, dest: &Path) -> Result<(), String> { // 定义函数 commit_part
    if std::fs::rename(part, dest).is_ok() { // 条件判断
        return Ok(()); // 返回结果
    } // 结束代码块
    if dest.exists() { // 条件判断
        std::fs::remove_file(dest).map_err(|e| format!("替换旧缓存失败：{e}"))?; // 字段/参数 std
    } // 结束代码块
    std::fs::rename(part, dest).map_err(|e| format!("保存缓存失败：{e}")) // 字段/参数 std
} // 结束代码块

fn temporary_part_path(dest: &Path) -> PathBuf { // 定义函数 temporary_part_path
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed); // 绑定变量 seq
    let name = dest // 绑定变量 name
        .file_name() // 调用方法 file_name
        .map(|n| n.to_string_lossy().to_string()) // 映射转换值
        .unwrap_or_else(|| "download".to_string()); // 调用方法 unwrap_or_else
    let dir = dest.parent().unwrap_or_else(|| Path::new(".")); // 绑定变量 dir
    dir.join(format!(".{name}.{}.{seq}.part", std::process::id())) // 执行语句
} // 结束代码块

fn validate_remote_url(raw: &str) -> Result<(), String> { // 定义函数 validate_remote_url
    let raw = raw.trim(); // 绑定变量 raw
    if raw.is_empty() || raw.len() > MAX_REMOTE_URL_LEN || raw.chars().any(char::is_control) { // 条件判断
        return Err("下载地址为空、过长或包含控制字符".to_string()); // 返回结果
    } // 结束代码块
    let url = Url::parse(raw).map_err(|e| format!("下载地址无效：{e}"))?; // 绑定变量 url
    if url.scheme() != "https" { // 条件判断
        return Err("只允许 HTTPS 下载地址".to_string()); // 返回结果
    } // 结束代码块
    if !url.username().is_empty() || url.password().is_some() { // 条件判断
        return Err("下载地址包含用户凭据，已拒绝".to_string()); // 返回结果
    } // 结束代码块
    let host = url.host().ok_or_else(|| "下载地址缺少主机名".to_string())?; // 绑定变量 host
    if host_is_local(&host) { // 条件判断
        return Err("下载地址指向本机或内网，已拒绝".to_string()); // 返回结果
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

fn host_is_local(host: &Host<&str>) -> bool { // 定义函数 host_is_local
    match host { // 模式匹配分支
        Host::Domain(name) => { // 匹配分支处理
            let name = name.trim_end_matches('.').to_ascii_lowercase(); // 绑定变量 name
            name == "localhost" || name.ends_with(".localhost") // 执行语句
        } // 结束代码块
        Host::Ipv4(ip) => { // 匹配分支处理
            ip.is_private() // 执行语句
                || ip.is_loopback() // 执行语句
                || ip.is_link_local() // 执行语句
                || ip.is_unspecified() // 执行语句
                || ip.is_broadcast() // 执行语句
        } // 结束代码块
        Host::Ipv6(ip) => { // 匹配分支处理
            ip.is_loopback() // 执行语句
                || ip.is_unspecified() // 执行语句
                || ip.is_unique_local() // 执行语句
                || ip.is_unicast_link_local() // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 提取 URL 的扩展名（小写，缺省 `jpg`）。
pub fn ext_of(url: &str) -> String { // 定义公开函数 ext_of
    let last = url.rsplit('/').next().unwrap_or("jpg"); // 绑定变量 last
    let name = last.split(['?', '&', '#']).next().unwrap_or("jpg"); // 绑定变量 name
    let ext = name.rsplit('.').next().unwrap_or("jpg"); // 绑定变量 ext
    let ext: String = ext // 绑定变量 ext
        .chars() // 调用方法 chars
        .filter(|c| c.is_ascii_alphanumeric()) // 按条件过滤
        .take(8) // 调用方法 take
        .collect(); // 收集为集合
    if ext.is_empty() || !name.contains('.') { // 条件判断
        "jpg".to_string() // 执行语句
    } else { // 否则分支
        ext.to_lowercase() // 执行语句
    } // 结束代码块
} // 结束代码块

/// URL 百分号编码（UTF-8 字节），保留 RFC 3986 unreserved 字符。
pub fn urlencode(s: &str) -> String { // 定义公开函数 urlencode
    let mut out = String::new(); // 声明可变变量 out
    for b in s.as_bytes() { // 遍历循环
        let c = *b as char; // 绑定变量 c
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~') { // 条件判断
            out.push(c); // 执行语句
        } else { // 否则分支
            out.push('%'); // 执行语句
            out.push_str(&format!("{b:02X}")); // 执行语句
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 由字符串生成稳定的 u32 键（FNV-1a）。
pub fn fnv(s: &str) -> u32 { // 定义公开函数 fnv
    let mut h: u32 = 0x811c_9dc5; // 声明可变变量 h
    for b in s.as_bytes() { // 遍历循环
        h ^= *b as u32; // 执行语句
        h = h.wrapping_mul(0x0100_0193); // 赋值 h
    } // 结束代码块
    h // 执行语句
} // 结束代码块

/// 把可能为相对地址的 `u` 补全为绝对地址（相对某个站点 `base`）。
pub fn absolute_join(base: &str, u: &str) -> String { // 定义公开函数 absolute_join
    if u.starts_with("http://") || u.starts_with("https://") { // 条件判断
        u.to_string() // 执行语句
    } else if let Some(rest) = u.strip_prefix("//") { // 否则若满足条件
        format!("https://{rest}") // 格式化字符串
    } else if u.starts_with('/') { // 否则若满足条件
        format!("{base}{u}") // 格式化字符串
    } else { // 否则分支
        format!("{base}/{u}") // 格式化字符串
    } // 结束代码块
} // 结束代码块

/// 取字符串末尾的十进制数字（无则 0）。
pub fn trailing_num(s: &str) -> u32 { // 定义公开函数 trailing_num
    let digits: String = s // 绑定变量 digits
        .chars() // 调用方法 chars
        .rev() // 调用方法 rev
        .take_while(|c| c.is_ascii_digit()) // 调用方法 take_while
        .collect::<String>() // 收集为集合
        .chars() // 调用方法 chars
        .rev() // 调用方法 rev
        .collect(); // 收集为集合
    digits.parse().unwrap_or(0) // 执行语句
} // 结束代码块

/// 取 `key="..."` 形式属性里引号内的值（`key` 需包含左引号，如 `src="`）。
pub fn attr_after(s: &str, key: &str) -> Option<String> { // 定义公开函数 attr_after
    let i = s.find(key)?; // 绑定变量 i
    let rest = &s[i + key.len()..]; // 绑定变量 rest
    let end = rest.find('"')?; // 绑定变量 end
    Some(rest[..end].to_string()) // 构造有值选项
} // 结束代码块

/// 扫描 `marker` 之后紧跟的数字并取最大值（用于推断总页数）。
pub fn max_number_after(s: &str, marker: &str) -> u32 { // 定义公开函数 max_number_after
    let mut maxn = 0u32; // 声明可变变量 maxn
    let mut idx = 0usize; // 声明可变变量 idx
    while let Some(rel) = s[idx..].find(marker) { // 模式匹配循环
        let p = idx + rel + marker.len(); // 绑定变量 p
        let digits: String = s[p..].chars().take_while(|c| c.is_ascii_digit()).collect(); // 绑定变量 digits
        if let Ok(n) = digits.parse::<u32>() { // 模式匹配条件分支
            maxn = maxn.max(n); // 赋值 maxn
        } // 结束代码块
        idx = p + digits.len().max(1); // 赋值 idx
        if idx >= s.len() { // 条件判断
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块
    maxn // 执行语句
} // 结束代码块

/// 浏览/搜索统一入口：`src` 是站点下标，`cat` 是分类下标，`res` 是清晰度筛选。
pub fn fetch( // 定义公开函数 fetch
    src: usize, // 字段/参数 src
    cat: usize, // 字段/参数 cat
    page: u32, // 字段/参数 page
    keyword: &str, // 字段/参数 keyword
    search_id: Option<u32>, // 字段/参数 search_id
    res: WebResFilter, // 字段/参数 res
) -> Result<Page, String> { // 执行语句
    let s = &SOURCES[src.min(SOURCES.len() - 1)]; // 绑定变量 s
    let cat = cat.min(s.cats.len().saturating_sub(1)); // 绑定变量 cat
    match s.key { // 模式匹配分支
        "bing" => crate::provider::bing::list(page, keyword), // 匹配分支处理
        "netbian" => crate::provider::netbian::list( // 匹配分支处理
            &s.cats[cat].path, // 执行语句
            page, // 传入或列举 page
            keyword, // 传入或列举 keyword
            search_id, // 传入或列举 search_id
        ), // 结束代码块
        "moewalls" => { // 匹配分支处理
            crate::provider::moewalls::list(&s.cats[cat].path, page, keyword, res) // 字段/参数 crate
        } // 结束代码块
        "motionbgs" => { // 匹配分支处理
            crate::provider::motionbgs::list(&s.cats[cat].path, page, keyword, res) // 字段/参数 crate
        } // 结束代码块
        _ => Err("未知站点".to_string()), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 某一类（静态 / 动态）站点分类的并集（保持首次出现的顺序，「全部」固定在最前）。
///
/// 汇总查询不再让用户选站点，分类切换对应「各站点同名分类」的并集：
/// 例如选「动漫」时，只向提供该分类的站点请求；选「全部」时每个站点
/// 都取自己的默认（最新）列表。
pub fn merged_categories(dynamic: bool) -> Vec<&'static str> { // 定义公开函数 merged_categories
    merged_categories_for(dynamic, WebResFilter::All) // 调用 merged_categories_for
} // 结束代码块

/// 按大类与清晰度筛选返回的分类列表。
///
/// 选中 `1080P` 时隐藏明确只含 4K/5K 的分类（保留「全部」在首位），减少空结果。
pub fn merged_categories_for(dynamic: bool, res: WebResFilter) -> Vec<&'static str> { // 定义公开函数 merged_categories_for
    let mut out: Vec<&'static str> = Vec::new(); // 声明可变变量 out
    for s in SOURCES { // 遍历循环
        if s.video != dynamic { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        for c in s.cats { // 遍历循环
            if res == WebResFilter::P1080 // 条件判断
                && (c.name == "4K" || c.name.starts_with("4K") || c.name.starts_with("5K")) // 执行语句
            { // 开始代码块
                continue; // 跳过本轮继续循环
            } // 结束代码块
            if !out.iter().any(|n| *n == c.name) { // 条件判断
                out.push(c.name); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    if let Some(pos) = out.iter().position(|n| *n == "全部") { // 模式匹配条件分支
        let all = out.remove(pos); // 绑定变量 all
        out.insert(0, all); // 执行语句
    } else if !out.iter().any(|n| *n == "全部") { // 否则若满足条件
        out.insert(0, "全部"); // 执行语句
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 汇总查询：并行请求所有站点同一页，按站点轮询交错合并。
///
/// - `category` 为 [`merged_categories_for`] 中的分类名；「全部」表示每站默认列表。
/// - `keyword` 非空时忽略分类，向所有站点搜索同一个关键词。
/// - `dynamic` 为 `true` 时只查动态壁纸站点，`false` 时只查静态壁纸站点。
/// - `res` 为清晰度筛选（全部 / 4K / 1080P）。
/// - 单个站点失败不会影响其它站点；只有全部失败才返回 `Err`。
pub fn fetch_all( // 定义公开函数 fetch_all
    page: u32, // 字段/参数 page
    keyword: &str, // 字段/参数 keyword
    category: &str, // 字段/参数 category
    search_ids: &[Option<u32>], // 字段/参数 search_ids
    dynamic: bool, // 字段/参数 dynamic
    res: WebResFilter, // 字段/参数 res
) -> Result<MergedPage, String> { // 执行语句
    let page = page.max(1); // 绑定变量 page
    let kw = keyword.trim().to_string(); // 绑定变量 kw
    let mut jobs: Vec<(usize, usize, Option<u32>)> = Vec::new(); // 声明可变变量 jobs
    for (i, s) in SOURCES.iter().enumerate() { // 遍历循环
        if s.video != dynamic { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let cat = if !kw.is_empty() { // 绑定变量 cat
            // 搜索与站点分类无关，统一用每站的第一个分类。
            0 // 执行语句
        } else if category == "全部" { // 否则若满足条件
            // 「全部」：每个站点都取自己的默认列表（必应只有「每日更新」）。
            s.cats.iter().position(|c| c.name == "全部").unwrap_or(0) // 执行语句
        } else { // 否则分支
            match s.cats.iter().position(|c| c.name == category) { // 模式匹配分支
                Some(idx) => idx, // 构造有值选项
                None => continue, // 匹配分支处理
            } // 结束代码块
        }; // 结束代码块
        jobs.push((i, cat, search_ids.get(i).copied().flatten())); // 执行语句
    } // 结束代码块
    if jobs.is_empty() { // 条件判断
        return Err("没有站点提供该分类".to_string()); // 返回结果
    } // 结束代码块

    let total_jobs = jobs.len(); // 绑定变量 total_jobs
    let (tx, rx) = channel(); // 解构绑定变量
    for (i, cat, sid) in jobs { // 遍历循环
        let tx = tx.clone(); // 绑定变量 tx
        let kw = kw.clone(); // 绑定变量 kw
        thread::spawn(move || { // 字段/参数 thread
            let r = fetch(i, cat, page, &kw, sid, res); // 绑定变量 r
            let _ = tx.send((i, r)); // 绑定变量 _
        }); // 结束代码块
    } // 结束代码块
    drop(tx); // 调用 drop

    // 汇总请求最多等待 50 秒：某个站点卡住时仍能显示其它站点的结果。
    let deadline = std::time::Instant::now() + Duration::from_secs(50); // 绑定变量 deadline
    let mut results: Vec<(usize, Result<Page, String>)> = Vec::new(); // 声明可变变量 results
    while results.len() < total_jobs { // 条件循环
        let left = deadline.saturating_duration_since(std::time::Instant::now()); // 绑定变量 left
        if left.is_zero() { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        match rx.recv_timeout(left) { // 模式匹配分支
            Ok(v) => results.push(v), // 返回成功结果
            Err(_) => break, // 返回错误结果
        } // 结束代码块
    } // 结束代码块
    results.sort_by_key(|(i, _)| *i); // 执行语句

    let mut search_ids_out = vec![None; SOURCES.len()]; // 声明可变变量 search_ids_out
    let mut queues: Vec<VecDeque<Item>> = (0..SOURCES.len()).map(|_| VecDeque::new()).collect(); // 声明可变变量 queues
    let mut failed = Vec::new(); // 声明可变变量 failed
    let mut errors = Vec::new(); // 声明可变变量 errors
    let mut success = 0usize; // 声明可变变量 success
    let mut total_pages = 1u32; // 声明可变变量 total_pages
    let mut has_more = false; // 声明可变变量 has_more
    for (i, r) in results { // 遍历循环
        match r { // 模式匹配分支
            Ok(p) => { // 返回成功结果
                success += 1; // 执行语句
                search_ids_out[i] = p.search_id; // 赋值 search_ids_out[i]
                queues[i] = p.items.into(); // 赋值 queues[i]
                total_pages = total_pages.max(p.total_pages.max(1)); // 赋值 total_pages
                has_more |= p.has_more; // 执行语句
            } // 结束代码块
            Err(e) => { // 返回错误结果
                failed.push(i); // 执行语句
                errors.push(e); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    if success == 0 { // 条件判断
        return Err(if errors.is_empty() { // 返回结果
            "汇总查询超时".to_string() // 执行语句
        } else { // 否则分支
            errors.join("；") // 执行语句
        }); // 结束代码块
    } // 结束代码块

    let mut items = Vec::new(); // 声明可变变量 items
    loop { // 持续循环
        let mut pushed = false; // 声明可变变量 pushed
        for q in queues.iter_mut() { // 遍历循环
            if let Some(it) = q.pop_front() { // 模式匹配条件分支
                items.push(it); // 执行语句
                pushed = true; // 赋值 pushed
            } // 结束代码块
        } // 结束代码块
        if !pushed { // 条件判断
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块
    if dynamic { // 条件判断
        items.retain(|it| it.is_video); // 执行语句
    } // 结束代码块
    if res != WebResFilter::All { // 条件判断
        items.retain(|it| it.resolution.matches(res)); // 执行语句
    } // 结束代码块

    Ok(MergedPage { // 返回成功结果
        items, // 传入或列举 items
        page, // 传入或列举 page
        total_pages, // 传入或列举 total_pages
        has_more, // 传入或列举 has_more
        search_ids: search_ids_out, // 字段/参数 search_ids
        failed, // 传入或列举 failed
    }) // 结束代码块
} // 结束代码块

/// 由站点 key 反查下标；未知 key 回落为 0（必应）。
pub fn source_index_by_key(key: &str) -> usize { // 定义公开函数 source_index_by_key
    SOURCES.iter().position(|s| s.key == key).unwrap_or(0) // 执行语句
} // 结束代码块

/// 解析并下载某张壁纸的原图（封面），必要时附带动态壁纸直链。
pub fn full(item: &Item, cache: &Path, prefer: WebResFilter) -> Result<Full, String> { // 定义公开函数 full
    match SOURCES[item.src.min(SOURCES.len() - 1)].key { // 模式匹配分支
        "bing" => crate::provider::bing::full(item, cache, prefer), // 匹配分支处理
        "netbian" => crate::provider::netbian::full(item, cache, prefer), // 匹配分支处理
        "moewalls" => crate::provider::moewalls::full(item, cache, prefer), // 匹配分支处理
        "motionbgs" => crate::provider::motionbgs::full(item, cache, prefer), // 匹配分支处理
        _ => Err("未知站点".to_string()), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 由 URL 生成稳定的缓存文件名（FNV-1a 哈希 + 扩展名）。
pub fn cache_name(url: &str) -> String { // 定义公开函数 cache_name
    let mut h: u64 = 0xcbf2_9ce4_8422_2325; // 声明可变变量 h
    for b in url.as_bytes() { // 遍历循环
        h ^= *b as u64; // 执行语句
        h = h.wrapping_mul(0x0000_0100_0000_01b3); // 赋值 h
    } // 结束代码块
    format!("t{h:016x}.{}", ext_of(url)) // 格式化字符串
} // 结束代码块

/// 缩略图后台下载 + 解码器：把远端 URL 拉取到本地缓存并解码为可上传的纹理数据。
///
/// 与 `crate::wallpaper::thumbs::Thumbnailer` 同一套「请求 / 轮询 / generation」模型，
/// 输入是 URL（带各自的 Referer），并带一个小型磁盘缓存避免重复下载。
pub struct ThumbWorker { // 定义结构体 ThumbWorker
    tx: Sender<(String, String, u64)>, // 字段/参数 tx
    rx: Receiver<(String, u64, Option<Thumb>)>, // 字段/参数 rx
    requested: HashSet<String>, // 字段/参数 requested
    generation: u64, // 字段/参数 generation
    cache_dir: PathBuf, // 字段/参数 cache_dir
} // 结束代码块

impl ThumbWorker { // 实现方法或特征
    pub fn new(cache_dir: PathBuf) -> Self { // 定义公开函数 new
        let (tx, rx_req) = channel::<(String, String, u64)>(); // 解构绑定变量
        let (tx_res, rx) = channel::<(String, u64, Option<Thumb>)>(); // 解构绑定变量
        // 4 个并发线程共享同一请求队列（仅在取任务时短暂加锁），
        // 让整屏缩略图并行下载，明显快于单线程串行。
        const WORKERS: usize = 4; // 定义常量 WORKERS
        let shared = Arc::new(Mutex::new(rx_req)); // 绑定变量 shared
        for _ in 0..WORKERS { // 遍历循环
            let shared = Arc::clone(&shared); // 绑定变量 shared
            let tx_res = tx_res.clone(); // 绑定变量 tx_res
            let dir = cache_dir.clone(); // 绑定变量 dir
            thread::spawn(move || loop { // 字段/参数 thread
                let job = { // 绑定变量 job
                    let guard = match shared.lock() { // 绑定变量 guard
                        Ok(g) => g, // 返回成功结果
                        Err(_) => break, // 返回错误结果
                    }; // 结束代码块
                    match guard.recv() { // 模式匹配分支
                        Ok(j) => j, // 返回成功结果
                        Err(_) => break, // 返回错误结果
                    } // 结束代码块
                }; // 结束代码块
                let (url, referer, gen) = job; // 解构绑定变量
                std::fs::create_dir_all(&dir).ok(); // 字段/参数 std
                let file = dir.join(cache_name(&url)); // 绑定变量 file
                let need = match std::fs::metadata(&file) { // 绑定变量 need
                    Ok(m) => m.len() < 1024, // 返回成功结果
                    Err(_) => true, // 返回错误结果
                }; // 结束代码块
                if need && download_to(&url, &file, &referer).is_err() { // 条件判断
                    let _ = tx_res.send((url, gen, None)); // 绑定变量 _
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let t = thumbs::load_image(&file, thumbs::THUMB_MAX); // 绑定变量 t
                if tx_res.send((url, gen, t)).is_err() { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
            }); // 结束代码块
        } // 结束代码块
        Self { // 构造或分支 Self
            tx, // 传入或列举 tx
            rx, // 传入或列举 rx
            requested: HashSet::new(), // 字段/参数 requested
            generation: 0, // 字段/参数 generation
            cache_dir, // 传入或列举 cache_dir
        } // 结束代码块
    } // 结束代码块

    pub fn cache_dir(&self) -> &Path { // 定义公开函数 cache_dir
        &self.cache_dir // 执行语句
    } // 结束代码块

    pub fn request(&mut self, url: &str, referer: &str) { // 定义公开函数 request
        if self.requested.insert(url.to_string()) { // 条件判断
            let _ = self // 绑定变量 _
                .tx // 调用方法 tx
                .send((url.to_string(), referer.to_string(), self.generation)); // 调用方法 send
        } // 结束代码块
    } // 结束代码块

    pub fn is_requested(&self, url: &str) -> bool { // 定义公开函数 is_requested
        self.requested.contains(url) // 执行语句
    } // 结束代码块

    pub fn forget(&mut self, url: &str) { // 定义公开函数 forget
        self.requested.remove(url); // 执行语句
    } // 结束代码块

    /// 切换列表时调用：丢弃之前排队的缩略图结果。
    pub fn reset(&mut self) { // 定义公开函数 reset
        self.requested.clear(); // 执行语句
        self.generation = self.generation.wrapping_add(1); // 赋值 self.generation
    } // 结束代码块

    pub fn poll(&mut self) -> Vec<(String, Option<Thumb>)> { // 定义公开函数 poll
        let mut v = Vec::new(); // 声明可变变量 v
        while let Ok((url, gen, t)) = self.rx.try_recv() { // 模式匹配循环
            if gen == self.generation { // 条件判断
                v.push((url, t)); // 执行语句
            } // 结束代码块
        } // 结束代码块
        v // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn sources_are_ordered_with_bing_first() { // 定义函数 sources_are_ordered_with_bing_first
        assert_eq!(SOURCES[SRC_BING].key, "bing"); // 断言校验结果
        assert_eq!(SOURCES[SRC_NETBIAN].key, "netbian"); // 断言校验结果
        assert_eq!(SOURCES[SRC_MOEWALLS].key, "moewalls"); // 断言校验结果
        assert_eq!(SOURCES[SRC_MOTIONBGS].key, "motionbgs"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn merged_categories_starts_with_all_and_has_no_duplicates() { // 定义函数 merged_categories_starts_with_all_and_has_no_duplicates
        for dynamic in [false, true] { // 遍历循环
            let cats = merged_categories(dynamic); // 绑定变量 cats
            assert_eq!(cats.first().copied(), Some("全部")); // 断言校验结果
            let mut seen = HashSet::new(); // 声明可变变量 seen
            for c in &cats { // 遍历循环
                assert!(seen.insert(*c), "分类重复：{c}"); // 断言校验结果
            } // 结束代码块
            if dynamic { // 条件判断
                assert!(cats.contains(&"动漫")); // 断言校验结果
            } else { // 否则分支
                assert!(cats.contains(&"4K动漫")); // 断言校验结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn merged_categories_for_hides_4k_only_in_1080p() { // 定义函数 merged_categories_for_hides_4k_only_in_1080p
        let s1080 = merged_categories_for(false, WebResFilter::P1080); // 绑定变量 s1080
        assert_eq!(s1080.first().copied(), Some("全部")); // 断言校验结果
        assert!(!s1080 // 断言校验结果
            .iter() // 调用方法 iter
            .any(|c| c.starts_with("4K") || c.starts_with("5K"))); // 调用方法 any

        let d1080 = merged_categories_for(true, WebResFilter::P1080); // 绑定变量 d1080
        assert_eq!(d1080.first().copied(), Some("全部")); // 断言校验结果
        assert!(!d1080.contains(&"4K")); // 断言校验结果
        assert!(d1080.contains(&"动漫")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn item_uid_keeps_sources_apart() { // 定义函数 item_uid_keeps_sources_apart
        let item = |src, id| Item { // 绑定变量 item
            id, // 传入或列举 id
            title: String::new(), // 字段/参数 title
            thumb: String::new(), // 字段/参数 thumb
            page: String::new(), // 字段/参数 page
            src, // 传入或列举 src
            full_url: None, // 字段/参数 full_url
            full_url_1080: None, // 字段/参数 full_url_1080
            video_url: None, // 字段/参数 video_url
            video_url_4k: None, // 字段/参数 video_url_4k
            is_video: false, // 字段/参数 is_video
            resolution: ResolutionTag::Unknown, // 字段/参数 resolution
        }; // 结束代码块
        assert_ne!(item(SRC_BING, 42).uid(), item(SRC_NETBIAN, 42).uid()); // 断言校验结果
        assert_eq!(item(SRC_BING, 42).uid(), item(SRC_BING, 42).uid()); // 断言校验结果
    } // 结束代码块

    /// 真实联网冒烟测试（默认忽略）。运行：
    /// `cargo test fetch_all_live_smoke -- --ignored --nocapture`（中文说明：测试）
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn fetch_all_live_smoke() { // 定义函数 fetch_all_live_smoke
        let ids = vec![None; SOURCES.len()]; // 绑定变量 ids
        let search = // 绑定变量 search
            fetch_all(1, "风景", "全部", &ids, false, WebResFilter::All).expect("静态汇总搜索"); // 调用 fetch_all
        assert!(!search.items.is_empty()); // 断言校验结果
        println!( // 输出控制台信息
            "汇总搜索：本页 {} 张，失败站点 {:?}", // 执行语句
            search.items.len(), // 执行语句
            search.failed // 执行语句
        ); // 执行语句
        let cats = merged_categories(true); // 绑定变量 cats
        let anime = cats.iter().position(|c| *c == "动漫").expect("动漫分类"); // 绑定变量 anime
        let p = fetch_all(1, "", cats[anime], &ids, true, WebResFilter::All).expect("动态分类汇总"); // 绑定变量 p
        assert!(!p.items.is_empty()); // 断言校验结果
        println!( // 输出控制台信息
            "动漫分类：本页 {} 张，失败站点 {:?}", // 执行语句
            p.items.len(), // 执行语句
            p.failed // 执行语句
        ); // 执行语句
        let all = fetch_all(1, "", "全部", &ids, true, WebResFilter::All).expect("动态全部汇总"); // 绑定变量 all
        assert!( // 断言校验结果
            all.items.iter().all(|it| it.is_video), // 执行语句
            "动态分类混入静态条目" // 执行语句
        ); // 执行语句
        println!( // 输出控制台信息
            "动态全部：本页 {} 张，失败站点 {:?}", // 执行语句
            all.items.len(), // 执行语句
            all.failed // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn urlencode_encodes_cjk_as_utf8() { // 定义函数 urlencode_encodes_cjk_as_utf8
        assert_eq!(urlencode("风景"), "%E9%A3%8E%E6%99%AF"); // 断言校验结果
        assert_eq!(urlencode("a b"), "a%20b"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn ext_of_handles_query_strings() { // 定义函数 ext_of_handles_query_strings
        assert_eq!(ext_of("https://a/b/c.jpg"), "jpg"); // 断言校验结果
        assert_eq!(ext_of("https://a/b/c.3840x2160.jpg?x=1&y=2"), "jpg"); // 断言校验结果
        assert_eq!(ext_of("https://a/b/c.mp4"), "mp4"); // 断言校验结果
        assert_eq!(ext_of("https://a/b/c"), "jpg"); // 断言校验结果
        assert_eq!(ext_of("https://a/b/c.superlongextension"), "superlon"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn remote_urls_must_be_https_and_public() { // 定义函数 remote_urls_must_be_https_and_public
        assert!(super::validate_remote_url("https://pic.netbian.com/uploads/a.jpg").is_ok()); // 断言校验结果
        for raw in [ // 遍历循环
            "http://pic.netbian.com/a.jpg", // 执行语句
            "https://localhost/a.jpg", // 执行语句
            "https://127.0.0.1/a.jpg", // 执行语句
            "https://[::1]/a.jpg", // 执行语句
            "https://user:pass@example.com/a.jpg", // 执行语句
            "file:///C:/Windows/win.ini", // 执行语句
        ] { // 执行语句
            assert!(super::validate_remote_url(raw).is_err(), "{raw}"); // 断言校验结果
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn max_number_after_picks_largest() { // 定义函数 max_number_after_picks_largest
        let html = // 绑定变量 html
            r#"<a href="/page/2/">2</a><a href="/page/313/">313</a><a href="/page/4/">4</a>"#; // 执行语句
        assert_eq!(max_number_after(html, "/page/"), 313); // 断言校验结果
    } // 结束代码块
} // 结束代码块
