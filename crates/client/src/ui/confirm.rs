//! Les alertes natives de l'app, sur le modèle d'Ostal Server (`crates/server-app/src/confirm.rs`) :
//! le titre pose la question, le texte dit ce qui change, le bouton destructif porte le verbe et
//! **Annuler est le bouton par défaut** (passé en premier : sur macOS il répond à Entrée).
//!
//! L'alerte bloque jusqu'à la réponse : on ne l'ouvre que depuis la logique de l'app, jamais
//! pendant le dessin d'une fenêtre secondaire.

use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

/// Le bouton qui annule.
pub const CANCEL: &str = "Annuler";

/// Les gestes qui se confirment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Confirmation {
    Logout,
    CutConnection {
        name: String,
    },
    ClearHistory {
        name: String,
    },
    Forget {
        name: String,
    },
    /// Un pont part avec les appareils qu'il expose : on les nomme.
    ForgetBridge {
        name: String,
        devices: Vec<String>,
    },
    DeleteFloor {
        name: String,
    },
    DeleteAutomation {
        name: String,
    },
    /// « Changer de serveur » en gardant l'accès (liaison perdue, Réglages).
    ChangeServerKeeping,
    /// « Changer de serveur » en le retirant (versions incompatibles).
    ChangeServerForgetting,
    /// Retirer le code de vérification approuvé.
    ForgetCode,
    /// Quitter alors que des modifications seraient perdues ; `lost` dit lesquelles.
    CloseUnsaved {
        lost: String,
    },
}

/// Ce que l'alerte affiche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    pub title: String,
    pub body: String,
    /// Le verbe du bouton qui agit.
    pub action: &'static str,
    /// Le bouton par défaut, qui ne fait rien.
    pub cancel: &'static str,
}

impl Confirmation {
    pub fn dialog(&self) -> Dialog {
        if let Confirmation::CloseUnsaved { lost } = self {
            return Dialog {
                title: "Modifications non enregistrées".into(),
                body: format!("Ces modifications seraient perdues : {lost}."),
                action: "Quitter sans enregistrer",
                cancel: "Rester",
            };
        }
        let (title, body, action) = match self {
            Confirmation::Logout => (
                "Se déconnecter ?".to_string(),
                "Il faudra se reconnecter avec le mot de passe.",
                "Se déconnecter",
            ),
            Confirmation::CutConnection { name } => (
                format!("Couper « {name} » ?"),
                "Il faudra se reconnecter avec le mot de passe.",
                "Couper",
            ),
            Confirmation::ClearHistory { name } => (
                format!("Supprimer l'historique de « {name} » ?"),
                "Toutes ses mesures seront effacées du serveur.",
                "Supprimer",
            ),
            Confirmation::Forget { name } => (
                format!("Supprimer « {name} » d'Ostal ?"),
                "Il reste dans l'app Maison.",
                "Supprimer",
            ),
            Confirmation::ForgetBridge { name, devices } => {
                return Dialog {
                    title: format!("Supprimer le pont « {name} » d'Ostal ?"),
                    body: leaving_with(devices),
                    action: "Supprimer",
                    cancel: CANCEL,
                }
            }
            Confirmation::DeleteFloor { name } => (
                format!("Supprimer l'étage « {name} » ?"),
                "Ses pièces et ses objets sont supprimés.",
                "Supprimer",
            ),
            Confirmation::DeleteAutomation { name } => (
                format!("Supprimer « {name} » ?"),
                "Cet automatisme ne s'exécutera plus.",
                "Supprimer",
            ),
            Confirmation::ChangeServerKeeping => (
                "Changer de serveur ?".to_string(),
                "Votre accès à ce serveur est gardé : vous pourrez y revenir.",
                "Changer",
            ),
            Confirmation::ChangeServerForgetting => (
                "Changer de serveur ?".to_string(),
                "Votre accès à ce serveur est retiré : il faudra le mot de passe pour y revenir.",
                "Changer",
            ),
            Confirmation::ForgetCode => (
                "Retirer le code de vérification de ce serveur ?".to_string(),
                "Votre accès est retiré aussi : il faudra approuver le code et se reconnecter.",
                "Retirer",
            ),
            Confirmation::CloseUnsaved { .. } => unreachable!("traité plus haut"),
        };
        Dialog {
            title,
            body: body.to_string(),
            action,
            cancel: CANCEL,
        }
    }
}

/// « « A », « B » et « C » partent avec lui. »
fn leaving_with(devices: &[String]) -> String {
    let quoted: Vec<String> = devices.iter().map(|d| format!("« {d} »")).collect();
    match quoted.as_slice() {
        [] => "Il reste dans l'app Maison.".into(),
        [one] => format!("{one} part avec lui. Tout reste dans l'app Maison."),
        [rest @ .., last] => format!(
            "{} et {last} partent avec lui. Tout reste dans l'app Maison.",
            rest.join(", ")
        ),
    }
}

/// `true` seulement si la réponse est le bouton qui agit : fermer, Échap ou Annuler annulent.
pub fn is_confirmed(result: &MessageDialogResult, action: &str) -> bool {
    matches!(result, MessageDialogResult::Custom(clicked) if clicked == action)
}

/// Pose la question dans une alerte native.
pub fn ask_native(dialog: &Dialog) -> bool {
    let result = MessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title(&dialog.title)
        .set_description(&dialog.body)
        .set_buttons(MessageButtons::OkCancelCustom(
            dialog.cancel.into(),
            dialog.action.into(),
        ))
        .show();
    is_confirmed(&result, dialog.action)
}

/// Une aide courte (menu Aide), dans une alerte native à un bouton.
pub fn inform_native(title: &str, body: &str) {
    MessageDialog::new()
        .set_level(MessageLevel::Info)
        .set_title(title)
        .set_description(body)
        .set_buttons(MessageButtons::Ok)
        .show();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_a_bridge_names_what_leaves_with_it() {
        let dialog = Confirmation::ForgetBridge {
            name: "Pont du bureau".into(),
            devices: vec!["Volet".into(), "Sonde".into(), "Prise".into()],
        }
        .dialog();
        assert_eq!(
            dialog.title,
            "Supprimer le pont « Pont du bureau » d'Ostal ?"
        );
        assert_eq!(
            dialog.body,
            "« Volet », « Sonde » et « Prise » partent avec lui. Tout reste dans l'app Maison."
        );
        assert_eq!(
            Confirmation::Forget {
                name: "Frigo".into()
            }
            .dialog()
            .body,
            "Il reste dans l'app Maison."
        );
    }

    #[test]
    fn changing_server_says_what_happens_to_the_access() {
        let keeping = Confirmation::ChangeServerKeeping.dialog();
        let forgetting = Confirmation::ChangeServerForgetting.dialog();
        assert_eq!(keeping.title, forgetting.title);
        assert!(keeping.body.contains("gardé"));
        assert!(forgetting.body.contains("retiré"));
        let close = Confirmation::CloseUnsaved {
            lost: "le plan".into(),
        }
        .dialog();
        assert_eq!(
            (close.cancel, close.action),
            ("Rester", "Quitter sans enregistrer")
        );
    }

    #[test]
    fn only_the_action_button_confirms() {
        let dialog = Confirmation::Forget {
            name: "Lampe".into(),
        }
        .dialog();
        assert_eq!(dialog.title, "Supprimer « Lampe » d'Ostal ?");
        assert!(is_confirmed(
            &MessageDialogResult::Custom("Supprimer".into()),
            dialog.action
        ));
        for other in [
            MessageDialogResult::Custom(CANCEL.into()),
            MessageDialogResult::Cancel,
            MessageDialogResult::Ok,
            MessageDialogResult::No,
        ] {
            assert!(!is_confirmed(&other, dialog.action), "{other:?}");
        }
    }
}
