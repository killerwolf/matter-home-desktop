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


### Lot 2 : essais dans l'app (29/11/2026, clavier français AZERTY)

Événements simulés envoyés à l'app de démonstration.
- **Chiffres** : ⌘1 à ⌘4 et ⌘0 agissent par la barre de menus (touche seule, sans Maj). Avec Maj,
  la barre ne répond pas : l'app traite elle-même les touches physiques (`commands::digit_command`),
  vérifié de même. Sur un vrai clavier, ⇧⌘3 et ⇧⌘4 restent les captures d'écran du système : ⌘3 et
  ⌘4 sans Maj sont le chemin.
- **Titre fondu** : segments, pastille et « Événements » reçoivent les clics, y compris dans les
  28 px du haut ; glisser le haut de la barre déplace la fenêtre ; le double-clic agrandit puis
  remet, une seule fois. Le bas de la barre déplace et agrandit aussi.
- **Place gardée** : `setFrameAutosaveName` (« OstalMainWindow ») ; déplacée, quittée, rouverte au
  même endroit. Avec `OSTAL_WINDOW`, elle n'est ni lue ni écrite.

### Lot 2 : écarts

- **Feux** à leur place d'origine (axe à 14 px), la maquette les centre dans les 44 px.
- **Segments** : le choisi n'est pas en gras (police d'egui sans graisse).
- **Ligne d'alerte** : plusieurs points disent « 2 points à regarder » (lexique), pas « A et B ne
  répondent plus » (maquette). Chaque appareil, caméra ou brouillon compte pour un, alors
  qu'Ostal Server et `protocol::status` comptent par catégorie (deux lampes muettes : un point). La panne d'ensemble garde sa phrase, coupée, entière au survol.
  Liaison perdue : seuls les brouillons en attente y restent, sans « Voir ».
- **Menu du mode** : les effets de `protocol` avec les mots d'Ostal Server (« arrêtées »,
  « en direct »), plus longs que ceux de la maquette. « Mode automatique » est une mention, pas un
  réglage. La démonstration n'a pas de box : la présence manque à la capture `mode.png`.
- **Barre étroite** : sans la place, « Événements » devient un signe à trois traits (mot au survol).
  L'ajout en cours, feuille fermée, est une roue à côté de la pastille.
- **Événements** masqués par défaut ; sous 900 px ils remplacent la mosaïque. La colonne large fait
  280 px.
- **Pas encore refaits** (lots 3 à 5) mais utilisables à 600 × 520 et 440 × 400 : tuiles, fiche
  (colonne de 360 px dès 900 px, « Fermer » au lieu de « ‹ »), barre du plan et sa légende,
  palette et liste des automatismes rétrécies, feuilles actuelles, « 1 semaine ».
- Écrans sans barre (connexion, certificat) : bande de 28 px sous les feux. « Liaison perdue »
  garde la barre, grisée (maquette : lot 6).

### Lot 3 : écarts

- **« Informations techniques… »** est aussi dans « ⋯ » et au clic droit (absent du tableau
  d'`archi.md` § 5), pour que l'ancien bloc de la fiche garde les trois chemins.
- **Menus** : les appareils d'extension (Somfy…) n'ont ni « Renommer… », ni « Réessayer », ni
  « Supprimer » : le serveur les refuse. « Réessayer » n'est au clic droit que s'il ne répond plus
  (la barre le laisse actif). Pas de raccourcis écrits dans les menus contextuels (maquette). Les
  menus contextuels sont dessinés par egui.
- **Clavier** : Tab s'arrête aussi sur les noms et les températures de pièce ; les flèches ne
  parcourent que les tuiles. « ⋯ », ▲ ▼ et l'interrupteur ne sont pas dans la chaîne du clavier
  (mêmes gestes par la barre de menus).
- **Feuilles** : copie courte dans `ui/sheets.rs` (le partage avec Ostal Server, comme
  `confirm.rs`, reste à faire). Le plan garde son éditeur de nom sur place (lot 4).
- **Fiche** : une porte lit une semaine d'historique pour ses quatre changements, sans courbe ni
  « Plus… » ; un compteur sans puissance n'a pas de courbe. Le nombre d'ouvertures sur la période
  n'est plus dit. Période par défaut : 24 h (maquette), au lieu de 15 min. L'axe vertical a trois
  repères et le texte des valeurs garde l'unité à chaque repère.
- **Tuiles** : « via … » n'est plus sur la tuile (fiche : « Par … ») ; « Depuis 18:02 » est au
  survol ; un volet sans position dit « Volet ».
- **Mots** : `api_message` (client) dit « Ajout » et « ne répond plus » ; les messages d'avancement
  envoyés par le serveur gardent « appairage », comme l'identité d'une sauvegarde (lot 6) et les
  caméras et automatismes (lots 4 et 5).
- **Levés depuis les lots 1 et 2** : « Renommer… » et « Informations techniques… » sont des
  feuilles ; les confirmations de la fiche sont des alertes ; tuiles, fiche (300 px, « ‹ » ou « × »)
  et « 7 j » sont refaits, page Températures comprise.


### Lot 4 : essais dans l'app (29/11/2026, clavier AZERTY, démonstration sur 127.0.0.1:18443)

- Fenêtres à part : ⌘E et ⌥⌘A les ouvrent, ⌘W et Échap les ferment ; Échap quitte d'abord un champ,
  un menu, puis (plan) la sélection. La fenêtre du plan reste vivante quand elle recouvre la
  principale.
- Plan : glisser un objet, ⌘Z, ⇧⌘Z, déposer une caméra depuis la colonne, ⌫, menu au clic droit.
  Vue : lampe basculée d'un clic, caméra en grand puis Échap vers le plan, menu du vide.
- Pas essayé dans l'app : principale réduite avec une fenêtre ouverte (d'après le code d'eframe,
  elle continue de dessiner), feuilles de la fenêtre du plan, alertes de suppression, thème clair.

### Lot 4 : écarts

- **Vue Plan** : seule la valeur est écrite (le nom au survol), sauf pour un appareil muet ou
  inconnu et un décor nommé. « Allumée » et « Éteinte » sont dits par l'icône ; un thermomètre dont
  la température est celle de la pièce n'écrit que l'humidité.
- **Caméras sur le plan** : le pictogramme orienté est gardé (la maquette a un disque simple). Au
  clic droit : « Voir en grand » et « Événements », sans « Qualité haute ». « ‹ Plan » est dans la
  page (la barre au lot 5), avec Échap.
- **Mots** : « Répond » et « Ne répond plus » au survol d'une caméra du plan ; la page Caméras et le
  lecteur disent encore « injoignable » (lot 5).
- **Modifier le plan** : « Renommer… » d'une pièce ou d'un décor donne le focus à son champ dans la
  colonne (pas de feuille) ; une caméra ne se renomme pas. Appareil et étage : feuilles.
  « Annuler mes changements » agit sans alerte, comme avant.
- **⌘Z** : 100 modifications du plan, un pas par glisser ou par saisie ; l'historique est vidé quand
  le plan est remplacé par une autre version. Les automatismes n'ont pas d'historique.
- **Automatismes** : « Envoyer à une adresse web » (la maquette dit « Ouvrir ») ; le type d'une
  condition ne se change pas sur sa ligne (retirer puis ajouter) ; « ↑ » et « × » suivent les
  champs au lieu d'être à droite ; « Tous les jours à » plutôt que « Tous les soirs ».
- **Nom par défaut** : l'app crée « Nouvel automatisme » ; `protocol` (inchangé) dit encore
  « Nouvelle règle », comme les messages envoyés par le serveur.
- Un message d'erreur se montre aussi dans la fenêtre à part ; les notifications restent dans la
  principale. Les chiffres avec Maj (⇧⌘0) ne sont traités que par la principale.
- `player()` (direct avec choix de la vidéo) ne sert plus qu'aux essais, jusqu'au lot 5.
- **Levés depuis les lots 1 à 3** : « Modifier le plan » et « Automatismes » ont leur fenêtre,
  ⌘Z agit sur le plan, la colonne rétrécie et la barre du plan ont disparu, les confirmations du
  plan et des automatismes sont des alertes (la pièce et l'objet se retirent sans alerte : ⌘Z).

### Lot 5 : essais dans l'app (29/11/2026, démonstration sur 127.0.0.1:18443, 600 × 520)

- Mosaïque, événements (⌥⌘E, clip lu d'un clic), Échap vers la mosaïque, caméra en grand en
  panne, températures ; 1000 × 600 (colonne de 280 px) et 440 × 400 en clair.
- La démonstration n'a ni direct ni détection : la caméra en grand reste « Connexion à la
  caméra… », et les passages montrés sont des fiches factices déposées dans son dossier
  `events-demo` (clip d'essai du dépôt).
- Pas essayé dans l'app : menus au clic droit, QuickTime, caméra arrêtée par un mode.

### Lot 5 : écarts

- **Clip** : la case « Boucle » est retirée, « Lire en boucle » est au clic droit (capture, rangée,
  vidéo) ; un clip ouvert se ferme par « × » (la maquette n'a rien). Le menu au clic droit n'existe
  que pour un passage avec clip ; il n'a pas d'équivalent dans la barre (`archi.md` § 5).
- **« Qualité haute »** : grisée et cochée quand la caméra n'a qu'une vidéo (maquette « états »),
  au lieu d'être absente. « À distance, la qualité haute est lourde. » : sous la vidéo et au survol
  de l'élément. « Événements » est aussi au clic droit de la caméra en grand.
- **Au survol du direct** : format de la vidéo et motif de la panne (la vidéo ne dit que « Ne
  répond plus depuis … »).
- **Colonne des événements** (grande fenêtre) : le titre « Événements » reste. « Actualiser » est
  remplacé par ⌘R et la liste est relue à chaque reconnexion.
- **Températures** : les puces défilent de côté quand elles ne tiennent pas. Les traits fins
  obliques du graphique existaient déjà au lot 4 (non traités).
- **Levés** : « ‹ Plan » est dans la barre ; « Qualité haute » est au clic droit d'une caméra du
  plan ; la page Caméras et le lecteur disent « ne répond plus » et « vidéo ». `player()` (choix de
  la vidéo) reste, pour les essais du contrat de lecture.

### Lot 6 : essais dans l'app (29/11/2026, 600 × 520 et 440 × 400)

- Connexion (serveur approuvé, sans accès : aucune recherche sur le réseau), approbation du code
  (adresse saisie, démonstration), code changé, versions incompatibles (faux serveur sur
  127.0.0.1:18445), reprise fictive (`--import-preview`), liaison perdue. Captures dans
  `captures/apres/`.
- Pas essayé dans l'app : la recherche sur le réseau et la carte du serveur trouvé (la recherche
  trouverait le vrai serveur de ce Mac), les alertes natives (fermeture, changer de serveur,
  retirer le code), « Aide d'Ostal » (aucun navigateur ouvert), une vraie sauvegarde et sa reprise.

### Lot 6 : écarts

- **« Changer de serveur… » dans les Réglages** garde l'accès, comme sur « Plus de connexion à la
  maison » (la maquette App-Alertes dit « retiré ») : le code fait foi et l'alerte dit ce qu'il
  fait. Depuis « Versions incompatibles », l'accès est retiré.
- **« Reprise acceptée » et « Sauvegarde non enregistrée »** sont des feuilles (la maquette : des
  alertes), qui ne bloquent pas l'app pendant que le serveur redémarre.
- **Connexion** : l'adresse à distance n'est que dans la saisie à la main, comme avant ; la note
  « La connexion est chiffrée… Détails » est retirée. « Chercher sur le réseau » cherche même
  quand un serveur est approuvé.
- **Question à la fermeture** : alerte native (« Rester » par défaut). Elle ne se retire plus
  toute seule pendant qu'elle est affichée ; quitter par le Dock passe toujours sans question.
- **« Annuler mes changements »** agit toujours sans alerte (la maquette en montre une).
- **Liaison perdue** : plus de barre ; le délai du prochain essai est au survol de « Réessayer » ;
  la ligne d'alerte des brouillons reste.
- **Versions** : les numéros de version ne sont plus qu'au journal technique.
- **Aide d'Ostal** (⌘?) ouvre `docs/utilisation.md` sur la branche `main` du dépôt GitHub, comme
  Ostal Server ouvre `docs/modes.md`. Le dépôt est public (`gh repo view`) et la page est
  publiée ; son nouveau texte n'y sera qu'après la fusion dans `main`.
- **Mots venus du serveur** : « appairage » est réécrit « ajout » dans les messages d'ajout ; le
  nom par défaut « Nouvelle règle » et les autres textes de `protocol` et du serveur restent (par
  exemple « automatisation « Nuit à 23 h » » dans le journal d'un changement de mode). Dans le code
  de l'app, la recherche des mots du lexique ne trouve plus de texte affiché à corriger.
- `docs/screenshots/` et les images du README montrent encore l'ancienne app.
- **Levés depuis les lots 1 à 5** : « Aide d'Ostal », le code de vérification en groupes sur
  l'écran de connexion, la sauvegarde sans « identité Matter », la liaison perdue refaite.

## « Oublis à éviter » (`audit.md` § 9), cochés contre le code (fin du lot 6)

Chemins relatifs à `crates/client/src/ui/`. « Dans le code » : vérifié par lecture, pas forcément
essayé à l'écran.

- [x] Copier l'adresse : Réglages › Serveur, « Copier » (`connections.rs::route_rows`).
- [x] Changer de serveur, en gardant ou non la session : liaison perdue et Réglages › Serveur
  (gardée, `mod.rs::change_server`) ; versions incompatibles (retirée,
  `settings.rs`, `Request::LeaveIncompatible`) ; « Se déconnecter… » (`mod.rs::log_out`) ;
  « Revenir à ce serveur » (`connect.rs::form`).
- [x] Adresse à distance : champ de la saisie à la main (`connect.rs::form`) ; adresses
  Tailscale dans Réglages › Serveur.
- [x] Approbation et changement de certificat : `connect.rs::confirm` et `certificate_changed` ;
  « Retirer son code de vérification… » sur l'écran de connexion.
- [x] Versions incompatibles : `connect.rs::incompatible`.
- [x] Export CSV : « Exporter en CSV… » (menu Appareil, clic droit ; `mod.rs::export_csv`).
- [x] Effacer l'historique : « Supprimer l'historique… » (`mod.rs::run_device_command`).
- [x] Oublier un appareil : « Supprimer d'Ostal… », pont compris (`confirm.rs::Forget`,
  `ForgetBridge`).
- [x] Nom et icône : feuille « Renommer » (`sheets.rs::rename_sheet`).
- [x] Appareils d'un pont : fiche du pont (`fiche.rs`), Présentation › Ponts.
- [x] Type Porte / Fenêtre et volet rattaché sur le plan : `plan/editor.rs` (« Type »),
  `plan.rs::shutter_picker`.
- [x] Champ des caméras (orientation, ouverture, portée, forme) : `plan/editor.rs`.
- [x] Décors du plan : colonne « Décor » (`plan/editor.rs`).
- [x] Étages : « + Étage », renommer et supprimer (menu Maison, clic droit ; `plan/editor.rs`).
- [x] 7 déclencheurs (`rules.rs::TRIGGER_KINDS`), 5 conditions (menu « + Condition »), 6 actions
  (menu « + Action »), jours (`rules.rs::DAYS`), délai (« Au plus une fois toutes les » et
  « Attendre »).
- [x] Test d'une règle : « Essayer » (`rules.rs`, `mod.rs::test_rule`).
- [x] Brouillon refusé, conflit, coupure : `windows.rs::draft_banner` et `conflict_banner`,
  ligne d'alerte (`mod.rs::sync_alerts`).
- [x] Question à la fermeture : `mod.rs::run_close_question` (testée).
- [x] Clips (lire, boucle, ouvrir dans QuickTime) : `events.rs::row` et `clip_menu`.
- [x] Descriptions par IA : `events.rs::description`.
- [x] Sauvegarde et reprise avec remplacement d'identité : `sheets.rs::data_sheets`,
  `mod.rs::confirm_import` (testés).
- [x] Couper une connexion : Réglages › Connexions, après alerte (`settings.rs`, `Request::Cut`).

## Relecture finale (29/11/2026)

Corrigé après relecture du code (`a1ae5e3`) :
- « Se déconnecter… » et « Changer de serveur… » nomment les brouillons qui seraient perdus (essai) ;
  ceux qui peuvent partir sont envoyés avant (réponse attendue 2 s au plus).
- Sous une feuille de « Modifier le plan », ⌫ et ⌘Z ne touchent plus au plan.
- Les Réglages au premier plan ne visent plus aucun appareil (⌘↩, ⌘↑, ⌘↓).
- « Renommer… » n'écrase plus une saisie ouverte dans l'autre fenêtre.

Les Réglages au premier plan ont aussi leur essai. Les deux autres points ne sont ni couverts par un
essai ni rejoués dans l'app, et aucune des quatre corrections n'a été rejouée à l'écran.

À essayer à l'écran : le clic qui ferme un menu contextuel atteint-il la tuile dessous ?

Mesuré sur les captures (600 × 520) : fenêtre − 71 % ; cadre permanent 44 px (74 avec la ligne
d'alerte) ; premier appareil à environ 111 px avec la ligne d'alerte (environ 81 sans, calculé) ;
tuile d'environ 184 × 52 px.
