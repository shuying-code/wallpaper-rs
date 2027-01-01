//! 远程桌面键鼠事件到 W3C 键码的映射器（适配 egui 0.29）。

use egui::{Key, Modifiers};
use wp_engine_remote::RemoteKeyEvent;

pub fn key_code(key: Key) -> Option<&'static str> {
    Some(match key {
        Key::ArrowDown => "ArrowDown",
        Key::ArrowLeft => "ArrowLeft",
        Key::ArrowRight => "ArrowRight",
        Key::ArrowUp => "ArrowUp",
        Key::Escape => "Escape",
        Key::Tab => "Tab",
        Key::Backspace => "Backspace",
        Key::Enter => "Enter",
        Key::Insert => "Insert",
        Key::Delete => "Delete",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "PageUp",
        Key::PageDown => "PageDown",
        Key::Space => "Space",
        Key::Minus => "Minus",
        Key::Plus | Key::Equals => "Equal",
        Key::Semicolon => "Semicolon",
        Key::Backslash => "Backslash",
        Key::Slash => "Slash",
        Key::OpenBracket => "BracketLeft",
        Key::CloseBracket => "BracketRight",
        Key::Quote => "Quote",
        Key::Comma => "Comma",
        Key::Period => "Period",
        Key::Backtick => "Backquote",
        Key::Num0 => "Digit0",
        Key::Num1 => "Digit1",
        Key::Num2 => "Digit2",
        Key::Num3 => "Digit3",
        Key::Num4 => "Digit4",
        Key::Num5 => "Digit5",
        Key::Num6 => "Digit6",
        Key::Num7 => "Digit7",
        Key::Num8 => "Digit8",
        Key::Num9 => "Digit9",
        Key::A => "KeyA",
        Key::B => "KeyB",
        Key::C => "KeyC",
        Key::D => "KeyD",
        Key::E => "KeyE",
        Key::F => "KeyF",
        Key::G => "KeyG",
        Key::H => "KeyH",
        Key::I => "KeyI",
        Key::J => "KeyJ",
        Key::K => "KeyK",
        Key::L => "KeyL",
        Key::M => "KeyM",
        Key::N => "KeyN",
        Key::O => "KeyO",
        Key::P => "KeyP",
        Key::Q => "KeyQ",
        Key::R => "KeyR",
        Key::S => "KeyS",
        Key::T => "KeyT",
        Key::U => "KeyU",
        Key::V => "KeyV",
        Key::W => "KeyW",
        Key::X => "KeyX",
        Key::Y => "KeyY",
        Key::Z => "KeyZ",
        Key::F1 => "F1",
        Key::F2 => "F2",
        Key::F3 => "F3",
        Key::F4 => "F4",
        Key::F5 => "F5",
        Key::F6 => "F6",
        Key::F7 => "F7",
        Key::F8 => "F8",
        Key::F9 => "F9",
        Key::F10 => "F10",
        Key::F11 => "F11",
        Key::F12 => "F12",
        _ => return None,
    })
}

pub fn is_text_key(key: Key) -> bool {
    matches!(
        key,
        Key::Space
            | Key::Minus
            | Key::Plus
            | Key::Equals
            | Key::Colon
            | Key::Comma
            | Key::Period
            | Key::Slash
            | Key::Backslash
            | Key::Semicolon
            | Key::Quote
            | Key::OpenBracket
            | Key::CloseBracket
            | Key::Backtick
            | Key::Questionmark
            | Key::Pipe
            | Key::Num0
            | Key::Num1
            | Key::Num2
            | Key::Num3
            | Key::Num4
            | Key::Num5
            | Key::Num6
            | Key::Num7
            | Key::Num8
            | Key::Num9
            | Key::A
            | Key::B
            | Key::C
            | Key::D
            | Key::E
            | Key::F
            | Key::G
            | Key::H
            | Key::I
            | Key::J
            | Key::K
            | Key::L
            | Key::M
            | Key::N
            | Key::O
            | Key::P
            | Key::Q
            | Key::R
            | Key::S
            | Key::T
            | Key::U
            | Key::V
            | Key::W
            | Key::X
            | Key::Y
            | Key::Z
    )
}

/// 欧洲键盘布局常将 Ctrl+Alt 用作 AltGr，不视为快捷键。
pub fn shortcut_modifier_active(modifiers: Modifiers) -> bool {
    (modifiers.ctrl && !modifiers.alt) || modifiers.mac_cmd
}

pub fn key_event_from_key(
    key: Key,
    pressed: bool,
    modifiers: Modifiers,
) -> Option<RemoteKeyEvent> {
    let code = key_code(key)?;
    if is_text_key(key) && !shortcut_modifier_active(modifiers) {
        return None;
    }
    Some(if pressed {
        RemoteKeyEvent::Down { key: code.into() }
    } else {
        RemoteKeyEvent::Up { key: code.into() }
    })
}

pub fn modifier_events(old: Modifiers, new: Modifiers) -> Vec<RemoteKeyEvent> {
    let mut events = Vec::new();
    let pairs = [
        ("ControlLeft", old.ctrl, new.ctrl),
        ("ShiftLeft", old.shift, new.shift),
        ("AltLeft", old.alt, new.alt),
        ("MetaLeft", old.mac_cmd, new.mac_cmd),
    ];
    for (code, was, now) in pairs {
        if was != now {
            events.push(if now {
                RemoteKeyEvent::Down { key: code.into() }
            } else {
                RemoteKeyEvent::Up { key: code.into() }
            });
        }
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_keys_and_shortcuts() {
        assert_eq!(key_code(Key::A), Some("KeyA"));
        assert_eq!(key_code(Key::Enter), Some("Enter"));
        assert_eq!(key_code(Key::F12), Some("F12"));
        assert_eq!(key_event_from_key(Key::C, true, Modifiers::default()), None);
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::default()
        };
        assert_eq!(
            key_event_from_key(Key::C, true, ctrl),
            Some(RemoteKeyEvent::Down { key: "KeyC".into() })
        );
        let mods = modifier_events(Modifiers::default(), ctrl);
        assert_eq!(
            mods,
            vec![RemoteKeyEvent::Down {
                key: "ControlLeft".into()
            }]
        );
    }
}
