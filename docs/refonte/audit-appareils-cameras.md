# Audit UX : Appareils, Caméras, descriptions par IA (Ostal Server, beta.4)

Périmètre : onglets **Appareils** et **Caméras** de la fenêtre d'Ostal Server (640 × 700), le formulaire de caméra, l'alerte de suppression et la page « Décrire les événements par IA ».
Sources :
- captures 05 à 11b (mode démo, Retina 1280 × 1400) ;
- `crates/server-app/src/ui/pages.rs` (`devices_page`, `cameras_page`, `device_line`), `cameras_ui.rs`, `cameras.rs`, `descriptions_ui.rs`, `descriptions.rs`, `confirm.rs` ;
- `crates/server/src/descriptions/settings.rs` ;
- `design/tokens.json` ;
- `docs/ux-serveur.md` (principes 1 à 8).

Les états qui n'apparaissent dans aucune capture ont été lus dans le code. Ils sont marqués **(code, non capturé)**.
Aucun secret n'est recopié ici : ni le mot de passe de la démo, ni les URL RTSP des captures.

Niveaux de gravité :
- **Bloquant** : empêche la tâche, perd une saisie ou trompe sur l'état ;
- **Gênant** : ralentit, fait hésiter ou fait commettre une erreur rattrapable ;
- **Mineur** : finition.

---

## 0. Problèmes communs à toute la zone

| Gravité | Problème | Capture | Cause | Piste (une ligne) |
|---|---|---|---|---|
| Gênant | Le bandeau « Démonstration » prend environ 330 px sur 700 en haut de **chaque** onglet. La liste des appareils et le formulaire de caméra passent sous la ligne de flottaison. Sous Caméras, le pied de fenêtre `BACKUP_NOTE` (2 lignes) reste en plus affiché en permanence. Au total, ces deux blocs prennent près de la moitié de la hauteur utile. | 05, 07, 08, 09, 11 | `demo_banner` est dessiné en tête de toutes les pages ; `cameras_ui::footer` est placé en pied fixe. | Réduire la démo à une pastille « Démo » dans la barre d'onglets, avec ses détails dans un popover, et ranger la note de sauvegarde dans l'aide du formulaire. |
| Gênant | Le mot de passe de la démo est écrit en clair dans le bandeau, sur chaque onglet. Cela va contre le principe 6 (« aucun secret affiché »), même s'il ne sert que le temps de la démo. Une capture d'écran partagée l'emporte avec elle. | 05, 07, 08, 09, 11 | `demo_banner` formate `st.demo_password` dans une phrase. | Le masquer derrière un bouton « Copier le mot de passe » et ne pas l'afficher. |
| Gênant | Navigation par onglets à la iOS (6 pilules, l'onglet actif rempli en bleu). Selon le HIG macOS, une fenêtre de réglages utilise une barre d'outils à icônes ; une fenêtre d'app utilise une barre latérale. Ici, Appareils et Caméras ne sont pas des réglages mais des listes d'objets. | toutes | `theme::tab` hérité du client. | Barre latérale (Vue d'ensemble / Appareils / Caméras / Connexion / Activité), et Réglages dans une fenêtre ⌘, à part. |
| Gênant | Les sous-pages **remplacent** la page : le formulaire de caméra prend la place de la liste, la page IA prend celle de l'onglet. `docs/ux-serveur.md` dénonçait déjà cet anti-motif (« Les pages secondaires remplacent la page ») : il est revenu à l'intérieur de l'onglet Caméras. | 08, 09, 11 | `cameras_page` fait `return self.cameras.show(...)` ou `self.descriptions.show(...)`. | Feuille (sheet) macOS pour Ajouter / Modifier une caméra, avec la liste qui reste visible derrière. |
| Gênant | Accessibilité, contrastes hors texte (WCAG 1.4.11) : cases et boutons radio non cochés, bords des champs et cartes. La case vide (surface_alt sur surface) est quasi invisible, autour de 1,1:1. Le trait `line` est à 1,45:1 sur `surface`. On ne voit pas qu'une case est cliquable. | 11a, 11b, 08 | Pas de trait autour des contrôles en état vide (tokens `surface_alt` et `line`). | Contour de 1 px en `text_faint` (4:1) sur les cases, les boutons radio et les champs. |
| Mineur | Les phrases d'aide sont en `small` (11 px) et souvent longues de 3 ou 4 lignes. Leur contraste est correct (`text_secondary` à 7:1) : le problème vient de la taille et de la longueur, qui en font des murs de texte, pas du gris. | 07b, 08b, 11, 11a | `widgets::hint` sur des paragraphes entiers. | Une phrase d'aide de 12 lignes au plus par écran ; le reste dans un bouton « ? » (popover). |

---

## 1. Appareils : liste (05, 05-bas)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| **Bloquant** | L'écran se contredit. Le titre dit « 7 appareils sur 8 sont joignables. Le dernier se connecte. », alors que les 8 lignes de la liste affichent « ✓ joignable ». L'utilisateur ne sait pas quel appareil pose problème (Nielsen n° 1, visibilité de l'état). | 05-appareils-bas | La phrase (`overview::devices_sentence`) et la liste (`health.listed[].reachable`) ne lisent pas le même état. « Se connecte » n'a pas d'équivalent dans la liste. | Une seule source pour les deux, avec un troisième état visible dans la liste : « connexion… » (point gris animé ou texte). |
| Gênant | Les noms sont coupés alors qu'il reste de la place : « Chambre — capteur endor… » est tronqué dans une colonne de 280 px. Le nom est limité à 168 px et suivi d'un « joignable » de 100 px qui se répète à chaque ligne. | 05, 06c | `device_line` : `set_width(280)` et nom à `168 px`, avec `.truncate()`. | Une ligne par appareil sur toute la largeur, le nom en entier, l'état réduit à une icône (le texte seulement pour « injoignable »). |
| Gênant | La grille sur 2 colonnes se lit en Z. Le saut de colonne ne suit pas la pièce (Cuisine : 2 à gauche, 1 à droite). L'œil cherche un ordre qu'il ne trouve pas. Le titre de pièce, en `strong` de même taille que les noms, se distingue mal. | 05 | `egui::Grid` à 2 colonnes, `end_row` sur l'index impair. | Liste groupée par pièce (titres de groupe en majuscules, 11 px, `text_secondary`), une colonne. |
| Gênant | 8 fois le même mot vert « joignable » : l'information se répète et noie l'exception. C'est contraire à ce que fait la liste des caméras (« seul un problème s'écrit »). | 05 | `theme::state_word(Ok, "joignable")` à chaque ligne. | Ne rien écrire pour un appareil qui va bien ; écrire seulement « injoignable depuis HH:MM ». |
| Gênant | La liste est en lecture seule : un clic sur un appareil n'ouvre rien. Aucun moyen de renommer, déplacer, retirer, ni de voir la dernière activité ou la pile. L'utilisateur qui a remarqué un problème depuis le Mac doit changer d'application. | 05 | Choix délibéré (« Pour voir et piloter vos appareils, utilisez Ostal »), mais rien n'y mène. | Au minimum, un bouton « Ouvrir dans Ostal » par ligne, ou un lien en pied de liste qui lance le client. |
| Mineur | « Vos appareils » est un titre de carte qui répète l'onglet « Appareils ». | 05 | `widgets::section`. | Supprimer le titre ; le résumé chiffré en tient lieu. |
| Mineur | Le suffixe « (démo) » est répété dans chaque nom. | 05 | Données de démo. | La pastille Démo globale suffit. |
| Mineur **(code, non capturé)** | Sans appareil, le titre est « Aucun appareil pour l'instant », sans action à côté. La carte « Ajouter un appareil » reste repliée plus bas. | — | `health.total == 0` → `headline` seul. | État vide : la carte d'ajout s'ouvre d'office, juste sous le titre. |
| Gênant **(code, non capturé)** | Si tous les appareils tombent ensemble, la liste « Injoignables » en montre N, chacune avec son propre « Réessayer », alors que la cause est commune (le réseau ou le Thread). | — | `dropped_together` ne change que la phrase d'aide. | Si tout tombe ensemble : une seule carte « Le réseau de la maison ne répond plus » et un seul « Réessayer tout ». |

## 2. Appareils : un appareil injoignable (06c)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | L'appareil injoignable apparaît deux fois : dans la carte « Injoignables en ce moment », puis dans la liste plus bas, avec deux styles différents (icône ⊘ + phrase, puis le mot orange « injoignable »). | 06c | Deux sections dessinées indépendamment. | Garder la carte d'alerte en haut, et dans la liste seulement un point orange, sans texte. |
| Gênant | La ligne d'alerte est trop dense : « Chambre — capteur endormi (démo) · Chambre · injoignable depuis 01:06 ». La pièce est répétée (elle figure déjà dans le nom), « injoignable » répète le titre de la carte, et « 01:06 » ne dit ni le jour ni la durée. | 06c | Concaténation `name · room · injoignable depuis HH:MM`. | Nom en gras, puis une 2ᵉ ligne grise « Ne répond plus depuis 2 h (01:06) ». |
| Mineur | La phrase d'aide « elle revient toute seule dès qu'elle répond » emploie un pronom féminin alors que le sujet est « l'appareil » ou « le capteur ». | 06c | Texte générique de `protocol::status::unreachable_advice`. | « Il revient tout seul dès qu'il répond. » |
| Mineur | Après « Réessayer », la capture ne montre aucun retour : pas de « Nouvel essai… », pas de résultat. | 06c | `retry_device` ne rend pas d'état visible dans la ligne. | Indicateur d'activité dans le bouton, puis « Toujours injoignable » ou la ligne qui disparaît. |

## 3. Appareils : ajouter un appareil (06)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | L'étape 3, « Dans Ostal : « + Ajouter »… », est ambiguë dans une application qui s'appelle elle-même « Ostal Server ». L'utilisateur cherche « + Ajouter » ici et ne le trouve pas. | 06 | Libellé court, sans préciser qu'il s'agit du client. | « Dans l'app Ostal (sur votre Mac ou votre iPhone, pas ici) », avec un bouton « Ouvrir Ostal ». |
| Gênant | Ajouter un appareil, la tâche n° 1 de la domotique, se trouve en bas de l'onglet, repliée, sous la liste. Il faut faire défiler pour la voir (05-bas). | 05, 05-bas | `fold_card` placée après la liste, repliée par défaut. | Bouton « Ajouter un appareil… » en haut à droite de l'onglet, qui ouvre une feuille avec les 3 étapes. |
| Mineur | Les étapes sont numérotées « à faire », en cercles creux, mais rien ne se coche ni n'avance : ce ne sont pas des étapes suivies, c'est une notice. Le pictogramme d'étape promet plus qu'il ne fait. | 06 | `StepState::Todo` pour les trois étapes. | Liste numérotée simple (1. 2. 3.), sans l'état d'étape. |
| Mineur | La précaution sur la pile (« réveillé juste avant l'étape 2 ») est placée **après** l'étape 3, en petit gris. | 06 | Phrase d'aide en fin de carte. | La mettre dans l'étape 2 elle-même. |

---

## 4. Caméras : liste (07, 07b)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | Pour régler ce que fait chaque caméra dans chaque mode (la tâche la plus fréquente après l'installation), il faut ouvrir **chaque** formulaire et descendre jusqu'aux listes déroulantes. Mettre « Nuit » en Surveillance sur 3 caméras demande 3 formulaires, 3 défilements et 3 « Enregistrer » : une dizaine de clics. | 07 → 09b | Les modes ne sont réglables que dans `Form`. | Sur la page Caméras, un tableau caméras × modes (Présent / Absent / Nuit / Vacances) avec des menus en ligne, enregistrés sans formulaire. |
| Gênant | Une caméra injoignable n'a pas de « Réessayer » ni de « Tester », alors qu'un appareil injoignable en a un. Pour vérifier qu'elle est revenue, il faut ouvrir « Modifier… ». | 07 | `row()` ne dessine que « Modifier… ». | Le même motif que pour les appareils : « Réessayer » en ligne, à côté de l'état. |
| Gênant | Le seul état visible est un point de 7 px. Vert, orange, gris ou rouge ne se distinguent que par la couleur (WCAG 1.4.1). « Éteinte dans ce mode » et « Pas encore vérifiée » donnent le même point gris, sans texte. | 07 | `dot()` ; `problem_text` n'écrit que l'état injoignable. | Ajouter un mot d'état court à droite du nom (« éteinte la nuit », « non vérifiée »), et une forme en plus de la couleur. |
| Gênant | « Détection absente en démo » est signalée par un **point rouge**, comme une panne. Cela contredit le principe 3 : ce qui n'est pas configuré n'est pas une panne. | 07, 07b | `detection_line` rend `Tone::Bad` quand `!available`. | Gris et texte neutre (« Détection non disponible en démo »). |
| Gênant | Trois cartes empilées (Vos caméras / Détection / Décrire par IA) qui ne sont pas au même niveau : une liste d'objets, un état système et une fonction payante facultative. La page IA n'est découvrable que par un « Configurer… » en bas. | 07b | `cameras_page`. | Liste de caméras seule dans l'onglet ; Détection et Descriptions IA dans Réglages › Caméras (ou dans une barre latérale « Caméras › Détection »). |
| Gênant | L'aide de la carte Détection renvoie l'utilisateur ailleurs : « bouton « Modifier… » de la caméra ». L'aide décrit un chemin au lieu de l'offrir. | 07b | Phrase d'aide. | Mettre la colonne « Surveillance » directement dans le tableau des modes (voir plus haut). |
| Mineur | « Modifier… » est répété 3 fois, en boutons pleine hauteur, et domine visuellement les noms. | 07 | `ui.button` par ligne. | Ligne entière cliquable avec chevron ›, ou bouton « Modifier » de taille réduite. |
| Mineur | Dans la carte IA, « Désactivées : rien n'est envoyé. » est au féminin pluriel (« les descriptions »), mais le titre de carte est « Décrire les événements… ». L'accord ne se rattache à rien. | 07b | `descriptions::status_line`. | « Désactivé : aucune image n'est envoyée. » |
| Mineur **(code, non capturé)** | État vide : « Aucune caméra pour l'instant. » suivi d'une phrase technique (« adresse « rtsp://… » ») avant même que l'utilisateur ait choisi d'ajouter une caméra. | — | `list_ui`. | État vide illustré : « Ajoutez votre première caméra » + bouton primaire ; le RTSP expliqué dans la feuille. |
| Gênant **(code, non capturé)** | « Détection suspendue sur N caméra(s) : machine surchargée · {moteur} » mêle la cause, le nom technique du moteur et l'accord « caméra(s) ». | — | `detection_line`. | « Détection en pause sur 2 caméras : le Mac est trop chaud. Elle reprend seule. » sans nom de moteur. |

## 5. Caméras : ajouter (08, 08b)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| **Bloquant** | Les textes indicatifs ressemblent à des valeurs déjà saisies : « Entrée » dans Nom, une URL d'exemple complète dans les deux adresses, avec seulement un gris un peu plus pâle. L'utilisateur croit le formulaire rempli et ne comprend pas pourquoi « Enregistrer » est grisé. En plus, « Entrée » est le nom d'une caméra qui existe déjà. | 08, 08b | `hint_text("Entrée")` et `hint_text("rtsp://192.168.1.20…")`. | Pas d'exemple dans les champs ; l'exemple va dans une ligne d'aide sous le champ (« ex. : rtsp://adresse:554/… »), en italique. |
| Gênant | Le formulaire est long (environ 1 000 px), on le parcourt en défilant, et les boutons sont tout en bas. Ajouter une caméra impose de descendre deux écrans pour trouver « Enregistrer ». | 08 → 08b | Formulaire inline, sans pied fixe. | Feuille de taille fixe, avec Annuler / Tester / Ajouter collés en bas, et la détection et l'aide Aqara dans une seconde section repliée. |
| Gênant | L'ordre des boutons ne suit pas le HIG : « Enregistrer · Tester · Annuler », alignés à gauche, tous du même poids. Selon le HIG, l'action par défaut est à droite et mise en avant, Annuler à sa gauche. « Tester » devrait venir avant l'enregistrement. | 08b, 09b | `ui.horizontal` : save, test, cancel. | À droite : Annuler · Tester · **Ajouter** (bouton primaire, touche Entrée). |
| Gênant | On peut enregistrer une caméra sans jamais l'avoir testée. Le test prend jusqu'à 8 s par flux ; rien ne propose de tester automatiquement à l'enregistrement. | 08b | `save` et `test` sont indépendants. | « Ajouter » lance le test, puis enregistre ; en cas d'échec, « Ajouter quand même ? ». |
| Gênant | Les champs débordent à droite : ils vont jusqu'au bord de la fenêtre et passent sous la barre de défilement, sans marge, alors que les cartes ont 20 px de marge. Le formulaire n'est pas dans une carte : son alignement diffère du reste de l'onglet. | 08, 09 | `desired_width(f32::INFINITY)` hors `widgets::section`. | Formulaire dans la même grille que le reste (marges de carte), libellés à gauche et champs à droite (formulaire macOS en deux colonnes). |
| Gênant | Le jargon arrive avant le besoin : « rtsp:// », « mosaïque », « flux principal », « Identifiant ». « Adresse pour la mosaïque » ne dit pas ce qu'est la mosaïque, ni que c'est le flux basse définition. | 08 | Libellés de `form_ui`. | « Adresse vidéo » et « Adresse vidéo légère (pour la grille de caméras, facultatif) » ; « Nom d'utilisateur ». |
| Gênant | Le texte d'aide des comportements par mode est un paragraphe de 2 lignes à lire avant de choisir : « Éteinte : ni direct… Diffusion : … Surveillance : comme Diffusion, et… ». | 08b | Note sous la grille des modes. | Libellés explicites dans les menus : « Éteinte », « Visible », « Visible + détection ». |
| Gênant | L'aide Aqara G100 est en bas du formulaire, alors qu'elle sert à remplir les champs du haut. Et elle ne concerne qu'une marque. | 08b | `CollapsingHeader(AQARA_TITLE)` après la détection. | Lien « Où trouver l'adresse de ma caméra ? » juste sous le champ adresse, qui ouvre une aide par marque. |
| Mineur | Le libellé de champ « Mot de passe » a pour texte indicatif « facultatif », mais « Identifiant », pourtant facultatif aussi, n'a rien. | 08 | `password_hint` seul. | Mention « (facultatif) » dans le libellé pour les deux, ou pour aucun. |
| Mineur | Le titre « Ajouter une caméra », en 15 px, est à peine plus grand que les libellés. Sans carte ni bouton retour, on ne voit pas qu'on est dans une sous-page. | 08 | `font.size.title`. | Résolu par la feuille (son titre dans la barre de la feuille). |
| — À garder | Un mot de passe collé dans l'URL passe tout seul dans son champ (`absorb_credentials`). La raison d'un bouton grisé est écrite (« Donnez un nom et l'adresse du flux principal pour continuer. »). | 08b | — | Garder les deux. |

## 6. Caméras : modifier (09, 09b) et états du formulaire

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | L'état « Injoignable : la caméra ne répond pas… » est écrit en **gris** dans le formulaire (avec un petit point orange), alors qu'il est **orange** dans la liste. Le même état n'a pas le même poids d'un écran à l'autre. | 09 vs 07 | `form_ui` : `RichText(text).color(p.text_secondary)`. | Même style partout : bandeau d'alerte orange en tête de la feuille, avec « Tester » à côté. |
| Gênant | La ligne du mot de passe change de forme selon trois états : « enregistré [Changer] [Effacer] », « sera effacé à l'enregistrement [Annuler] » (code, non capturé), puis un champ avec « Garder l'ancien » (code, non capturé). Le second bouton « Annuler » se confond avec le « Annuler » du formulaire. | 09 | Trois branches dans `form_ui`. | Un seul champ, « •••••••• » en texte indicatif (laissé vide = inchangé), et une case « Pas de mot de passe ». |
| Gênant | « Supprimer cette caméra… » est isolé tout en bas, après un séparateur. C'est correct, mais on n'y accède qu'après deux écrans de défilement : pour supprimer, il faut ouvrir, défiler, cliquer, confirmer. | 09b | Pied du formulaire. | Aussi dans un menu contextuel sur la ligne de la liste (clic droit › Supprimer…), comme dans le Finder. |
| Gênant **(code, non capturé)** | Section « Détection » : une grille de 3 colonnes (case, « certitude minimale », curseur) × 4 classes. Avec la largeur d'un curseur egui, elle **risque fort de dépasser 640 px** (à vérifier). « Certitude minimale », répété 4 fois, est du jargon de modèle. | — | `detection_ui`, `Grid` à 3 colonnes. | Un seul réglage « Sensibilité : Basse / Normale / Haute » par caméra ; les seuils par classe dans « Avancé ». |
| **Bloquant (code, non capturé)** | Les zones et masques se saisissent en **coordonnées de polygones** tapées à la main (« 0,0.5 1,0.5 1,1 0,1 »). C'est inutilisable sans formation technique, et rien ne montre l'image de la caméra. Une ligne mal écrite donne un polygone vide refusé à l'enregistrement. | — | `TextEdit::multiline(zones)` + `ZONES_HINT`. | Éditeur visuel sur une capture de la caméra (cliquer pour poser les points) ; à défaut, des zones prédéfinies (moitié haute, basse, gauche, droite). |
| Gênant **(code, non capturé)** | Pendant le test (jusqu'à 8 s par flux), Enregistrer et Tester sont grisés ; seul un « Connexion à la caméra… » à côté des boutons, en bas, dit ce qui se passe. Si l'utilisateur est remonté, il ne le voit pas. | — | `busy` dans `form_ui`. | Résultat du test placé en tête de la feuille, sous le nom. |
| Mineur | « Emplacement : Extérieure » : l'adjectif s'accorde avec « caméra », alors que le libellé est « Emplacement ». | 09 | `CameraPlacement::label`. | « Dehors » / « Dedans ». |
| — À garder | Le résultat du test est placé sous l'adresse du flux concerné (`test_result`). Le mot de passe enregistré n'est jamais réaffiché. L'emplacement pré-remplit les modes. | 09 | — | Garder. |

## 7. Caméras : confirmation de suppression (10)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | Alerte modale de l'application avec un triangle jaune générique, et non une feuille attachée à la fenêtre. Le HIG réserve l'icône d'avertissement aux cas exceptionnels et préfère l'icône de l'app ; dans une fenêtre, la confirmation se fait par une feuille. | 10 | `rfd::MessageDialog`, `MessageLevel::Warning`. | Feuille attachée à la fenêtre, avec l'icône Ostal. |
| Gênant | Le bouton « Supprimer » est gris neutre, et non marqué destructif (rouge, `hasDestructiveAction`). | 10 | `OkCancelCustom` ne permet pas le style destructif. | Style destructif sur « Supprimer » ; garder « Annuler » par défaut. |
| Mineur | Le texte ne dit pas ce que deviennent les événements, captures et clips de la caméra (gardés ? effacés ?), ni que l'action est définitive. | 10 | `Confirmation::DeleteCamera`. | « Ses événements et clips passés restent dans l'historique. Cette action est définitive. » (à ajuster au comportement réel). |
| — À garder | « Annuler » est le bouton par défaut ; le titre nomme la caméra. | 10 | — | Garder. |

---

## 8. Décrire les événements par IA (11, 11a, 11b)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| **Bloquant** | « ‹ Retour aux caméras » **jette sans prévenir** tout ce qui a été réglé à l'étape 2 et pas encore enregistré (modèle, caméras, classes, plafond). Cela viole le principe 8 (« le menu ne jette jamais une saisie ») : c'est une perte de saisie silencieuse. | 11 | `cameras_page` : `self.descriptions.reset()` au retour. | Enregistrement immédiat de chaque réglage (comme les Réglages Système), ou alerte « Enregistrer les modifications ? ». |
| Gênant | Le modèle choisi par défaut est **Opus**, le plus cher : environ 0,9 centime par événement, 45 fois Haiku, pour une fonction présentée comme « payante à l'usage ». Avec le plafond par défaut de 200 par jour, cela fait jusqu'à environ 1,80 par jour, soit 54 par mois. L'unité « centime » ne dit pas la monnaie, et le plafond est exprimé en nombre de descriptions, jamais en argent. | 11a | `#[default] Opus` dans `settings.rs`. | Haiku par défaut, coût affiché en dollars, et « Environ 1,80 $ par jour au maximum » calculé sous le plafond. |
| Gênant | Le retour d'action est loin de l'action : « Clé enregistrée. » (et toute erreur sur la clé) s'affiche **tout en bas de la page**, après l'étape 2, hors de l'écran quand on vient de cliquer dans l'étape 1. | 11 (code) | Un seul `notice`, dessiné en fin de `show()`. | Message sous le champ de la clé pour la clé, sous le bouton pour les réglages. |
| Gênant | L'étape 2 est entièrement modifiable alors qu'il n'y a pas de clé : on peut tout régler et enregistrer « activé » sans clé. Le cercle d'étape vide (« à faire ») est le seul signe que ce n'est pas encore le moment. | 11a | `widgets::step(2, Todo, …)` ne désactive rien. | Étape 2 grisée tant que la clé manque, avec « Enregistrez d'abord une clé ». |
| Gênant | La page est un mur de texte. On lit 4 paragraphes avant le premier contrôle : intro, état, confidentialité (4 lignes), consigne de l'étape 1. Puis 3 notes en bas, dont `RULES_NOTE` : « Une règle dont le texte contient {description} ou {niveau}… ». Ce jargon de gabarit renvoie à une fonction (les règles) d'un autre écran, d'une autre application. | 11, 11a, 11b | `PRIVACY_NOTE`, `ON_OPEN_NOTE`, `SPEND_NOTE`, `RULES_NOTE`. | Intro en une phrase, confidentialité en popover « Ce qui est envoyé », supprimer `RULES_NOTE` d'ici (la mettre dans l'éditeur de règles du client). |
| Gênant | « Le plafond quotidien ci-dessous » : le plafond est en réalité **au-dessus** de la phrase. | 11b | `SPEND_NOTE` placé après le champ. | « Le plafond ci-dessus ». |
| Gênant | « Activez, choisissez, puis enregistrez » : trois verbes, et la case « Décrire les événements de détection » est perdue parmi les réglages. L'interrupteur principal de la fonction a le même poids qu'une option. | 11a | Deux `checkbox` de même style. | Interrupteur (switch) en tête de page, à côté du titre ; les options en dessous, grisées quand il est coupé. |
| Gênant | Consigne de la console Anthropic en anglais (« API keys » → « Create key »), sur une ligne qui se coupe au milieu du chevron « → « », avec le bouton « Ouvrir la console Anthropic » glissé en milieu de phrase. | 11 | `horizontal_wrapped`. | Le bouton seul sur sa ligne, et la consigne en liste à puces (1. Créer un compte… 2. API keys › Create key). |
| Mineur | La case « Décrire dès l'ouverture du passage » emploie un vocabulaire interne (« ouverture du passage »), expliqué dans une note de 2 lignes. | 11a | `ON_OPEN_NOTE`. | Choix entre deux boutons radio : « Une description à la fin (moins cher) » / « Une tout de suite + une à la fin (2× le prix) ». |
| Mineur | « Ces caméras seulement » ne déplie la liste des caméras qu'une fois choisi (code) ; sur la capture, on ne voit pas qu'un choix suivra. | 11a | `CameraFilter::List`. | « Certaines caméras… » avec les cases visibles et grisées. |
| Mineur | « Enregistrer les réglages » n'est pas un bouton primaire et n'est pas collé en bas : il faut défiler pour le trouver. | 11b | `egui::Button` simple. | Bouton primaire, ou enregistrement immédiat (voir le point bloquant). |
| Mineur | Le titre de la carte (« … (facultatif) », 07b) et celui de la page (sans « facultatif ») diffèrent, et « Configurer… » ne dit pas ce qu'il ouvre. | 07b, 11 | — | Même libellé partout ; bouton « Régler les descriptions… ». |
| Mineur **(code, non capturé)** | « Retirer la clé… » apparaît dans la même rangée que « Enregistrer la clé » : destructif et constructif collés. | — | `descriptions_ui`. | « Retirer la clé… » sur sa propre ligne, sous l'état « Une clé est enregistrée ». |
| — À garder | La clé n'est jamais réaffichée ; la confirmation du retrait est native ; le coût est affiché par modèle ; le plafond par jour existe, avec le conseil de limite côté Anthropic. | 11, 11a | — | Garder. |

---

## Les 5 problèmes les plus graves de la zone

1. **Sous-pages qui remplacent la page, et perte de saisie.** Le formulaire de caméra et la page IA prennent la place de l'onglet (régression par rapport à ux-serveur.md). « ‹ Retour aux caméras » jette sans prévenir les réglages IA non enregistrés (principe 8 violé). → Feuilles macOS, enregistrement immédiat ou demande de confirmation. (08, 09, 11)
2. **L'état affiché ment ou se contredit.** Sur 05-bas, le titre dit « 7 sur 8 » alors que les 8 lignes sont vertes. « Détection absente en démo » est en rouge comme une panne (07). L'état « Injoignable » est orange dans la liste et gris dans le formulaire (07 vs 09). → Une seule source d'état, un seul style par état, et le neutre pour ce qui n'est pas configuré.
3. **Le formulaire de caméra est inutilisable sans connaissances techniques.** Des exemples pris pour des valeurs (08), RTSP, « mosaïque » et « flux » dès l'entrée, un formulaire d'environ 1 000 px avec les boutons en bas dans l'ordre inverse du HIG, et des zones de détection saisies en coordonnées de polygones (code). → Feuille courte avec test automatique, aide par marque près du champ, éditeur de zones visuel.
4. **Régler ce que font les caméras selon le mode coûte une dizaine de clics par caméra.** Il faut ouvrir chaque formulaire et descendre jusqu'aux menus. La carte Détection renvoie vers « Modifier… » au lieu d'agir. → Tableau caméras × modes directement sur la page Caméras.
5. **Coût de l'IA mal cadré, et page IA en mur de texte.** Opus (le plus cher) par défaut, plafond en nombre et pas en argent, monnaie non dite. Quatre paragraphes avant le premier contrôle, `{description}`/`{niveau}` hors contexte. L'étape 2 est modifiable sans clé, et le retour « Clé enregistrée » s'affiche hors de l'écran. → Haiku par défaut, coût maximal en argent, interrupteur en tête, aide en popover.

Juste en dessous de ce classement : la liste des appareils est en lecture seule, avec des noms tronqués à 168 px dans une colonne de 280. L'alerte de suppression n'est ni une feuille, ni marquée destructive. Les cases à cocher sont invisibles sur fond sombre (1,1:1).

## Ce qui marche et doit être gardé

- **Seul un problème s'écrit** dans la liste des caméras (07) : le bon principe, à étendre à la liste des appareils, qui répète « joignable » 8 fois.
- **Carte « Injoignables en ce moment »** en tête de l'onglet Appareils, avec heure, conseil et « Réessayer » (06c) : le bon motif d'exception, à reprendre pour les caméras.
- **La raison d'un bouton grisé est écrite** sous les boutons (« Donnez un nom et l'adresse du flux principal… », « Collez une clé pour pouvoir l'enregistrer »).
- **`absorb_credentials`** : un mot de passe collé dans l'URL RTSP passe tout seul dans son champ et disparaît de l'adresse.
- **Secrets jamais réaffichés** : « Mot de passe : enregistré [Changer] [Effacer] », clé Anthropic masquée et non sauvegardée.
- **Résultat du test sous le flux concerné**, et test lancé dans un fil à part (la fenêtre ne se fige pas).
- **L'emplacement pré-remplit les modes**, et chaque mode reste modifiable.
- **« Annuler » par défaut** dans les confirmations, titre qui nomme l'objet (« Supprimer la caméra Garage ? »).
- **Coût affiché par modèle** et **plafond quotidien** pour les descriptions, avec le renvoi vers la limite de dépense chez Anthropic.
- **« Ajouter un appareil » en 3 étapes courtes** qui disent où aller (app Maison › Réglages › mode jumelage) : à garder, en levant l'ambiguïté « Dans Ostal ».
- **Vocabulaire du quotidien** déjà largement adopté (« joignable », « Surveillance », « Diffusion », « Entrée / Garage / Jardin »), et contrastes de texte corrects (`text_secondary` à 7:1 sur `surface`).
