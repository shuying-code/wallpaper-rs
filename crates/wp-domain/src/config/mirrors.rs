//! 运行时依赖的公共 GitHub 加速渠道。
//!
//! mpv、DirectML 运行库与人脸模型都可能在 GitHub 直连不稳定时下载。这里只保留
//! 一份候选列表；各下载器仍会并发测速，失败后按顺序回退，并可用环境变量追加
//! 自定义地址。

use std::io::Read; // 引入模块 std::io::Read
use std::time::Duration; // 引入模块 std::time::Duration

pub const GITHUB_PROXIES: &[&str] = &[ // 定义常量 GITHUB_PROXIES
    "https://gh-proxy.com/", // 执行语句
    "https://ghfast.top/", // 执行语句
    "https://hk.gh-proxy.com/", // 执行语句
    "https://ghproxy.net/", // 执行语句
    "https://mirror.ghproxy.com/", // 执行语句
    "https://gh.llkk.cc/", // 执行语句
    "https://github.moeyy.xyz/", // 执行语句
    "https://gitdl.cn/", // 执行语句
    "https://ghproxy.cc/", // 执行语句
    "https://gh-proxy.net/", // 执行语句
    "https://ghproxy.cn/", // 执行语句
    "https://gh.xxooo.cf/", // 执行语句
    "https://ghp.ci/", // 执行语句
    "https://ghproxy.1888866.xyz/", // 执行语句
]; // 执行语句

/// 生成「镜像前缀 + 原始 GitHub 地址」候选，最后附加直连地址。
pub fn github_urls(direct: &str) -> Vec<String> { // 定义公开函数 github_urls
    let mut urls: Vec<String> = GITHUB_PROXIES // 声明可变变量 urls
        .iter() // 调用方法 iter
        .map(|prefix| format!("{prefix}{direct}")) // 映射转换值
        .collect(); // 收集为集合
    urls.push(direct.to_string()); // 执行语句
    urls // 执行语句
} // 结束代码块

/// 读取 GitHub API 的小型 JSON 响应。
///
/// 加速代理也可能返回错误页或被篡改的响应，因此限制响应体大小，避免在解析前
/// 就把任意长度内容读入内存。SHA-256 仍由调用方校验，不能用本函数的成功返回
/// 直接作为文件可信的依据。
pub fn fetch_github_json( // 定义公开函数 fetch_github_json
    url: &str, // 字段/参数 url
    user_agent: &str, // 字段/参数 user_agent
    timeout: Duration, // 字段/参数 timeout
    max_bytes: usize, // 字段/参数 max_bytes
) -> Option<serde_json::Value> { // 执行语句
    let agent = ureq::AgentBuilder::new() // 绑定变量 agent
        .user_agent(user_agent) // 调用方法 user_agent
        .timeout_connect(timeout.min(Duration::from_secs(4))) // 调用方法 timeout_connect
        .timeout_read(timeout) // 调用方法 timeout_read
        .timeout(timeout) // 调用方法 timeout
        .build(); // 调用方法 build
    let mut body = Vec::new(); // 声明可变变量 body
    agent // 执行语句
        .get(url) // 调用方法 get
        .set("Accept", "application/vnd.github+json") // 调用方法 set
        .call() // 调用方法 call
        .ok()? // 调用方法 ok
        .into_reader() // 调用方法 into_reader
        .take(max_bytes as u64 + 1) // 调用方法 take
        .read_to_end(&mut body) // 调用方法 read_to_end
        .ok()?; // 调用方法 ok
    if body.len() > max_bytes { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    serde_json::from_slice(&body).ok() // 字段/参数 serde_json
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn proxy_pool_is_large_and_unique() { // 定义函数 proxy_pool_is_large_and_unique
        assert!(GITHUB_PROXIES.len() >= 14); // 断言校验结果
        let mut seen = std::collections::BTreeSet::new(); // 声明可变变量 seen
        for proxy in GITHUB_PROXIES { // 遍历循环
            assert!(proxy.starts_with("https://") && proxy.ends_with('/')); // 断言校验结果
            assert!(seen.insert(*proxy), "duplicate proxy: {proxy}"); // 断言校验结果
        } // 结束代码块
        let urls = github_urls("https://github.com/a/b.7z"); // 绑定变量 urls
        assert_eq!(urls.len(), GITHUB_PROXIES.len() + 1); // 断言校验结果
        assert_eq!(urls.last().unwrap(), "https://github.com/a/b.7z"); // 断言校验结果
    } // 结束代码块
} // 结束代码块
