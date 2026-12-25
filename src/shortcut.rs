use anyhow::{Context, Result, ensure};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

const NEEDS_MODIFIER: &str = if cfg!(target_os = "macos") {
    "Hold Control, Option or Command as well."
} else {
    "Hold Ctrl or Alt as well."
};

pub struct Shortcut {
    manager: GlobalHotKeyManager,
    active: Option<HotKey>,
}

impl Shortcut {
    pub fn new(pressed: impl Fn() + Send + Sync + 'static) -> Result<Self> {
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state == HotKeyState::Pressed {
                pressed();
            }
        }));
        Ok(Self { manager: GlobalHotKeyManager::new()?, active: None })
    }

    pub fn set(&mut self, keys: &str) -> Result<()> {
        let wanted = parse(keys)?;
        self.clear();
        self.manager.register(wanted).context("Another app already uses this shortcut.")?;
        self.active = Some(wanted);
        Ok(())
    }

    pub fn clear(&mut self) {
        if let Some(active) = self.active.take() {
            let _ = self.manager.unregister(active);
        }
    }
}

fn parse(keys: &str) -> Result<HotKey> {
    let wanted: HotKey = keys.parse().ok().context("This shortcut is not supported.")?;
    let function_key = keys.strip_prefix('F').is_some_and(|number| number.parse::<u8>().is_ok());
    ensure!(!wanted.mods.is_empty() || function_key, NEEDS_MODIFIER);
    Ok(wanted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DEFAULT_SHORTCUT;

    #[test]
    fn shortcuts_need_a_modifier_or_a_function_key() {
        for good in [DEFAULT_SHORTCUT, "Ctrl+Shift+KeyK", "Super+Digit1", "F9"] {
            assert!(parse(good).is_ok(), "{good}");
        }
        for bad in ["", "KeyK", "Space", "Alt", "Alt+", "Alt+Nothing"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
