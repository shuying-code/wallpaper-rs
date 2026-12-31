//! 网上壁纸库客户端 —— 彼岸图网 4K 站（`pic.netbian.com`）。
//!
//! 全部对应站点真实的 HTTP 接口：
//! - **分类浏览**：`GET /4k*/`、`GET /4k*/index_N.html`（分页）。
//! - **关键词搜索**：`POST /e/search/index.php`（表单字段 `keyboard`），
//!   站点 302 跳转到 `/search/{id}-0.html`，翻页用 `/search/{id}-N.html`。
//! - **原图下载**：详情页 `/tupian/{id}.html` 里 `#img` 的 `src` 即原始大图
//!   直链（`/uploads/allimg/...jpg`），直接 GET 即可下载。
//!
//! 站点为 UTF-8 编码，因此关键词无需再做 GBK 转码。

use crate::provider::websrc::{ // 引入模块 crate::provider::websrc::
    absolute_join, attr_after, download_to, ext_of, urlencode, Category, Full, Item, Page, // 执行语句
    ResolutionTag, WebResFilter, SRC_NETBIAN, // 构造或分支 ResolutionTag
}; // 结束代码块
use std::path::Path; // 引入模块 std::path::Path

/// 站点根地址（4K 站）。
pub const BASE: &str = "https://pic.netbian.com"; // 定义常量 BASE
/// 下载/请求时携带的 Referer，避免被防盗链拦截。
pub const REFERER: &str = "https://pic.netbian.com/"; // 定义常量 REFERER

/// 4K 站分类导航（`path` 为空表示首页「全部/最新」）。
pub const CATEGORIES: &[Category] = &[ // 定义常量 CATEGORIES
    Category { // 构造或分支 Category
        name: "全部", // 字段/参数 name
        path: "", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K动漫", // 字段/参数 name
        path: "/4kdongman/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K游戏", // 字段/参数 name
        path: "/4kyouxi/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K美女", // 字段/参数 name
        path: "/4kmeinv/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K风景", // 字段/参数 name
        path: "/4kfengjing/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K剧照", // 字段/参数 name
        path: "/4kjuzhao/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K汽车", // 字段/参数 name
        path: "/4kqiche/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K动物", // 字段/参数 name
        path: "/4kdongwu/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K宗教", // 字段/参数 name
        path: "/4kzongjiao/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K背景", // 字段/参数 name
        path: "/4kbeijing/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K手机", // 字段/参数 name
        path: "/shoujibizhi/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "车机", // 字段/参数 name
        path: "/cheji/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "5K带鱼屏", // 字段/参数 name
        path: "/5120x2160/", // 字段/参数 path
    }, // 结束代码块
    Category { // 构造或分支 Category
        name: "4K极简", // 字段/参数 name
        path: "/s/4Kjijian/", // 字段/参数 path
    }, // 结束代码块
]; // 执行语句

/// 使用全站共享 agent（带 Cookie 罐）：彼岸图网在百度 WAF 之后，必须把首包下发的
/// `abymg_id` 等 Cookie 回传，否则后续请求会被拦截（「接口访问不通」）。
fn agent() -> ureq::Agent { // 定义函数 agent
    crate::provider::websrc::agent() // 字段/参数 crate
} // 结束代码块

/// 带浏览器式请求头 + 退避重试的 GET。
fn get(url: &str) -> Result<String, String> { // 定义函数 get
    crate::provider::websrc::get_text(url, REFERER) // 字段/参数 crate
} // 结束代码块

/// 把站点里可能出现的相对地址补全为绝对地址。
fn absolute(u: &str) -> String { // 定义函数 absolute
    absolute_join(BASE, u) // 调用 absolute_join
} // 结束代码块

/// 构造分类分页地址：第 1 页是栏目根，第 N(≥2) 页是 `index_N.html`。
fn category_url(path: &str, page: u32) -> String { // 定义函数 category_url
    let base = if path.is_empty() { // 绑定变量 base
        format!("{BASE}/") // 格式化字符串
    } else { // 否则分支
        format!("{BASE}{path}") // 格式化字符串
    }; // 结束代码块
    if page <= 1 { // 条件判断
        base // 执行语句
    } else { // 否则分支
        format!("{base}index_{page}.html") // 格式化字符串
    } // 结束代码块
} // 结束代码块

/// 从 `/tupian/{id}.html` 里取数字 id。
fn extract_id(chunk: &str) -> Option<u32> { // 定义函数 extract_id
    let i = chunk.find("/tupian/")?; // 绑定变量 i
    let rest = &chunk[i + "/tupian/".len()..]; // 绑定变量 rest
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect(); // 绑定变量 digits
    digits.parse().ok() // 执行语句
} // 结束代码块

/// 推断彼岸图网条目的清晰度：优先 `data-w` / `data-h`，其次标题关键词，再按分类路径回退。
fn infer_resolution(li_attrs: &str, title: &str, cat_path: &str) -> ResolutionTag { // 定义函数 infer_resolution
    if let (Some(ws), Some(hs)) = ( // 模式匹配条件分支
        attr_after(li_attrs, "data-w=\""), // 调用 attr_after
        attr_after(li_attrs, "data-h=\""), // 调用 attr_after
    ) { // 执行语句
        if let (Ok(w), Ok(h)) = (ws.parse::<u32>(), hs.parse::<u32>()) { // 模式匹配条件分支
            let tag = ResolutionTag::from_dimensions(w, h); // 绑定变量 tag
            if tag != ResolutionTag::Unknown { // 条件判断
                return tag; // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    let lower = title.to_ascii_lowercase(); // 绑定变量 lower
    if lower.contains("1920x1080") || lower.contains("1920*1080") || lower.contains("1080p") { // 条件判断
        return ResolutionTag::P1080; // 返回结果
    } // 结束代码块
    if lower.contains("2560x1440") || lower.contains("2560*1440") || lower.contains("2k") { // 条件判断
        return ResolutionTag::Qhd2k; // 返回结果
    } // 结束代码块
    if lower.contains("4k") // 条件判断
        || lower.contains("5k") // 执行语句
        || lower.contains("8k") // 执行语句
        || lower.contains("3840x2160") // 执行语句
        || lower.contains("3840*2160") // 执行语句
        || lower.contains("5120x") // 执行语句
    { // 开始代码块
        return ResolutionTag::Uhd4k; // 返回结果
    } // 结束代码块
    if cat_path.is_empty() // 条件判断
        || cat_path.starts_with("/4k") // 执行语句
        || cat_path.starts_with("/s/4K") // 执行语句
        || cat_path == "/5120x2160/" // 执行语句
    { // 开始代码块
        ResolutionTag::Uhd4k // 执行语句
    } else { // 否则分支
        ResolutionTag::Unknown // 执行语句
    } // 结束代码块
} // 结束代码块

/// 解析列表页里的所有壁纸卡片。
fn parse_items(html: &str, cat_path: &str) -> Vec<Item> { // 定义函数 parse_items
    // 优先只取列表容器（`class="slist"`，手机壁纸页是 `class="alist"`）到第一个
    // `</ul>` 之间的条目，避开友情链接等无关内容。
    let start = html // 绑定变量 start
        .find("class=\"slist\"") // 调用方法 find
        .or_else(|| html.find("class=\"alist\"")); // 调用方法 or_else
    let region = match start { // 绑定变量 region
        Some(i) => { // 构造有值选项
            let r = &html[i..]; // 绑定变量 r
            match r.find("</ul>") { // 模式匹配分支
                Some(j) => &r[..j], // 构造有值选项
                None => r, // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        None => html, // 匹配分支处理
    }; // 结束代码块
    let mut out = Vec::new(); // 声明可变变量 out
    // 以 `<li` 切分，兼容 `<li>` 与 `<li data-w="…" data-h="…">` 两种写法。
    for raw in region.split("<li") { // 遍历循环
        let Some(gt) = raw.find('>') else { continue }; // 绑定变量 Some
        let li_attrs = &raw[..gt]; // 绑定变量 li_attrs
        let body = &raw[gt + 1..]; // 绑定变量 body
        let chunk = match body.find("</li>") { // 绑定变量 chunk
            Some(j) => &body[..j], // 构造有值选项
            None => body, // 匹配分支处理
        }; // 结束代码块
        let Some(id) = extract_id(chunk) else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        let Some(src) = attr_after(chunk, "src=\"") else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        let title = attr_after(chunk, "alt=\"").unwrap_or_default(); // 绑定变量 title
        let resolution = infer_resolution(li_attrs, &title, cat_path); // 绑定变量 resolution
        out.push(Item { // 执行语句
            id, // 传入或列举 id
            title, // 传入或列举 title
            thumb: absolute(&src), // 字段/参数 thumb
            page: format!("{BASE}/tupian/{id}.html"), // 字段/参数 page
            src: SRC_NETBIAN, // 字段/参数 src
            full_url: None, // 字段/参数 full_url
            full_url_1080: None, // 字段/参数 full_url_1080
            video_url: None, // 字段/参数 video_url
            video_url_4k: None, // 字段/参数 video_url_4k
            is_video: false, // 字段/参数 is_video
            resolution, // 传入或列举 resolution
        }); // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 取字符串末尾的十进制数字（无则 0）。
fn trailing_num(s: &str) -> u32 { // 定义函数 trailing_num
    crate::provider::websrc::trailing_num(s) // 字段/参数 crate
} // 结束代码块

/// 在字符串里反复匹配 `marker` 后面的数字并取最大值。
///
/// - 分类：`marker = "index_"`，数字即页码（1 基）。
/// - 搜索：`marker = "/search/"`，需先跳过结果 id 与 `-`，数字为 0 基页号。
fn max_number_after(s: &str, marker: &str, skip_id_dash: bool, plus_one: bool) -> u32 { // 定义函数 max_number_after
    let mut maxn = 0u32; // 声明可变变量 maxn
    let mut idx = 0usize; // 声明可变变量 idx
    let bytes = s.as_bytes(); // 绑定变量 bytes
    while let Some(rel) = s[idx..].find(marker) { // 模式匹配循环
        let mut p = idx + rel + marker.len(); // 声明可变变量 p
        if skip_id_dash { // 条件判断
            while p < bytes.len() && bytes[p].is_ascii_digit() { // 条件循环
                p += 1; // 执行语句
            } // 结束代码块
            if p < bytes.len() && bytes[p] == b'-' { // 条件判断
                p += 1; // 执行语句
            } else { // 否则分支
                idx = p.max(idx + 1); // 赋值 idx
                if idx >= s.len() { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
                continue; // 跳过本轮继续循环
            } // 结束代码块
        } // 结束代码块
        let digits: String = s[p..].chars().take_while(|c| c.is_ascii_digit()).collect(); // 绑定变量 digits
        if let Ok(n) = digits.parse::<u32>() { // 模式匹配条件分支
            maxn = maxn.max(if plus_one { n + 1 } else { n }); // 赋值 maxn
        } // 结束代码块
        idx = p + digits.len().max(1); // 赋值 idx
        if idx >= s.len() { // 条件判断
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块
    maxn // 执行语句
} // 结束代码块

/// 从分页区（`class="page"`）推断总页数：优先「尾页」链接，缺失时回退到
/// 分页区里出现的最大页码。
fn parse_total_pages(html: &str, search: bool) -> u32 { // 定义函数 parse_total_pages
    let region = match html.find("class=\"page\"") { // 绑定变量 region
        Some(i) => { // 构造有值选项
            let r = &html[i..]; // 绑定变量 r
            match r.find("</div>") { // 模式匹配分支
                Some(j) => &r[..j], // 构造有值选项
                None => r, // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        None => return 1, // 匹配分支处理
    }; // 结束代码块
    // 1) 尾页链接（href 位于「尾页」文字之前）。
    if let Some(pos) = region.find("尾页") { // 模式匹配条件分支
        if let Some(h) = region[..pos].rfind("href=\"") { // 模式匹配条件分支
            let rest = &region[h + "href=\"".len()..]; // 绑定变量 rest
            let end = rest.find('"').unwrap_or(rest.len()); // 绑定变量 end
            let n = trailing_num(rest[..end].trim_end_matches(".html")); // 绑定变量 n
            if n > 0 { // 条件判断
                return if search { n + 1 } else { n }; // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    // 2) 回退：分页区里最大的页码。
    let n = if search { // 绑定变量 n
        max_number_after(region, "/search/", true, true) // 调用 max_number_after
    } else { // 否则分支
        max_number_after(region, "index_", false, false) // 调用 max_number_after
    }; // 结束代码块
    n.max(1) // 执行语句
} // 结束代码块

/// 从任意 `/search/{id}-N.html` 链接里取结果 id。
fn parse_search_id(html: &str) -> Option<u32> { // 定义函数 parse_search_id
    let region = match html.find("class=\"page\"") { // 绑定变量 region
        Some(i) => &html[i..], // 构造有值选项
        None => html, // 匹配分支处理
    }; // 结束代码块
    let i = region.find("/search/")?; // 绑定变量 i
    let rest = &region[i + "/search/".len()..]; // 绑定变量 rest
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect(); // 绑定变量 digits
    digits.parse().ok() // 执行语句
} // 结束代码块

/// 解析详情页 `#img` 的原图直链（返回 `(绝对地址, 标题)`）。
fn parse_detail_image(html: &str) -> Option<(String, String)> { // 定义函数 parse_detail_image
    let i = html.find("class=\"photo-pic\"")?; // 绑定变量 i
    let r = &html[i..]; // 绑定变量 r
    let region = match r.find("</div>") { // 绑定变量 region
        Some(j) => &r[..j], // 构造有值选项
        None => r, // 匹配分支处理
    }; // 结束代码块
    let src = attr_after(region, "src=\"")?; // 绑定变量 src
    let alt = attr_after(region, "alt=\"").unwrap_or_default(); // 绑定变量 alt
    Some((absolute(&src), alt)) // 构造有值选项
} // 结束代码块

fn html_title(html: &str) -> Option<String> { // 定义函数 html_title
    let i = html.find("<title>")?; // 绑定变量 i
    let rest = &html[i + "<title>".len()..]; // 绑定变量 rest
    let end = rest.find("</title>")?; // 绑定变量 end
    Some(rest[..end].trim().to_string()) // 构造有值选项
} // 结束代码块

/// 浏览某个分类的第 `page` 页（1 基）。
fn fetch_category(path: &str, page: u32) -> Result<Page, String> { // 定义函数 fetch_category
    let html = get(&category_url(path, page.max(1)))?; // 绑定变量 html
    let total = parse_total_pages(&html, false).max(1); // 绑定变量 total
    Ok(Page { // 返回成功结果
        items: parse_items(&html, path), // 字段/参数 items
        page, // 传入或列举 page
        total_pages: total, // 字段/参数 total_pages
        has_more: page < total, // 字段/参数 has_more
        search_id: None, // 字段/参数 search_id
    }) // 结束代码块
} // 结束代码块

/// 关键词搜索：`id` 已知且 `page > 1` 时直接翻页，否则重新发起一次
/// `POST /e/search/index.php`（第 1 页）并顺带取回结果 `id`。
fn fetch_search(keyword: &str, page: u32, id: Option<u32>) -> Result<Page, String> { // 定义函数 fetch_search
    if let (Some(id), true) = (id, page > 1) { // 模式匹配条件分支
        let url = format!("{BASE}/search/{id}-{}.html", page - 1); // 绑定变量 url
        let html = get(&url)?; // 绑定变量 html
        let total = parse_total_pages(&html, true).max(1); // 绑定变量 total
        return Ok(Page { // 返回结果
            items: parse_items(&html, ""), // 字段/参数 items
            page, // 传入或列举 page
            total_pages: total, // 字段/参数 total_pages
            has_more: page < total, // 字段/参数 has_more
            search_id: Some(id), // 字段/参数 search_id
        }); // 结束代码块
    } // 结束代码块

    // 第 1 页：POST 表单，站点 302 跳到 /search/{id}-0.html。
    // 现在跟随跳转（沿用同一 Cookie 罐），再用最终 URL 解析搜索结果 id。
    let body = format!( // 绑定变量 body
        "keyboard={}&tempid=1&tbname=photo&show=title", // 执行语句
        urlencode(keyword) // 调用 urlencode
    ); // 执行语句
    let resp = agent() // 绑定变量 resp
        .post(&format!("{BASE}/e/search/index.php")) // 调用方法 post
        .set("Content-Type", "application/x-www-form-urlencoded") // 调用方法 set
        .set("Referer", REFERER) // 调用方法 set
        .set( // 调用方法 set
            "Accept", // 执行语句
            crate::provider::websrc::ACCEPT_HTML, // 字段/参数 crate
        ) // 结束代码块
        .set( // 调用方法 set
            "Accept-Language", // 执行语句
            crate::provider::websrc::ACCEPT_LANG, // 字段/参数 crate
        ) // 结束代码块
        .send_string(&body) // 调用方法 send_string
        .map_err(|e| format!("搜索请求失败：{e}"))?; // 错误处理与转换
    let final_url = resp.get_url().to_string(); // 绑定变量 final_url
    let html = resp // 绑定变量 html
        .into_string() // 调用方法 into_string
        .map_err(|e| format!("读取响应失败：{e}"))?; // 错误处理与转换
    let search_id = parse_search_id(&final_url).or_else(|| parse_search_id(&html)); // 绑定变量 search_id

    let total = parse_total_pages(&html, true).max(1); // 绑定变量 total
    Ok(Page { // 返回成功结果
        items: parse_items(&html, ""), // 字段/参数 items
        page: 1, // 字段/参数 page
        total_pages: total, // 字段/参数 total_pages
        has_more: 1 < total, // 字段/参数 has_more
        search_id, // 传入或列举 search_id
    }) // 结束代码块
} // 结束代码块

/// 统一入口：`keyword` 非空走搜索，否则按分类浏览。
pub fn list(path: &str, page: u32, keyword: &str, search_id: Option<u32>) -> Result<Page, String> { // 定义公开函数 list
    let kw = keyword.trim(); // 绑定变量 kw
    if kw.is_empty() { // 条件判断
        fetch_category(path, page) // 调用 fetch_category
    } else { // 否则分支
        fetch_search(kw, page, search_id) // 调用 fetch_search
    } // 结束代码块
} // 结束代码块

/// 取详情页原图地址并下载到 `cache_dir`，返回原图元信息。
pub fn full(item: &Item, cache_dir: &Path, _prefer: WebResFilter) -> Result<Full, String> { // 定义公开函数 full
    let html = get(&item.page)?; // 绑定变量 html
    let (url, alt) = parse_detail_image(&html).ok_or_else(|| "未找到原图地址".to_string())?; // 解构绑定变量
    std::fs::create_dir_all(cache_dir).ok(); // 字段/参数 std
    let dest = cache_dir.join(format!("netbian_{}.{}", item.id, ext_of(&url))); // 绑定变量 dest
    let need = match std::fs::metadata(&dest) { // 绑定变量 need
        Ok(m) => m.len() < 1024, // 返回成功结果
        Err(_) => true, // 返回错误结果
    }; // 结束代码块
    if need { // 条件判断
        download_to(&url, &dest, REFERER)?; // 调用 download_to
    } // 结束代码块
    let resolution = if item.resolution == ResolutionTag::Unknown { // 绑定变量 resolution
        crate::wallpaper::thumbs::image_dimensions(&dest) // 字段/参数 crate
            .map(|(w, h)| ResolutionTag::from_dimensions(w, h)) // 映射转换值
            .unwrap_or(ResolutionTag::Unknown) // 调用方法 unwrap_or
    } else { // 否则分支
        item.resolution // 执行语句
    }; // 结束代码块
    let (url_4k, url_1080) = match resolution { // 解构绑定变量
        ResolutionTag::Uhd4k => (Some(url.clone()), None), // 匹配分支处理
        ResolutionTag::P1080 => (None, Some(url.clone())), // 匹配分支处理
        _ => (None, None), // 匹配分支处理
    }; // 结束代码块
    let title = if alt.trim().is_empty() { // 绑定变量 title
        html_title(&html).unwrap_or_else(|| item.title.clone()) // 调用 html_title
    } else { // 否则分支
        alt // 执行语句
    }; // 结束代码块
    Ok(Full { // 返回成功结果
        id: item.id, // 字段/参数 id
        src: item.src, // 字段/参数 src
        title, // 传入或列举 title
        url, // 传入或列举 url
        path: dest, // 字段/参数 path
        video: None, // 字段/参数 video
        video_name: None, // 字段/参数 video_name
        resolution, // 传入或列举 resolution
        url_4k, // 传入或列举 url_4k
        url_1080, // 传入或列举 url_1080
        video_4k: None, // 字段/参数 video_4k
        video_1080: None, // 字段/参数 video_1080
    }) // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn parses_list_items_from_slist() { // 定义函数 parses_list_items_from_slist
        let html = r#"<div class="slist"><ul class="clearfix">
        <li><a href="/tupian/44679.html" target="_blank"><img src="/uploads/allimg/261104/122549-179376634911c8.jpg" alt="天空云朵 山脉 极简4K壁纸" /><b>天空云朵</b></a></li>
        <li><a href="/tupian/44394.html" target="_blank"><img src="/uploads/allimg/261018/080747-17922820678d67.jpg" alt="内藏山秋景4k壁纸" /><b>内藏山</b></a></li>
        </ul></div>"#; // 执行语句
        let items = parse_items(html, "/4kfengjing/"); // 绑定变量 items
        assert_eq!(items.len(), 2); // 断言校验结果
        assert_eq!(items[0].id, 44679); // 断言校验结果
        assert_eq!(items[0].title, "天空云朵 山脉 极简4K壁纸"); // 断言校验结果
        assert_eq!(items[0].resolution, ResolutionTag::Uhd4k); // 断言校验结果
        assert!(items[0] // 断言校验结果
            .thumb // 调用方法 thumb
            .starts_with("https://pic.netbian.com/uploads/")); // 调用方法 starts_with
        assert_eq!(items[0].page, "https://pic.netbian.com/tupian/44679.html"); // 断言校验结果
        assert_eq!(items[0].src, SRC_NETBIAN); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn infers_resolution_from_attrs_title_and_category() { // 定义函数 infers_resolution_from_attrs_title_and_category
        assert_eq!( // 断言校验结果
            infer_resolution( // 调用 infer_resolution
                r#" data-w="1920" data-h="1080""#, // 执行语句
                "风景壁纸", // 执行语句
                "/4kfengjing/" // 执行语句
            ), // 结束代码块
            ResolutionTag::P1080 // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            infer_resolution( // 调用 infer_resolution
                r#" data-w="3840" data-h="2160""#, // 执行语句
                "风景壁纸", // 执行语句
                "/shoujibizhi/" // 执行语句
            ), // 结束代码块
            ResolutionTag::Uhd4k // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            infer_resolution("", "星空 1920x1080 壁纸", ""), // 调用 infer_resolution
            ResolutionTag::P1080 // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            infer_resolution("", "海岸线4K壁纸", ""), // 调用 infer_resolution
            ResolutionTag::Uhd4k // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            infer_resolution("", "带鱼屏", "/5120x2160/"), // 调用 infer_resolution
            ResolutionTag::Uhd4k // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            infer_resolution("", "手机壁纸", "/shoujibizhi/"), // 调用 infer_resolution
            ResolutionTag::Unknown // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_category_total_pages() { // 定义函数 parses_category_total_pages
        let html = r#"<div class="page"><b>1</b><a href="/4kfengjing/index_2.html">2</a>
        <span class="slh">…</span><a href="/4kfengjing/index_326.html">326</a>
        <a href="/4kfengjing/index_2.html">下一页</a></div>"#; // 执行语句
        assert_eq!(parse_total_pages(html, false), 326); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_search_total_pages_is_zero_based() { // 定义函数 parses_search_total_pages_is_zero_based
        let html = r#"<div class="page"><b>1</b><a href="/search/220-1.html">2</a>
        <a href="/search/220-1.html">下一页</a><a href="/search/220-9.html">尾页</a></div>"#; // 执行语句
        assert_eq!(parse_total_pages(html, true), 10); // 断言校验结果
        assert_eq!(parse_search_id(html), Some(220)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_detail_image() { // 定义函数 parses_detail_image
        let html = r#"<div class="photo-pic"><a href="" id="img"><img src="/uploads/allimg/261104/122549-17937663495501.jpg" data-pic="/uploads/allimg/261104/122549-179376634911c8.jpg" alt="天空云朵 极简4K壁纸" title="x" /></a></div>"#; // 绑定变量 html
        let (url, alt) = parse_detail_image(html).unwrap(); // 解构绑定变量
        assert_eq!( // 断言校验结果
            url, // 传入或列举 url
            "https://pic.netbian.com/uploads/allimg/261104/122549-17937663495501.jpg" // 执行语句
        ); // 执行语句
        assert_eq!(alt, "天空云朵 极简4K壁纸"); // 断言校验结果
    } // 结束代码块

    /// 真实联网冒烟测试（默认忽略）。运行：
    /// `cargo test netbian_live -- --ignored --nocapture`（中文说明：测试）
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn netbian_live_smoke() { // 定义函数 netbian_live_smoke
        let cat = list("/4kfengjing/", 1, "", None).expect("category fetch"); // 绑定变量 cat
        assert!(!cat.items.is_empty(), "category should return items"); // 断言校验结果
        let first = cat.items[0].clone(); // 绑定变量 first

        let s1 = list("", 1, "风景", None).expect("search page 1"); // 绑定变量 s1
        assert!(!s1.items.is_empty(), "search should return items"); // 断言校验结果

        let dir = std::env::temp_dir().join("wp_netbian_live"); // 绑定变量 dir
        let full = full(&first, &dir, WebResFilter::Uhd4k).expect("detail + download"); // 绑定变量 full
        let bytes = std::fs::metadata(&full.path).expect("file exists").len(); // 绑定变量 bytes
        assert!(bytes > 10_000, "downloaded image should be non-trivial"); // 断言校验结果
        println!( // 输出控制台信息
            "netbian ok first=#{} {:?} bytes={}", // 执行语句
            full.id, full.title, bytes // 执行语句
        ); // 执行语句
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块

    /// 统计各分类的总页数（默认忽略）。运行：
    /// `cargo test netbian_live_stats -- --ignored --nocapture`（中文说明：测试）
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn netbian_live_stats() { // 定义函数 netbian_live_stats
        for c in CATEGORIES { // 遍历循环
            match fetch_category(c.path, 1) { // 模式匹配分支
                Ok(p) => println!( // 返回成功结果
                    "{:>10}  path={:<14} pages={:<5} first_page_items={}", // 执行语句
                    c.name, // 执行语句
                    c.path, // 执行语句
                    p.total_pages, // 执行语句
                    p.items.len() // 执行语句
                ), // 结束代码块
                Err(e) => println!("{:>10}  path={:<14} ERR={e}", c.name, c.path), // 返回错误结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
