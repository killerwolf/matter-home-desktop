//! Les commandes de l'app, en un seul endroit : la barre de menus (`docs/refonte-app/archi.md`
//! § 4), les raccourcis et, plus tard, les menus contextuels s'en servent tous.
//!
//! [`availability`] dit, pour une commande et une situation données, si elle est utilisable,
//! cochée, comment elle s'appelle et si son raccourci est actif. C'est une fonction pure : elle se
//! teste sans fenêtre, et la barre de menus ne fait que recopier son résultat.

use protocol::mode::HomeMode;

/// Commandes du menu Édition, rejouées dans la fenêtre au premier plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditCommand {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    /// « Supprimer » : la sélection du texte, ou celle du plan en modification.
    Delete,
    SelectAll,
}

/// Tout ce qu'un menu (ou un raccourci) peut demander à l'application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    // Ostal
    Settings,
    Logout,
    /// Quitter (⌘Q) : passe par la fermeture de la fenêtre, donc par la question « modifications
    /// non envoyées » si besoin.
    Quit,
    // Fichier
    AddDevice,
    NewRule,
    SaveBackup,
    RestoreBackup,
    /// Ferme la fenêtre au premier plan (fermer la principale quitte l'app).
    CloseWindow,
    // Édition
    Edit(EditCommand),
    // Présentation
    ShowDevices,
    ShowPlan,
    ShowCameras,
    ShowTemperatures,
    ShowSheet,
    ShowEvents,
    HighQuality,
    FitPlan,
    Refresh,
    /// La fiche d'un pont (sous-menu « Ponts », construit selon la maison).
    Bridge(u64),
    Fullscreen,
    // Maison
    Mode(HomeMode),
    EditPlan,
    RenameFloor,
    DeleteFloor,
    ShowRules,
    // Appareil
    ToggleOnOff,
    CoverOpen,
    CoverStop,
    CoverClose,
    Rename,
    ExportCsv,
    Retry,
    TechInfo,
    ClearHistory,
    Forget,
    // Aide
    /// « Aide d'Ostal » : le guide d'utilisation en ligne.
    Help,
    PlanGestures,
    RuleVariables,
    ShowJournal,
}

/// Touches qui accompagnent la touche d'un raccourci.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mods {
    /// La touche seule (⌫).
    None,
    Cmd,
    CmdShift,
    CmdAlt,
    CmdCtrl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    /// L'équivalent clavier au sens d'AppKit (« \r » : retour, « \u{F700} » : flèche haut…).
    pub key: &'static str,
    pub mods: Mods,
}

impl Shortcut {
    /// Comme macOS l'écrit : « ⇧⌘N ».
    pub fn label(&self) -> String {
        let mods = match self.mods {
            Mods::None => "",
            Mods::Cmd => "⌘",
            Mods::CmdShift => "⇧⌘",
            Mods::CmdAlt => "⌥⌘",
            Mods::CmdCtrl => "⌃⌘",
        };
        let key = match self.key {
            "\r" => "↩".to_string(),
            "\u{8}" => "⌫".to_string(),
            "\u{F700}" => "↑".to_string(),
            "\u{F701}" => "↓".to_string(),
            k => k.to_uppercase(),
        };
        format!("{mods}{key}")
    }
}

impl MenuCommand {
    /// Le raccourci de la commande, s'il y en a un.
    pub fn shortcut(self) -> Option<Shortcut> {
        use MenuCommand as C;
        let (key, mods) = match self {
            C::Settings => (",", Mods::Cmd),
            C::Quit => ("q", Mods::Cmd),
            C::AddDevice => ("n", Mods::Cmd),
            C::NewRule => ("n", Mods::CmdShift),
            C::CloseWindow => ("w", Mods::Cmd),
            C::Edit(EditCommand::Undo) => ("z", Mods::Cmd),
            C::Edit(EditCommand::Redo) => ("z", Mods::CmdShift),
            C::Edit(EditCommand::Cut) => ("x", Mods::Cmd),
            C::Edit(EditCommand::Copy) => ("c", Mods::Cmd),
            C::Edit(EditCommand::Paste) => ("v", Mods::Cmd),
            C::Edit(EditCommand::Delete) => ("\u{8}", Mods::None),
            C::Edit(EditCommand::SelectAll) => ("a", Mods::Cmd),
            C::ShowDevices => ("1", Mods::Cmd),
            C::ShowPlan => ("2", Mods::Cmd),
            C::ShowCameras => ("3", Mods::Cmd),
            C::ShowTemperatures => ("4", Mods::Cmd),
            C::ShowSheet => ("i", Mods::Cmd),
            C::ShowEvents => ("e", Mods::CmdAlt),
            C::FitPlan => ("0", Mods::Cmd),
            C::Refresh => ("r", Mods::Cmd),
            C::Fullscreen => ("f", Mods::CmdCtrl),
            C::EditPlan => ("e", Mods::Cmd),
            C::ShowRules => ("a", Mods::CmdAlt),
            C::Help => ("?", Mods::Cmd),
            C::ToggleOnOff => ("\r", Mods::Cmd),
            C::CoverOpen => ("\u{F700}", Mods::Cmd),
            C::CoverClose => ("\u{F701}", Mods::Cmd),
            _ => return None,
        };
        Some(Shortcut { key, mods })
    }

    /// La commande agit dans la fenêtre principale : elle la ramène devant (depuis les Réglages).
    pub fn needs_main_window(self) -> bool {
        use MenuCommand as C;
        !matches!(
            self,
            C::Settings
                | C::Quit
                | C::CloseWindow
                | C::Edit(_)
                | C::ShowJournal
                | C::Help
                | C::PlanGestures
                | C::RuleVariables
                | C::Mode(_)
                // Ils ouvrent leur propre fenêtre.
                | C::EditPlan
                | C::ShowRules
                | C::NewRule
                | C::RenameFloor
                | C::DeleteFloor
        )
    }
}

/// La commande à chiffre d'une touche **physique** (rangée du haut). Sur un clavier AZERTY les
/// chiffres se tapent avec Maj : la barre de menus répond à la touche seule (⌘& pour ⌘1), pas à
/// ⌘⇧1, que l'app traite donc elle-même.
pub fn digit_command(key: eframe::egui::Key) -> Option<MenuCommand> {
    use eframe::egui::Key;
    Some(match key {
        Key::Num1 => MenuCommand::ShowDevices,
        Key::Num2 => MenuCommand::ShowPlan,
        Key::Num3 => MenuCommand::ShowCameras,
        Key::Num4 => MenuCommand::ShowTemperatures,
        Key::Num0 => MenuCommand::FitPlan,
        _ => return None,
    })
}

/// Éléments fournis par macOS lui-même.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    About,
    Hide,
    HideOthers,
    ShowAll,
    Minimize,
    Zoom,
    BringAllToFront,
}

impl System {
    pub fn title(self) -> &'static str {
        match self {
            System::About => "À propos d'Ostal",
            System::Hide => "Masquer Ostal",
            System::HideOthers => "Masquer les autres",
            System::ShowAll => "Tout afficher",
            System::Minimize => "Placer dans le Dock",
            System::Zoom => "Zoom",
            System::BringAllToFront => "Tout ramener au premier plan",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    Item(MenuCommand),
    System(System),
    /// Le sous-menu « Ponts ».
    Bridges,
    Separator,
}

pub struct MenuSpec {
    pub title: &'static str,
    pub entries: &'static [Entry],
}

use Entry::{Bridges, Item, Separator};
use MenuCommand as C;

/// La barre de menus, dans l'ordre (`archi.md` § 4).
pub const MENUS: [MenuSpec; 8] = [
    MenuSpec {
        title: "Ostal",
        entries: &[
            Entry::System(System::About),
            Item(C::Settings),
            Item(C::Logout),
            Separator,
            Entry::System(System::Hide),
            Entry::System(System::HideOthers),
            Entry::System(System::ShowAll),
            Separator,
            Item(C::Quit),
        ],
    },
    MenuSpec {
        title: "Fichier",
        entries: &[
            Item(C::AddDevice),
            Item(C::NewRule),
            Separator,
            Item(C::SaveBackup),
            Item(C::RestoreBackup),
            Separator,
            Item(C::CloseWindow),
        ],
    },
    MenuSpec {
        title: "Édition",
        entries: &[
            Item(C::Edit(EditCommand::Undo)),
            Item(C::Edit(EditCommand::Redo)),
            Separator,
            Item(C::Edit(EditCommand::Cut)),
            Item(C::Edit(EditCommand::Copy)),
            Item(C::Edit(EditCommand::Paste)),
            Item(C::Edit(EditCommand::Delete)),
            Item(C::Edit(EditCommand::SelectAll)),
        ],
    },
    MenuSpec {
        title: "Présentation",
        entries: &[
            Item(C::ShowDevices),
            Item(C::ShowPlan),
            Item(C::ShowCameras),
            Item(C::ShowTemperatures),
            Separator,
            Item(C::ShowSheet),
            Item(C::ShowEvents),
            Item(C::HighQuality),
            Item(C::FitPlan),
            Item(C::Refresh),
            Bridges,
            Separator,
            Item(C::Fullscreen),
        ],
    },
    MenuSpec {
        title: "Maison",
        entries: &[
            Item(C::Mode(HomeMode::Present)),
            Item(C::Mode(HomeMode::Absent)),
            Item(C::Mode(HomeMode::Nuit)),
            Item(C::Mode(HomeMode::Vacances)),
            Separator,
            Item(C::EditPlan),
            Item(C::RenameFloor),
            Item(C::DeleteFloor),
            Item(C::ShowRules),
        ],
    },
    MenuSpec {
        title: "Appareil",
        entries: &[
            Item(C::ToggleOnOff),
            Item(C::CoverOpen),
            Item(C::CoverStop),
            Item(C::CoverClose),
            Separator,
            Item(C::Rename),
            Item(C::ExportCsv),
            Item(C::Retry),
            Item(C::TechInfo),
            Separator,
            Item(C::ClearHistory),
            Item(C::Forget),
        ],
    },
    MenuSpec {
        title: "Fenêtre",
        entries: &[
            Entry::System(System::Minimize),
            Entry::System(System::Zoom),
            Separator,
            Entry::System(System::BringAllToFront),
        ],
    },
    MenuSpec {
        title: "Aide",
        entries: &[
            Item(C::Help),
            Item(C::PlanGestures),
            Item(C::RuleVariables),
            Item(C::ShowJournal),
        ],
    },
];

/// Toutes les commandes de la barre (hors ponts), dans l'ordre des menus.
pub fn all_commands() -> Vec<MenuCommand> {
    MENUS
        .iter()
        .flat_map(|m| m.entries)
        .filter_map(|e| match e {
            Item(c) => Some(*c),
            _ => None,
        })
        .collect()
}

/// L'écran montré dans la fenêtre principale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Devices,
    Plan,
    Temperatures,
    Cameras,
}

/// La fenêtre au premier plan : « Annuler », « Supprimer » et « Ajuster » agissent chez elle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Front {
    #[default]
    Main,
    /// « Modifier le plan ».
    Plan,
    /// « Automatismes ».
    Rules,
}

/// L'appareil sur lequel agit le menu « Appareil » : la fiche ouverte, sinon la tuile qui a le
/// focus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Subject {
    /// `Some` : une lumière ou une prise joignable, allumée ou non.
    pub on: Option<bool>,
    pub cover: bool,
    /// Le volet sait s'arrêter (pas un volet Somfy RTS).
    pub can_stop: bool,
    pub temperature: bool,
    /// Exposé par un pont : il ne se supprime pas d'Ostal tout seul.
    pub bridged: bool,
    /// C'est lui, le pont.
    pub bridge: bool,
    /// Apporté par une extension : le serveur refuse de le renommer, de le relancer et de le
    /// supprimer (Ostal Server › Extensions).
    pub extension: bool,
    /// Il ne répond plus.
    pub unreachable: bool,
    /// Sa fiche est déjà ouverte.
    pub sheet_open: bool,
}

/// Ce dont dépend l'état des éléments de menu.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MenuContext {
    /// Une session est ouverte (pas l'écran de connexion).
    pub session_open: bool,
    pub connected: bool,
    /// `None` : le serveur n'a pas de modes.
    pub mode: Option<HomeMode>,
    pub screen: Screen,
    pub subject: Option<Subject>,
    pub front: Front,
    /// Une pièce ou un objet est sélectionné dans « Modifier le plan ».
    pub plan_selection: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    /// Un automatisme est choisi dans « Automatismes ».
    pub rule_selected: bool,
    pub floors: usize,
    /// La caméra ouverte en grand : (qualité haute, elle a aussi une vidéo allégée).
    pub camera: Option<(bool, bool)>,
    pub events_shown: bool,
    /// Un champ de texte de la fenêtre au premier plan a le focus.
    pub text_focus: bool,
    pub fullscreen: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemState {
    pub enabled: bool,
    pub checked: bool,
    pub title: &'static str,
    /// Le raccourci est actif ; sinon la touche reste au champ de texte.
    pub shortcut: bool,
}

pub fn availability(command: MenuCommand, cx: &MenuContext) -> ItemState {
    let connected = cx.connected;
    let subject = cx.subject.filter(|_| connected);
    let has = |test: fn(&Subject) -> bool| subject.as_ref().is_some_and(test);
    let shows = |screen| connected && cx.screen == screen;
    let mut checked = false;
    let mut shortcut = true;
    let (title, enabled): (&'static str, bool) = match command {
        C::Settings => ("Réglages…", true),
        C::Logout => ("Se déconnecter…", cx.session_open),
        C::Quit => ("Quitter Ostal", true),
        C::AddDevice => ("Ajouter un appareil…", connected),
        C::NewRule => ("Nouvel automatisme", connected),
        C::SaveBackup => ("Enregistrer une sauvegarde…", connected),
        C::RestoreBackup => ("Reprendre une sauvegarde…", connected),
        C::CloseWindow => ("Fermer", true),
        C::Edit(edit) => match edit {
            // Dans « Modifier le plan », hors d'un champ : les modifications du plan.
            EditCommand::Undo => (
                "Annuler",
                cx.front != Front::Plan || cx.text_focus || cx.can_undo,
            ),
            EditCommand::Redo => (
                "Rétablir",
                cx.front != Front::Plan || cx.text_focus || cx.can_redo,
            ),
            EditCommand::Cut => ("Couper", true),
            EditCommand::Copy => ("Copier", true),
            EditCommand::Paste => ("Coller", true),
            EditCommand::Delete => {
                // Dans un champ de texte, ⌫ reste au texte.
                shortcut = !cx.text_focus;
                let selected = match cx.front {
                    Front::Main => false,
                    Front::Plan => cx.plan_selection,
                    Front::Rules => cx.rule_selected,
                };
                ("Supprimer", cx.text_focus || (connected && selected))
            }
            EditCommand::SelectAll => ("Tout sélectionner", true),
        },
        C::ShowDevices => {
            checked = shows(Screen::Devices);
            ("Appareils", connected)
        }
        C::ShowPlan => {
            checked = shows(Screen::Plan);
            ("Plan", connected)
        }
        C::ShowCameras => {
            checked = shows(Screen::Cameras);
            ("Caméras", connected)
        }
        C::ShowTemperatures => {
            checked = shows(Screen::Temperatures);
            ("Températures", connected)
        }
        C::ShowSheet => ("Afficher la fiche", has(|s| !s.sheet_open)),
        C::ShowEvents => {
            checked = shows(Screen::Cameras) && cx.events_shown;
            ("Événements", connected)
        }
        C::HighQuality => {
            let camera = cx.camera.filter(|_| shows(Screen::Cameras));
            checked = camera.is_some_and(|(high, _)| high);
            // Sans vidéo allégée, la qualité haute est la seule : rien à choisir.
            ("Qualité haute", camera.is_some_and(|(_, sub)| sub))
        }
        C::FitPlan => (
            "Ajuster le plan",
            connected && (cx.front == Front::Plan || shows(Screen::Plan)),
        ),
        C::Refresh => ("Actualiser", cx.session_open),
        C::Bridge(_) => ("Pont", connected),
        C::Fullscreen => (
            if cx.fullscreen {
                "Désactiver le mode plein écran"
            } else {
                "Activer le mode plein écran"
            },
            true,
        ),
        C::Mode(mode) => {
            let current = cx.mode.filter(|_| connected);
            checked = current == Some(mode);
            (mode.label(), current.is_some())
        }
        C::EditPlan => ("Modifier le plan", connected),
        C::RenameFloor => ("Renommer l'étage…", connected && cx.floors > 0),
        // Le dernier étage ne se supprime pas.
        C::DeleteFloor => ("Supprimer l'étage…", connected && cx.floors > 1),
        C::ShowRules => ("Automatismes", connected),
        C::ToggleOnOff => {
            shortcut = !cx.text_focus;
            let on = subject.and_then(|s| s.on);
            let title = match on {
                Some(true) => "Éteindre",
                Some(false) => "Allumer",
                None => "Allumer / Éteindre",
            };
            (title, on.is_some())
        }
        C::CoverOpen => {
            shortcut = !cx.text_focus;
            ("Ouvrir le volet", has(|s| s.cover))
        }
        C::CoverStop => ("Arrêter le volet", has(|s| s.cover && s.can_stop)),
        C::CoverClose => {
            shortcut = !cx.text_focus;
            ("Fermer le volet", has(|s| s.cover))
        }
        C::Rename => ("Renommer…", has(|s| !s.extension)),
        C::ExportCsv => ("Exporter en CSV…", has(|s| s.temperature)),
        C::Retry => ("Réessayer", has(|s| !s.extension)),
        C::TechInfo => ("Informations techniques…", subject.is_some()),
        C::ClearHistory => ("Supprimer l'historique…", has(|s| !s.extension)),
        C::Forget => ("Supprimer d'Ostal…", has(|s| !s.bridged && !s.extension)),
        C::Help => ("Aide d'Ostal", true),
        C::PlanGestures => ("Gestes du plan", true),
        C::RuleVariables => ("Variables des automatismes", true),
        C::ShowJournal => ("Journal", true),
    };
    // Un raccourci qui laisse la touche au texte ne s'applique pas à un élément grisé.
    let bare = matches!(
        command,
        C::Edit(EditCommand::Delete) | C::CoverOpen | C::CoverClose | C::ToggleOnOff
    );
    ItemState {
        enabled,
        checked,
        title,
        shortcut: shortcut && (enabled || !bare),
    }
}

/// Le menu d'un appareil (clic droit, « ⋯ ») : les commandes de la barre, dans l'ordre
/// d'`archi.md` § 5. Ce qui est impossible est absent ; « Réessayer » n'apparaît que s'il ne
/// répond plus. `None` : un séparateur.
pub fn context_menu(cx: &MenuContext) -> Vec<Option<(MenuCommand, &'static str)>> {
    let Some(subject) = cx.subject else {
        return Vec::new();
    };
    // `None` : un séparateur.
    let c = Some;
    let wanted: Vec<Option<MenuCommand>> = if subject.bridge {
        let mut list = vec![c(C::ShowSheet), c(C::Rename)];
        if subject.unreachable {
            list.push(c(C::Retry));
        }
        list.extend([c(C::TechInfo), c(C::Forget)]);
        list
    } else {
        let mut list = Vec::new();
        if subject.cover {
            list.extend([c(C::CoverOpen), c(C::CoverStop), c(C::CoverClose)]);
        }
        list.extend([c(C::ToggleOnOff), c(C::ShowSheet)]);
        if subject.temperature {
            list.push(c(C::ShowTemperatures));
        }
        list.extend([None, c(C::Rename)]);
        if subject.temperature {
            list.push(c(C::ExportCsv));
        }
        if subject.unreachable {
            list.push(c(C::Retry));
        }
        list.extend([c(C::TechInfo), None, c(C::ClearHistory), c(C::Forget)]);
        list
    };
    let mut items: Vec<Option<(MenuCommand, &'static str)>> = Vec::new();
    for entry in wanted {
        match entry {
            Some(command) => {
                let state = availability(command, cx);
                if !state.enabled {
                    continue;
                }
                // Au clic droit, le nom de l'appareil est sous la souris : titres courts.
                let title = match command {
                    C::CoverOpen => "Ouvrir",
                    C::CoverStop => "Arrêter",
                    C::CoverClose => "Fermer",
                    C::ShowTemperatures => "Voir les températures",
                    _ => state.title,
                };
                items.push(Some((command, title)));
            }
            // Jamais en tête, ni deux de suite.
            None => {
                if items.last().is_some_and(Option::is_some) {
                    items.push(None);
                }
            }
        }
    }
    if items.last().is_some_and(Option::is_none) {
        items.pop();
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connected() -> MenuContext {
        MenuContext {
            session_open: true,
            connected: true,
            mode: Some(HomeMode::Present),
            floors: 1,
            events_shown: true,
            ..Default::default()
        }
    }

    fn enabled(command: MenuCommand, cx: &MenuContext) -> bool {
        availability(command, cx).enabled
    }

    #[test]
    fn there_are_eight_menus_in_the_agreed_order_and_shortcuts_are_unique() {
        let titles: Vec<&str> = MENUS.iter().map(|m| m.title).collect();
        assert_eq!(
            titles,
            [
                "Ostal",
                "Fichier",
                "Édition",
                "Présentation",
                "Maison",
                "Appareil",
                "Fenêtre",
                "Aide"
            ]
        );
        let mut seen: Vec<String> = Vec::new();
        for command in all_commands() {
            if let Some(shortcut) = command.shortcut() {
                let label = shortcut.label();
                assert!(!seen.contains(&label), "{label} sert deux fois");
                seen.push(label);
            }
        }
        // Les raccourcis de la maquette (App-Barre-menus).
        for expected in [
            "⌘,", "⌘Q", "⌘N", "⇧⌘N", "⌘W", "⌘Z", "⇧⌘Z", "⌘X", "⌘C", "⌘V", "⌫", "⌘A", "⌘1", "⌘2",
            "⌘3", "⌘4", "⌘I", "⌥⌘E", "⌘0", "⌘R", "⌃⌘F", "⌘E", "⌥⌘A", "⌘↩", "⌘↑", "⌘↓", "⌘?",
        ] {
            assert!(seen.iter().any(|s| s == expected), "{expected} manque");
        }
    }

    /// Comme l'ancien menu Fichier : les sauvegardes demandent une connexion ; « Se déconnecter »
    /// existe dès qu'une session est ouverte.
    #[test]
    fn file_items_follow_the_connection() {
        let off = MenuContext {
            session_open: true,
            ..Default::default()
        };
        assert!(!enabled(C::SaveBackup, &off));
        assert!(!enabled(C::RestoreBackup, &off));
        assert!(!enabled(C::AddDevice, &off));
        assert!(enabled(C::Logout, &off));
        assert!(enabled(C::SaveBackup, &connected()));
        assert!(enabled(C::RestoreBackup, &connected()));
    }

    #[test]
    fn on_the_login_screen_only_what_works_without_a_server_is_left() {
        let cx = MenuContext::default();
        let left: Vec<MenuCommand> = all_commands()
            .into_iter()
            .filter(|c| enabled(*c, &cx))
            .collect();
        use EditCommand as E;
        assert_eq!(
            left,
            [
                C::Settings,
                C::Quit,
                C::CloseWindow,
                C::Edit(E::Undo),
                C::Edit(E::Redo),
                C::Edit(E::Cut),
                C::Edit(E::Copy),
                C::Edit(E::Paste),
                C::Edit(E::SelectAll),
                C::Fullscreen,
                C::Help,
                C::PlanGestures,
                C::RuleVariables,
                C::ShowJournal,
            ]
        );
    }

    #[test]
    fn the_current_view_and_mode_are_checked() {
        let mut cx = connected();
        cx.screen = Screen::Plan;
        assert!(availability(C::ShowPlan, &cx).checked);
        assert!(!availability(C::ShowDevices, &cx).checked);
        assert!(availability(C::Mode(HomeMode::Present), &cx).checked);
        assert!(!availability(C::Mode(HomeMode::Nuit), &cx).checked);
        // Un serveur sans modes : les quatre sont grisés, aucun n'est coché.
        cx.mode = None;
        let item = availability(C::Mode(HomeMode::Present), &cx);
        assert!(!item.enabled && !item.checked);
    }

    #[test]
    fn titles_follow_the_state() {
        let mut cx = connected();
        cx.subject = Some(Subject {
            on: Some(true),
            ..Default::default()
        });
        assert_eq!(availability(C::ToggleOnOff, &cx).title, "Éteindre");
        cx.subject = Some(Subject {
            on: Some(false),
            ..Default::default()
        });
        assert_eq!(availability(C::ToggleOnOff, &cx).title, "Allumer");
        // « Modifier le plan » ouvre sa fenêtre : son titre ne change plus.
        cx.screen = Screen::Plan;
        cx.front = Front::Plan;
        assert_eq!(availability(C::EditPlan, &cx).title, "Modifier le plan");
        cx.fullscreen = true;
        assert_eq!(
            availability(C::Fullscreen, &cx).title,
            "Désactiver le mode plein écran"
        );
    }

    #[test]
    fn the_device_menu_follows_its_subject() {
        let mut cx = connected();
        for c in [C::Rename, C::Retry, C::Forget, C::ShowSheet, C::CoverOpen] {
            assert!(!enabled(c, &cx), "{c:?} sans appareil");
        }
        // Volet Somfy exposé par un pont : pas d'arrêt, pas de suppression.
        cx.subject = Some(Subject {
            cover: true,
            bridged: true,
            ..Default::default()
        });
        assert!(enabled(C::CoverOpen, &cx) && enabled(C::CoverClose, &cx));
        assert!(!enabled(C::CoverStop, &cx));
        assert!(!enabled(C::Forget, &cx));
        assert!(!enabled(C::ToggleOnOff, &cx));
        assert!(!enabled(C::ExportCsv, &cx));
        cx.subject = Some(Subject {
            temperature: true,
            sheet_open: true,
            ..Default::default()
        });
        assert!(enabled(C::ExportCsv, &cx) && enabled(C::Forget, &cx));
        assert!(!enabled(C::ShowSheet, &cx), "déjà affichée");
        // Apporté par une extension : le serveur refuse ces gestes, ils sont grisés.
        cx.subject = Some(Subject {
            cover: true,
            extension: true,
            ..Default::default()
        });
        for c in [C::Rename, C::Retry, C::Forget, C::ClearHistory] {
            assert!(!enabled(c, &cx), "{c:?} sur une extension");
        }
        assert!(enabled(C::TechInfo, &cx));
        // Liaison perdue : plus rien.
        cx.connected = false;
        assert!(!enabled(C::Rename, &cx));
    }

    /// Dans un champ de texte, ⌘↑, ⌘↓ et ⌫ restent au texte (`archi.md` § 4).
    #[test]
    fn a_text_field_keeps_its_keys() {
        let mut cx = connected();
        cx.subject = Some(Subject {
            cover: true,
            ..Default::default()
        });
        let delete = C::Edit(EditCommand::Delete);
        assert!(availability(C::CoverOpen, &cx).shortcut);
        // Rien à supprimer, pas de champ : la touche passe à l'écran.
        assert!(!enabled(delete, &cx) && !availability(delete, &cx).shortcut);
        cx.text_focus = true;
        for c in [C::CoverOpen, C::CoverClose, delete] {
            let item = availability(c, &cx);
            assert!(item.enabled && !item.shortcut, "{c:?}");
        }
        // Une sélection dans « Modifier le plan » ou dans « Automatismes » : ⌫ la supprime.
        cx.text_focus = false;
        cx.front = Front::Plan;
        cx.plan_selection = true;
        let item = availability(delete, &cx);
        assert!(item.enabled && item.shortcut);
        cx.front = Front::Rules;
        assert!(!enabled(delete, &cx));
        cx.rule_selected = true;
        assert!(enabled(delete, &cx));
    }

    /// Dans « Modifier le plan », ⌘Z et ⇧⌘Z suivent l'historique du plan ; dans un champ, ils
    /// restent au texte.
    #[test]
    fn undo_follows_the_front_window() {
        let undo = C::Edit(EditCommand::Undo);
        let redo = C::Edit(EditCommand::Redo);
        let mut cx = connected();
        assert!(enabled(undo, &cx) && enabled(redo, &cx));
        cx.front = Front::Plan;
        assert!(!enabled(undo, &cx) && !enabled(redo, &cx));
        cx.can_undo = true;
        assert!(enabled(undo, &cx) && !enabled(redo, &cx));
        cx.text_focus = true;
        assert!(enabled(redo, &cx));
        // « Ajuster le plan » agit aussi dans la fenêtre du plan.
        assert!(enabled(C::FitPlan, &cx));
        cx.front = Front::Main;
        assert!(!enabled(C::FitPlan, &cx));
    }

    #[test]
    fn floors_and_cameras() {
        let mut cx = connected();
        assert!(!enabled(C::DeleteFloor, &cx), "le dernier étage reste");
        cx.floors = 2;
        assert!(enabled(C::DeleteFloor, &cx));
        assert!(!enabled(C::HighQuality, &cx));
        cx.screen = Screen::Cameras;
        cx.camera = Some((true, true));
        let item = availability(C::HighQuality, &cx);
        assert!(item.enabled && item.checked);
        cx.camera = Some((true, false));
        let item = availability(C::HighQuality, &cx);
        assert!(!item.enabled && item.checked);
        assert!(availability(C::ShowEvents, &cx).checked);
        cx.events_shown = false;
        assert!(!availability(C::ShowEvents, &cx).checked);
    }

    /// Les menus au clic droit (`archi.md` § 5) : ce qui est impossible est absent.
    #[test]
    fn context_menus_follow_the_agreed_table() {
        use MenuCommand as M;
        let titles = |subject: Subject| -> Vec<String> {
            let cx = MenuContext {
                subject: Some(subject),
                ..connected()
            };
            context_menu(&cx)
                .into_iter()
                .map(|i| i.map_or_else(|| "—".to_string(), |(_, t)| t.to_string()))
                .collect()
        };
        assert_eq!(
            titles(Subject {
                on: Some(true),
                ..Default::default()
            }),
            [
                "Éteindre",
                "Afficher la fiche",
                "—",
                "Renommer…",
                "Informations techniques…",
                "—",
                "Supprimer l'historique…",
                "Supprimer d'Ostal…"
            ]
        );
        // Volet d'un pont qui ne répond plus : « Réessayer », pas de suppression ; sans arrêt.
        assert_eq!(
            titles(Subject {
                cover: true,
                bridged: true,
                unreachable: true,
                ..Default::default()
            }),
            [
                "Ouvrir",
                "Fermer",
                "Afficher la fiche",
                "—",
                "Renommer…",
                "Réessayer",
                "Informations techniques…",
                "—",
                "Supprimer l'historique…"
            ]
        );
        assert_eq!(
            titles(Subject {
                temperature: true,
                sheet_open: true,
                ..Default::default()
            }),
            [
                "Voir les températures",
                "—",
                "Renommer…",
                "Exporter en CSV…",
                "Informations techniques…",
                "—",
                "Supprimer l'historique…",
                "Supprimer d'Ostal…"
            ],
            "la fiche ouverte : pas d'« Afficher la fiche »"
        );
        assert_eq!(
            titles(Subject {
                bridge: true,
                ..Default::default()
            }),
            [
                "Afficher la fiche",
                "Renommer…",
                "Informations techniques…",
                "Supprimer d'Ostal…"
            ]
        );
        // Extension (Somfy) : le serveur ne sait ni la renommer ni la supprimer.
        let somfy = context_menu(&MenuContext {
            subject: Some(Subject {
                cover: true,
                bridged: true,
                extension: true,
                ..Default::default()
            }),
            ..connected()
        });
        assert!(somfy
            .iter()
            .flatten()
            .all(|(c, _)| !matches!(c, M::Rename | M::Retry | M::Forget | M::ClearHistory)));
        assert!(context_menu(&connected()).is_empty());
    }
}
