//! 极简 XML 扫描器。
//!
//! Aura / Fan Xpert 的报文体量小（10–500 KB）且结构固定，引入完整 XML 依赖
//! 会给 `opt-level="z"` 的发行包增加体积；这里只做「取标签文本 / 取属性 /
//! 遍历同名节点」三件事，够用且零依赖。

/// 一个节点的起始位置与结束位置（不含结束标签）。
#[derive(Clone, Debug)] // 派生常用特征实现
pub struct Node { // 定义结构体 Node
    /// 起始标签之后的内容起点。
    pub body_start: usize, // 字段/参数 body_start
    /// 结束标签的起点。
    pub body_end: usize, // 字段/参数 body_end
    /// 起始标签内（`<tag ...>`）的文本，用于取属性。
    pub tag: String, // 字段/参数 tag
} // 结束代码块

/// 找到所有 `<tag ...> ... </tag>` 节点（不嵌套同名标签时可靠）。
pub fn nodes(src: &str, tag: &str) -> Vec<Node> { // 定义公开函数 nodes
    let open = format!("<{tag}"); // 绑定变量 open
    let close = format!("</{tag}>"); // 绑定变量 close
    let mut out = Vec::new(); // 声明可变变量 out
    let mut from = 0; // 声明可变变量 from
    while let Some(i) = src[from..].find(&open) { // 模式匹配循环
        let start = from + i; // 绑定变量 start
        // 避免 `<tagx` 被当成 `<tag`
        let after = src[start + open.len()..].chars().next(); // 绑定变量 after
        if !matches!( // 条件判断
            after, // 传入或列举 after
            Some('>') | Some(' ') | Some('\t') | Some('\r') | Some('\n') | Some('/') // 构造有值选项
        ) { // 执行语句
            from = start + open.len(); // 赋值 from
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let Some(gt_rel) = src[start..].find('>') else { // 绑定变量 Some
            break; // 跳出循环
        }; // 结束代码块
        let body_start = start + gt_rel + 1; // 绑定变量 body_start
        let Some(end_rel) = src[body_start..].find(&close) else { // 绑定变量 Some
            break; // 跳出循环
        }; // 结束代码块
        let body_end = body_start + end_rel; // 绑定变量 body_end
        out.push(Node { // 执行语句
            body_start, // 传入或列举 body_start
            body_end, // 传入或列举 body_end
            tag: src[start..body_start].to_string(), // 字段/参数 tag
        }); // 结束代码块
        from = body_end + close.len(); // 赋值 from
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 第一个同名节点的文本内容（trim 后）。
pub fn text(src: &str, tag: &str) -> Option<String> { // 定义公开函数 text
    nodes(src, tag) // 调用 nodes
        .into_iter() // 调用方法 into_iter
        .next() // 调用方法 next
        .map(|n| src[n.body_start..n.body_end].trim().to_string()) // 映射转换值
} // 结束代码块

/// 所有同名节点的文本内容。
pub fn texts(src: &str, tag: &str) -> Vec<String> { // 定义公开函数 texts
    nodes(src, tag) // 调用 nodes
        .into_iter() // 调用方法 into_iter
        .map(|n| src[n.body_start..n.body_end].trim().to_string()) // 映射转换值
        .collect() // 收集为集合
} // 结束代码块

/// 取节点内某个子标签的文本。
pub fn child_text(src: &str, node: &Node, tag: &str) -> Option<String> { // 定义公开函数 child_text
    text(&src[node.body_start..node.body_end], tag) // 调用 text
} // 结束代码块

/// 取起始标签里的属性值（`key="value"` 或 `key='value'`）。
pub fn attr(tag: &str, key: &str) -> Option<String> { // 定义公开函数 attr
    for quote in ['"', '\''] { // 遍历循环
        let pat = format!("{key}={quote}"); // 绑定变量 pat
        if let Some(i) = tag.find(&pat) { // 模式匹配条件分支
            let rest = &tag[i + pat.len()..]; // 绑定变量 rest
            if let Some(j) = rest.find(quote) { // 模式匹配条件分支
                return Some(rest[..j].to_string()); // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    None // 空选项值
} // 结束代码块

/// 转义后写入 XML 文本节点。
pub fn esc(s: &str) -> String { // 定义公开函数 esc
    s.replace('&', "&amp;") // 执行语句
        .replace('<', "&lt;") // 调用方法 replace
        .replace('>', "&gt;") // 调用方法 replace
} // 结束代码块

/// 把某个标签的文本替换成新值（只替换第一个）。找不到时返回 `None`。
pub fn replace_text(src: &str, tag: &str, value: &str) -> Option<String> { // 定义公开函数 replace_text
    let n = nodes(src, tag).into_iter().next()?; // 绑定变量 n
    let mut out = String::with_capacity(src.len() + value.len()); // 声明可变变量 out
    out.push_str(&src[..n.body_start]); // 执行语句
    out.push_str(value); // 执行语句
    out.push_str(&src[n.body_end..]); // 执行语句
    Some(out) // 构造有值选项
} // 结束代码块

/// 把第一个 `<funcid>N</funcid>` 改成 1：Aura 下发要求（cli 结论，必须照做）。
pub fn force_funcid_one(src: &str) -> String { // 定义公开函数 force_funcid_one
    replace_text(src, "funcid", "1").unwrap_or_else(|| src.to_string()) // 调用 replace_text
} // 结束代码块

/// 从 `key="N"` 形式的节点里取 key。
pub fn key_of(node: &Node) -> Option<u32> { // 定义公开函数 key_of
    attr(&node.tag, "key").and_then(|k| k.parse::<u32>().ok()) // 调用 attr
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn reads_text_and_attrs() { // 定义函数 reads_text_and_attrs
        let s = // 绑定变量 s
            r#"<root><a key="1"><name>Static</name></a><a key="2"><name>Wave</name></a></root>"#; // 执行语句
        assert_eq!(text(s, "name").unwrap(), "Static"); // 断言校验结果
        assert_eq!(texts(s, "name"), vec!["Static", "Wave"]); // 断言校验结果
        let ns = nodes(s, "a"); // 绑定变量 ns
        assert_eq!(ns.len(), 2); // 断言校验结果
        assert_eq!(key_of(&ns[1]).unwrap(), 2); // 断言校验结果
        assert_eq!(child_text(s, &ns[1], "name").unwrap(), "Wave"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn funcid_is_forced_to_one() { // 定义函数 funcid_is_forced_to_one
        let s = "<root><funcid>20</funcid><x>1</x></root>"; // 绑定变量 s
        assert_eq!( // 断言校验结果
            force_funcid_one(s), // 调用 force_funcid_one
            "<root><funcid>1</funcid><x>1</x></root>" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn self_closing_and_prefix_tags_are_not_confused() { // 定义函数 self_closing_and_prefix_tags_are_not_confused
        let s = r#"<root><ledlist><ledcount>4</ledcount></ledlist><ledger>9</ledger></root>"#; // 绑定变量 s
        assert_eq!(nodes(s, "led").len(), 0); // 断言校验结果
        assert_eq!(text(s, "ledcount").unwrap(), "4"); // 断言校验结果
    } // 结束代码块
} // 结束代码块
