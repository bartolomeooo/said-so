use crate::picture;
use anyhow::Result;
use std::sync::Arc;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Toggle,
    Show,
    Update,
    Animations,
    Quit,
}

const CHOICES: [(Choice, &str); 5] = [
    (Choice::Toggle, "toggle"),
    (Choice::Show, "show"),
    (Choice::Update, "update"),
    (Choice::Animations, "animations"),
    (Choice::Quit, "quit"),
];

impl Choice {
    fn id(self) -> &'static str {
        CHOICES.iter().find(|(choice, _)| *choice == self).map_or("", |(_, id)| id)
    }

    fn from_id(id: &str) -> Option<Self> {
        CHOICES.iter().find(|(_, name)| *name == id).map(|(choice, _)| *choice)
    }
}

pub struct Menus {
    _tray: TrayIcon,
    menu: Menu,
    toggle: MenuItem,
    animations: Vec<CheckMenuItem>,
    #[cfg(target_os = "macos")]
    _bar: Menu,
}

impl Menus {
    pub fn new(animations: bool, choose: impl Fn(Choice) + Send + Sync + 'static) -> Result<Self> {
        let choose = Arc::new(choose);
        let chosen = choose.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some(choice) = Choice::from_id(event.id.as_ref()) {
                chosen(choice);
            }
        })));
        TrayIconEvent::set_event_handler(Some(move |event| {
            if cfg!(windows) && clicked(&event) {
                choose(Choice::Show);
            }
        }));

        let toggle = MenuItem::with_id(Choice::Toggle.id(), "Start recording", true, None);
        let moving = check(animations);
        let menu = Menu::with_items(&[
            &toggle,
            &MenuItem::with_id(Choice::Show.id(), "Open Said So", true, None),
            &PredefinedMenuItem::separator(),
            &moving,
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(Choice::Quit.id(), "Quit Said So", true, None),
        ])?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_menu_on_left_click(!cfg!(windows))
            .with_tooltip("Said So");
        let picture = picture::decode(picture::TRAY)?;
        #[cfg(target_os = "macos")]
        let tray = tray.with_icon_templated(Icon::from_rgba_with_scale(
            picture.pixels,
            picture.width,
            picture.height,
            2.0,
        )?);
        #[cfg(not(target_os = "macos"))]
        let tray = tray.with_icon(Icon::from_rgba(picture.pixels, picture.width, picture.height)?);
        #[cfg(target_os = "macos")]
        let (bar, moving_too) = bar(animations)?;
        Ok(Self {
            _tray: tray.build()?,
            menu,
            toggle,
            #[cfg(target_os = "macos")]
            animations: vec![moving, moving_too],
            #[cfg(not(target_os = "macos"))]
            animations: vec![moving],
            #[cfg(target_os = "macos")]
            _bar: bar,
        })
    }

    pub fn set_recording(&self, recording: bool) {
        self.toggle.set_text(if recording { "Stop recording" } else { "Start recording" });
    }

    pub fn set_animations(&self, animations: bool) {
        self.animations.iter().for_each(|item| item.set_checked(animations));
    }

    pub fn offer_update(&self, version: &str) {
        let text = format!("Update to {version}");
        let item = MenuItem::with_id(Choice::Update.id(), text, true, None);
        let _ = self.menu.insert(&item, 2);
    }
}

fn check(animations: bool) -> CheckMenuItem {
    CheckMenuItem::with_id(Choice::Animations.id(), "Animations", true, animations, None)
}

fn clicked(event: &TrayIconEvent) -> bool {
    use tray_icon::{MouseButton, MouseButtonState};
    matches!(
        event,
        TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
    )
}

#[cfg(target_os = "macos")]
fn bar(animations: bool) -> Result<(Menu, CheckMenuItem)> {
    use tray_icon::menu::Submenu;
    use tray_icon::menu::accelerator::{Accelerator, Code, Modifiers};
    let separator = PredefinedMenuItem::separator;
    let moving = check(animations);
    let command_q = Accelerator::new(Modifiers::META, Code::KeyQ);
    let app = Submenu::with_items(
        "Said So",
        true,
        &[
            &PredefinedMenuItem::about(None, None),
            &separator(),
            &moving,
            &separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &separator(),
            &MenuItem::with_id(Choice::Quit.id(), "Quit Said So", true, Some(command_q)),
        ],
    )?;
    let edit = Submenu::with_items(
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ],
    )?;
    let window = Submenu::with_items(
        "Window",
        true,
        &[&PredefinedMenuItem::minimize(None), &PredefinedMenuItem::close_window(None)],
    )?;
    let bar = Menu::with_items(&[&app, &edit, &window])?;
    bar.init_for_nsapp();
    Ok((bar, moving))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_has_its_own_name() {
        for (choice, id) in CHOICES {
            assert_eq!(Choice::from_id(id), Some(choice));
            assert_eq!(choice.id(), id);
        }
        assert_eq!(Choice::from_id("other"), None);
    }
}
