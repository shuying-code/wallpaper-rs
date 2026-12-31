//! 网上壁纸库客户端 —— 微软必应每日壁纸 4K（`bing.ioliu.cn`，数据源 `cn.bing.com`）。
//!
//! 该站是 SvelteKit 应用，真实接口为：
//! - **列表/搜索**：`GET /api/wallpapers?page=1&pageSize=24[&q=关键词]`。
//! - **反爬挑战**：命中 429(`x-bf-challenge: refresh`) 时先 `GET /api/public/challenge`
//!   取 `{nonce, token}` 与 `bf_vid` Cookie，再带 `x-bf-nonce` / `x-bf-token` /
//!   `x-bf-ts` 头重试。
//! - **原图**：`GET https://cn.bing.com/th?id=<urlbase>_UHD.jpg`（3840x2160）。
//! - **缩略图**：`GET https://cn.bing.com/th?id=<urlbase>_1920x1080.jpg&w=800&h=450`。
//! - **详情页**：`GET /wallpapers/{slug}`。

use crate::infrastructure::provider::websrc::{
    download_to, ext_of, fnv, urlencode, Category, Full, Item, Page, ResolutionTag, WebResFilter,
    SRC_BING,
};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const BASE: &str = "https://bing.ioliu.cn";
pub const REFERER: &str = "https://bing.ioliu.cn/";
/// 图片由微软官方 CDN 提供。
pub const CDN: &str = "https://cn.bing.com";
pub const PAGESIZE: u32 = 24;

/// 必应每日壁纸没有分类，仅「每日更新」一档（搜索框可用关键词）。
pub const CATEGORIES: &[Category] = &[Category {
    name: "每日更新",
    path: "",
}];

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

struct Challenge {
    cookie: String,
    nonce: String,
    token: String,
}

fn challenge(agent: &ureq::Agent) -> Result<Challenge, String> {
    let resp = agent
        .get(&format!("{BASE}/api/public/challenge"))
        .set("Referer", REFERER)
        .call()
        .map_err(|e| format!("挑战请求失败：{e}"))?;
    let cookie = resp
        .header("set-cookie")
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .to_string();
    let body = resp
        .into_string()
        .map_err(|e| format!("读取挑战失败：{e}"))?;
    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("挑战解析失败：{e}"))?;
    let nonce = v
        .get("nonce")
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string();
    let token = v
        .get("token")
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string();
    if nonce.is_empty() || token.is_empty() {
        return Err("挑战令牌为空".to_string());
    }
    Ok(Challenge {
        cookie,
        nonce,
        token,
    })
}

/// 从列表项推断可用的图片地址。
///
/// 站点第 10 页后可能返回新版 Bing Spotlight 条目：其 `urlbase` 是
/// `OBTQ...`，但微软 CDN 不再支持 `_1920x1080.jpg` / `_UHD.jpg` 形式；
/// 这些条目改用 `rs=2&c=1` 加 `w`/`h` 参数请求。旧版 OHR 条目仍走原地址。
fn image_url(urlbase: &str, full: bool) -> Option<String> {
    if urlbase.is_empty() {
        return None;
    }
    if urlbase.starts_with("OHR.") {
        return Some(if full {
            format!("{CDN}/th?id={urlbase}_UHD.jpg")
        } else {
            format!("{CDN}/th?id={urlbase}_1920x1080.jpg&w=800&h=450")
        });
    }
    Some(if full {
        format!("{CDN}/th?id={urlbase}&rs=2&c=1&w=3840&h=2160")
    } else {
        format!("{CDN}/th?id={urlbase}&rs=2&c=1&w=800&h=450")
    })
}

/// 生成 1920×1080（1080P）静态原图地址。
fn image_url_1080(urlbase: &str) -> Option<String> {
    if urlbase.is_empty() {
        return None;
    }
    if urlbase.starts_with("OHR.") {
        Some(format!("{CDN}/th?id={urlbase}_1920x1080.jpg"))
    } else {
        Some(format!("{CDN}/th?id={urlbase}&rs=2&c=1&w=1920&h=1080"))
    }
}

/// 带挑战重试的 API GET。
fn api_get(url: &str) -> Result<String, String> {
    let agent = crate::infrastructure::provider::websrc::agent();
    let mut last = String::new();
    for _ in 0..3 {
        let ch = challenge(&agent)?;
        let ts = now_ms().to_string();
        match agent
            .get(url)
            .set("Referer", REFERER)
            .set("Cookie", &ch.cookie)
            .set("x-bf-nonce", &ch.nonce)
            .set("x-bf-token", &ch.token)
            .set("x-bf-ts", &ts)
            .call()
        {
            Ok(resp) => {
                return resp.into_string().map_err(|e| format!("读取响应失败：{e}"));
            }
            Err(ureq::Error::Status(code, resp)) => {
                last = format!("HTTP {code}");
                if code == 429 {
                    std::thread::sleep(Duration::from_millis(800));
                    continue;
                }
                let body = resp.into_string().unwrap_or_default();
                let snippet: String = body.chars().take(120).collect();
                return Err(format!("接口错误 {code}：{snippet}"));
            }
            Err(e) => return Err(format!("请求失败：{e}")),
        }
    }
    Err(format!("被站点限流（{last}），请稍后再试"))
}

/// 解析 `/api/wallpapers` 的 JSON。
fn parse_page(body: &str, page: u32) -> Result<Page, String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| format!("解析失败：{e}"))?;
    let arr = v
        .get("items")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    let cur = v
        .get("page")
        .and_then(|x| x.as_u64())
        .unwrap_or(page as u64) as u32;
    let size = v
        .get("pageSize")
        .and_then(|x| x.as_u64())
        .unwrap_or(PAGESIZE as u64)
        .max(1) as u32;
    let total = v.get("total").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
    let has_more = v.get("hasMore").and_then(|x| x.as_bool()).unwrap_or(false);
    let total_pages = ((total + size - 1) / size).max(1);
    let items = arr
        .iter()
        .map(|it| {
            let slug = it.get("slug").and_then(|x| x.as_str()).unwrap_or_default();
            let urlbase = it
                .get("urlbase")
                .and_then(|x| x.as_str())
                .unwrap_or_default();
            let title = it
                .get("title")
                .and_then(|x| x.as_str())
                .unwrap_or_default()
                .to_string();
            Item {
                id: fnv(slug),
                title,
                thumb: image_url(urlbase, false).unwrap_or_default(),
                page: format!("{BASE}/wallpapers/{slug}"),
                src: SRC_BING,
                full_url: image_url(urlbase, true),
                full_url_1080: image_url_1080(urlbase),
                video_url: None,
                video_url_4k: None,
                is_video: false,
                resolution: ResolutionTag::Both1080And4k,
            }
        })
        .collect();
    Ok(Page {
        items,
        page: cur.max(1),
        total_pages,
        has_more,
        search_id: None,
    })
}

/// 浏览/搜索第 `page` 页；`keyword` 非空时按关键词搜索。
pub fn list(page: u32, keyword: &str) -> Result<Page, String> {
    let page = page.max(1);
    let kw = keyword.trim();
    let mut url = format!("{BASE}/api/wallpapers?page={page}&pageSize={PAGESIZE}");
    if !kw.is_empty() {
        url.push_str(&format!("&q={}", urlencode(kw)));
    }
    let body = api_get(&url)?;
    parse_page(&body, page)
}

/// 下载必应原图（按 `prefer` 选择 1080P 或 UHD 4K，默认 4K）。
pub fn full(item: &Item, cache: &Path, prefer: WebResFilter) -> Result<Full, String> {
    let use_1080 = prefer == WebResFilter::P1080 && item.full_url_1080.is_some();
    let url = if use_1080 {
        item.full_url_1080.clone()
    } else {
        item.full_url.clone()
    }
    .ok_or_else(|| "缺少原图地址".to_string())?;
    let suffix = if use_1080 { "1080p" } else { "4k" };
    std::fs::create_dir_all(cache).ok();
    let dest = cache.join(format!("bing_{}_{suffix}.{}", item.id, ext_of(&url)));
    let need = match std::fs::metadata(&dest) {
        Ok(m) => m.len() < 1024,
        Err(_) => true,
    };
    if need {
        download_to(&url, &dest, REFERER)?;
    }
    Ok(Full {
        id: item.id,
        src: SRC_BING,
        title: item.title.clone(),
        url,
        path: dest,
        video: None,
        video_name: None,
        resolution: ResolutionTag::Both1080And4k,
        url_4k: item.full_url.clone(),
        url_1080: item.full_url_1080.clone(),
        video_4k: None,
        video_1080: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_spotlight_image_urls() {
        assert_eq!(
            image_url("OBTQ.BT1234", false),
            Some("https://cn.bing.com/th?id=OBTQ.BT1234&rs=2&c=1&w=800&h=450".to_string())
        );
        assert_eq!(
            image_url("OBTQ.BT1234", true),
            Some("https://cn.bing.com/th?id=OBTQ.BT1234&rs=2&c=1&w=3840&h=2160".to_string())
        );
    }

    #[test]
    fn builds_ohr_image_urls() {
        assert_eq!(
            image_url("OHR.Example_ZH-CN1234", false),
            Some(
                "https://cn.bing.com/th?id=OHR.Example_ZH-CN1234_1920x1080.jpg&w=800&h=450"
                    .to_string()
            )
        );
        assert_eq!(
            image_url("OHR.Example_ZH-CN1234", true),
            Some("https://cn.bing.com/th?id=OHR.Example_ZH-CN1234_UHD.jpg".to_string())
        );
    }

    #[test]
    fn builds_1080p_image_urls() {
        assert_eq!(
            image_url_1080("OHR.Example_ZH-CN1234"),
            Some("https://cn.bing.com/th?id=OHR.Example_ZH-CN1234_1920x1080.jpg".to_string())
        );
        assert_eq!(
            image_url_1080("OBTQ.BT1234"),
            Some("https://cn.bing.com/th?id=OBTQ.BT1234&rs=2&c=1&w=1920&h=1080".to_string())
        );
    }

    #[test]
    fn parses_list_json() {
        let body = r#"{"items":[
            {"slug":"abc123","title":"大西洋森林，巴西","urlbase":"OHR.Atlantica_ZH-CN6593995386"},
            {"slug":"def456","title":"A field of poppies","urlbase":"OHR.PoppiesField_EN-GB3947926925"}
        ],"page":2,"pageSize":24,"total":4310,"hasMore":true}"#;
        let p = parse_page(body, 2).unwrap();
        assert_eq!(p.items.len(), 2);
        assert_eq!(p.page, 2);
        assert!(p.has_more);
        assert_eq!(p.total_pages, (4310 + 23) / 24);
        assert_eq!(p.items[0].src, SRC_BING);
        assert_eq!(p.items[0].resolution, ResolutionTag::Both1080And4k);
        assert_eq!(
            p.items[0].thumb,
            "https://cn.bing.com/th?id=OHR.Atlantica_ZH-CN6593995386_1920x1080.jpg&w=800&h=450"
        );
        assert_eq!(
            p.items[0].full_url.as_deref(),
            Some("https://cn.bing.com/th?id=OHR.Atlantica_ZH-CN6593995386_UHD.jpg")
        );
        assert_eq!(
            p.items[0].full_url_1080.as_deref(),
            Some("https://cn.bing.com/th?id=OHR.Atlantica_ZH-CN6593995386_1920x1080.jpg")
        );
        assert_eq!(p.items[0].page, "https://bing.ioliu.cn/wallpapers/abc123");
        assert_eq!(p.items[0].title, "大西洋森林，巴西");
    }

    /// 真实联网冒烟测试（默认忽略）。运行：
    /// `cargo test bing_live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn bing_live_smoke() {
        let p1 = list(1, "").expect("home page");
        assert!(!p1.items.is_empty());
        assert!(p1.total_pages > 1);
        let p2 = list(2, "").expect("page 2");
        assert!(!p2.items.is_empty());
        assert_ne!(p1.items[0].id, p2.items[0].id, "pages differ");
        let s = list(1, "森林").expect("search");
        assert!(!s.items.is_empty());
        println!(
            "bing ok p1={} p2={} total={} search={}",
            p1.items.len(),
            p2.items.len(),
            p1.total_pages,
            s.items.len()
        );
        let dir = std::env::temp_dir().join("wp_bing_live");
        let full = full(&p1.items[0], &dir, WebResFilter::Uhd4k).expect("uhd download");
        let dim = crate::application::service::wallpaper::thumbs::image_dimensions(&full.path);
        let bytes = std::fs::metadata(&full.path).map(|m| m.len()).unwrap_or(0);
        println!("bing uhd {:?} bytes={}", dim, bytes);
        assert_eq!(dim, Some((3840, 2160)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `cargo test bing_live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn bing_live_thumbs() {
        let dir = std::env::temp_dir().join("wp_bing_thumbs_p10");
        let _ = std::fs::remove_dir_all(&dir);
        let p = list(10, "").expect("page 10");
        for (idx, item) in p.items.iter().enumerate() {
            let dest = dir.join(format!("{idx}.jpg"));
            crate::infrastructure::provider::websrc::download_to(&item.thumb, &dest, REFERER)
                .expect("page 10 thumbnail should download");
            let _ = std::fs::remove_file(dest);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
