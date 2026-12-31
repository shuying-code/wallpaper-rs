//! 网上壁纸库客户端 —— MotionBGs（`motionbgs.com`）。
//!
//! 服务端渲染 HTML + htmx：
//! - **分类浏览**：`GET /4k/`、`GET /mobile/`、`GET /gifs/`、`GET /tag:xxx/`，
//!   第 N 页为 `{栏目}/N/`。
//! - **关键词搜索**：`GET /search?q=关键词`（命中同名 tag 时 302 到 `/tag:xxx/`），
//!   翻页 `?page=N` 或 `{tag}/N/`。
//! - **缩略图**：`GET /i/c/364x205/media/{id}/{slug}.jpg`，去掉尺寸目录
//!   （`/1920x1080/`）即 1920x1080 封面。
//! - **动态壁纸**：`GET /dl/hd/{id}/`（1920x1080 mp4）或 `/dl/4k/{id}/`。
//!
//! 该站内容是**动态壁纸（mp4）**：设为桌面/锁屏使用其封面静图，下载可取 MP4。

use crate::provider::websrc::{ // 引入模块 crate::provider::websrc::
    absolute_join, download_to, ext_of, get_text, urlencode, Category, Full, Item, Page, // 执行语句
    ResolutionTag, WebResFilter, SRC_MOTIONBGS, // 构造或分支 ResolutionTag
}; // 结束代码块
use std::path::Path; // 引入模块 std::path::Path
use std::time::Duration; // 引入模块 std::time::Duration

pub const BASE: &str = "https://motionbgs.com"; // 定义常量 BASE
pub const REFERER: &str = "https://motionbgs.com/"; // 定义常量 REFERER

pub const CATEGORIES: &[Category] = &[ // 定义常量 CATEGORIES
    Category { // 构造或分支 Category
        name: "全部", // 字段/参数 name
        path: "", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K", // 字段/参数 name
        path: "/4k/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "手机", // 字段/参数 name
        path: "/mobile/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "GIF", // 字段/参数 name
        path: "/gifs/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "动漫", // 字段/参数 name
        path: "/tag:anime/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "游戏", // 字段/参数 name
        path: "/tag:games/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "自然", // 字段/参数 name
        path: "/tag:nature/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "车", // 字段/参数 name
        path: "/tag:car/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "超级英雄", // 字段/参数 name
        path: "/tag:superhero/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "太空", // 字段/参数 name
        path: "/tag:space/", // 字段/参数 path
    }, // 结束代码块
]; // 执行语句

fn agent_noredirect() -> ureq::Agent { // 定义函数 agent_noredirect
    ureq::AgentBuilder::new() // 字段/参数 ureq
        .timeout_connect(Duration::from_secs(8)) // 调用方法 timeout_connect
        .timeout_read(Duration::from_secs(30)) // 调用方法 timeout_read
        .user_agent(crate::provider::websrc::UA) // 调用方法 user_agent
        .redirects(0) // 调用方法 redirects
        .build() // 调用方法 build
} // 结束代码块

fn absolute(u: &str) -> String { // 定义函数 absolute
    absolute_join(BASE, u) // 调用 absolute_join
} // 结束代码块

/// 读取 `key=值`（值不带引号）到空白或 `>` 前。
fn attr_unquoted(s: &str, key: &str) -> Option<String> { // 定义函数 attr_unquoted
    let i = s.find(key)?; // 绑定变量 i
    let rest = &s[i + key.len()..]; // 绑定变量 rest
    let end = rest // 绑定变量 end
        .find(|c: char| c.is_whitespace() || c == '>') // 调用方法 find
        .unwrap_or(rest.len()); // 调用方法 unwrap_or
    Some(rest[..end].to_string()) // 构造有值选项
} // 结束代码块

/// 探测关键词是否命中同名 tag；命中返回 `Some(tag 路径)`。
fn search_tag_base(keyword: &str) -> Option<String> { // 定义函数 search_tag_base
    let url = format!("{BASE}/search?q={}", urlencode(keyword)); // 绑定变量 url
    match agent_noredirect().get(&url).set("Referer", REFERER).call() { // 模式匹配分支
        Err(ureq::Error::Status(_, resp)) => { // 返回错误结果
            let loc = resp.header("location").unwrap_or("").to_string(); // 绑定变量 loc
            if loc.is_empty() { // 条件判断
                None // 空选项值
            } else if loc.starts_with('/') { // 否则若满足条件
                Some(format!("{BASE}{loc}")) // 构造有值选项
            } else { // 否则分支
                Some(loc) // 构造有值选项
            } // 结束代码块
        } // 结束代码块
        _ => None, // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn with_page(base: &str, page: u32) -> String { // 定义函数 with_page
    if page <= 1 { // 条件判断
        base.to_string() // 执行语句
    } else if base.ends_with('/') { // 否则若满足条件
        format!("{base}{page}/") // 格式化字符串
    } else { // 否则分支
        format!("{base}/{page}/") // 格式化字符串
    } // 结束代码块
} // 结束代码块

/// 列表页是否还有下一页。
///
/// 普通栏目页会输出 `<link rel=next ...>`；首页「全部」改用 htmx 懒加载，
/// 只留下 `hx-get=/hx2/latest/2/` 这类触发器，没有 `rel=next`。
/// 两种标记都要识别，否则「全部」第 1 页的「下一页」会被误判为不可用。
fn has_next_page(html: &str) -> bool { // 定义函数 has_next_page
    if html.contains("rel=next") || html.contains("rel=\"next\"") || html.contains("rel='next'") { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    // htmx：`hx-get=/hx2/latest/2/`、`hx-get="/hx2/latest/2/"` 等写法。
    if html.contains("hx-get=/hx2/") // 条件判断
        || html.contains("hx-get=\"/hx2/") // 执行语句
        || html.contains("hx-get='/hx2/") // 执行语句
    { // 开始代码块
        return true; // 返回结果
    } // 结束代码块
    // 搜索结果页的翻页条：`<section class=pag>...<a ...> Next ...</a></section>`。
    // 它既没有 rel=next，也不是 htmx，只能看翻页区里是否还有 Next。
    html.contains("class=pag") && html.contains("Next") // 执行语句
} // 结束代码块

/// 构造列表/搜索分页地址。
fn list_url(path: &str, page: u32, keyword: &str) -> String { // 定义函数 list_url
    let kw = keyword.trim(); // 绑定变量 kw
    if !kw.is_empty() { // 条件判断
        if let Some(tag) = search_tag_base(kw) { // 模式匹配条件分支
            with_page(&tag, page) // 调用 with_page
        } else if page <= 1 { // 否则若满足条件
            format!("{BASE}/search?q={}", urlencode(kw)) // 格式化字符串
        } else { // 否则分支
            format!("{BASE}/search?q={}&page={}", urlencode(kw), page) // 格式化字符串
        } // 结束代码块
    } else { // 否则分支
        let base = if path.is_empty() { // 绑定变量 base
            format!("{BASE}/") // 格式化字符串
        } else { // 否则分支
            format!("{BASE}{path}") // 格式化字符串
        }; // 结束代码块
        with_page(&base, page) // 调用 with_page
    } // 结束代码块
} // 结束代码块

/// 解析卡片清晰度：4K 条目同时提供 `/dl/4k/{id}/` 和 `/dl/hd/{id}/`。
fn parse_resolution(seg: &str, thumb: &str) -> ResolutionTag { // 定义函数 parse_resolution
    let thumb_lower = thumb.to_ascii_lowercase(); // 绑定变量 thumb_lower
    let frm_4k = seg.contains("<span class=frm>") // 绑定变量 frm_4k
        && seg // 执行语句
            .split("<span class=frm>") // 调用方法 split
            .nth(1) // 调用方法 nth
            .and_then(|r| r.split("</span>").next()) // 映射转换值
            .is_some_and(|t| t.to_ascii_uppercase().contains("4K")); // 调用方法 is_some_and
    if frm_4k || thumb_lower.contains(".3840x2160.") || thumb_lower.contains(".5120x") { // 条件判断
        ResolutionTag::Both1080And4k // 执行语句
    } else if thumb_lower.contains(".2560x1440.") { // 否则若满足条件
        ResolutionTag::Qhd2k // 执行语句
    } else { // 否则分支
        ResolutionTag::P1080 // 执行语句
    } // 结束代码块
} // 结束代码块

/// 解析卡片列表。
fn parse_items(html: &str) -> Vec<Item> { // 定义函数 parse_items
    let mut out = Vec::new(); // 声明可变变量 out
    let mut rest = html; // 声明可变变量 rest
    while let Some(i) = rest.find("<a title=\"") { // 模式匹配循环
        let after = &rest[i + "<a title=\"".len()..]; // 绑定变量 after
        let Some(q) = after.find('"') else { break }; // 绑定变量 Some
        let title = after[..q].to_string(); // 绑定变量 title
        let Some(endrel) = after.find("</a>") else { // 绑定变量 Some
            break; // 跳出循环
        }; // 结束代码块
        let seg = &after[..endrel]; // 绑定变量 seg
        let href = attr_unquoted(seg, "href="); // 绑定变量 href
        let thumb = attr_unquoted(seg, "src="); // 绑定变量 thumb
        if title.ends_with("wallpaper") { // 条件判断
            if let (Some(href), Some(thumb)) = (href, thumb) { // 模式匹配条件分支
                if thumb.starts_with("/i/c/") { // 条件判断
                    let id = thumb // 绑定变量 id
                        .find("/media/") // 调用方法 find
                        .map(|p| { // 映射转换值
                            let d: String = thumb[p + "/media/".len()..] // 绑定变量 d
                                .chars() // 调用方法 chars
                                .take_while(|c| c.is_ascii_digit()) // 调用方法 take_while
                                .collect(); // 收集为集合
                            d.parse::<u32>().unwrap_or(0) // 执行语句
                        }) // 结束代码块
                        .unwrap_or(0); // 调用方法 unwrap_or
                    let full_url = if thumb.contains("/364x205/") { // 绑定变量 full_url
                        Some(absolute(&thumb.replace("/364x205/", "/1920x1080/"))) // 构造有值选项
                    } else { // 否则分支
                        None // 空选项值
                    }; // 结束代码块
                    let lower = title.to_lowercase(); // 绑定变量 lower
                    let is_video = // 绑定变量 is_video
                        lower.contains("live wallpaper") || lower.contains("animated wallpaper"); // 执行语句
                    let resolution = parse_resolution(seg, &thumb); // 绑定变量 resolution
                    let video_url_4k = matches!( // 绑定变量 video_url_4k
                        resolution, // 传入或列举 resolution
                        ResolutionTag::Uhd4k | ResolutionTag::Both1080And4k // 执行语句
                    ) // 结束代码块
                    .then(|| format!("{BASE}/dl/4k/{id}/")); // 调用方法 then
                    out.push(Item { // 执行语句
                        id: if id == 0 { // 字段/参数 id
                            crate::provider::websrc::fnv(&href) // 字段/参数 crate
                        } else { // 否则分支
                            id // 执行语句
                        }, // 结束代码块
                        title, // 传入或列举 title
                        thumb: absolute(&thumb), // 字段/参数 thumb
                        page: absolute(&href), // 字段/参数 page
                        src: SRC_MOTIONBGS, // 字段/参数 src
                        full_url_1080: full_url.clone(), // 字段/参数 full_url_1080
                        full_url, // 传入或列举 full_url
                        video_url: Some(format!("{BASE}/dl/hd/{id}/")), // 字段/参数 video_url
                        video_url_4k, // 传入或列举 video_url_4k
                        is_video, // 传入或列举 is_video
                        resolution, // 传入或列举 resolution
                    }); // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        rest = &after[q..]; // 赋值 rest
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 根据清晰度筛选选择 MotionBGs 真实服务端列表（仅「全部」分类且非搜索时生效）。
fn effective_path<'a>(path: &'a str, keyword: &str, res: WebResFilter) -> &'a str { // 定义函数 effective_path
    if keyword.trim().is_empty() && path.is_empty() { // 条件判断
        match res { // 模式匹配分支
            WebResFilter::Uhd4k => "/4k/", // 匹配分支处理
            WebResFilter::P1080 => "/hd/", // 匹配分支处理
            WebResFilter::All => "", // 匹配分支处理
        } // 结束代码块
    } else { // 否则分支
        path // 执行语句
    } // 结束代码块
} // 结束代码块

/// 浏览/搜索第 `page` 页。
pub fn list(path: &str, page: u32, keyword: &str, res: WebResFilter) -> Result<Page, String> { // 定义公开函数 list
    let page = page.max(1); // 绑定变量 page
    let path = effective_path(path, keyword, res); // 绑定变量 path
    let html = get_text(&list_url(path, page, keyword), REFERER)?; // 绑定变量 html
    let has_more = has_next_page(&html); // 绑定变量 has_more
    Ok(Page { // 返回成功结果
        items: parse_items(&html), // 字段/参数 items
        page, // 传入或列举 page
        // 站点只提供「下一页」，无法可靠得知总页数。
        total_pages: 0, // 字段/参数 total_pages
        has_more, // 传入或列举 has_more
        search_id: None, // 字段/参数 search_id
    }) // 结束代码块
} // 结束代码块

/// 取 1920x1080 封面并下载，同时按 `prefer` 选择 4K 或 1080P MP4 直链。
pub fn full(item: &Item, cache: &Path, prefer: WebResFilter) -> Result<Full, String> { // 定义公开函数 full
    let url = item // 绑定变量 url
        .full_url // 调用方法 full_url
        .clone() // 克隆数据
        .ok_or_else(|| "缺少封面地址".to_string())?; // 错误处理与转换
    std::fs::create_dir_all(cache).ok(); // 字段/参数 std
    let dest = cache.join(format!("mbgs_{}.{}", item.id, ext_of(&url))); // 绑定变量 dest
    let need = match std::fs::metadata(&dest) { // 绑定变量 need
        Ok(m) => m.len() < 1024, // 返回成功结果
        Err(_) => true, // 返回错误结果
    }; // 结束代码块
    if need { // 条件判断
        download_to(&url, &dest, REFERER)?; // 调用 download_to
    } // 结束代码块
    let video_4k = item.video_url_4k.clone(); // 绑定变量 video_4k
    let video_1080 = item.video_url.clone(); // 绑定变量 video_1080
    let (video, video_name) = if prefer == WebResFilter::P1080 { // 解构绑定变量
        if let Some(u) = video_1080.clone() { // 模式匹配条件分支
            (Some(u), Some(format!("{}_1080p.mp4", item.id))) // 执行语句
        } else { // 否则分支
            ( // 开始代码块
                video_4k.clone(), // 执行语句
                video_4k.as_ref().map(|_| format!("{}_4k.mp4", item.id)), // 执行语句
            ) // 结束代码块
        } // 结束代码块
    } else if let Some(u) = video_4k.clone() { // 否则若满足条件
        (Some(u), Some(format!("{}_4k.mp4", item.id))) // 执行语句
    } else { // 否则分支
        ( // 开始代码块
            video_1080.clone(), // 执行语句
            video_1080 // 执行语句
                .as_ref() // 调用方法 as_ref
                .map(|_| format!("{}_1080p.mp4", item.id)), // 映射转换值
        ) // 结束代码块
    }; // 结束代码块
    Ok(Full { // 返回成功结果
        id: item.id, // 字段/参数 id
        src: item.src, // 字段/参数 src
        title: item.title.clone(), // 字段/参数 title
        url, // 传入或列举 url
        path: dest, // 字段/参数 path
        video_name, // 传入或列举 video_name
        video, // 传入或列举 video
        resolution: item.resolution, // 字段/参数 resolution
        url_4k: None, // 字段/参数 url_4k
        url_1080: item.full_url_1080.clone(), // 字段/参数 url_1080
        video_4k, // 传入或列举 video_4k
        video_1080, // 传入或列举 video_1080
    }) // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn parses_cards() { // 定义函数 parses_cards
        let html = r#"<section class=tmb><a title="A Galaxy Within live wallpaper" href=/a-galaxy-within> <figure><picture><source media="(-webkit-min-device-pixel-ratio: 1.5)" srcset=/i/c/546x308/media/10270/a-galaxy-within.3840x2160.jpg.webp type=image/webp><source media="(-webkit-min-device-pixel-ratio: 1.5)" srcset=/i/c/546x308/media/10270/a-galaxy-within.3840x2160.jpg type=image/jpeg><source srcset=/i/c/364x205/media/10270/a-galaxy-within.3840x2160.jpg.webp type=image/webp><source srcset=/i/c/364x205/media/10270/a-galaxy-within.3840x2160.jpg type=image/jpeg><img alt="a galaxy within live wallpaper" height=205 src=/i/c/364x205/media/10270/a-galaxy-within.3840x2160.jpg width=364></picture></figure> <span class=ttl>A Galaxy Within</span> <span class=frm> 4K </span> </a></section>"#; // 绑定变量 html
        let items = parse_items(html); // 绑定变量 items
        assert_eq!(items.len(), 1); // 断言校验结果
        let it = &items[0]; // 绑定变量 it
        assert_eq!(it.id, 10270); // 断言校验结果
        assert_eq!(it.title, "A Galaxy Within live wallpaper"); // 断言校验结果
        assert_eq!( // 断言校验结果
            it.thumb, // 执行语句
            "https://motionbgs.com/i/c/364x205/media/10270/a-galaxy-within.3840x2160.jpg" // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            it.full_url.as_deref(), // 执行语句
            Some("https://motionbgs.com/i/c/1920x1080/media/10270/a-galaxy-within.3840x2160.jpg") // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            it.video_url.as_deref(), // 执行语句
            Some("https://motionbgs.com/dl/hd/10270/") // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            it.video_url_4k.as_deref(), // 执行语句
            Some("https://motionbgs.com/dl/4k/10270/") // 构造有值选项
        ); // 执行语句
        assert_eq!(it.resolution, ResolutionTag::Both1080And4k); // 断言校验结果
        assert_eq!(it.src, SRC_MOTIONBGS); // 断言校验结果
        assert!(it.is_video); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_hd_card_and_resolution_list_urls() { // 定义函数 parses_hd_card_and_resolution_list_urls
        let html = r#"<section class=tmb><a title="Calm Lake live wallpaper" href=/calm-lake> <figure><img src=/i/c/364x205/media/9999/calm-lake.1920x1080.jpg width=364></figure> <span class=ttl>Calm Lake</span> <span class=frm> HD </span> </a></section>"#; // 绑定变量 html
        let items = parse_items(html); // 绑定变量 items
        assert_eq!(items.len(), 1); // 断言校验结果
        assert_eq!(items[0].resolution, ResolutionTag::P1080); // 断言校验结果
        assert!(items[0].video_url_4k.is_none()); // 断言校验结果
        assert_eq!( // 断言校验结果
            items[0].video_url.as_deref(), // 执行语句
            Some("https://motionbgs.com/dl/hd/9999/") // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            list_url(effective_path("", "", WebResFilter::Uhd4k), 1, ""), // 调用 list_url
            "https://motionbgs.com/4k/" // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            list_url(effective_path("", "", WebResFilter::P1080), 2, ""), // 调用 list_url
            "https://motionbgs.com/hd/2/" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn treats_animated_wallpaper_as_video() { // 定义函数 treats_animated_wallpaper_as_video
        let html = r#"<section class=tmb><a title="Itachi Uchiha in Front of the Red Moon animated wallpaper" href=/itachi-uchiha-red-moon> <figure><picture><source srcset=/i/c/364x205/media/10582/itachi-uchiha-red-moon.3840x2160.jpg><img alt="" height=205 src=/i/c/364x205/media/10582/itachi-uchiha-red-moon.3840x2160.jpg width=364></picture></figure> </a></section>"#; // 绑定变量 html
        let items = parse_items(html); // 绑定变量 items
        assert_eq!(items.len(), 1); // 断言校验结果
        assert!(items[0].is_video); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn list_urls_for_categories() { // 定义函数 list_urls_for_categories
        assert_eq!( // 断言校验结果
            list_url("/tag:anime/", 2, ""), // 调用 list_url
            "https://motionbgs.com/tag:anime/2/" // 执行语句
        ); // 执行语句
        assert_eq!(list_url("", 3, ""), "https://motionbgs.com/3/"); // 断言校验结果
        assert_eq!(list_url("", 1, ""), "https://motionbgs.com/"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn detects_next_page_from_htmx_and_rel_next() { // 定义函数 detects_next_page_from_htmx_and_rel_next
        // 「全部」首页：只有 htmx 懒加载触发器。
        let home = r#"<span hx-get=/hx2/latest/2/ hx-indicator=#mxspin hx-target=#mxposts></span>"#; // 绑定变量 home
        assert!(has_next_page(home)); // 断言校验结果
        // 普通栏目页：标准 rel=next（有引号 / 无引号都兼容）。
        assert!(has_next_page(r#"<link rel="next" href="/2/">"#)); // 断言校验结果
        assert!(has_next_page(r#"<link rel=next href=/2/>"#)); // 断言校验结果
        // 搜索结果页：分页条里的 Next 链接。
        assert!(has_next_page( // 断言校验结果
            r#"<section class=pag><a href=/search?q=galaxy&page=2> Next </a></section>"# // 执行语句
        )); // 执行语句
        // 最后一页：两种「下一页」标记都没有。
        assert!(!has_next_page( // 断言校验结果
            r#"<section class=pag><a href=/search?q=galaxy> Previous </a></section>"# // 执行语句
        )); // 执行语句
    } // 结束代码块

    /// 真实联网冒烟测试（默认忽略）。运行：
    /// `cargo test motionbgs_live -- --ignored --nocapture`（中文说明：测试）
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn motionbgs_live_smoke() { // 定义函数 motionbgs_live_smoke
        // 「全部」首页只有 htmx 懒加载，必须仍能翻到第 2 页。
        let home = list("", 1, "", WebResFilter::All).expect("home"); // 绑定变量 home
        assert!(!home.items.is_empty()); // 断言校验结果
        assert!(home.has_more, "home page must report a next page"); // 断言校验结果
        let next = list("", 2, "", WebResFilter::All).expect("home page 2"); // 绑定变量 next
        assert_eq!(next.page, 2); // 断言校验结果
        assert!(!next.items.is_empty()); // 断言校验结果

        let p = list("/tag:anime/", 1, "", WebResFilter::All).expect("tag page"); // 绑定变量 p
        assert!(!p.items.is_empty()); // 断言校验结果
        let s = list("", 1, "galaxy", WebResFilter::All).expect("search"); // 绑定变量 s
        assert!(!s.items.is_empty()); // 断言校验结果
        assert!(s.has_more, "search page must report a next page"); // 断言校验结果
        let s2 = list("", 2, "galaxy", WebResFilter::All).expect("search page 2"); // 绑定变量 s2
        assert!(!s2.items.is_empty()); // 断言校验结果
        let first = p.items[0].clone(); // 绑定变量 first
        let dir = std::env::temp_dir().join("wp_mbgs_live"); // 绑定变量 dir
        let f = full(&first, &dir, WebResFilter::All).expect("poster"); // 绑定变量 f
        let dim = crate::wallpaper::thumbs::image_dimensions(&f.path); // 绑定变量 dim
        println!( // 输出控制台信息
            "motionbgs ok id={} title={:?} dim={:?} video={:?}", // 执行语句
            f.id, f.title, dim, f.video // 执行语句
        ); // 执行语句
        assert!(dim.map(|(w, _)| w >= 1280).unwrap_or(false)); // 断言校验结果
        assert!(f.video.is_some()); // 断言校验结果
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块
} // 结束代码块
