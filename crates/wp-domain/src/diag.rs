//! 轻量级诊断面包屑钩子，用于解耦底层引擎与 `wp-engine-peripherals::report`。

use std::sync::OnceLock; // 引入模块 std::sync::OnceLock

type NoteHook = fn(&str); // 定义类型别名 NoteHook

static NOTE_HOOK: OnceLock<NoteHook> = OnceLock::new(); // 定义静态变量 NOTE_HOOK

/// 注册面包屑接收函数（由 `wp-engine-peripherals::report::install()` 调用）。
pub fn set_note_hook(hook: NoteHook) { // 定义公开函数 set_note_hook
    let _ = NOTE_HOOK.set(hook); // 绑定变量 _
} // 结束代码块

/// 记录一条诊断面包屑；未注册钩子时静默忽略。
pub fn note(msg: &str) { // 定义公开函数 note
    if let Some(hook) = NOTE_HOOK.get() { // 模式匹配条件分支
        hook(msg); // 调用 hook
    } // 结束代码块
} // 结束代码块
