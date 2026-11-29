//! Barre de menus native de macOS (ticket n° 20) : les huit menus de `commands::MENUS`.
//!
//! La partie commune (traduction des commandes d'édition en événements egui) ne dépend d'aucun
//! système et se teste partout. La partie AppKit (module `appkit`) n'existe que sur macOS ;
//! ailleurs `NativeMenu::install` rend `None` et l'interface dessine les mêmes menus dans la
//! fenêtre.
//!
//! Un clic sur un élément de menu est reçu par le thread principal (AppKit), qui dépose une
//! commande dans un canal et réveille l'interface ; `MatterApp::logic` la lit, comme les
//! événements du réseau. L'état des éléments vient de `commands::availability`.

use std::sync::mpsc;

use eframe::egui;

use super::commands::{EditCommand, ItemState, MenuCommand};

/// Événements egui qui reproduisent une commande d'Édition. `clipboard` est le texte du
/// presse-papiers, lu au moment du clic (utile pour Coller seulement).
pub fn edit_events(command: EditCommand, clipboard: Option<String>) -> Vec<egui::Event> {
    // Touche enfoncée puis relâchée, comme au clavier.
    let key = |key| {
        let modifiers = egui::Modifiers {
            command: true,
            mac_cmd: true,
            ..Default::default()
        };
        [true, false].map(|pressed| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        })
    };
    match command {
        EditCommand::Undo => key(egui::Key::Z).to_vec(),
        EditCommand::SelectAll => key(egui::Key::A).to_vec(),
        EditCommand::Redo => key(egui::Key::Z)
            .into_iter()
            .map(|mut e| {
                if let egui::Event::Key { modifiers, .. } = &mut e {
                    modifiers.shift = true;
                }
                e
            })
            .collect(),
        // La touche seule : le champ de texte efface sa sélection, le plan retire la sienne.
        EditCommand::Delete => [true, false]
            .map(|pressed| egui::Event::Key {
                key: egui::Key::Backspace,
                physical_key: Some(egui::Key::Backspace),
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            })
            .to_vec(),
        EditCommand::Cut => vec![egui::Event::Cut],
        EditCommand::Copy => vec![egui::Event::Copy],
        EditCommand::Paste => clipboard
            .filter(|t| !t.is_empty())
            .map(|t| vec![egui::Event::Paste(t)])
            .unwrap_or_default(),
    }
}

/// La barre de menus installée et le canal de ses commandes.
pub struct NativeMenu {
    rx: mpsc::Receiver<MenuCommand>,
    #[cfg(target_os = "macos")]
    appkit: appkit::Handles,
    last_states: Vec<(MenuCommand, ItemState)>,
    last_bridges: Option<Vec<(u64, String)>>,
}

impl NativeMenu {
    /// Installe la barre de menus du Mac. `None` hors macOS (ou hors fil principal) : l'interface
    /// dessine alors les menus dans la fenêtre.
    pub fn install(ctx: &egui::Context) -> Option<Self> {
        #[cfg(target_os = "macos")]
        {
            let (tx, rx) = mpsc::channel();
            let appkit = appkit::install(tx, ctx.clone())?;
            Some(Self {
                rx,
                appkit,
                last_states: Vec::new(),
                last_bridges: None,
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = ctx;
            None
        }
    }

    /// Prochaine commande cliquée, s'il y en a une.
    pub fn try_recv(&self) -> Option<MenuCommand> {
        self.rx.try_recv().ok()
    }

    /// Recopie l'état des éléments (rien si rien n'a changé).
    pub fn set_states(&mut self, states: Vec<(MenuCommand, ItemState)>) {
        if self.last_states == states {
            return;
        }
        #[cfg(target_os = "macos")]
        self.appkit.apply(&states);
        self.last_states = states;
    }

    /// Le contenu du sous-menu « Ponts » : (identifiant, nom).
    pub fn set_bridges(&mut self, bridges: Vec<(u64, String)>) {
        if self.last_bridges.as_ref() == Some(&bridges) {
            return;
        }
        #[cfg(target_os = "macos")]
        self.appkit.set_bridges(&bridges);
        self.last_bridges = Some(bridges);
    }

    /// Texte du presse-papiers du système (Coller).
    pub fn clipboard_text(&self) -> Option<String> {
        #[cfg(target_os = "macos")]
        {
            appkit::clipboard_text()
        }
        #[cfg(not(target_os = "macos"))]
        {
            None
        }
    }
}

/// Fait garder à macOS la taille et la place de la fenêtre titrée `title`, sous le nom `name`
/// (préférences du système : aucun fichier de plus). `false` : la fenêtre n'existe pas encore.
pub fn remember_frame(title: &str, name: &str) -> bool {
    #[cfg(target_os = "macos")]
    {
        appkit::remember_frame(title, name)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, name);
        true
    }
}

#[cfg(target_os = "macos")]
mod appkit {
    use std::cell::RefCell;
    use std::sync::mpsc::Sender;

    use eframe::egui;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObjectProtocol, Sel};
    use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
    use objc2_app_kit::{
        NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem, NSPasteboard,
        NSPasteboardTypeString,
    };
    use objc2_foundation::{NSObject, NSString};

    use crate::ui::commands::{
        all_commands, availability, EditCommand, Entry, ItemState, MenuCommand, MenuContext, Mods,
        System, MENUS,
    };

    /// Les éléments « Ponts » portent un numéro (tag) à partir de celui-ci.
    const BRIDGE_TAG: isize = 1000;

    /// Ce que la cible garde : où déposer la commande, qui réveiller, et à quoi correspondent
    /// les numéros des éléments.
    struct Ivars {
        tx: Sender<MenuCommand>,
        ctx: egui::Context,
        commands: Vec<MenuCommand>,
        bridges: RefCell<Vec<u64>>,
    }

    define_class!(
        /// Cible des éléments de menu : traduit chaque clic en `MenuCommand`.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "OstalMenuTarget"]
        #[ivars = Ivars]
        struct Target;

        impl Target {
            #[unsafe(method(runCommand:))]
            fn run_command(&self, sender: Option<&AnyObject>) {
                let Some(sender) = sender else { return };
                let tag: isize = unsafe { msg_send![sender, tag] };
                let command = if tag >= BRIDGE_TAG {
                    let index = (tag - BRIDGE_TAG) as usize;
                    self.ivars().bridges.borrow().get(index).copied().map(MenuCommand::Bridge)
                } else {
                    self.ivars().commands.get(tag as usize).copied()
                };
                if let Some(command) = command {
                    self.send(command);
                }
            }
        }

        unsafe impl NSObjectProtocol for Target {}
    );

    impl Target {
        fn new(mtm: MainThreadMarker, ivars: Ivars) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(ivars);
            unsafe { msg_send![super(this), init] }
        }

        fn send(&self, command: MenuCommand) {
            let app = NSApplication::sharedApplication(self.mtm());
            let modal = app.modalWindow().is_some();
            // Édition : seules les fenêtres egui (principales quand elles sont au premier plan)
            // reçoivent la commande. Une fenêtre modale (alerte, sélecteur de fichier) ou un
            // panneau (À propos) garde l'action standard (`copy:`, `paste:`…), envoyée à la
            // chaîne des répondeurs.
            if let MenuCommand::Edit(edit) = command {
                let egui_is_key = !modal
                    && matches!((app.keyWindow(), app.mainWindow()), (Some(k), Some(m)) if k == m);
                if !egui_is_key {
                    let action = match edit {
                        EditCommand::Undo => sel!(undo:),
                        EditCommand::Redo => sel!(redo:),
                        EditCommand::Cut => sel!(cut:),
                        EditCommand::Copy => sel!(copy:),
                        EditCommand::Paste => sel!(paste:),
                        EditCommand::Delete => sel!(delete:),
                        EditCommand::SelectAll => sel!(selectAll:),
                    };
                    unsafe { app.sendAction_to_from(action, None, None) };
                    return;
                }
            } else if modal {
                // Une question est posée : rien d'autre ne part pendant ce temps.
                return;
            }
            // ⌘W : la fenêtre au premier plan, quelle qu'elle soit. winit en fait une demande de
            // fermeture de ce viewport.
            if command == MenuCommand::CloseWindow {
                if let Some(window) = app.keyWindow() {
                    unsafe {
                        let _: () = msg_send![&*window, performClose: Option::<&AnyObject>::None];
                    }
                }
                self.ivars().ctx.request_repaint();
                return;
            }
            let ivars = self.ivars();
            // Le récepteur n'existe plus quand l'application se ferme : rien à faire alors.
            if ivars.tx.send(command).is_ok() {
                ivars.ctx.request_repaint();
            }
        }
    }

    /// Ce qu'il faut garder en vie (AppKit ne retient pas la cible des éléments) et modifier
    /// ensuite.
    pub struct Handles {
        target: Retained<Target>,
        items: Vec<(MenuCommand, Retained<NSMenuItem>)>,
        bridges_top: Retained<NSMenuItem>,
    }

    impl Handles {
        pub fn apply(&self, states: &[(MenuCommand, ItemState)]) {
            for (command, state) in states {
                if let Some((_, item)) = self.items.iter().find(|(c, _)| c == command) {
                    set_item(item, *command, state);
                }
            }
        }

        pub fn set_bridges(&self, bridges: &[(u64, String)]) {
            let mtm = self.target.mtm();
            let menu = menu_of(&self.bridges_top);
            menu.removeAllItems();
            *self.target.ivars().bridges.borrow_mut() = bridges.iter().map(|b| b.0).collect();
            for (index, (_, name)) in bridges.iter().enumerate() {
                let entry = item_to(mtm, Some(&self.target), name, sel!(runCommand:), "");
                entry.setTag(BRIDGE_TAG + index as isize);
                menu.addItem(&entry);
            }
            self.bridges_top.setEnabled(!bridges.is_empty());
        }
    }

    /// Titre, grisé, coche et raccourci d'un élément. Un raccourci inactif est retiré : la touche
    /// arrive alors à la fenêtre (champ de texte).
    fn set_item(item: &NSMenuItem, command: MenuCommand, state: &ItemState) {
        item.setTitle(&NSString::from_str(state.title));
        item.setEnabled(state.enabled);
        let checked: isize = state.checked.into();
        unsafe {
            let _: () = msg_send![item, setState: checked];
        }
        if let Some(shortcut) = command.shortcut() {
            let key = if state.shortcut { shortcut.key } else { "" };
            item.setKeyEquivalent(&NSString::from_str(key));
            let command_key = NSEventModifierFlags::Command;
            item.setKeyEquivalentModifierMask(match shortcut.mods {
                Mods::None => NSEventModifierFlags::empty(),
                Mods::Cmd => command_key,
                Mods::CmdShift => command_key | NSEventModifierFlags::Shift,
                Mods::CmdAlt => command_key | NSEventModifierFlags::Option,
                Mods::CmdCtrl => command_key | NSEventModifierFlags::Control,
            });
        }
    }

    fn item(
        mtm: MainThreadMarker,
        title: &str,
        action: Option<Sel>,
        key: &str,
    ) -> Retained<NSMenuItem> {
        unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(title),
                action,
                &NSString::from_str(key),
            )
        }
    }

    /// Élément qui agit sur la cible (`target`) ; sans cible, l'action suit la chaîne des
    /// répondeurs (application, fenêtre).
    fn item_to(
        mtm: MainThreadMarker,
        target: Option<&Target>,
        title: &str,
        action: Sel,
        key: &str,
    ) -> Retained<NSMenuItem> {
        let it = item(mtm, title, Some(action), key);
        if let Some(target) = target {
            unsafe { it.setTarget(Some(target)) };
        }
        it
    }

    fn system_item(mtm: MainThreadMarker, which: System) -> Retained<NSMenuItem> {
        let (action, key) = match which {
            System::About => (sel!(orderFrontStandardAboutPanel:), ""),
            System::Hide => (sel!(hide:), "h"),
            System::HideOthers => (sel!(hideOtherApplications:), "h"),
            System::ShowAll => (sel!(unhideAllApplications:), ""),
            System::Minimize => (sel!(performMiniaturize:), "m"),
            System::Zoom => (sel!(performZoom:), ""),
            System::BringAllToFront => (sel!(arrangeInFront:), ""),
        };
        let it = item_to(mtm, None, which.title(), action, key);
        if which == System::HideOthers {
            it.setKeyEquivalentModifierMask(
                NSEventModifierFlags::Command | NSEventModifierFlags::Option,
            );
        }
        it
    }

    fn submenu(mtm: MainThreadMarker, title: &str) -> Retained<NSMenuItem> {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(title));
        let top = item(mtm, title, None, "");
        top.setSubmenu(Some(&menu));
        top
    }

    fn menu_of(top: &NSMenuItem) -> Retained<NSMenu> {
        top.submenu().expect("sous-menu posé à la création")
    }

    pub fn install(tx: Sender<MenuCommand>, ctx: egui::Context) -> Option<Handles> {
        let mtm = MainThreadMarker::new()?;
        let commands = all_commands();
        let target = Target::new(
            mtm,
            Ivars {
                tx,
                ctx,
                commands: commands.clone(),
                bridges: RefCell::new(Vec::new()),
            },
        );
        let app = NSApplication::sharedApplication(mtm);
        let bridges_top = submenu(mtm, "Ponts");
        menu_of(&bridges_top).setAutoenablesItems(false);
        bridges_top.setEnabled(false);
        let mut items = Vec::new();
        let bar = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(""));
        // État de départ : rien n'est connecté.
        let start = MenuContext::default();
        for spec in &MENUS {
            let top = submenu(mtm, spec.title);
            let menu = menu_of(&top);
            // Griser à la main (selon la situation), pas selon ce que la cible sait faire. Le
            // menu Fenêtre ne porte que des actions de macOS, qu'il grise lui-même.
            menu.setAutoenablesItems(spec.title == "Fenêtre");
            for entry in spec.entries {
                match entry {
                    Entry::Separator => menu.addItem(&NSMenuItem::separatorItem(mtm)),
                    Entry::System(which) => menu.addItem(&system_item(mtm, *which)),
                    Entry::Bridges => menu.addItem(&bridges_top),
                    Entry::Item(command) => {
                        let it = item_to(mtm, Some(&target), "", sel!(runCommand:), "");
                        let tag = commands.iter().position(|c| c == command)?;
                        it.setTag(tag as isize);
                        set_item(&it, *command, &availability(*command, &start));
                        menu.addItem(&it);
                        items.push((*command, it));
                    }
                }
            }
            bar.addItem(&top);
            if spec.title == "Fenêtre" {
                app.setWindowsMenu(Some(&menu));
            }
            if spec.title == "Aide" {
                app.setHelpMenu(Some(&menu));
            }
        }
        // Remplace le menu par défaut installé par winit.
        app.setMainMenu(Some(&bar));
        Some(Handles {
            target,
            items,
            bridges_top,
        })
    }

    pub fn remember_frame(title: &str, name: &str) -> bool {
        let Some(mtm) = MainThreadMarker::new() else {
            return true;
        };
        let windows = NSApplication::sharedApplication(mtm).windows();
        let Some(window) = windows.iter().find(|w| w.title().to_string() == title) else {
            return false;
        };
        let name = NSString::from_str(name);
        // D'abord reprendre la place gardée, puis la suivre.
        let _: bool = unsafe { msg_send![&*window, setFrameUsingName: &*name] };
        window.setFrameAutosaveName(&name);
        true
    }

    pub fn clipboard_text() -> Option<String> {
        let board = NSPasteboard::generalPasteboard();
        let text = unsafe { board.stringForType(NSPasteboardTypeString) }?;
        // Le presse-papiers peut contenir des fins de ligne CRLF : egui attend « \n ».
        Some(text.to_string().replace("\r\n", "\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_commands_become_egui_events() {
        assert_eq!(edit_events(EditCommand::Copy, None), [egui::Event::Copy]);
        assert_eq!(edit_events(EditCommand::Cut, None), [egui::Event::Cut]);
        assert_eq!(
            edit_events(EditCommand::Paste, Some("abc".into())),
            [egui::Event::Paste("abc".into())]
        );
        // Presse-papiers vide : rien à coller.
        assert!(edit_events(EditCommand::Paste, None).is_empty());
        assert!(edit_events(EditCommand::Paste, Some(String::new())).is_empty());
        for (cmd, expected) in [
            (EditCommand::Undo, egui::Key::Z),
            (EditCommand::SelectAll, egui::Key::A),
        ] {
            match edit_events(cmd, None).as_slice() {
                [egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                }, egui::Event::Key {
                    key: released,
                    pressed: false,
                    ..
                }] => {
                    assert_eq!(*key, expected);
                    assert_eq!(*released, expected);
                    assert!(modifiers.command);
                }
                other => panic!("événement inattendu : {other:?}"),
            }
        }
    }

    #[test]
    fn redo_holds_shift_and_delete_is_the_bare_key() {
        match edit_events(EditCommand::Redo, None).as_slice() {
            [egui::Event::Key {
                key: egui::Key::Z,
                modifiers,
                ..
            }, _] => assert!(modifiers.shift && modifiers.command),
            other => panic!("événement inattendu : {other:?}"),
        }
        match edit_events(EditCommand::Delete, None).as_slice() {
            [egui::Event::Key {
                key: egui::Key::Backspace,
                modifiers,
                pressed: true,
                ..
            }, _] => assert!(modifiers.is_none()),
            other => panic!("événement inattendu : {other:?}"),
        }
    }
}
