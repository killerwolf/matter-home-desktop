# Architecture recommandée de l'app « Ostal »

## Décisions (validées par Hamdi le 29/11/2026)

Les cinq recommandations sont retenues.

| n° | Décision | Retenu | Écarté |
|---|---|---|---|
| 1 | **Navigation** : une barre unique fondue dans la barre de titre (Appareils · Plan · Caméras), sans barre latérale ; le reste dans les menus | Oui | Barre latérale comme Ostal Server : plus cohérente, mais 184 px de large pour 3 vues |
| 2 | **Fenêtre** : 600 × 520 par défaut, 440 × 400 au minimum, taille et place mémorisées (aujourd'hui 1280 × 800, aussi le minimum) | Oui | 440 × 640, en hauteur (2 colonnes) |
| 3 | **Deux écrans rares ont leur fenêtre** : « Modifier le plan » (⌘E, 900 × 600) et « Automatismes » (⌥⌘A, 760 × 520) | Oui | Tout dans la fenêtre principale : moins de code, mais éditeurs à l'étroit |
| 4 | **Prises** : l'interrupteur sur la rangée allume ou éteint en un clic ; cliquer ailleurs ouvre la fiche (la prise du frigo ne se coupe pas par mégarde) | Oui | Comme aujourd'hui : fiche puis interrupteur |
| 5 | **Mots** : « Enregistrer / Reprendre une sauvegarde… » (au lieu d'Exporter / Importer) et « Supprimer d'Ostal… » (au lieu d'Oublier) | Oui | Garder les mots actuels |

## 0. Pistes comparées

Deux pistes ont été étudiées à part : « la plus petite fenêtre » (barre d'outils, 420 × 640,
tout le rare dans des fenêtres) et « HIG et famille du serveur » (barre latérale repliable,
580 × 440). Retenu : la barre d'outils de la première (3 vues seulement : une barre latérale
prendrait 31 % de la largeur) ; de la seconde, la barre de menus complète, les menus contextuels
identiques aux menus, les Réglages en ⌘, et la prise commandée par son seul interrupteur. Écartés :
une fenêtre par caméra, par graphique ou pour les événements (chaque fenêtre egui est un chantier) ;
une icône dans la barre de menus (nouvelle dépendance, et deux icônes Ostal sur le Mac serveur) ;
des « favoris » (fonction nouvelle).

La cohérence avec le serveur passe par ce qui se partage : jetons de couleur, rangées, feuilles,
alertes natives, lexique, « on ne signale que l'anormal ».

## 1. Principes

1. **Le coup d'œil d'abord** : à l'ouverture, les appareils, en un écran, sans texte inutile.
2. **Un clic pour le quotidien** : lumière, prise, volet, mode.
3. **L'anormal seulement** : pas d'alerte quand tout va bien.
4. **Le rare hors de l'écran** : menus, clic droit, Réglages.
5. **Tout ce qui est au clic droit est aussi dans un menu**, avec le même effet.
6. **Pas de modale inutile** : feuille pour saisir, alerte native pour détruire.

## 2. Fenêtre principale (600 × 520)

- **Barre unique, 44 px** : boutons de la fenêtre ; segments « Appareils · Plan · Caméras » ;
  à droite le mode (« Présent ▾ », avec la présence dans son menu) et, selon la vue, un seul
  bouton (« Événements » sur Caméras). Titre de fenêtre masqué.
- **Ligne d'alerte, 30 px, seulement s'il y a un point** : « Garage ne répond plus · Voir ».
- **Contenu** : marges 14 × 12.
- **Message d'erreur** : posé en bas, par-dessus, avec « Réessayer » et « × » ; la page ne bouge pas.
- **Ni journal, ni adresse du serveur, ni version** : dans les Réglages.
- Sous 440 px, rien : c'est le minimum (la barre ne tient pas en dessous).
- ⌘W ferme la fenêtre au premier plan. Fermer la fenêtre principale quitte l'app ; la question sur
  les modifications non enregistrées reste posée.

### Appareils (⌘1)

Pièces à la suite, côte à côte quand elles tiennent (en-tête de 20 px : nom, température
cliquable), rangées-tuiles de 52 px en colonnes d'au moins 170 px (3 colonnes à 600 px). Icône,
nom, une valeur. « ⋯ » au survol et au focus. Lumière : la rangée bascule (comme aujourd'hui).
Prise : l'interrupteur seul. Volet : la rangée ouvre, ferme ou arrête (comme aujourd'hui), ▲ ▼ au
survol. Capteur, porte, télécommande : la rangée ouvre la fiche.

### Fiche (⌘I)

Elle remplace le contenu (« ‹ Appareils », Échap) ; à partir de 900 px de large elle se met à
droite (300 px). En-tête, commande, courbe de 130 px s'il y en a une, derniers changements (4).
Aucun bouton d'action rare à l'écran : un « ⋯ » dans la barre (même menu que le clic droit), le
menu « Appareil » et le clic droit. « ‹ » ramène à la vue d'où l'on vient (« ‹ Plan » depuis le
plan), pour la fiche, la caméra en grand et les températures. La fenêtre ne s'élargit jamais seule.

### Plan (⌘2)

Le plan seul, plein cadre. Étages en segments en bas à gauche (s'il y en a au moins deux).
Mêmes gestes qu'aux Appareils : un clic bascule une lumière, ouvre la fiche d'un capteur.
Double-clic dans le vide ou ⌘0 : ajuster. Une caméra s'ouvre en grand dans la vue Caméras
(plus de fenêtre flottante).

### Caméras (⌘3)

Mosaïque en 2 colonnes à 600 px, nom posé sur l'image. En grand : « ‹ Caméras » et Échap.
Événements : masqués ; le bouton de la barre (⌥⌘E) les affiche à la place de la mosaïque
(à droite, 280 px, à partir de 900 px de large).

### Températures (⌘4)

Pas de segment : on y arrive en cliquant une température ou par le menu. « ‹ Appareils » à la
place des segments. Puces par pièce (cliquables pour masquer), périodes, graphique.

## 3. Fenêtres secondaires

| Fenêtre | Contenu |
|---|---|
| **Modifier le plan** (⌘E, 900 × 600) | barre de 36 px (étages, + Étage, + Pièce ; pas de « Terminé » : elle enregistre seule), colonne de 200 px (sélection, Appareils, Caméras, Décor), canevas. ⌘Z annule. |
| **Automatismes** (⌥⌘A, 760 × 520) | liste de 220 px (interrupteur, nom, une ligne), éditeur « Quand · Si · Alors » ; Essayer ; « + » en bas de liste ; historique au pied. |
| **Réglages** (⌘,, 520 × 420) | volets **Serveur** (adresse, à distance, comment ce Mac joint la maison, version, code de vérification, Se déconnecter, Changer de serveur), **Connexions** (ex « Mes connexions »), **Journal**. Disponible aussi déconnecté. |

## 4. Barre de menus

| Menu | Éléments |
|---|---|
| **Ostal** | À propos d'Ostal · Réglages… ⌘, · Se déconnecter… · Masquer Ostal ⌘H · Masquer les autres ⌥⌘H · Tout afficher · Quitter Ostal ⌘Q |
| **Fichier** | Ajouter un appareil… ⌘N · Nouvel automatisme ⇧⌘N · — · Enregistrer une sauvegarde… · Reprendre une sauvegarde… · — · Fermer ⌘W |
| **Édition** | Annuler ⌘Z · Rétablir ⇧⌘Z · — · Couper ⌘X · Copier ⌘C · Coller ⌘V · Supprimer ⌫ · Tout sélectionner ⌘A |
| **Présentation** | Appareils ⌘1 · Plan ⌘2 · Caméras ⌘3 · Températures ⌘4 · — · Afficher la fiche ⌘I · Événements ⌥⌘E · Qualité haute · Ajuster le plan ⌘0 · Actualiser ⌘R · Ponts ▸ · — · Activer le mode plein écran ⌃⌘F |
| **Maison** | Présent · Absent · Nuit · Vacances · — · Modifier le plan ⌘E · Renommer l'étage… · Supprimer l'étage… · Automatismes ⌥⌘A |
| **Appareil** | Allumer / Éteindre (titre selon l'état) ⌘↩ · Ouvrir le volet ⌘↑ · Arrêter le volet · Fermer le volet ⌘↓ · — · Renommer… · Exporter en CSV… · Réessayer · Informations techniques… · — · Supprimer l'historique… · Supprimer d'Ostal… |
| **Fenêtre** | Placer dans le Dock ⌘M · Zoom · Tout ramener au premier plan |
| **Aide** | Aide d'Ostal ⌘? · Gestes du plan · Variables des automatismes · Journal (ouvre Réglages › Journal) |

Pas de raccourci pour les modes (⌃1 à ⌃4 appartiennent à Mission Control) ni pour les
sauvegardes (gestes rares et lourds). Les éléments sans objet sont grisés. Le menu « Appareil » agit sur la tuile qui a le focus ou la
fiche ouverte. Dans un champ de texte, ⌘↑, ⌘↓ et ⌫ restent au texte.

## 5. Menus contextuels (clic droit)

| Sur | Éléments |
|---|---|
| Lumière, prise | Allumer / Éteindre · Afficher la fiche · — · Renommer… · Réessayer · — · Supprimer l'historique… · Supprimer d'Ostal… |
| Volet | Ouvrir · Arrêter · Fermer · Afficher la fiche · — · Renommer… · Réessayer · — · Supprimer l'historique… · Supprimer d'Ostal… |
| Capteur | Afficher la fiche · Voir les températures · — · Renommer… · Exporter en CSV… · — · Supprimer l'historique… · Supprimer d'Ostal… |
| Nom de pièce | Voir les températures · Voir sur le plan |
| Caméra | Voir en grand · Qualité haute · Événements |
| Événement | Ouvrir dans QuickTime · Lire en boucle |
| Pont (liste des ponts, fiche) | Afficher la fiche · Renommer… · Supprimer d'Ostal… |
| Plan | Modifier le plan… · Ajuster le plan |
| Éditeur du plan : pièce / objet / étage | Renommer… · Supprimer |
| Automatisme | Essayer · Activer ou désactiver · Supprimer… |
| Connexion (Réglages) | Couper… |

Un élément impossible est absent (appareil d'un pont : pas de « Supprimer d'Ostal… »).

## 6. Ancien → nouveau

| Aujourd'hui | Demain |
|---|---|
| Barre du haut, phrase d'état, onglets, journal (158 px) | barre unique de 44 px + ligne d'alerte au besoin |
| « + Ajouter » | Fichier ⌘N ; bouton de l'état vide ; feuille |
| Adresse · version | Réglages › Serveur |
| Présence | menu du mode |
| Onglet Températures | température de pièce, ⌘4 |
| Onglet Automatisations | fenêtre Automatismes |
| Plan : « Modifier », « Recentrer », légende | fenêtre « Modifier le plan », ⌘0, légende retirée |
| Plan : fenêtre de direct | caméra en grand dans Caméras |
| Fiche : actions en bas | menu Appareil, clic droit |
| Fiche : « Infos techniques » | feuille « Informations techniques… » |
| Colonne Événements permanente | ⌥⌘E |
| Fichier › Mes connexions… | Réglages › Connexions |
| Menu de l'adresse (copier, se déconnecter) | Réglages › Serveur |
| Journal replié | Réglages › Journal (Aide › Journal) |
| Tuile d'un pont | Présentation › Ponts ; « Par TaHoma › » dans les informations techniques |
| Alertes « ⚠ Plan / Règles non enregistré » | bandeau dans la fenêtre concernée ; ligne d'alerte de la fenêtre principale |

## 7. Place gagnée

Chiffres **calculés** d'après le code et les maquettes, pas mesurés sur une app construite.
Hors barre de titre macOS avant (828 px avec elle).

| | Aujourd'hui | Refonte |
|---|---|---|
| Fenêtre | 1280 × 828 = 1,06 million de px² | 600 × 520 = 0,31 million (**− 71 %**) |
| Cadre permanent | 28 + 52 + 36 + 42 + 28 = **186 px** | **44 px** (74 avec une alerte) |
| Premier appareil, depuis le haut | environ 205 px | environ 80 px |
| Appareils : une tuile | 192 × 112 = 21 500 px² | 185 × 52 = 9 600 px² (**− 55 %**) |
| Fiche | colonne de 360 px permanente à côté, actions comprises | remplace la liste, 0 action rare |
| Plan : cadre propre à la vue | barre d'environ 50 px (85 en modification) | 0 (modification : sa fenêtre) |
| Caméras : colonne Événements | 360 px, 28 % de la largeur | 0 par défaut |
| Températures : au-dessus du graphique | environ 90 px | environ 50 px (puces et périodes) |
| Automatismes : une ligne de liste | environ 98 px | 44 px |

## 8. Faisabilité egui (rien n'a été compilé pour la refonte)

- Disponibles dans egui 0.37 : titre fondu (`with_fullsize_content_view`, `with_title_shown`),
  menu contextuel (`Response::context_menu`), fenêtres supplémentaires
  (`show_viewport_immediate`). Aucune nouvelle crate.
- **Coût principal** : les trois fenêtres secondaires. `native_menu.rs` n'envoie « Édition » à egui
  que si la fenêtre clé est la fenêtre principale : à refaire, avec le focus et Échap.
- **À écrire** : déplacer la fenêtre par la barre fondue, sous-menus et coches dynamiques, ⌘Z du
  plan (inexistant aujourd'hui), mémorisation de la taille (le client n'écrit que son fichier de
  connexion).
- Les menus contextuels et le contrôle segmenté sont dessinés par egui, pas par AppKit.
- Jetons : `size.window_desktop_*` change, un minimum s'ajoute ; `tokens.css` à régénérer ;
  `docs/design-system.md` (principe 5, tuile) à réécrire.
- Les feuilles et alertes réemploient celles d'Ostal Server (`ui/sheet.rs`, `confirm.rs`), à
  déplacer dans un endroit partagé.

## 9. Risques

- 440 à 600 px : une grande maison défile, les noms longs sont coupés (complets en info-bulle).
- Le plan d'une grande maison devient petit à 600 px : agrandir la fenêtre.
- La fiche masque la liste à la taille par défaut.
- Fermer la fenêtre principale quittant l'app, chaque réouverture se reconnecte.
- Automatismes et Températures ne sont plus visibles : on les trouve par les menus.
