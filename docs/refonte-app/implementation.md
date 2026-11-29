# Mise en code de la refonte de l'app

Conception : `archi.md` (validée le 29/11/2026), `lexique.md`, maquettes `canvas/project/App-*.dc.html`,
oublis à éviter `audit.md` § 9. Quand une maquette contredit le code, le code fait foi (noter l'écart
en bas de ce fichier).

## Règles de chaque lot
- Respecter `CLAUDE.md` (serveur de production sur ce Mac : jamais 8443, jamais d'app lancée sans
  `connexion.json` de démonstration dans un HOME factice ; pas de nouvelle crate ; `cargo --offline`).
- Toutes les fonctions restent atteignables à chaque commit : on n'enlève un bouton qu'une fois son
  nouveau chemin en place.
- Les tests sont adaptés au nouveau comportement, jamais supprimés pour passer.
- Textes de `protocol` inchangés (partagés avec le serveur et le web) : retouche à l'affichage.
- Les options de lancement (`--plan`, `--rules`, `--device`, `--add`, `--import-preview`,
  `--error-preview`, etc.) continuent de marcher.
- Fin de lot : `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, tests node, un commit en français, puis `cargo clean`.

## Lots
1. Essais egui (titre fondu, fenêtre secondaire, ⌘C/⌘V/⌘W/Échap dedans, taille mémorisée par
   `setFrameAutosaveName`), couche de commandes unique (menus, clic droit, raccourcis, grisé testé),
   barre de menus complète, fenêtre Réglages (Serveur, Connexions, Journal).
2. Fenêtre 600 × 520 (jetons), barre fondue (segments, mode), ligne d'alerte, message d'erreur
   par-dessus, retrait du cadre.
3. Appareils (rangées-tuiles, clics), clic droit, fiche sans actions, feuilles et alertes.
4. Plan, fenêtres « Modifier le plan » et « Automatismes ».
5. Caméras, événements, températures.
6. Connexion, certificat, liaison perdue, mots du lexique, docs, CHANGELOG.

## Écarts et points ouverts

### Lot 1 : essais egui 0.37 (faits le 29/11/2026)

- **Fenêtre secondaire** (`show_viewport_immediate`) : marche.
- **Édition dans cette fenêtre** : `raw_input_hook` ne voit que la fenêtre principale. Repli retenu :
  les événements attendent la fenêtre au premier plan, qui les reprend au début de son dessin
  (`deliver_edit_events`). ⌘A, ⌘C et ⌘V vérifiés sur un champ d'une fenêtre secondaire (essai
  jetable ; les Réglages n'ont aucun champ de texte).
- **⌘W** : `performClose:` sur la fenêtre clé, appelé par notre cible (l'élément sans cible restait
  grisé). **Échap** : consommé par la seule fenêtre secondaire.
- **Taille et place** : `setFrameUsingName` puis `setFrameAutosaveName` ; la place est reprise.
  macOS l'écrit dans les préférences du système (`~/Library/Preferences`), même avec un HOME
  factice. Posé sur les Réglages ; la fenêtre principale viendra au lot 2.
- **Titre fondu** : faisable (`with_fullsize_content_view`, `with_title_shown(false)` : style et
  titre masqué vérifiés sur la fenêtre). Rendu, boutons et déplacement de la fenêtre : au lot 2.

### Lot 1 : écarts

- **« Aide d'Ostal ⌘? »** absent : il n'y a pas encore d'aide à ouvrir (lot 6).
- **« Informations techniques… »** déplie la section actuelle de la fiche (feuille : lot 3).
- **« Renommer… »** ouvre l'éditeur de la fiche, **« Renommer l'étage… »** le champ du plan en
  modification (feuilles : lots 3 et 4). Annuler ⌘Z n'agit que dans les champs (plan : lot 4).
- **« Modifier le plan »** devient « Terminer la modification » pendant l'édition (fenêtre à part :
  lot 4). « Nouvel automatisme » et « Automatismes » ouvrent l'onglet actuel, encore nommé
  « Automatisations ».
- **« Événements »** montre ou masque la colonne actuelle, montrée par défaut (masquée : lot 5).
- **Volet** : titres d'`archi.md` (« Ouvrir le volet », « Arrêter le volet »), la maquette dit
  « Ouvrir », « Arrêter ».
- **Clavier AZERTY** : macOS adapte lui-même les raccourcis à chiffres (⌘& pour ⌘1, ⌘é, ⌘", ⌘',
  ⌘à pour ⌘0). Gardé tel quel ; à confirmer au clavier.
- **Alertes** : comme Ostal Server (`rfd` sans fenêtre mère), macOS les affiche à part de l'app ;
  elles restent à l'écran si l'app est arrêtée de force. Copie courte dans `ui/confirm.rs`
  (partage avec le serveur : à voir au lot 3).
- **Code de vérification** : en groupes de quatre comme la maquette ; l'écran de connexion garde
  les deux-points (lot 6).
- Les boutons de la fiche et du plan gardent leur confirmation sur place jusqu'aux lots 3 et 4.
- Le journal n'est plus visible que dans les Réglages ; « resynchronisation » et « à distance » ne
  sont plus dits dans la fenêtre principale (« à distance » : Réglages › Serveur).
- Le nom du compte a quitté le menu Fichier pour Réglages › Serveur.
- Hors macOS, les menus sont dessinés dans la fenêtre, sans « Édition » ni « Fenêtre ».

