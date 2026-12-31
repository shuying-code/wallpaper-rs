//! 网上壁纸库客户端 —— MoeWalls（`moewalls.com`）。
//!
//! WordPress（bimber 主题）站点，列表为服务端渲染 HTML：
//! - **分类浏览**：`GET /`、`GET /page/N/`、`GET /category/{slug}/`、
//!   `GET /category/{slug}/page/N/`。（中文说明：获取）
//! - **关键词搜索**：`GET /?s=关键词`、`GET /page/N/?s=关键词`。
//! - **详情/下载**：详情页里 `<a id="moe-download" data-url="...">` 的令牌，
//!   真实文件地址 `GET https://go.moewalls.com/download.php?video=<令牌>`（mp4）。
//!   封面图：`.../xxx-thumb-364x205.jpg` 去掉尺寸后缀即 1920 宽的 `xxx-thumb.jpg`。
//!
//! 该站内容是**动态壁纸（mp4）**：设为桌面/锁屏使用其封面静图，下载可取 MP4。

use crate::provider::websrc::{ // 引入模块 crate::provider::websrc::
    absolute_join, attr_after, download_to, ext_of, get_text, max_number_after, urlencode, // 执行语句
    Category, Full, Item, Page, ResolutionTag, WebResFilter, SRC_MOEWALLS, // 构造或分支 Category
}; // 结束代码块
use std::path::Path; // 引入模块 std::path::Path

pub const BASE: &str = "https://moewalls.com"; // 定义常量 BASE
pub const REFERER: &str = "https://moewalls.com/"; // 定义常量 REFERER
/// 真实文件下载走独立子域。
pub const DL_BASE: &str = "https://go.moewalls.com"; // 定义常量 DL_BASE

pub const CATEGORIES: &[Category] = &[ // 定义常量 CATEGORIES
    Category { // 构造或分支 Category
        name: "全部", // 字段/参数 name
        path: "", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "抽象", // 字段/参数 name
        path: "/category/abstract/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "动物", // 字段/参数 name
        path: "/category/animal/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "动漫", // 字段/参数 name
        path: "/category/anime/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "奇幻", // 字段/参数 name
        path: "/category/fantasy/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "游戏", // 字段/参数 name
        path: "/category/games/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "风景", // 字段/参数 name
        path: "/category/landscape/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "生活", // 字段/参数 name
        path: "/category/lifestyle/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "电影", // 字段/参数 name
        path: "/category/movies/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "其他", // 字段/参数 name
        path: "/category/others/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "像素", // 字段/参数 name
        path: "/category/pixel-art/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "科幻", // 字段/参数 name
        path: "/category/sci-fi/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "车辆", // 字段/参数 name
        path: "/category/vehicle/", // 字段/参数 path
    }, // 结束代码块
]; // 执行语句

fn absolute(u: &str) -> String { // 定义函数 absolute
    absolute_join(BASE, u) // 调用 absolute_join
} // 结束代码块

/// 构造列表/搜索分页地址。
fn list_url(path: &str, page: u32, keyword: &str) -> String { // 定义函数 list_url
    let page = page.max(1); // 绑定变量 page
    let kw = keyword.trim(); // 绑定变量 kw
    if !kw.is_empty() { // 条件判断
        if page <= 1 { // 条件判断
            format!("{BASE}/?s={}", urlencode(kw)) // 格式化字符串
        } else { // 否则分支
            format!("{BASE}/page/{page}/?s={}", urlencode(kw)) // 格式化字符串
        } // 结束代码块
    } else if page <= 1 { // 否则若满足条件
        if path.is_empty() { // 条件判断
            format!("{BASE}/") // 格式化字符串
        } else { // 否则分支
            format!("{BASE}{path}") // 格式化字符串
        } // 结束代码块
    } else if path.is_empty() { // 否则若满足条件
        format!("{BASE}/page/{page}/") // 格式化字符串
    } else { // 否则分支
        format!("{BASE}{path}page/{page}/") // 格式化字符串
    } // 结束代码块
} // 结束代码块

/// 从 `post-{id}` 类名里取数字 id。
fn post_id(chunk: &str) -> Option<u32> { // 定义函数 post_id
    let i = chunk.find("post-")?; // 绑定变量 i
    let rest = &chunk[i + "post-".len()..]; // 绑定变量 rest
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect(); // 绑定变量 digits
    digits.parse().ok() // 执行语句
} // 结束代码块

/// 从 `<article class="... resolutions-3840x2160 ...">` 或标题中提取清晰度标记。
fn parse_resolution(chunk: &str, title: &str) -> ResolutionTag { // 定义函数 parse_resolution
    let mut best = ResolutionTag::Unknown; // 声明可变变量 best
    let mut rest = chunk; // 声明可变变量 rest
    while let Some(i) = rest.find("resolutions-") { // 模式匹配循环
        let after = &rest[i + "resolutions-".len()..]; // 绑定变量 after
        let token: String = after // 绑定变量 token
            .chars() // 调用方法 chars
            .take_while(|c| c.is_ascii_digit() || *c == 'x' || *c == 'X') // 调用方法 take_while
            .collect(); // 收集为集合
        if let Some((ws, hs)) = token.split_once(['x', 'X']) { // 模式匹配条件分支
            if let (Ok(w), Ok(h)) = (ws.parse::<u32>(), hs.parse::<u32>()) { // 模式匹配条件分支
                let tag = ResolutionTag::from_dimensions(w, h); // 绑定变量 tag
                if matches!(tag, ResolutionTag::Uhd4k) { // 条件判断
                    return tag; // 返回结果
                } // 结束代码块
                if best == ResolutionTag::Unknown // 条件判断
                    || (matches!(best, ResolutionTag::P1080) && matches!(tag, ResolutionTag::Qhd2k)) // 执行语句
                { // 开始代码块
                    best = tag; // 赋值 best
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        rest = after; // 赋值 rest
    } // 结束代码块
    if best != ResolutionTag::Unknown { // 条件判断
        return best; // 返回结果
    } // 结束代码块
    let lower = title.to_ascii_lowercase(); // 绑定变量 lower
    if lower.contains("4k") || lower.contains("3840x2160") { // 条件判断
        ResolutionTag::Uhd4k // 执行语句
    } else if lower.contains("2k") || lower.contains("2560x1440") { // 否则若满足条件
        ResolutionTag::Qhd2k // 执行语句
    } else if lower.contains("1080p") || lower.contains("1920x1080") { // 否则若满足条件
        ResolutionTag::P1080 // 执行语句
    } else { // 否则分支
        ResolutionTag::Unknown // 执行语句
    } // 结束代码块
} // 结束代码块

/// 解析列表里的壁纸卡片。
fn parse_items(html: &str) -> Vec<Item> { // 定义函数 parse_items
    let mut out = Vec::new(); // 声明可变变量 out
    for raw in html.split("<article class=\"entry-tpl-grid") { // 遍历循环
        let chunk = match raw.find("</article>") { // 绑定变量 chunk
            Some(j) => &raw[..j], // 构造有值选项
            None => continue, // 匹配分支处理
        }; // 结束代码块
        let Some(href) = attr_after(chunk, "g1-frame\" href=\"") else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        let Some(thumb) = attr_after(chunk, "src=\"") else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        let title = attr_after(chunk, "title=\"").unwrap_or_default(); // 绑定变量 title
        let id = // 绑定变量 id
            post_id(chunk).unwrap_or_else(|| crate::provider::websrc::fnv(&href)); // 调用 post_id
        // 364x205 缩略图去掉尺寸后缀即 1920 宽封面。
        let full_url = if thumb.contains("-364x205") { // 绑定变量 full_url
            Some(thumb.replace("-364x205", "")) // 构造有值选项
        } else { // 否则分支
            None // 空选项值
        }; // 结束代码块
        let is_video = title.to_lowercase().contains("live wallpaper"); // 绑定变量 is_video
        let resolution = parse_resolution(chunk, &title); // 绑定变量 resolution
        out.push(Item { // 执行语句
            id, // 传入或列举 id
            title, // 传入或列举 title
            thumb: absolute(&thumb), // 字段/参数 thumb
            page: absolute(&href), // 字段/参数 page
            src: SRC_MOEWALLS, // 字段/参数 src
            full_url, // 传入或列举 full_url
            full_url_1080: None, // 字段/参数 full_url_1080
            video_url: None, // 字段/参数 video_url
            video_url_4k: None, // 字段/参数 video_url_4k
            is_video, // 传入或列举 is_video
            resolution, // 传入或列举 resolution
        }); // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 从分页区推断总页数。
fn parse_total_pages(html: &str) -> u32 { // 定义函数 parse_total_pages
    let region = match html.find("class=\"pagination") { // 绑定变量 region
        Some(i) => &html[i..], // 构造有值选项
        None => html, // 匹配分支处理
    }; // 结束代码块
    max_number_after(region, "/page/").max(1) // 调用 max_number_after
} // 结束代码块

/// 根据清晰度筛选选择 MoeWalls 真实服务端分辨率入口（仅「全部」分类且非搜索时生效）。
fn effective_path<'a>(path: &'a str, keyword: &str, res: WebResFilter) -> &'a str { // 定义函数 effective_path
    if keyword.trim().is_empty() && path.is_empty() { // 条件判断
        match res { // 模式匹配分支
            WebResFilter::Uhd4k => "/resolution/3840x2160/", // 匹配分支处理
            WebResFilter::P1080 => "/resolution/1920x1080/", // 匹配分支处理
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
    let total = parse_total_pages(&html).max(1); // 绑定变量 total
    let items = parse_items(&html); // 绑定变量 items
    Ok(Page { // 返回成功结果
        items, // 传入或列举 items
        page, // 传入或列举 page
        total_pages: total, // 字段/参数 total_pages
        has_more: page < total, // 字段/参数 has_more
        search_id: None, // 字段/参数 search_id
    }) // 结束代码块
} // 结束代码块

/// 从详情页取下载令牌。
fn download_token(html: &str) -> Option<String> { // 定义函数 download_token
    let i = html.find("moe-download")?; // 绑定变量 i
    let region = &html[i..]; // 绑定变量 region
    attr_after(region, "data-url=\"") // 调用 attr_after
} // 结束代码块

/// 从详情页取封面。
fn detail_poster(html: &str) -> Option<String> { // 定义函数 detail_poster
    attr_after(html, "poster=\"").map(|p| absolute(&p)) // 调用 attr_after
} // 结束代码块

fn slug_of(page: &str) -> String { // 定义函数 slug_of
    page.trim_end_matches('/') // 执行语句
        .rsplit('/') // 调用方法 rsplit
        .next() // 调用方法 next
        .unwrap_or("moewalls") // 调用方法 unwrap_or
        .to_string() // 类型/字符串转换
} // 结束代码块

/// 取详情页封面并下载，同时带回 MP4 直链。
pub fn full(item: &Item, cache: &Path, _prefer: WebResFilter) -> Result<Full, String> { // 定义公开函数 full
    let html = get_text(&item.page, REFERER)?; // 绑定变量 html
    let poster = item // 绑定变量 poster
        .full_url // 调用方法 full_url
        .clone() // 克隆数据
        .or_else(|| detail_poster(&html)) // 调用方法 or_else
        .ok_or_else(|| "未找到封面地址".to_string())?; // 错误处理与转换
    let video = download_token(&html).map(|t| format!("{DL_BASE}/download.php?video={t}")); // 绑定变量 video
    std::fs::create_dir_all(cache).ok(); // 字段/参数 std
    let dest = cache.join(format!("moe_{}.{}", item.id, ext_of(&poster))); // 绑定变量 dest
    let need = match std::fs::metadata(&dest) { // 绑定变量 need
        Ok(m) => m.len() < 1024, // 返回成功结果
        Err(_) => true, // 返回错误结果
    }; // 结束代码块
    if need { // 条件判断
        download_to(&poster, &dest, REFERER)?; // 调用 download_to
    } // 结束代码块
    let (video_4k, video_1080) = match item.resolution { // 解构绑定变量
        ResolutionTag::Uhd4k => (video.clone(), None), // 匹配分支处理
        ResolutionTag::P1080 => (None, video.clone()), // 匹配分支处理
        _ => (None, None), // 匹配分支处理
    }; // 结束代码块
    Ok(Full { // 返回成功结果
        id: item.id, // 字段/参数 id
        src: item.src, // 字段/参数 src
        title: item.title.clone(), // 字段/参数 title
        url: poster, // 字段/参数 url
        path: dest, // 字段/参数 path
        video_name: video // 字段/参数 video_name
            .as_ref() // 调用方法 as_ref
            .map(|_| format!("{}.mp4", slug_of(&item.page))), // 映射转换值
        video, // 传入或列举 video
        resolution: item.resolution, // 字段/参数 resolution
        url_4k: None, // 字段/参数 url_4k
        url_1080: None, // 字段/参数 url_1080
        video_4k, // 传入或列举 video_4k
        video_1080, // 传入或列举 video_1080
    }) // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn parses_grid_items() { // 定义函数 parses_grid_items
        let html = r#"<li class="g1-collection-item"><article class="entry-tpl-grid entry-tpl-grid-m g1-card post-21641 post type-post category-anime resolutions-3840x2160">
        <div class="entry-featured-media "><a title="Elaina Blade Wandering Witch Live Wallpaper" class="g1-frame" href="https://moewalls.com/anime/elaina-blade-wandering-witch-live-wallpaper/"><div class="g1-frame-inner"><img width="364" height="205" src="https://moewalls.com/wp-content/uploads/2026/11/elaina-blade-wandering-witch-thumb-364x205.jpg" class="attachment-bimber-grid-standard wp-post-image" alt="" /></div></a></div>
        </article></li>"#; // 执行语句
        let items = parse_items(html); // 绑定变量 items
        assert_eq!(items.len(), 1); // 断言校验结果
        assert_eq!(items[0].id, 21641); // 断言校验结果
        assert_eq!( // 断言校验结果
            items[0].title, // 执行语句
            "Elaina Blade Wandering Witch Live Wallpaper" // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            items[0].thumb, // 执行语句
            "https://moewalls.com/wp-content/uploads/2026/11/elaina-blade-wandering-witch-thumb-364x205.jpg" // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            items[0].full_url.as_deref(), // 执行语句
            Some("https://moewalls.com/wp-content/uploads/2026/11/elaina-blade-wandering-witch-thumb.jpg") // 构造有值选项
        ); // 执行语句
        assert_eq!(items[0].src, SRC_MOEWALLS); // 断言校验结果
        assert!(items[0].is_video); // 断言校验结果
        assert_eq!(items[0].resolution, ResolutionTag::Uhd4k); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_resolution_classes_and_list_urls() { // 定义函数 parses_resolution_classes_and_list_urls
        assert_eq!( // 断言校验结果
            parse_resolution( // 调用 parse_resolution
                "post type-post resolutions-1920x1080", // 执行语句
                "Test Live Wallpaper" // 执行语句
            ), // 结束代码块
            ResolutionTag::P1080 // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            parse_resolution( // 调用 parse_resolution
                "post type-post resolutions-2560x1440", // 执行语句
                "Test Live Wallpaper" // 执行语句
            ), // 结束代码块
            ResolutionTag::Qhd2k // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            parse_resolution( // 调用 parse_resolution
                "post type-post resolutions-3840x2160", // 执行语句
                "Test Live Wallpaper" // 执行语句
            ), // 结束代码块
            ResolutionTag::Uhd4k // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            list_url(effective_path("", "", WebResFilter::Uhd4k), 1, ""), // 调用 list_url
            "https://moewalls.com/resolution/3840x2160/" // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            list_url(effective_path("", "", WebResFilter::P1080), 2, ""), // 调用 list_url
            "https://moewalls.com/resolution/1920x1080/page/2/" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_download_token_and_pages() { // 定义函数 parses_download_token_and_pages
        let html = r##"<div class="pagination"><a class="page-numbers" href="https://moewalls.com/page/2/">2</a><a class="page-numbers" href="https://moewalls.com/page/313/">313</a></div>
        <a id="moe-download" data-id ="21641" data-url="ABC%2Bdef" rel="nofollow" class="g1-button" href="#"> Download Wallpaper</a>"##; // 执行语句
        assert_eq!(parse_total_pages(html), 313); // 断言校验结果
        assert_eq!(download_token(html).as_deref(), Some("ABC%2Bdef")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn builds_list_urls() { // 定义函数 builds_list_urls
        assert_eq!( // 断言校验结果
            list_url("/category/anime/", 2, ""), // 调用 list_url
            "https://moewalls.com/category/anime/page/2/" // 执行语句
        ); // 执行语句
        assert_eq!(list_url("", 3, ""), "https://moewalls.com/page/3/"); // 断言校验结果
        assert_eq!(list_url("", 1, "elaina"), "https://moewalls.com/?s=elaina"); // 断言校验结果
    } // 结束代码块

    /// 真实联网冒烟测试（默认忽略）。运行：
    /// `cargo test moewalls_live -- --ignored --nocapture`（中文说明：测试）
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn moewalls_live_smoke() { // 定义函数 moewalls_live_smoke
        let p = list("/category/anime/", 1, "", WebResFilter::All).expect("category"); // 绑定变量 p
        assert!(!p.items.is_empty()); // 断言校验结果
        assert!(p.total_pages > 1); // 断言校验结果
        let first = p.items[0].clone(); // 绑定变量 first
        let dir = std::env::temp_dir().join("wp_moewalls_live"); // 绑定变量 dir
        let f = full(&first, &dir, WebResFilter::All).expect("detail"); // 绑定变量 f
        println!( // 输出控制台信息
            "moewalls ok id={} title={:?} poster={} video={:?}", // 执行语句
            f.id, f.title, f.url, f.video // 执行语句
        ); // 执行语句
        let bytes = std::fs::metadata(&f.path).map(|m| m.len()).unwrap_or(0); // 绑定变量 bytes
        assert!(bytes > 10_000); // 断言校验结果
        assert!(f.video.is_some(), "should expose an mp4 link"); // 断言校验结果
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块
} // 结束代码块
