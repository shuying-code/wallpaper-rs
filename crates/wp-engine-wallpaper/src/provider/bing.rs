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

use crate::provider::websrc::{ // 引入模块 crate::provider::websrc::
    download_to, ext_of, fnv, urlencode, Category, Full, Item, Page, ResolutionTag, WebResFilter, // 执行语句
    SRC_BING, // 构造或分支 SRC_BING
}; // 结束代码块
use std::path::Path; // 引入模块 std::path::Path
use std::time::{Duration, SystemTime, UNIX_EPOCH}; // 引入模块 std::time::

pub const BASE: &str = "https://bing.ioliu.cn"; // 定义常量 BASE
pub const REFERER: &str = "https://bing.ioliu.cn/"; // 定义常量 REFERER
/// 图片由微软官方 CDN 提供。
pub const CDN: &str = "https://cn.bing.com"; // 定义常量 CDN
pub const PAGESIZE: u32 = 24; // 定义常量 PAGESIZE

/// 必应每日壁纸没有分类，仅「每日更新」一档（搜索框可用关键词）。
pub const CATEGORIES: &[Category] = &[Category { // 定义常量 CATEGORIES
    name: "每日更新", // 字段/参数 name
    path: "", // 字段/参数 path
}]; // 执行语句

fn now_ms() -> u128 { // 定义函数 now_ms
    SystemTime::now() // 执行语句
        .duration_since(UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_millis()) // 映射转换值
        .unwrap_or(0) // 调用方法 unwrap_or
} // 结束代码块

struct Challenge { // 定义结构体 Challenge
    cookie: String, // 字段/参数 cookie
    nonce: String, // 字段/参数 nonce
    token: String, // 字段/参数 token
} // 结束代码块

fn challenge(agent: &ureq::Agent) -> Result<Challenge, String> { // 定义函数 challenge
    let resp = agent // 绑定变量 resp
        .get(&format!("{BASE}/api/public/challenge")) // 调用方法 get
        .set("Referer", REFERER) // 调用方法 set
        .call() // 调用方法 call
        .map_err(|e| format!("挑战请求失败：{e}"))?; // 错误处理与转换
    let cookie = resp // 绑定变量 cookie
        .header("set-cookie") // 调用方法 header
        .unwrap_or("") // 调用方法 unwrap_or
        .split(';') // 调用方法 split
        .next() // 调用方法 next
        .unwrap_or("") // 调用方法 unwrap_or
        .to_string(); // 类型/字符串转换
    let body = resp // 绑定变量 body
        .into_string() // 调用方法 into_string
        .map_err(|e| format!("读取挑战失败：{e}"))?; // 错误处理与转换
    let v: serde_json::Value = // 绑定变量 v
        serde_json::from_str(&body).map_err(|e| format!("挑战解析失败：{e}"))?; // 字段/参数 serde_json
    let nonce = v // 绑定变量 nonce
        .get("nonce") // 调用方法 get
        .and_then(|x| x.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    let token = v // 绑定变量 token
        .get("token") // 调用方法 get
        .and_then(|x| x.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    if nonce.is_empty() || token.is_empty() { // 条件判断
        return Err("挑战令牌为空".to_string()); // 返回结果
    } // 结束代码块
    Ok(Challenge { // 返回成功结果
        cookie, // 传入或列举 cookie
        nonce, // 传入或列举 nonce
        token, // 传入或列举 token
    }) // 结束代码块
} // 结束代码块

/// 从列表项推断可用的图片地址。
///
/// 站点第 10 页后可能返回新版 Bing Spotlight 条目：其 `urlbase` 是
/// `OBTQ...`，但微软 CDN 不再支持 `_1920x1080.jpg` / `_UHD.jpg` 形式；
/// 这些条目改用 `rs=2&c=1` 加 `w`/`h` 参数请求。旧版 OHR 条目仍走原地址。
fn image_url(urlbase: &str, full: bool) -> Option<String> { // 定义函数 image_url
    if urlbase.is_empty() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    if urlbase.starts_with("OHR.") { // 条件判断
        return Some(if full { // 返回结果
            format!("{CDN}/th?id={urlbase}_UHD.jpg") // 格式化字符串
        } else { // 否则分支
            format!("{CDN}/th?id={urlbase}_1920x1080.jpg&w=800&h=450") // 格式化字符串
        }); // 结束代码块
    } // 结束代码块
    Some(if full { // 构造有值选项
        format!("{CDN}/th?id={urlbase}&rs=2&c=1&w=3840&h=2160") // 格式化字符串
    } else { // 否则分支
        format!("{CDN}/th?id={urlbase}&rs=2&c=1&w=800&h=450") // 格式化字符串
    }) // 结束代码块
} // 结束代码块

/// 生成 1920×1080（1080P）静态原图地址。
fn image_url_1080(urlbase: &str) -> Option<String> { // 定义函数 image_url_1080
    if urlbase.is_empty() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    if urlbase.starts_with("OHR.") { // 条件判断
        Some(format!("{CDN}/th?id={urlbase}_1920x1080.jpg")) // 构造有值选项
    } else { // 否则分支
        Some(format!("{CDN}/th?id={urlbase}&rs=2&c=1&w=1920&h=1080")) // 构造有值选项
    } // 结束代码块
} // 结束代码块

/// 带挑战重试的 API GET。
fn api_get(url: &str) -> Result<String, String> { // 定义函数 api_get
    let agent = crate::provider::websrc::agent(); // 绑定变量 agent
    let mut last = String::new(); // 声明可变变量 last
    for _ in 0..3 { // 遍历循环
        let ch = challenge(&agent)?; // 绑定变量 ch
        let ts = now_ms().to_string(); // 绑定变量 ts
        match agent // 模式匹配分支
            .get(url) // 调用方法 get
            .set("Referer", REFERER) // 调用方法 set
            .set("Cookie", &ch.cookie) // 调用方法 set
            .set("x-bf-nonce", &ch.nonce) // 调用方法 set
            .set("x-bf-token", &ch.token) // 调用方法 set
            .set("x-bf-ts", &ts) // 调用方法 set
            .call() // 调用方法 call
        { // 开始代码块
            Ok(resp) => { // 返回成功结果
                return resp.into_string().map_err(|e| format!("读取响应失败：{e}")); // 返回结果
            } // 结束代码块
            Err(ureq::Error::Status(code, resp)) => { // 返回错误结果
                last = format!("HTTP {code}"); // 赋值 last
                if code == 429 { // 条件判断
                    std::thread::sleep(Duration::from_millis(800)); // 字段/参数 std
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let body = resp.into_string().unwrap_or_default(); // 绑定变量 body
                let snippet: String = body.chars().take(120).collect(); // 绑定变量 snippet
                return Err(format!("接口错误 {code}：{snippet}")); // 返回结果
            } // 结束代码块
            Err(e) => return Err(format!("请求失败：{e}")), // 返回错误结果
        } // 结束代码块
    } // 结束代码块
    Err(format!("被站点限流（{last}），请稍后再试")) // 返回错误结果
} // 结束代码块

/// 解析 `/api/wallpapers` 的 JSON。
fn parse_page(body: &str, page: u32) -> Result<Page, String> { // 定义函数 parse_page
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| format!("解析失败：{e}"))?; // 绑定变量 v
    let arr = v // 绑定变量 arr
        .get("items") // 调用方法 get
        .and_then(|x| x.as_array()) // 映射转换值
        .cloned() // 调用方法 cloned
        .unwrap_or_default(); // 调用方法 unwrap_or_default
    let cur = v // 绑定变量 cur
        .get("page") // 调用方法 get
        .and_then(|x| x.as_u64()) // 映射转换值
        .unwrap_or(page as u64) as u32; // 调用方法 unwrap_or
    let size = v // 绑定变量 size
        .get("pageSize") // 调用方法 get
        .and_then(|x| x.as_u64()) // 映射转换值
        .unwrap_or(PAGESIZE as u64) // 调用方法 unwrap_or
        .max(1) as u32; // 调用方法 max
    let total = v.get("total").and_then(|x| x.as_u64()).unwrap_or(0) as u32; // 绑定变量 total
    let has_more = v.get("hasMore").and_then(|x| x.as_bool()).unwrap_or(false); // 绑定变量 has_more
    let total_pages = ((total + size - 1) / size).max(1); // 绑定变量 total_pages
    let items = arr // 绑定变量 items
        .iter() // 调用方法 iter
        .map(|it| { // 映射转换值
            let slug = it.get("slug").and_then(|x| x.as_str()).unwrap_or_default(); // 绑定变量 slug
            let urlbase = it // 绑定变量 urlbase
                .get("urlbase") // 调用方法 get
                .and_then(|x| x.as_str()) // 映射转换值
                .unwrap_or_default(); // 调用方法 unwrap_or_default
            let title = it // 绑定变量 title
                .get("title") // 调用方法 get
                .and_then(|x| x.as_str()) // 映射转换值
                .unwrap_or_default() // 调用方法 unwrap_or_default
                .to_string(); // 类型/字符串转换
            Item { // 构造或分支 Item
                id: fnv(slug), // 字段/参数 id
                title, // 传入或列举 title
                thumb: image_url(urlbase, false).unwrap_or_default(), // 字段/参数 thumb
                page: format!("{BASE}/wallpapers/{slug}"), // 字段/参数 page
                src: SRC_BING, // 字段/参数 src
                full_url: image_url(urlbase, true), // 字段/参数 full_url
                full_url_1080: image_url_1080(urlbase), // 字段/参数 full_url_1080
                video_url: None, // 字段/参数 video_url
                video_url_4k: None, // 字段/参数 video_url_4k
                is_video: false, // 字段/参数 is_video
                resolution: ResolutionTag::Both1080And4k, // 字段/参数 resolution
            } // 结束代码块
        }) // 结束代码块
        .collect(); // 收集为集合
    Ok(Page { // 返回成功结果
        items, // 传入或列举 items
        page: cur.max(1), // 字段/参数 page
        total_pages, // 传入或列举 total_pages
        has_more, // 传入或列举 has_more
        search_id: None, // 字段/参数 search_id
    }) // 结束代码块
} // 结束代码块

/// 浏览/搜索第 `page` 页；`keyword` 非空时按关键词搜索。
pub fn list(page: u32, keyword: &str) -> Result<Page, String> { // 定义公开函数 list
    let page = page.max(1); // 绑定变量 page
    let kw = keyword.trim(); // 绑定变量 kw
    let mut url = format!("{BASE}/api/wallpapers?page={page}&pageSize={PAGESIZE}"); // 声明可变变量 url
    if !kw.is_empty() { // 条件判断
        url.push_str(&format!("&q={}", urlencode(kw))); // 执行语句
    } // 结束代码块
    let body = api_get(&url)?; // 绑定变量 body
    parse_page(&body, page) // 调用 parse_page
} // 结束代码块

/// 下载必应原图（按 `prefer` 选择 1080P 或 UHD 4K，默认 4K）。
pub fn full(item: &Item, cache: &Path, prefer: WebResFilter) -> Result<Full, String> { // 定义公开函数 full
    let use_1080 = prefer == WebResFilter::P1080 && item.full_url_1080.is_some(); // 绑定变量 use_1080
    let url = if use_1080 { // 绑定变量 url
        item.full_url_1080.clone() // 执行语句
    } else { // 否则分支
        item.full_url.clone() // 执行语句
    } // 结束代码块
    .ok_or_else(|| "缺少原图地址".to_string())?; // 错误处理与转换
    let suffix = if use_1080 { "1080p" } else { "4k" }; // 绑定变量 suffix
    std::fs::create_dir_all(cache).ok(); // 字段/参数 std
    let dest = cache.join(format!("bing_{}_{suffix}.{}", item.id, ext_of(&url))); // 绑定变量 dest
    let need = match std::fs::metadata(&dest) { // 绑定变量 need
        Ok(m) => m.len() < 1024, // 返回成功结果
        Err(_) => true, // 返回错误结果
    }; // 结束代码块
    if need { // 条件判断
        download_to(&url, &dest, REFERER)?; // 调用 download_to
    } // 结束代码块
    Ok(Full { // 返回成功结果
        id: item.id, // 字段/参数 id
        src: SRC_BING, // 字段/参数 src
        title: item.title.clone(), // 字段/参数 title
        url, // 传入或列举 url
        path: dest, // 字段/参数 path
        video: None, // 字段/参数 video
        video_name: None, // 字段/参数 video_name
        resolution: ResolutionTag::Both1080And4k, // 字段/参数 resolution
        url_4k: item.full_url.clone(), // 字段/参数 url_4k
        url_1080: item.full_url_1080.clone(), // 字段/参数 url_1080
        video_4k: None, // 字段/参数 video_4k
        video_1080: None, // 字段/参数 video_1080
    }) // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn builds_spotlight_image_urls() { // 定义函数 builds_spotlight_image_urls
        assert_eq!( // 断言校验结果
            image_url("OBTQ.BT1234", false), // 调用 image_url
            Some("https://cn.bing.com/th?id=OBTQ.BT1234&rs=2&c=1&w=800&h=450".to_string()) // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            image_url("OBTQ.BT1234", true), // 调用 image_url
            Some("https://cn.bing.com/th?id=OBTQ.BT1234&rs=2&c=1&w=3840&h=2160".to_string()) // 构造有值选项
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn builds_ohr_image_urls() { // 定义函数 builds_ohr_image_urls
        assert_eq!( // 断言校验结果
            image_url("OHR.Example_ZH-CN1234", false), // 调用 image_url
            Some( // 构造有值选项
                "https://cn.bing.com/th?id=OHR.Example_ZH-CN1234_1920x1080.jpg&w=800&h=450" // 执行语句
                    .to_string() // 类型/字符串转换
            ) // 结束代码块
        ); // 执行语句
        assert_eq!( // 断言校验结果
            image_url("OHR.Example_ZH-CN1234", true), // 调用 image_url
            Some("https://cn.bing.com/th?id=OHR.Example_ZH-CN1234_UHD.jpg".to_string()) // 构造有值选项
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn builds_1080p_image_urls() { // 定义函数 builds_1080p_image_urls
        assert_eq!( // 断言校验结果
            image_url_1080("OHR.Example_ZH-CN1234"), // 调用 image_url_1080
            Some("https://cn.bing.com/th?id=OHR.Example_ZH-CN1234_1920x1080.jpg".to_string()) // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            image_url_1080("OBTQ.BT1234"), // 调用 image_url_1080
            Some("https://cn.bing.com/th?id=OBTQ.BT1234&rs=2&c=1&w=1920&h=1080".to_string()) // 构造有值选项
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_list_json() { // 定义函数 parses_list_json
        let body = r#"{"items":[
            {"slug":"abc123","title":"大西洋森林，巴西","urlbase":"OHR.Atlantica_ZH-CN6593995386"},
            {"slug":"def456","title":"A field of poppies","urlbase":"OHR.PoppiesField_EN-GB3947926925"}
        ],"page":2,"pageSize":24,"total":4310,"hasMore":true}"#; // 执行语句
        let p = parse_page(body, 2).unwrap(); // 绑定变量 p
        assert_eq!(p.items.len(), 2); // 断言校验结果
        assert_eq!(p.page, 2); // 断言校验结果
        assert!(p.has_more); // 断言校验结果
        assert_eq!(p.total_pages, (4310 + 23) / 24); // 断言校验结果
        assert_eq!(p.items[0].src, SRC_BING); // 断言校验结果
        assert_eq!(p.items[0].resolution, ResolutionTag::Both1080And4k); // 断言校验结果
        assert_eq!( // 断言校验结果
            p.items[0].thumb, // 执行语句
            "https://cn.bing.com/th?id=OHR.Atlantica_ZH-CN6593995386_1920x1080.jpg&w=800&h=450" // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            p.items[0].full_url.as_deref(), // 执行语句
            Some("https://cn.bing.com/th?id=OHR.Atlantica_ZH-CN6593995386_UHD.jpg") // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            p.items[0].full_url_1080.as_deref(), // 执行语句
            Some("https://cn.bing.com/th?id=OHR.Atlantica_ZH-CN6593995386_1920x1080.jpg") // 构造有值选项
        ); // 执行语句
        assert_eq!(p.items[0].page, "https://bing.ioliu.cn/wallpapers/abc123"); // 断言校验结果
        assert_eq!(p.items[0].title, "大西洋森林，巴西"); // 断言校验结果
    } // 结束代码块

    /// 真实联网冒烟测试（默认忽略）。运行：
    /// `cargo test bing_live -- --ignored --nocapture`（中文说明：测试）
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn bing_live_smoke() { // 定义函数 bing_live_smoke
        let p1 = list(1, "").expect("home page"); // 绑定变量 p1
        assert!(!p1.items.is_empty()); // 断言校验结果
        assert!(p1.total_pages > 1); // 断言校验结果
        let p2 = list(2, "").expect("page 2"); // 绑定变量 p2
        assert!(!p2.items.is_empty()); // 断言校验结果
        assert_ne!(p1.items[0].id, p2.items[0].id, "pages differ"); // 断言校验结果
        let s = list(1, "森林").expect("search"); // 绑定变量 s
        assert!(!s.items.is_empty()); // 断言校验结果
        println!( // 输出控制台信息
            "bing ok p1={} p2={} total={} search={}", // 执行语句
            p1.items.len(), // 执行语句
            p2.items.len(), // 执行语句
            p1.total_pages, // 执行语句
            s.items.len() // 执行语句
        ); // 执行语句
        let dir = std::env::temp_dir().join("wp_bing_live"); // 绑定变量 dir
        let full = full(&p1.items[0], &dir, WebResFilter::Uhd4k).expect("uhd download"); // 绑定变量 full
        let dim = crate::wallpaper::thumbs::image_dimensions(&full.path); // 绑定变量 dim
        let bytes = std::fs::metadata(&full.path).map(|m| m.len()).unwrap_or(0); // 绑定变量 bytes
        println!("bing uhd {:?} bytes={}", dim, bytes); // 输出控制台信息
        assert_eq!(dim, Some((3840, 2160))); // 断言校验结果
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块

    /// `cargo test bing_live -- --ignored --nocapture`（中文说明：测试）
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn bing_live_thumbs() { // 定义函数 bing_live_thumbs
        let dir = std::env::temp_dir().join("wp_bing_thumbs_p10"); // 绑定变量 dir
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
        let p = list(10, "").expect("page 10"); // 绑定变量 p
        for (idx, item) in p.items.iter().enumerate() { // 遍历循环
            let dest = dir.join(format!("{idx}.jpg")); // 绑定变量 dest
            crate::provider::websrc::download_to(&item.thumb, &dest, REFERER) // 字段/参数 crate
                .expect("page 10 thumbnail should download"); // 提取结果值
            let _ = std::fs::remove_file(dest); // 绑定变量 _
        } // 结束代码块
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块
} // 结束代码块
