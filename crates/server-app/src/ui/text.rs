//! Les tailles de texte d'Ostal Server : celles du design system partagé avec l'app de bureau
//! (`design/tokens.json` : légende 11, corps 13, titre 15, titre de page 18), **plus 2 px** partout.
//! La fenêtre du serveur se lit de plus loin et plus rarement : ses textes sont agrandis ici, en un
//! seul endroit, sans toucher aux jetons ni à l'app de bureau. Tout texte de la fenêtre passe par
//! les styles d'egui posés par [`apply`] (`.small()`, corps, boutons) ou par les tailles de ce
//! module (titres de page, de section et de feuille, barre latérale).

use eframe::egui::{self, FontId, TextStyle};
use ostal_theme as theme;

/// Ce qu'Ostal Server ajoute à chaque taille de texte du design system.
pub const UP: f32 = 2.0;

/// Légende (`.small()`) : 13 px.
pub fn caption() -> f32 {
    theme::tokens().font.size.caption + UP
}

/// Corps et boutons : 15 px.
pub fn body() -> f32 {
    theme::tokens().font.size.body + UP
}

/// Titre de section et de feuille : 17 px.
pub fn title() -> f32 {
    theme::tokens().font.size.title + UP
}

/// Titre de page : 20 px.
pub fn heading() -> f32 {
    theme::tokens().font.size.heading + UP
}

/// Pose les styles de texte agrandis, après `ostal_theme::apply`.
pub fn apply(ctx: &egui::Context) {
    ctx.all_styles_mut(|s| {
        for (style, font) in [
            (TextStyle::Small, FontId::proportional(caption())),
            (TextStyle::Body, FontId::proportional(body())),
            (TextStyle::Button, FontId::proportional(body())),
            (TextStyle::Heading, FontId::proportional(heading())),
            (TextStyle::Monospace, FontId::monospace(body())),
        ] {
            s.text_styles.insert(style, font);
        }
        // Des contrôles à la hauteur du texte agrandi.
        s.spacing.interact_size.y = theme::tokens().size.control + UP;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use ostal_server_app::dest::GROUPS;

    /// La largeur d'un texte d'une ligne à cette taille, avec les polices de la fenêtre.
    pub(crate) fn width_of(text: &str, size: f32) -> f32 {
        let ctx = egui::Context::default();
        let mut width = 0.0;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            width = ui.fonts_mut(|f| {
                f.layout_no_wrap(
                    text.into(),
                    FontId::proportional(size),
                    egui::Color32::WHITE,
                )
                .size()
                .x
            });
        });
        out.textures_delta.clear();
        width
    }

    /// Chaque libellé de la barre latérale tient sur sa ligne, pastille comprise, à la taille
    /// agrandie ; les titres d'état fixes aussi (un nom de caméra long est coupé par « … », avec
    /// une infobulle).
    #[test]
    fn the_sidebar_labels_fit_at_the_bigger_size() {
        use crate::ui::shell::{ENTRY_LABEL_ROOM, STATE_LABEL_ROOM};
        for (_, pages) in GROUPS {
            for page in pages.iter() {
                let w = width_of(page.label(), body());
                assert!(
                    w <= ENTRY_LABEL_ROOM,
                    "{} : {w:.1} > {ENTRY_LABEL_ROOM}",
                    page.label()
                );
            }
        }
        for title in [
            "Serveur à l'arrêt",
            "Installation à finir",
            "Arrêt en cours…",
            "Démarrage…",
        ] {
            let w = width_of(title, body());
            assert!(
                w <= STATE_LABEL_ROOM,
                "{title} : {w:.1} > {STATE_LABEL_ROOM}"
            );
        }
        // Et le texte a bien grandi de 2 px par rapport à l'app de bureau.
        assert_eq!(body(), theme::tokens().font.size.body + 2.0);
        assert!(width_of("Raccourcis du mode", body()) > width_of("Raccourcis du mode", 13.0));
    }
}
