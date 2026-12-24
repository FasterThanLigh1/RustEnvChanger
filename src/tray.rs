//! The menu bar item and its dropdown.

use crate::store::{Project, Store, active_label, label};
use std::path::PathBuf;
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem},
};

#[derive(Debug, PartialEq)]
pub enum Action {
    Manage,
    Quit,
    /// `None` is Original.
    Switch(u64, Option<PathBuf>),
}

pub fn create() -> TrayIcon {
    let builder = TrayIconBuilder::new();
    #[cfg(target_os = "macos")]
    let builder = builder.with_icon_templated(icon());
    #[cfg(not(target_os = "macos"))]
    let builder = builder.with_icon(icon());
    builder
        .build()
        .expect("the system could not create the icon")
}

/// Rebuilds everything: the system moves checkmarks on click, even if the switch is then cancelled.
pub fn refresh(tray: &TrayIcon, store: Option<&Store>) {
    let projects = store.map_or(&[][..], |s| s.projects());
    let menu = Menu::new();
    let add = |item: &dyn IsMenuItem| menu.append(item).expect("menu items can always be added");
    for project in projects {
        add(&MenuItem::new(escape(&project.name), false, None));
        for (id, text, active) in entries(project) {
            add(&CheckMenuItem::with_id(id, escape(&text), true, active, None));
        }
        add(&PredefinedMenuItem::separator());
    }
    add(&MenuItem::with_id("manage", "Manage Projects…", true, None));
    add(&MenuItem::with_id("quit", "Quit EnvChanger", true, None));
    tray.set_menu(Some(Box::new(menu)));
    let last = store.and_then(|s| s.last_switched());
    // Windows shows no title, so there the tooltip is the only place for this.
    tray.set_title(last.map(|p| shorten(&active_label(p), 12)));
    let tooltip = last.map_or("EnvChanger".into(), |p| format!("{}: {}", p.name, active_label(p)));
    _ = tray.set_tooltip(Some(shorten(&tooltip, 60)));
}

/// Menu id, text and whether it is active. The id holds the path, not a position, so a menu that
/// was open while the project changed can never switch to a different file.
fn entries(project: &Project) -> Vec<(String, String, bool)> {
    let variants = project.variants.iter().map(|v| {
        (format!("{}:{}", project.id, v.display()), label(project, v), project.active.as_ref() == Some(v))
    });
    variants.chain([(format!("{}:", project.id), "Original".into(), project.active.is_none())]).collect()
}

pub fn parse(id: &str) -> Option<Action> {
    match id {
        "manage" => Some(Action::Manage),
        "quit" => Some(Action::Quit),
        _ => {
            let (project, path) = id.split_once(':')?;
            Some(Action::Switch(project.parse().ok()?, (!path.is_empty()).then(|| path.into())))
        }
    }
}

/// `&` marks a keyboard shortcut in menu text.
fn escape(text: &str) -> String {
    text.replace('&', "&&")
}

/// macOS hides wide items when the menu bar is full, and Windows cuts off long tooltips.
fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max { text.into() } else { text.chars().take(max - 1).chain(['…']).collect() }
}

/// Two arrows pointing opposite ways, drawn for Retina. macOS colours it to match the menu bar.
/// Windows does not, so there it needs a background to be visible on any taskbar.
fn icon() -> Icon {
    const SIZE: i32 = 36;
    let mut rgba = Vec::new();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let arrow = |x: i32, y: i32| {
                let shaft = (4..24).contains(&x) && y.abs() <= 1;
                let head = (22..32).contains(&x) && y.abs() <= (31 - x) * 7 / 9;
                shaft || head
            };
            let on = arrow(x, y - 11) || arrow(SIZE - 1 - x, y - 24);
            rgba.extend(match (cfg!(windows), on) {
                (true, true) => [255, 255, 255, 255],
                (true, false) => [47, 111, 224, 255],
                (false, true) => [0, 0, 0, 255],
                (false, false) => [0, 0, 0, 0],
            });
        }
    }
    Icon::from_rgba_with_scale(rgba, SIZE as u32, SIZE as u32, 2.0).expect("the size matches the pixels")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_map_back_to_their_switch() {
        let dev = PathBuf::from("/a:b/.env.dev");
        let project = Project {
            id: 7,
            name: "app".into(),
            folder: "/a:b".into(),
            base: "/a:b/.env".into(),
            variants: vec![dev.clone()],
            active: Some(dev.clone()),
        };
        let entries = entries(&project);
        assert_eq!((entries[0].1.as_str(), entries[0].2), (".env.dev", true));
        assert_eq!((entries[1].1.as_str(), entries[1].2), ("Original", false));
        assert_eq!(parse(&entries[0].0), Some(Action::Switch(7, Some(dev))));
        assert_eq!(parse(&entries[1].0), Some(Action::Switch(7, None)));
        assert_eq!(parse("junk"), None);
    }

    #[test]
    fn long_labels_are_shortened() {
        assert_eq!(shorten(".env.dev", 12), ".env.dev");
        assert_eq!(shorten(".env.production", 12), ".env.produc…");
    }
}
