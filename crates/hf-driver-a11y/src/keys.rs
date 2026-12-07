//! The text of a key press as xa11y's [`Key`]s: `enter`, `ctrl+l`, `shift+tab`, `f5`.

use hf_driver::StepError;
use xa11y::input::Key;

/// A key press: the key to tap and the modifiers held while it is tapped.
pub type KeyPress = (Key, Vec<Key>);

fn modifier(name: &str) -> Option<Key> {
    match name {
        "ctrl" | "control" => Some(Key::Ctrl),
        "shift" => Some(Key::Shift),
        "alt" => Some(Key::Alt),
        "meta" | "super" | "cmd" | "win" => Some(Key::Meta),
        _ => None,
    }
}

fn named(name: &str) -> Option<Key> {
    Some(match name {
        "enter" | "return" => Key::Enter,
        "escape" | "esc" => Key::Escape,
        "backspace" => Key::Backspace,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "delete" | "del" => Key::Delete,
        "insert" => Key::Insert,
        "up" | "arrowup" => Key::ArrowUp,
        "down" | "arrowdown" => Key::ArrowDown,
        "left" | "arrowleft" => Key::ArrowLeft,
        "right" | "arrowright" => Key::ArrowRight,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        _ => {
            let n = name.strip_prefix('f')?.parse::<u8>().ok()?;
            if !(1..=24).contains(&n) {
                return None;
            }
            Key::F(n)
        }
    })
}

/// Reads `text` (case does not matter) as modifiers joined by `+` and a last key: a name
/// (`enter`, `escape`, `tab`, `space`, `backspace`, `delete`, `insert`, `up`, `down`, `left`,
/// `right`, `home`, `end`, `pageup`, `pagedown`, `f1` to `f24`) or one character. The `+` key
/// itself is written `plus`.
///
/// # Errors
/// `BadArgs` when the text is empty, a modifier is repeated or not one, or the key is unknown.
pub fn parse_key(text: &str) -> Result<KeyPress, StepError> {
    let bad = |why: &str| StepError::BadArgs(format!("not a key press `{text}`: {why}"));
    let lower = text.trim().to_lowercase();
    let mut parts: Vec<&str> = lower.split('+').map(str::trim).collect();
    let last = parts
        .pop()
        .filter(|k| !k.is_empty())
        .ok_or_else(|| bad("no key"))?;
    let key = if last == "plus" {
        Key::Char('+')
    } else if let Some(k) = named(last) {
        k
    } else if let Some(m) = modifier(last) {
        // A modifier alone is tapped as itself.
        m
    } else {
        let mut chars = last.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Key::Char(c),
            _ => return Err(bad("unknown key name")),
        }
    };
    let mut held = Vec::new();
    for part in parts {
        let m = modifier(part)
            .ok_or_else(|| bad("only ctrl, shift, alt and meta can come before the key"))?;
        if held.contains(&m) {
            return Err(bad("a modifier is repeated"));
        }
        held.push(m);
    }
    Ok((key, held))
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
