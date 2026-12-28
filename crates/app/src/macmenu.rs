//! macOS: MDM's menus (Tasks, File, Downloads, View, Help) in the system's menu bar, made from
//! the same entries as the menu bar in the window (app.rs `menu_entries`), after the app's own
//! menu (About, Settings, Hide, Quit). The Mac look has no other menu bar; with any other theme
//! both are there.
//!
//! A command chosen comes back as its place in the entries ([`MacMenu::chosen`]), read at the
//! app's next frame.

use std::sync::{Arc, Mutex};

use tray_icon::menu::accelerator::{Accelerator, Code, Modifiers};
use tray_icon::menu::{
    CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu,
};

use crate::chrome::MenuEntry;

/// What the ids of this menu bar's items start with (the tray's menu has its own).
const PREFIX: &str = "menubar:";

/// The items chosen since the app last looked.
static CHOSEN: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Whether the chosen item `id` is the menu bar's; kept for the app when it is. Asked by the
/// one handler the menu library has, whoever set it (here, or tray.rs with its icon).
pub fn take(id: &MenuId) -> bool {
    let Some(n) = id.0.strip_prefix(PREFIX).and_then(|n| n.parse().ok()) else {
        return false;
    };
    CHOSEN.lock().unwrap_or_else(|e| e.into_inner()).push(n);
    true
}

/// One line of the menus, as compared from one look to the next.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Line {
    Item {
        text: String,
        enabled: bool,
        checked: bool,
    },
    Sub {
        text: String,
        enabled: bool,
    },
    End,
    Sep,
}

/// The menus as [`Line`]s, and each item's command in order.
fn lines<C: Copy>(menus: &[(String, Vec<MenuEntry<C>>)]) -> (Vec<Line>, Vec<C>) {
    fn add<C: Copy>(entries: &[MenuEntry<C>], out: &mut Vec<Line>, cmds: &mut Vec<C>) {
        let shown = |label| crate::chrome::plain(crate::i18n::tc("menu", label)).0;
        for e in entries {
            match e {
                MenuEntry::Item(label, c, enabled, checked)
                | MenuEntry::Radio(label, c, enabled, checked) => {
                    cmds.push(*c);
                    out.push(Line::Item {
                        text: shown(label),
                        enabled: *enabled,
                        checked: *checked,
                    });
                }
                MenuEntry::Sub(label, enabled, inner) => {
                    out.push(Line::Sub {
                        text: shown(label),
                        enabled: *enabled,
                    });
                    add(inner, out, cmds);
                    out.push(Line::End);
                }
                MenuEntry::Sep => out.push(Line::Sep),
            }
        }
    }
    let (mut out, mut cmds) = (Vec::new(), Vec::new());
    for (title, entries) in menus {
        out.push(Line::Sub {
            text: title.clone(),
            enabled: true,
        });
        add(entries, &mut out, &mut cmds);
        out.push(Line::End);
    }
    (out, cmds)
}

pub struct MacMenu<C> {
    lines: Vec<Line>,
    cmds: Vec<C>,
    /// The menu bar AppKit shows, kept as long as it does.
    menu: Option<Menu>,
    looked: Option<std::time::Instant>,
}

impl<C> Default for MacMenu<C> {
    fn default() -> Self {
        MacMenu {
            lines: Vec::new(),
            cmds: Vec::new(),
            menu: None,
            looked: None,
        }
    }
}

/// How often the entries are looked at for a change while the window draws.
const EVERY: std::time::Duration = std::time::Duration::from_millis(300);

impl<C: Copy + PartialEq> MacMenu<C> {
    /// Whether it is time to look at the entries again; asks for a frame when it will be, so the
    /// last change before the window rests is seen too.
    pub fn due(&mut self, ctx: &egui::Context) -> bool {
        if let Some(at) = self.looked
            && let Some(left) = EVERY.checked_sub(at.elapsed())
        {
            // One frame more after a burst of them, none while nothing is drawn.
            if ctx.input(|i| !i.events.is_empty()) {
                ctx.request_repaint_after(left);
            }
            return false;
        }
        self.looked = Some(std::time::Instant::now());
        true
    }

    /// The menu bar follows `menus` (each a title and its entries); `about` and `settings` are
    /// the app menu's own commands, `keys` the commands with a key of their own there. Made again
    /// only when a line changed.
    pub fn follow(
        &mut self,
        ctx: &egui::Context,
        menus: &[(String, Vec<MenuEntry<C>>)],
        (about, settings): (C, C),
        keys: &[(C, Code)],
    ) {
        let (lines, mut cmds) = lines(menus);
        cmds.extend([about, settings]);
        if self.menu.is_some() && lines == self.lines {
            // The same lines may stand for other commands (a queue in another's place).
            self.cmds = cmds;
            return;
        }
        if self.menu.is_none() {
            hear(ctx.clone());
        }
        let key = |c: &C| {
            keys.iter()
                .find(|(k, _)| k == c)
                .map(|(_, code)| Accelerator::new(Modifiers::META, *code))
        };
        let bar = Menu::new();
        let n = cmds.len();
        let app = app_menu(&format!("{PREFIX}{}", n - 2), &format!("{PREFIX}{}", n - 1));
        let _ = bar.append(&app);
        let mut open: Vec<Submenu> = Vec::new();
        let mut at = 0;
        for line in &lines {
            match line {
                Line::Sub { text, enabled } => {
                    let sub = Submenu::new(text.replace('&', "&&"), *enabled);
                    let _ = match open.last() {
                        Some(parent) => parent.append(&sub),
                        None => bar.append(&sub),
                    };
                    open.push(sub);
                }
                Line::End => {
                    open.pop();
                }
                Line::Sep => {
                    if let Some(parent) = open.last() {
                        let _ = parent.append(&PredefinedMenuItem::separator());
                    }
                }
                Line::Item {
                    text,
                    enabled,
                    checked,
                } => {
                    let id = format!("{PREFIX}{at}");
                    let text = text.replace('&', "&&");
                    let accel = key(&cmds[at]);
                    at += 1;
                    let Some(parent) = open.last() else { continue };
                    let _ = if *checked {
                        parent.append(&CheckMenuItem::with_id(id, text, *enabled, true, accel))
                    } else {
                        parent.append(&MenuItem::with_id(id, text, *enabled, accel))
                    };
                }
            }
        }
        bar.init_for_nsapp();
        self.menu = Some(bar);
        self.lines = lines;
        self.cmds = cmds;
    }

    /// The commands chosen since the last look. The menu bar is made again at the next one: the
    /// system ticks and unticks a chosen item by itself.
    pub fn chosen(&mut self) -> Vec<C> {
        let places = std::mem::take(&mut *CHOSEN.lock().unwrap_or_else(|e| e.into_inner()));
        if !places.is_empty() {
            self.lines.clear();
            self.looked = None;
        }
        places
            .into_iter()
            .filter_map(|n| self.cmds.get(n).copied())
            .collect()
    }
}

/// The app's own menu, the first one (macOS shows the app's name over it).
fn app_menu(about: &str, settings: &str) -> Submenu {
    let t = crate::i18n::t;
    let app = Submenu::new(crate::brand::NAME, true);
    let comma = Accelerator::new(Modifiers::META, Code::Comma);
    let title = crate::chrome::plain(crate::i18n::tc("menu", "&About Mister Download Manager")).0;
    let _ = app.append_items(&[
        &MenuItem::with_id(about, title, true, None),
        &PredefinedMenuItem::separator(),
        // i18n: the app's menu in macOS's menu bar: opens the Options window
        &MenuItem::with_id(settings, t("Settings..."), true, Some(comma)),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::services(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::hide(None),
        &PredefinedMenuItem::hide_others(None),
        &PredefinedMenuItem::show_all(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::quit(None),
    ]);
    app
}

/// Hears the menu library's choices where the tray icon hasn't set its handler (tray.rs, which
/// asks [`take`] first); one set already goes on hearing its own.
fn hear(ctx: egui::Context) {
    let before: Arc<Mutex<Option<tray_icon::menu::MenuEventHandler>>> = Arc::default();
    let theirs = before.clone();
    let old = MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        if take(&e.id) {
            crate::crash::asked();
            ctx.request_repaint();
            return;
        }
        let next = theirs.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(next) = next {
            next(e);
        }
    })));
    *before.lock().unwrap_or_else(|e| e.into_inner()) = old;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_keeps_its_command_in_order() {
        let menus = [(
            "File".to_owned(),
            vec![
                MenuEntry::Item("&Open", 1, true, false),
                MenuEntry::Sep,
                MenuEntry::Sub("More", true, vec![MenuEntry::Radio("A", 2, true, true)]),
                MenuEntry::Item("Close", 3, false, false),
            ],
        )];
        let (lines, cmds) = lines(&menus);
        assert_eq!(cmds, [1, 2, 3]);
        let item = |text: &str, enabled, checked| Line::Item {
            text: text.into(),
            enabled,
            checked,
        };
        let sub = |text: &str| Line::Sub {
            text: text.into(),
            enabled: true,
        };
        assert_eq!(
            lines,
            [
                sub("File"),
                item("Open", true, false),
                Line::Sep,
                sub("More"),
                item("A", true, true),
                Line::End,
                item("Close", false, false),
                Line::End,
            ]
        );
    }

    #[test]
    fn only_the_menu_bars_own_items_are_taken() {
        assert!(!take(&MenuId::new("7")));
        assert!(!take(&MenuId::new("menubar:x")));
    }
}
