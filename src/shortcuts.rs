//! One keyboard trigger, or a mouse button with an optional held key.
//! The first two values are Win32 MOD_* and VK_* codes.
use crate::model::Fallible;
pub type Binding = (u32, u32, u32);
pub fn shortcut(s: &str) -> Fallible<Binding> {
    let mut parts: Vec<_> = s
        .split('+')
        .map(|k| k.trim().to_ascii_uppercase())
        .collect();
    let mouse = match parts.last().map(String::as_str) {
        Some("MOUSE4" | "XBUTTON1") => 4,
        Some("MOUSE5" | "XBUTTON2") => 5,
        Some("MOUSE3" | "MIDDLE") => 3,
        _ => 0,
    };
    if mouse != 0 {
        parts.pop();
    }
    let mut mods = 0;
    let mut key = 0;
    for (i, k) in parts.iter().enumerate() {
        let flag = match k.as_str() {
            "ALT" => 1,
            "CTRL" | "CONTROL" => 2,
            "SHIFT" => 4,
            "WIN" => 8,
            _ => 0,
        };
        if flag != 0 {
            if mods & flag != 0 {
                return Err("Duplicate modifier".into());
            }
            mods |= flag;
            if mouse == 0 && i + 1 == parts.len() {
                key = match flag {
                    1 => 18,
                    2 => 17,
                    4 => 16,
                    _ => 91,
                };
            }
        } else if i + 1 == parts.len() {
            key = virtual_key(k).ok_or_else(|| format!("Unknown key — {k}"))?;
        } else {
            return Err("Use modifiers before the trigger key.".into());
        }
    }
    if mouse == 0 && key == 0 {
        return Err("Select a key.".into());
    }
    Ok((mods, key, mouse))
}
fn virtual_key(k: &str) -> Option<u32> {
    if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(k.as_bytes()[0] as u32);
    }
    if let Some(n) = k
        .strip_prefix('F')
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|n| (1..=24).contains(n))
    {
        return Some(111 + n);
    }
    if let Some(n) = k
        .strip_prefix("NUMPAD")
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|n| *n < 10)
    {
        return Some(96 + n);
    }
    // Additional OEM, media and layout-specific keys use their decimal VK code.
    if let Some(n) = k
        .strip_prefix("VK")
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|n| (8..=254).contains(n))
    {
        return Some(n);
    }
    Some(match k {
        "BACKSPACE" => 8,
        "TAB" => 9,
        "CLEAR" => 12,
        "ENTER" | "RETURN" => 13,
        "PAUSE" => 19,
        "CAPSLOCK" => 20,
        "ESC" | "ESCAPE" => 27,
        "SPACE" => 32,
        "PAGEUP" => 33,
        "PAGEDOWN" => 34,
        "END" => 35,
        "HOME" => 36,
        "LEFT" | "ARROWLEFT" => 37,
        "UP" | "ARROWUP" => 38,
        "RIGHT" | "ARROWRIGHT" => 39,
        "DOWN" | "ARROWDOWN" => 40,
        "PRINTSCREEN" => 44,
        "INSERT" => 45,
        "DELETE" => 46,
        "CONTEXTMENU" => 93,
        "NUMPADMULTIPLY" => 106,
        "NUMPADADD" => 107,
        "NUMPADSUBTRACT" => 109,
        "NUMPADDECIMAL" => 110,
        "NUMPADDIVIDE" => 111,
        "NUMLOCK" => 144,
        "SCROLLLOCK" => 145,
        "BROWSERBACK" => 166,
        "BROWSERFORWARD" => 167,
        "AUDIOVOLUMEMUTE" => 173,
        "AUDIOVOLUMEDOWN" => 174,
        "AUDIOVOLUMEUP" => 175,
        "MEDIATRACKNEXT" => 176,
        "MEDIATRACKPREVIOUS" => 177,
        "MEDIASTOP" => 178,
        "MEDIAPLAYPAUSE" => 179,
        "SEMICOLON" => 186,
        "EQUAL" => 187,
        "COMMA" => 188,
        "MINUS" => 189,
        "PERIOD" => 190,
        "SLASH" => 191,
        "BACKQUOTE" => 192,
        "BRACKETLEFT" => 219,
        "BACKSLASH" => 220,
        "BRACKETRIGHT" => 221,
        "QUOTE" => 222,
        "INTLBACKSLASH" => 226,
        _ => return None,
    })
}

// A held-key chord takes precedence over a less specific mouse shortcut.
pub fn mouse_action(
    bindings: &[Binding],
    button: u32,
    mods: u32,
    down: impl Fn(u32) -> bool,
) -> Option<usize> {
    bindings
        .iter()
        .enumerate()
        .filter(|(_, b)| b.2 == button && b.0 == mods && (b.1 == 0 || down(b.1)))
        .max_by_key(|(_, b)| b.1 != 0)
        .map(|(i, _)| i + 1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standalone() {
        for (s, v) in [
            ("F24", 135),
            ("J", 74),
            ("Esc", 27),
            ("Tab", 9),
            ("Space", 32),
            ("ArrowDown", 40),
            ("Numpad0", 96),
            ("Slash", 191),
            ("MediaPlayPause", 179),
            ("VK231", 231),
        ] {
            assert_eq!(shortcut(s), Ok((0, v, 0)))
        }
        assert_eq!(shortcut("Shift"), Ok((4, 16, 0)));
    }
    #[test]
    fn side_chords() {
        let b =
            ["Mouse4", "Ctrl+Mouse5", "Ctrl+K+Mouse5", "Alt+Mouse3"].map(|k| shortcut(k).unwrap());
        assert_eq!(mouse_action(&b, 4, 0, |_| false), Some(1));
        assert_eq!(mouse_action(&b, 5, 2, |_| false), Some(2));
        assert_eq!(mouse_action(&b, 5, 2, |k| k == 75), Some(3));
        assert_eq!(mouse_action(&b, 5, 6, |_| true), None);
        assert_eq!(mouse_action(&b, 3, 1, |_| false), Some(4));
        assert_eq!(shortcut("Ctrl+Shift+XButton1"), Ok((6, 0, 4)));
    }
}
