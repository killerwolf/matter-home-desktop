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
    CutConnection { name: String },
    ClearHistory { name: String },
    Forget { name: String },
    DeleteFloor { name: String },
}

/// Ce que l'alerte affiche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    pub title: String,
    pub body: &'static str,
    /// Le verbe du bouton qui agit.
    pub action: &'static str,
}

impl Confirmation {
    pub fn dialog(&self) -> Dialog {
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
                "Les mesures enregistrées sur le serveur sont effacées.",
                "Supprimer",
            ),
            Confirmation::Forget { name } => (
                format!("Supprimer « {name} » d'Ostal ?"),
                "Il reste dans l'app Maison.",
                "Supprimer",
            ),
            Confirmation::DeleteFloor { name } => (
                format!("Supprimer l'étage « {name} » ?"),
                "Ses pièces et ses objets sont supprimés.",
                "Supprimer",
            ),
        };
        Dialog {
            title,
            body,
            action,
        }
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
        .set_description(dialog.body)
        .set_buttons(MessageButtons::OkCancelCustom(
            CANCEL.into(),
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
