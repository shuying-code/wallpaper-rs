//! 轻量级诊断面包屑钩子，用于解耦底层引擎与 `wp-engine-peripherals::report`。

use std::sync::OnceLock;

type NoteHook = fn(&str);

static NOTE_HOOK: OnceLock<NoteHook> = OnceLock::new();

/// 注册面包屑接收函数（由 `wp-engine-peripherals::report::install()` 调用）。
pub fn set_note_hook(hook: NoteHook) {
    let _ = NOTE_HOOK.set(hook);
}

/// 记录一条诊断面包屑；未注册钩子时静默忽略。
pub fn note(msg: &str) {
    if let Some(hook) = NOTE_HOOK.get() {
        hook(msg);
    }
}
