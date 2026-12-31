//! 网上壁纸库：统一的多站点客户端。
//!
//! 一个界面同时对接四个真实站点，每个站点都走各自站点真实的 HTTP 接口：
//! - **微软必应每日壁纸**（`bing.ioliu.cn`，JSON API + 反爬挑战令牌）
//! - **彼岸图网 4K**（`pic.netbian.com`，栏目/搜索 + 详情页原图直链）
//! - **MoeWalls**（`moewalls.com`，WordPress 列表 + 详情页下载令牌 -> MP4）
//! - **MotionBGs**（`motionbgs.com`，服务端渲染列表 + 直链下载 MP4）
//!
//! 站点顺序即 `Item::src`（见 `SRC_*` 常量），UI 依赖该顺序。

use crate::application::service::wallpaper::thumbs::{self, Thumb};
pub use crate::infrastructure::config::{ResolutionTag, WebResFilter};
use std::collections::{HashSet, VecDeque};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;
use url::{Host, Url};

pub const SRC_BING: usize = 0;
pub const SRC_NETBIAN: usize = 1;
pub const SRC_MOEWALLS: usize = 2;
pub const SRC_MOTIONBGS: usize = 3;

/// 单个网络下载的硬上限：阻止错误页面 / 恶意响应把磁盘写满。
/// 512 MiB 足够容纳 4K 动态壁纸 MP4，又远小于老机器的可用磁盘。
const MAX_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;
/// 单页 HTML 上限，避免站点异常或恶意响应把整个页面读进内存。
const MAX_PAGE_BYTES: usize = 8 * 1024 * 1024;
const MAX_REMOTE_URL_LEN: usize = 8192;
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// 一个分类（或站点栏目）导航项；`path` 为空表示「全部/最新」。
pub struct Category {
    pub name: &'static str,
    pub path: &'static str,
}

/// 一个壁纸站点。
pub struct Source {
    /// 稳定短标识（用于保存目录名）。
    pub key: &'static str,
    /// 中文/英文展示名。
    pub name: &'static str,
    /// 站点域名（展示用）。
    pub host: &'static str,
    /// 请求时携带的 `Referer`（部分站点有防盗链）。
    pub referer: &'static str,
    /// 站点特点小标签。
    pub tag: &'static str,
    /// 该站内容是否为动态壁纸（mp4）。
    pub video: bool,
    /// 分类列表。
    pub cats: &'static [Category],
}

/// 站点顺序固定，`Item::src` 即此数组下标；**必应排第一**。
pub const SOURCES: &[Source] = &[
    Source {
        key: "bing",
        name: "微软必应每日壁纸",
        host: "bing.ioliu.cn",
        referer: "https://bing.ioliu.cn/",
        tag: "4K 每日更新",
        video: false,
        cats: crate::infrastructure::provider::bing::CATEGORIES,
    },
    Source {
        key: "netbian",
        name: "彼岸图网",
        host: "pic.netbian.com",
        referer: "https://pic.netbian.com/",
        tag: "4K / 8K 高清",
        video: false,
        cats: crate::infrastructure::provider::netbian::CATEGORIES,
    },
    Source {
        key: "moewalls",
        name: "MoeWalls",
        host: "moewalls.com",
        referer: "https://moewalls.com/",
        tag: "动态壁纸 MP4",
        video: true,
        cats: crate::infrastructure::provider::moewalls::CATEGORIES,
    },
    Source {
        key: "motionbgs",
        name: "MotionBGs",
        host: "motionbgs.com",
        referer: "https://motionbgs.com/",
        tag: "动态壁纸 MP4",
        video: true,
        cats: crate::infrastructure::provider::motionbgs::CATEGORIES,
    },
];

/// 列表中的一张壁纸（轻量，用于网格展示）。
#[derive(Clone, Debug)]
pub struct Item {
    /// 站点内稳定的数字 id（用于预览/缓存键）。
    pub id: u32,
    pub title: String,
    /// 缩略图绝对地址（网格用）。
    pub thumb: String,
    /// 详情页绝对地址。
    pub page: String,
    /// 所属站点下标。
    pub src: usize,
    /// 已知的原图（封面 / 4K）直链；未知时由 `full()` 现取。
    pub full_url: Option<String>,
    /// 已知的 1080P 静态原图直链。
    pub full_url_1080: Option<String>,
    /// 已知的动态壁纸直链（mp4 / 1080P）。
    pub video_url: Option<String>,
    /// 已知的 4K 动态壁纸直链（mp4）。
    pub video_url_4k: Option<String>,
    /// 该条目是否为动态壁纸（列表阶段即可判定）。
    pub is_video: bool,
    /// 该条目的清晰度标记（1080P / 2K / 4K / 双版本 / 未知）。
    pub resolution: ResolutionTag,
}

impl Item {
    /// 跨站点稳定的唯一键：高 32 位是站点下标，低 32 位是站点内 id。
    ///
    /// 汇总查询会把多个站点的条目混在同一个网格里，而不同站点的数字 id
    /// 可能重复；预览 / 原图缓存等按条目索引的状态必须用这个键。
    pub fn uid(&self) -> u64 {
        ((self.src as u64) << 32) | self.id as u64
    }
}

/// 一页列表结果。
#[derive(Clone, Debug)]
pub struct Page {
    pub items: Vec<Item>,
    /// 当前页（1 基）。
    pub page: u32,
    /// 总页数；0 表示未知（部分站点只提供「下一页」）。
    pub total_pages: u32,
    /// 是否还有下一页。
    pub has_more: bool,
    /// 关键词搜索的结果 id（彼岸图网翻页用）；其它站点为 `None`。
    pub search_id: Option<u32>,
}

/// 汇总查询的一页结果：所有可访问站点的条目按站点轮询交错合并。
#[derive(Clone, Debug)]
pub struct MergedPage {
    pub items: Vec<Item>,
    pub page: u32,
    pub total_pages: u32,
    pub has_more: bool,
    /// 各站点的搜索 id（仅供彼岸图网这类需要结果 id 才能翻页的站点使用）。
    pub search_ids: Vec<Option<u32>>,
    /// 本次请求失败的站点下标。
    pub failed: Vec<usize>,
}

/// 一张已下载到本地的原图（+ 可选的动态壁纸直链）。
#[derive(Clone, Debug)]
pub struct Full {
    pub id: u32,
    /// 所属站点下标。
    pub src: usize,
    pub title: String,
    /// 原图（封面）直链。
    pub url: String,
    /// 本地缓存文件路径。
    pub path: PathBuf,
    /// 动态壁纸（mp4）直链（按当前清晰度偏好选定）。
    pub video: Option<String>,
    /// 动态壁纸保存时的文件名。
    pub video_name: Option<String>,
    /// 清晰度标记。
    pub resolution: ResolutionTag,
    /// 4K 静态原图直链（若提供）。
    pub url_4k: Option<String>,
    /// 1080P 静态原图直链（若提供）。
    pub url_1080: Option<String>,
    /// 4K 动态壁纸 MP4 直链（若提供）。
    pub video_4k: Option<String>,
    /// 1080P 动态壁纸 MP4 直链（若提供）。
    pub video_1080: Option<String>,
}

/// 统一 UA。
pub const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
    (KHTML, like Gecko) Chrome/124.0 Safari/537.36";

/// 浏览器式 `Accept`：部分站点（含百度 WAF 后的彼岸图网）会按请求头判定是否为脚本。
pub const ACCEPT_HTML: &str =
    "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8";
/// 浏览器式 `Accept-Language`。
pub const ACCEPT_LANG: &str = "zh-CN,zh;q=0.9,en;q=0.8";

/// 全站共享的 HTTP agent。
///
/// 关键：复用**同一个**底层 `ureq::Agent`（克隆共享 Arc 状态），让站点下发的
/// Cookie 在同一会话内持久化、连接池复用。彼岸图网坐落在百度 WAF 之后，首包会
/// 下发 `abymg_id` 等令牌；旧实现每次请求都新建 agent，令牌无法回传，后续请求
/// 常被拦截，表现为「接口访问不通」。共享 agent 后即可稳定浏览。
pub fn agent() -> ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT
        .get_or_init(|| {
            ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(10))
                .timeout_read(Duration::from_secs(45))
                .user_agent(UA)
                .build()
        })
        .clone()
}

/// GET 文本（带 Referer 与浏览器式请求头），失败自动重试 3 次（线性退避）。
pub fn get_text(url: &str, referer: &str) -> Result<String, String> {
    validate_remote_url(url)?;
    let mut last = String::new();
    for attempt in 0..3u64 {
        match agent()
            .get(url)
            .set("Referer", referer)
            .set("Accept", ACCEPT_HTML)
            .set("Accept-Language", ACCEPT_LANG)
            .call()
        {
            Ok(resp) => {
                let mut text = String::new();
                let read = resp
                    .into_reader()
                    .take(MAX_PAGE_BYTES as u64 + 1)
                    .read_to_string(&mut text)
                    .map_err(|e| format!("读取响应失败：{e}"))?;
                if read > MAX_PAGE_BYTES {
                    return Err(format!(
                        "页面超过 {} MiB 上限，已拒绝",
                        MAX_PAGE_BYTES / 1024 / 1024
                    ));
                }
                return Ok(text);
            }
            Err(e) => last = format!("请求失败：{e}"),
        }
        // 短暂退避后重试（0.3s / 0.6s），避免瞬时抖动直接判定失败。
        std::thread::sleep(Duration::from_millis(300 * (attempt + 1)));
    }
    Err(last)
}

/// 下载任意地址到 `dest`。
///
/// 边读边写临时文件，完成后原子替换目标；这样既不会把整段视频读进内存，
/// 也不会在中断时留下看似完整、实际损坏的半截缓存。
pub fn download_to(url: &str, dest: &Path, referer: &str) -> Result<(), String> {
    validate_remote_url(url)?;
    let resp = agent()
        .get(url)
        .set("Referer", referer)
        .set("Accept", "*/*")
        .set("Accept-Language", ACCEPT_LANG)
        .call()
        .map_err(|e| format!("下载失败：{e}"))?;
    if let Some(length) = resp
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
    {
        if length > MAX_DOWNLOAD_BYTES {
            return Err(format!(
                "文件大小 {} MiB 超过上限 {} MiB，已拒绝",
                length / 1024 / 1024,
                MAX_DOWNLOAD_BYTES / 1024 / 1024
            ));
        }
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建缓存目录失败：{e}"))?;
    }
    let part = temporary_part_path(dest);
    let result = (|| -> Result<(), String> {
        let mut reader = resp.into_reader();
        let mut file =
            std::fs::File::create(&part).map_err(|e| format!("创建缓存临时文件失败：{e}"))?;
        let mut buf = [0u8; 64 * 1024];
        let mut total: u64 = 0;
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| format!("下载中断：{e}"))?;
            if n == 0 {
                break;
            }
            total = total.saturating_add(n as u64);
            if total > MAX_DOWNLOAD_BYTES {
                return Err(format!(
                    "下载超过 {} MiB 上限，已中止",
                    MAX_DOWNLOAD_BYTES / 1024 / 1024
                ));
            }
            file.write_all(&buf[..n])
                .map_err(|e| format!("写入缓存失败：{e}"))?;
        }
        file.flush().map_err(|e| format!("刷新缓存失败：{e}"))?;
        if total < 1024 {
            return Err("下载内容过小，可能被拦截".to_string());
        }
        drop(file);
        commit_part(&part, dest)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}

/// 把同目录临时文件替换为目标；Windows 上目标存在时先删除再改名。
fn commit_part(part: &Path, dest: &Path) -> Result<(), String> {
    if std::fs::rename(part, dest).is_ok() {
        return Ok(());
    }
    if dest.exists() {
        std::fs::remove_file(dest).map_err(|e| format!("替换旧缓存失败：{e}"))?;
    }
    std::fs::rename(part, dest).map_err(|e| format!("保存缓存失败：{e}"))
}

fn temporary_part_path(dest: &Path) -> PathBuf {
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let name = dest
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "download".to_string());
    let dir = dest.parent().unwrap_or_else(|| Path::new("."));
    dir.join(format!(".{name}.{}.{seq}.part", std::process::id()))
}

fn validate_remote_url(raw: &str) -> Result<(), String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > MAX_REMOTE_URL_LEN || raw.chars().any(char::is_control) {
        return Err("下载地址为空、过长或包含控制字符".to_string());
    }
    let url = Url::parse(raw).map_err(|e| format!("下载地址无效：{e}"))?;
    if url.scheme() != "https" {
        return Err("只允许 HTTPS 下载地址".to_string());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("下载地址包含用户凭据，已拒绝".to_string());
    }
    let host = url.host().ok_or_else(|| "下载地址缺少主机名".to_string())?;
    if host_is_local(&host) {
        return Err("下载地址指向本机或内网，已拒绝".to_string());
    }
    Ok(())
}

fn host_is_local(host: &Host<&str>) -> bool {
    match host {
        Host::Domain(name) => {
            let name = name.trim_end_matches('.').to_ascii_lowercase();
            name == "localhost" || name.ends_with(".localhost")
        }
        Host::Ipv4(ip) => {
            ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_broadcast()
        }
        Host::Ipv6(ip) => {
            ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_unique_local()
                || ip.is_unicast_link_local()
        }
    }
}

/// 提取 URL 的扩展名（小写，缺省 `jpg`）。
pub fn ext_of(url: &str) -> String {
    let last = url.rsplit('/').next().unwrap_or("jpg");
    let name = last.split(['?', '&', '#']).next().unwrap_or("jpg");
    let ext = name.rsplit('.').next().unwrap_or("jpg");
    let ext: String = ext
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(8)
        .collect();
    if ext.is_empty() || !name.contains('.') {
        "jpg".to_string()
    } else {
        ext.to_lowercase()
    }
}

/// URL 百分号编码（UTF-8 字节），保留 RFC 3986 unreserved 字符。
pub fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        let c = *b as char;
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~') {
            out.push(c);
        } else {
            out.push('%');
            out.push_str(&format!("{b:02X}"));
        }
    }
    out
}

/// 由字符串生成稳定的 u32 键（FNV-1a）。
pub fn fnv(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in s.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// 把可能为相对地址的 `u` 补全为绝对地址（相对某个站点 `base`）。
pub fn absolute_join(base: &str, u: &str) -> String {
    if u.starts_with("http://") || u.starts_with("https://") {
        u.to_string()
    } else if let Some(rest) = u.strip_prefix("//") {
        format!("https://{rest}")
    } else if u.starts_with('/') {
        format!("{base}{u}")
    } else {
        format!("{base}/{u}")
    }
}

/// 取字符串末尾的十进制数字（无则 0）。
pub fn trailing_num(s: &str) -> u32 {
    let digits: String = s
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    digits.parse().unwrap_or(0)
}

/// 取 `key="..."` 形式属性里引号内的值（`key` 需包含左引号，如 `src="`）。
pub fn attr_after(s: &str, key: &str) -> Option<String> {
    let i = s.find(key)?;
    let rest = &s[i + key.len()..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// 扫描 `marker` 之后紧跟的数字并取最大值（用于推断总页数）。
pub fn max_number_after(s: &str, marker: &str) -> u32 {
    let mut maxn = 0u32;
    let mut idx = 0usize;
    while let Some(rel) = s[idx..].find(marker) {
        let p = idx + rel + marker.len();
        let digits: String = s[p..].chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(n) = digits.parse::<u32>() {
            maxn = maxn.max(n);
        }
        idx = p + digits.len().max(1);
        if idx >= s.len() {
            break;
        }
    }
    maxn
}

/// 浏览/搜索统一入口：`src` 是站点下标，`cat` 是分类下标，`res` 是清晰度筛选。
pub fn fetch(
    src: usize,
    cat: usize,
    page: u32,
    keyword: &str,
    search_id: Option<u32>,
    res: WebResFilter,
) -> Result<Page, String> {
    let s = &SOURCES[src.min(SOURCES.len() - 1)];
    let cat = cat.min(s.cats.len().saturating_sub(1));
    match s.key {
        "bing" => crate::infrastructure::provider::bing::list(page, keyword),
        "netbian" => crate::infrastructure::provider::netbian::list(
            &s.cats[cat].path,
            page,
            keyword,
            search_id,
        ),
        "moewalls" => {
            crate::infrastructure::provider::moewalls::list(&s.cats[cat].path, page, keyword, res)
        }
        "motionbgs" => {
            crate::infrastructure::provider::motionbgs::list(&s.cats[cat].path, page, keyword, res)
        }
        _ => Err("未知站点".to_string()),
    }
}

/// 某一类（静态 / 动态）站点分类的并集（保持首次出现的顺序，「全部」固定在最前）。
///
/// 汇总查询不再让用户选站点，分类切换对应「各站点同名分类」的并集：
/// 例如选「动漫」时，只向提供该分类的站点请求；选「全部」时每个站点
/// 都取自己的默认（最新）列表。
pub fn merged_categories(dynamic: bool) -> Vec<&'static str> {
    merged_categories_for(dynamic, WebResFilter::All)
}

/// 按大类与清晰度筛选返回的分类列表。
///
/// 选中 `1080P` 时隐藏明确只含 4K/5K 的分类（保留「全部」在首位），减少空结果。
pub fn merged_categories_for(dynamic: bool, res: WebResFilter) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for s in SOURCES {
        if s.video != dynamic {
            continue;
        }
        for c in s.cats {
            if res == WebResFilter::P1080
                && (c.name == "4K" || c.name.starts_with("4K") || c.name.starts_with("5K"))
            {
                continue;
            }
            if !out.iter().any(|n| *n == c.name) {
                out.push(c.name);
            }
        }
    }
    if let Some(pos) = out.iter().position(|n| *n == "全部") {
        let all = out.remove(pos);
        out.insert(0, all);
    } else if !out.iter().any(|n| *n == "全部") {
        out.insert(0, "全部");
    }
    out
}

/// 汇总查询：并行请求所有站点同一页，按站点轮询交错合并。
///
/// - `category` 为 [`merged_categories_for`] 中的分类名；「全部」表示每站默认列表。
/// - `keyword` 非空时忽略分类，向所有站点搜索同一个关键词。
/// - `dynamic` 为 `true` 时只查动态壁纸站点，`false` 时只查静态壁纸站点。
/// - `res` 为清晰度筛选（全部 / 4K / 1080P）。
/// - 单个站点失败不会影响其它站点；只有全部失败才返回 `Err`。
pub fn fetch_all(
    page: u32,
    keyword: &str,
    category: &str,
    search_ids: &[Option<u32>],
    dynamic: bool,
    res: WebResFilter,
) -> Result<MergedPage, String> {
    let page = page.max(1);
    let kw = keyword.trim().to_string();
    let mut jobs: Vec<(usize, usize, Option<u32>)> = Vec::new();
    for (i, s) in SOURCES.iter().enumerate() {
        if s.video != dynamic {
            continue;
        }
        let cat = if !kw.is_empty() {
            // 搜索与站点分类无关，统一用每站的第一个分类。
            0
        } else if category == "全部" {
            // 「全部」：每个站点都取自己的默认列表（必应只有「每日更新」）。
            s.cats.iter().position(|c| c.name == "全部").unwrap_or(0)
        } else {
            match s.cats.iter().position(|c| c.name == category) {
                Some(idx) => idx,
                None => continue,
            }
        };
        jobs.push((i, cat, search_ids.get(i).copied().flatten()));
    }
    if jobs.is_empty() {
        return Err("没有站点提供该分类".to_string());
    }

    let total_jobs = jobs.len();
    let (tx, rx) = channel();
    for (i, cat, sid) in jobs {
        let tx = tx.clone();
        let kw = kw.clone();
        thread::spawn(move || {
            let r = fetch(i, cat, page, &kw, sid, res);
            let _ = tx.send((i, r));
        });
    }
    drop(tx);

    // 汇总请求最多等待 50 秒：某个站点卡住时仍能显示其它站点的结果。
    let deadline = std::time::Instant::now() + Duration::from_secs(50);
    let mut results: Vec<(usize, Result<Page, String>)> = Vec::new();
    while results.len() < total_jobs {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            break;
        }
        match rx.recv_timeout(left) {
            Ok(v) => results.push(v),
            Err(_) => break,
        }
    }
    results.sort_by_key(|(i, _)| *i);

    let mut search_ids_out = vec![None; SOURCES.len()];
    let mut queues: Vec<VecDeque<Item>> = (0..SOURCES.len()).map(|_| VecDeque::new()).collect();
    let mut failed = Vec::new();
    let mut errors = Vec::new();
    let mut success = 0usize;
    let mut total_pages = 1u32;
    let mut has_more = false;
    for (i, r) in results {
        match r {
            Ok(p) => {
                success += 1;
                search_ids_out[i] = p.search_id;
                queues[i] = p.items.into();
                total_pages = total_pages.max(p.total_pages.max(1));
                has_more |= p.has_more;
            }
            Err(e) => {
                failed.push(i);
                errors.push(e);
            }
        }
    }
    if success == 0 {
        return Err(if errors.is_empty() {
            "汇总查询超时".to_string()
        } else {
            errors.join("；")
        });
    }

    let mut items = Vec::new();
    loop {
        let mut pushed = false;
        for q in queues.iter_mut() {
            if let Some(it) = q.pop_front() {
                items.push(it);
                pushed = true;
            }
        }
        if !pushed {
            break;
        }
    }
    if dynamic {
        items.retain(|it| it.is_video);
    }
    if res != WebResFilter::All {
        items.retain(|it| it.resolution.matches(res));
    }

    Ok(MergedPage {
        items,
        page,
        total_pages,
        has_more,
        search_ids: search_ids_out,
        failed,
    })
}

/// 由站点 key 反查下标；未知 key 回落为 0（必应）。
pub fn source_index_by_key(key: &str) -> usize {
    SOURCES.iter().position(|s| s.key == key).unwrap_or(0)
}

/// 解析并下载某张壁纸的原图（封面），必要时附带动态壁纸直链。
pub fn full(item: &Item, cache: &Path, prefer: WebResFilter) -> Result<Full, String> {
    match SOURCES[item.src.min(SOURCES.len() - 1)].key {
        "bing" => crate::infrastructure::provider::bing::full(item, cache, prefer),
        "netbian" => crate::infrastructure::provider::netbian::full(item, cache, prefer),
        "moewalls" => crate::infrastructure::provider::moewalls::full(item, cache, prefer),
        "motionbgs" => crate::infrastructure::provider::motionbgs::full(item, cache, prefer),
        _ => Err("未知站点".to_string()),
    }
}

/// 由 URL 生成稳定的缓存文件名（FNV-1a 哈希 + 扩展名）。
pub fn cache_name(url: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in url.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("t{h:016x}.{}", ext_of(url))
}

/// 缩略图后台下载 + 解码器：把远端 URL 拉取到本地缓存并解码为可上传的纹理数据。
///
/// 与 `crate::application::service::wallpaper::thumbs::Thumbnailer` 同一套「请求 / 轮询 / generation」模型，
/// 输入是 URL（带各自的 Referer），并带一个小型磁盘缓存避免重复下载。
pub struct ThumbWorker {
    tx: Sender<(String, String, u64)>,
    rx: Receiver<(String, u64, Option<Thumb>)>,
    requested: HashSet<String>,
    generation: u64,
    cache_dir: PathBuf,
}

impl ThumbWorker {
    pub fn new(cache_dir: PathBuf) -> Self {
        let (tx, rx_req) = channel::<(String, String, u64)>();
        let (tx_res, rx) = channel::<(String, u64, Option<Thumb>)>();
        // 4 个并发线程共享同一请求队列（仅在取任务时短暂加锁），
        // 让整屏缩略图并行下载，明显快于单线程串行。
        const WORKERS: usize = 4;
        let shared = Arc::new(Mutex::new(rx_req));
        for _ in 0..WORKERS {
            let shared = Arc::clone(&shared);
            let tx_res = tx_res.clone();
            let dir = cache_dir.clone();
            thread::spawn(move || loop {
                let job = {
                    let guard = match shared.lock() {
                        Ok(g) => g,
                        Err(_) => break,
                    };
                    match guard.recv() {
                        Ok(j) => j,
                        Err(_) => break,
                    }
                };
                let (url, referer, gen) = job;
                std::fs::create_dir_all(&dir).ok();
                let file = dir.join(cache_name(&url));
                let need = match std::fs::metadata(&file) {
                    Ok(m) => m.len() < 1024,
                    Err(_) => true,
                };
                if need && download_to(&url, &file, &referer).is_err() {
                    let _ = tx_res.send((url, gen, None));
                    continue;
                }
                let t = thumbs::load_image(&file, thumbs::THUMB_MAX);
                if tx_res.send((url, gen, t)).is_err() {
                    break;
                }
            });
        }
        Self {
            tx,
            rx,
            requested: HashSet::new(),
            generation: 0,
            cache_dir,
        }
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    pub fn request(&mut self, url: &str, referer: &str) {
        if self.requested.insert(url.to_string()) {
            let _ = self
                .tx
                .send((url.to_string(), referer.to_string(), self.generation));
        }
    }

    pub fn is_requested(&self, url: &str) -> bool {
        self.requested.contains(url)
    }

    pub fn forget(&mut self, url: &str) {
        self.requested.remove(url);
    }

    /// 切换列表时调用：丢弃之前排队的缩略图结果。
    pub fn reset(&mut self) {
        self.requested.clear();
        self.generation = self.generation.wrapping_add(1);
    }

    pub fn poll(&mut self) -> Vec<(String, Option<Thumb>)> {
        let mut v = Vec::new();
        while let Ok((url, gen, t)) = self.rx.try_recv() {
            if gen == self.generation {
                v.push((url, t));
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_are_ordered_with_bing_first() {
        assert_eq!(SOURCES[SRC_BING].key, "bing");
        assert_eq!(SOURCES[SRC_NETBIAN].key, "netbian");
        assert_eq!(SOURCES[SRC_MOEWALLS].key, "moewalls");
        assert_eq!(SOURCES[SRC_MOTIONBGS].key, "motionbgs");
    }

    #[test]
    fn merged_categories_starts_with_all_and_has_no_duplicates() {
        for dynamic in [false, true] {
            let cats = merged_categories(dynamic);
            assert_eq!(cats.first().copied(), Some("全部"));
            let mut seen = HashSet::new();
            for c in &cats {
                assert!(seen.insert(*c), "分类重复：{c}");
            }
            if dynamic {
                assert!(cats.contains(&"动漫"));
            } else {
                assert!(cats.contains(&"4K动漫"));
            }
        }
    }

    #[test]
    fn merged_categories_for_hides_4k_only_in_1080p() {
        let s1080 = merged_categories_for(false, WebResFilter::P1080);
        assert_eq!(s1080.first().copied(), Some("全部"));
        assert!(!s1080
            .iter()
            .any(|c| c.starts_with("4K") || c.starts_with("5K")));

        let d1080 = merged_categories_for(true, WebResFilter::P1080);
        assert_eq!(d1080.first().copied(), Some("全部"));
        assert!(!d1080.contains(&"4K"));
        assert!(d1080.contains(&"动漫"));
    }

    #[test]
    fn item_uid_keeps_sources_apart() {
        let item = |src, id| Item {
            id,
            title: String::new(),
            thumb: String::new(),
            page: String::new(),
            src,
            full_url: None,
            full_url_1080: None,
            video_url: None,
            video_url_4k: None,
            is_video: false,
            resolution: ResolutionTag::Unknown,
        };
        assert_ne!(item(SRC_BING, 42).uid(), item(SRC_NETBIAN, 42).uid());
        assert_eq!(item(SRC_BING, 42).uid(), item(SRC_BING, 42).uid());
    }

    /// 真实联网冒烟测试（默认忽略）。运行：
    /// `cargo test fetch_all_live_smoke -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn fetch_all_live_smoke() {
        let ids = vec![None; SOURCES.len()];
        let search =
            fetch_all(1, "风景", "全部", &ids, false, WebResFilter::All).expect("静态汇总搜索");
        assert!(!search.items.is_empty());
        println!(
            "汇总搜索：本页 {} 张，失败站点 {:?}",
            search.items.len(),
            search.failed
        );
        let cats = merged_categories(true);
        let anime = cats.iter().position(|c| *c == "动漫").expect("动漫分类");
        let p = fetch_all(1, "", cats[anime], &ids, true, WebResFilter::All).expect("动态分类汇总");
        assert!(!p.items.is_empty());
        println!(
            "动漫分类：本页 {} 张，失败站点 {:?}",
            p.items.len(),
            p.failed
        );
        let all = fetch_all(1, "", "全部", &ids, true, WebResFilter::All).expect("动态全部汇总");
        assert!(
            all.items.iter().all(|it| it.is_video),
            "动态分类混入静态条目"
        );
        println!(
            "动态全部：本页 {} 张，失败站点 {:?}",
            all.items.len(),
            all.failed
        );
    }

    #[test]
    fn urlencode_encodes_cjk_as_utf8() {
        assert_eq!(urlencode("风景"), "%E9%A3%8E%E6%99%AF");
        assert_eq!(urlencode("a b"), "a%20b");
    }

    #[test]
    fn ext_of_handles_query_strings() {
        assert_eq!(ext_of("https://a/b/c.jpg"), "jpg");
        assert_eq!(ext_of("https://a/b/c.3840x2160.jpg?x=1&y=2"), "jpg");
        assert_eq!(ext_of("https://a/b/c.mp4"), "mp4");
        assert_eq!(ext_of("https://a/b/c"), "jpg");
        assert_eq!(ext_of("https://a/b/c.superlongextension"), "superlon");
    }

    #[test]
    fn remote_urls_must_be_https_and_public() {
        assert!(super::validate_remote_url("https://pic.netbian.com/uploads/a.jpg").is_ok());
        for raw in [
            "http://pic.netbian.com/a.jpg",
            "https://localhost/a.jpg",
            "https://127.0.0.1/a.jpg",
            "https://[::1]/a.jpg",
            "https://user:pass@example.com/a.jpg",
            "file:///C:/Windows/win.ini",
        ] {
            assert!(super::validate_remote_url(raw).is_err(), "{raw}");
        }
    }

    #[test]
    fn max_number_after_picks_largest() {
        let html =
            r#"<a href="/page/2/">2</a><a href="/page/313/">313</a><a href="/page/4/">4</a>"#;
        assert_eq!(max_number_after(html, "/page/"), 313);
    }
}
