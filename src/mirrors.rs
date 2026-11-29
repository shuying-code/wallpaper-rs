//! 运行时依赖的公共 GitHub 加速渠道。
//!
//! mpv、DirectML 运行库与人脸模型都可能在 GitHub 直连不稳定时下载。这里只保留
//! 一份候选列表；各下载器仍会并发测速，失败后按顺序回退，并可用环境变量追加
//! 自定义地址。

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
