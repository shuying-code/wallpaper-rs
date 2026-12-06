//! 运行时依赖的公共 GitHub 加速渠道。
//!
//! mpv、DirectML 运行库与人脸模型都可能在 GitHub 直连不稳定时下载。这里只保留
//! 一份候选列表；各下载器仍会并发测速，失败后按顺序回退，并可用环境变量追加
//! 自定义地址。

use std::io::Read;
use std::time::Duration;

pub const GITHUB_PROXIES: &[&str] = &[
    "https://gh-proxy.com/",
    "https://ghfast.top/",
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

/// 生成「镜像前缀 + 原始 GitHub 地址」候选，最后附加直连地址。
pub fn github_urls(direct: &str) -> Vec<String> {
    let mut urls: Vec<String> = GITHUB_PROXIES
        .iter()
        .map(|prefix| format!("{prefix}{direct}"))
        .collect();
    urls.push(direct.to_string());
    urls
}

/// 读取 GitHub API 的小型 JSON 响应。
///
/// 加速代理也可能返回错误页或被篡改的响应，因此限制响应体大小，避免在解析前
/// 就把任意长度内容读入内存。SHA-256 仍由调用方校验，不能用本函数的成功返回
/// 直接作为文件可信的依据。
pub(crate) fn fetch_github_json(
    url: &str,
    user_agent: &str,
    timeout: Duration,
    max_bytes: usize,
) -> Option<serde_json::Value> {
    let agent = ureq::AgentBuilder::new()
        .user_agent(user_agent)
        .timeout_connect(timeout.min(Duration::from_secs(4)))
        .timeout_read(timeout)
        .timeout(timeout)
        .build();
    let mut body = Vec::new();
    agent
        .get(url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .ok()?
        .into_reader()
        .take(max_bytes as u64 + 1)
        .read_to_end(&mut body)
        .ok()?;
    if body.len() > max_bytes {
        return None;
    }
    serde_json::from_slice(&body).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_pool_is_large_and_unique() {
        assert!(GITHUB_PROXIES.len() >= 14);
        let mut seen = std::collections::BTreeSet::new();
        for proxy in GITHUB_PROXIES {
            assert!(proxy.starts_with("https://") && proxy.ends_with('/'));
            assert!(seen.insert(*proxy), "duplicate proxy: {proxy}");
        }
        let urls = github_urls("https://github.com/a/b.7z");
        assert_eq!(urls.len(), GITHUB_PROXIES.len() + 1);
        assert_eq!(urls.last().unwrap(), "https://github.com/a/b.7z");
    }
}
