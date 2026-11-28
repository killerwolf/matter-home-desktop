# Audit UX : onglets Connexion et Activité (Ostal Server, beta.4)

Zone auditée : onglet **Connexion** (4 plis : ordinateur, iPhone hors maison, notifications, changer de mode) et onglet **Activité**.
Sources : captures 12, 12b, 12c, 13, 13b, 14, 15, 16 (mode démo, fenêtre de 640×700 pt) ; code `crates/server-app/src/ui/pages.rs` (`connect_page`, `desktop_steps`, `remote_steps`, `push_section`, `shortcuts_steps`, `copy_field`), `ui.rs` (`open_tab`, `open_from_menu`, `hide_window`), `tailscale.rs` (`WebAccess`), `journal_ui.rs`, `journal.rs` ; `docs/ux-serveur.md` (8 principes).
Grilles appliquées : heuristiques de Nielsen (H1 à H10), HIG macOS, hiérarchie et densité, mise en page à 640 pt, cohérence des composants, rédaction, accessibilité, nombre de clics.

Mention « *code* » : état non capturé, déduit du code (fonction citée).
Gravité : **B** = bloquant (la tâche échoue ou induit en erreur), **G** = gênant (la tâche aboutit, avec effort ou doute), **m** = mineur.

Note sur les contrastes : `text_secondary` (#9aacb5) sur `surface` (#12202a) donne 7,06:1, sur `surface_alt` 6,28:1. Le niveau AA est donc respecté. Le défaut des « gris » ne tient pas au contraste. Il tient à la **taille** (aides en `caption` de 11 pt, sur plusieurs lignes) et à la **hiérarchie** : de l'information indispensable est rangée dans ces aides.

---

## 0. Transversal à la zone

| Grav. | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| **B** | Les entrées « Connecter un Mac ou un iPhone… » (menu), « Utiliser l'iPhone même hors de la maison », « Terminer l'accès à distance… » et le bouton « Configurer » (vue d'ensemble) mènent toutes à l'onglet Connexion **avec le pli « ordinateur » ouvert**, ou avec le dernier pli ouvert, jamais avec le pli iPhone. | 12 (état d'arrivée) ; *code* | `connect_open` vaut 0 à l'init (`ui.rs:552`). Ni `open_tab`, ni `open_from_menu`, ni les liens de `overview_page` (l. 924-925, 869) ne passent de sous-cible. Seul `Tab::Connect` est transmis. | Faire de chaque sujet une destination (`Tab::Connect(Section)`, ou une page à part) et ouvrir directement la bonne section. |
| **B** | Accordéon exclusif (une seule carte ouverte) alors que les cartes dépendent les unes des autres. « Changer de mode » renvoie à « l'accès à distance, juste au-dessus » et à « l'étape 4 ci-dessus ». « Notifications » renvoie à « étape 4 ci-dessus ». Or ces contenus sont **fermés de force** à l'ouverture de la carte courante. | 14, 15 | `connect_page` : `connect_open` est unique (l. 1200-1230). Les textes supposent une page continue. | Supprimer l'accordéon : une page par sujet, ou des cartes indépendantes. Remplacer « ci-dessus » par un lien ou un bouton qui ouvre la cible. |
| G | L'onglet « Connexion » rassemble quatre sujets sans lien de nature : connecter un client, accès distant, push, automatisation du mode. Son nom se lit « se connecter ». | 12c | Regroupement fait par la refonte n° 21. | Barre latérale de réglages (HIG) : « Ordinateurs », « iPhone et accès à distance », « Notifications », « Raccourcis ». Ou deux onglets : « Accès » et « Automatisations ». |
| G | Le réglage de l'accès distant est éclaté. « Adresse publique » et « Relais de confiance » sont dans **Réglages** alors qu'ils changent l'étape 4 (adresse à ouvrir) et l'URL des Raccourcis. Depuis Connexion, on ne peut que lire « Elle se change dans Réglages », sans lien. | *code* (`remote_steps` l. 1240, `public_section`, `relays_section`) | Ajouts postérieurs aux captures, rangés dans Réglages. | Les ranger dans la section « Accès à distance », sous « Avancé : relais et adresse publique », repliée. |
| G | La fenêtre de 640 pt est une fenêtre d'app à onglets en haut, et non une fenêtre de réglages macOS (barre d'outils à icônes, ou barre latérale). Six onglets textuels dans une barre fixe, sans icône. | 12 à 16 | Choix egui (`theme::tab`). | Voir la section 3 : barre latérale à gauche (180 pt) et contenu à droite. Ou barre d'outils de préférences à icônes. |
| m | Bandeau de démonstration : il occupe ~35 % de la hauteur visible **sur chaque onglet** et affiche le mot de passe de démo en clair, dans une phrase. Propre au mode démo, compté une seule fois ici. | 12, 12c, 13, 14, 16 | `demo_banner` dans `content()` pour tous les onglets. | Bandeau d'une ligne (« Démonstration · Quitter »), et accès « ouvrir dans le navigateur » via un bouton plutôt qu'un mot de passe dans le texte. |

---

## 1. Connexion › Pli « Depuis un ordinateur de la maison »

Captures 12, 12b. Fonction `desktop_steps` (partagée avec l'écran de fin de première installation).

| Grav. | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| G | Aucune boucle de retour : les 4 étapes restent toujours « à faire » (cercles vides). Rien ne dit qu'un ordinateur s'est déjà connecté, ni lequel (H1, état du système). | 12 | `StepState::Todo` codé en dur pour les 4 étapes. | Afficher en tête « Ordinateurs connectés : MacBook de Hamdi, il y a 5 min » (à partir des sessions), et réduire les étapes à une aide repliée quand au moins un client existe. |
| G | La comparaison de l'empreinte (32 octets, 95 caractères sur 2 lignes) est une tâche irréaliste pour un humain. C'est pourtant le seul garde-fou de sécurité de l'étape. | 12, 12b | Empreinte SHA-256 affichée en entier. | Comparer un code court : 4 groupes de 4 caractères, mis en avant, avec l'empreinte complète en « Détails ». À terme, appairage par code QR ou code à 6 chiffres. |
| G | Étape 1 sans lien de téléchargement : « Installez et ouvrez l'application Ostal sur votre Mac ». Où la trouver ? | 12 | Pas de `HelpPage` pour le client. | Bouton « Télécharger Ostal » qui ouvre une `HelpPage` fixe. |
| G | Les mots « ordinateur » (titre), « votre Mac » et « ce Mac » se mélangent dans la même phrase de l'étape 1. Le serveur est lui-même un Mac, d'où l'ambiguïté. | 12 | Rédaction. | Dire « ce Mac (le serveur) » une fois, puis « l'autre Mac », ou nommer le serveur par son nom d'hôte. |
| G | Mot de passe oublié : le texte renvoie à « l'onglet Réglages » sans lien. L'information est en gris 11 pt, en pied de carte. | 12 | `widgets::hint`. | Lien « Changer le mot de passe… » qui ouvre la fiche du compte. |
| m | Boutons « Copier » mal alignés : collés au bord droit, loin du champ d'URL court (loi de proximité). Le champ d'URL et celui de l'empreinte n'ont pas la même largeur. | 12 | `copy_field` : `right_to_left`, puis `value_box` de largeur libre. | Mettre le bouton « Copier » juste après le champ, ou utiliser un champ pleine largeur avec une icône de copie intégrée. |
| m | Le résumé à droite du titre (« Adresse et code de vérification ») décrit le contenu, alors que les trois autres résumés donnent un état. Incohérence (H4). | 12c | `summaries[0]` en dur. | Afficher un état : « 2 ordinateurs connectés » ou « aucun ordinateur connecté ». |
| m | Le jargon « empreinte du certificat » est maintenu entre parenthèses et guillemets dans une phrase de deux lignes. | 12 | Principe 5 appliqué au maximum. | « Code de vérification », avec le terme technique dans « Détails ». |

---

## 2. Connexion › Pli « Depuis l'iPhone, même hors de la maison »

Captures 13, 13b (état `NotInstalled`). États non capturés, d'après `remote_steps` et `WebAccess` : `Checking`, `Disconnected`, `Unavailable`, `Off`, `NeedsAuth`, `On`, `PortBusy`, `Funnel`, adresse publique réglée.

| Grav. | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| G | Le passage de l'adresse vers l'iPhone repose sur l'utilisateur : copier, puis compter sur le presse-papiers universel ou « envoyez-la-vous par message ». C'est la seule étape côté iPhone, et elle n'est pas assistée. | *code* (état `On`, étape 4) | Pas de code QR (aucune crate de QR ; une nouvelle crate demande l'accord d'Hamdi). | Code QR de l'adresse `/app/` affiché à l'étape 4 : un scan avec l'appareil photo, et c'est ouvert. |
| G | Vérification manuelle : « C'est fait, vérifier ». Après l'installation de Tailscale ou l'autorisation HTTPS, l'écran ne bouge pas tout seul (H1). | 13 ; *code* (`NeedsAuth`, `Disconnected`) | `web_stale` n'est remis qu'au clic ou à l'ouverture de l'onglet. | Relire l'état de Tailscale (lecture seule) toutes les 5 s tant que le pli est ouvert et l'étape non faite. Garder le bouton en secours. |
| G | Les étapes 3 et 4 s'affichent en texte normal (blanc) alors qu'elles sont « plus tard ». L'étape 2, elle, est grise. La hiérarchie de l'état futur n'est pas cohérente. | 13 | Étape 3 : `ui.label` sans `text_secondary`. | Toutes les étapes futures en `text_secondary`, avec le même gabarit (titre et une ligne). |
| G | `NeedsAuth` : la consigne comporte un mot anglais (« Enable HTTPS ») et deux boutons, « Ouvrir la page d'autorisation » et « C'est fait, activer ». L'ordre impose un aller-retour vers le navigateur sans confirmation automatique. | *code* | — | Après le clic sur « Ouvrir… », surveiller l'état et activer tout seul dès qu'il est autorisé. |
| G | Ordre de lecture : le paragraphe d'introduction (2 lignes) répète le titre. La promesse de sécurité (« rien n'est ouvert sur Internet ») est noyée dans la phrase. | 13 | Rédaction. | Une ligne : « Ouvrez Ostal dans Safari, même hors de la maison. Rien n'est ouvert sur Internet. » Le reste va dans une aide. |
| m | `Funnel` : un danger réel (le Mac est exposé à Internet) n'est signalé qu'à l'intérieur de l'étape 2, en texte coloré dans un pli qu'il faut ouvrir. Le résumé du pli affiche « pas activé ». | *code* (`summaries[1]` ne connaît pas `Funnel`) | Le résumé ne lit que `On`, `Checking` et l'adresse publique. | Résumé « Danger : exposé à Internet » en couleur `error`, et ligne dans la vue d'ensemble. |
| m | « Essayer sur ce Mac » ouvre l'app web dans le navigateur du Mac : c'est utile, mais le libellé ne dit pas qu'il s'agit du navigateur. | *code* | — | « Ouvrir dans le navigateur de ce Mac ». |
| m | Le résumé « Activé » prend une majuscule, alors que « pas activé » et « vérification… » sont en minuscules. | 12c ; *code* | Chaînes écrites à la main. | Une seule casse, et une pastille d'état (point coloré et mot) comme ailleurs. |

---

## 3. Connexion › Pli « Notifications sur l'iPhone et l'iPad »

Capture 14. Fonction `push_section`.

| Grav. | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| G | La marche à suivre pour abonner un appareil est la vraie tâche de ce pli. Elle est rangée dans l'aide grise de 11 pt en bas (« ouvrez Ostal sur l'iPhone depuis son icône… iOS 16.4… Appareils › Notifications »). Elle renvoie en plus à « étape 4 ci-dessus », qui est fermée. | 14 | `widgets::hint`, accordéon. | Liste numérotée (1. Accès à distance activé ✓, 2. Ajouter Ostal à l'écran d'accueil, 3. Activer dans Appareils › Notifications), avec l'état de chaque étape, comme dans les autres plis. |
| G | La case « Envoyer les notifications aux appareils abonnés » est cochée alors qu'il n'y a aucun abonné. Un réglage général présenté en case à cocher n'est pas un interrupteur macOS (HIG : un réglage on/off se présente en interrupteur). | 14 | `ui.checkbox`, alors que `switch_w` et `switch_h` existent dans les tokens. | Interrupteur aligné à droite du titre de la section, et désactivé avec une explication tant qu'aucun appareil n'est abonné. |
| G | Aucun moyen de tester : pas de bouton « Envoyer une notification d'essai ». En cas d'échec, la ligne affiche `dernier envoi : {error}` brut, en rouge, à côté de « Révoquer… ». | *code* | — | Bouton « Envoyer un essai » par appareil. Erreur traduite (« L'iPhone ne répond plus : réabonnez-le »). |
| m | « Révoquer… » ici, mais « Supprimer le code… » pour le jeton. Le même geste porte deux verbes. | 14 ; *code* | Rédaction. | « Retirer cet appareil… » pour l'abonnement, et un seul verbe par type d'objet. |
| m | L'aide parle du chiffrement par Apple dans la même phrase que le mode d'emploi. | 14 | Une phrase pour deux sujets. | Séparer les deux, ou mettre le chiffrement dans « En savoir plus ». |

---

## 4. Connexion › Pli « Changer de mode automatiquement »

Capture 15 (accès distant non activé, pas de code). États non capturés, d'après `shortcuts_steps` : code affiché une seule fois, code existant (« Créer un nouveau code… », « Supprimer le code… »), confirmation de renouvellement en ligne, jeton de lecture actif.

| Grav. | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| **B** | Hiérarchie inversée. Le chemin recommandé (« Plus simple : app web › Widgets et raccourcis › Installer mes raccourcis ») tient en **2 lignes grises de 11 pt**. Le corps de la carte est le chemin expert : PUT, `Authorization = Bearer…`, « Corps (JSON) », `mode = absent (ou present, nuit, vacances)`. Cela contredit le principe 5 (« les mots de l'utilisateur »). | 15 | `widgets::hint` pour le chemin simple, `Grid` de détails pour le chemin manuel. | Mettre le chemin simple en premier, avec un bouton (ou un code QR) « Installer les raccourcis sur l'iPhone ». Le chemin manuel va dans « Automatisation manuelle (avancé) », repliée. |
| **B** | Étape 1 trompeuse : son titre est « Accès à distance activé » alors que l'accès n'est **pas** activé. La pastille bleue de l'étape « en cours » renforce le contresens (déjà repéré). | 15 | Chaîne littérale `"Accès à distance activé"`, quel que soit l'état de `remote`. | Titre d'action « Activer l'accès à distance », avec un bouton « Activer… » qui mène à la section concernée. Le libellé « Activé ✓ » ne s'affiche qu'une fois l'étape faite. |
| **B** | Le code secret, montré une seule fois, s'efface sans avertir dès qu'on ouvre un autre pli ou qu'on cache la fenêtre (H5, prévention des erreurs). Pour l'utilisateur, il faut alors le recréer, ce qui casse les automatisations existantes. | *code* (`connect_page` l. 1223, `hide_window`) | Choix de sécurité sans garde-fou. | Afficher le code dans une **feuille** (sheet) modale « Copiez ce code » avec « Copier » et « J'ai copié le code », et confirmer la fermeture si le code n'a pas été copié. |
| G | Une ligne hors sujet et jargonneuse : « Widget de l'iPhone : aucun jeton de lecture » (avec « Révoquer… » quand il est actif). Elle n'a rien à voir avec le changement de mode. | 15 | Rangée là, faute de mieux. | La déplacer dans une section « Widgets et raccourcis » qui liste chaque jeton (mode, lecture) et son appareil. |
| G | « Le code secret d'ici est celui du premier compte » : la règle des comptes multiples est obscure, et rien ne dit quel compte. | 15 | Rédaction. | « Ce code agit au nom de « Hamdi » », et un code par compte, à terme. |
| G | L'étape 3 reste toujours « à faire », même quand tout est prêt. L'URL contient « (l'adresse de l'étape 4 ci-dessus) », qui renvoie à un autre pli fermé. Le bouton « Créer le code secret » est désactivé, avec sa raison répétée deux fois (étape 1 et à côté du bouton). | 15 | `StepState::Todo` codé en dur, texte de repli de l'URL, aide redondante. | N'afficher l'étape 3 qu'une fois l'étape 2 faite (divulgation progressive), et l'URL réelle avec un bouton « Copier ». |
| m | Le renouvellement du code se confirme en ligne, dans le texte, avec « Oui, créer un nouveau code » et « Annuler ». La suppression, elle, passe par une alerte système (`confirm::ask`). Deux modèles pour le même niveau de risque. | *code* | — | Alerte macOS dans les deux cas, avec le bouton destructif nommé (« Remplacer le code »). |
| m | « Ouvrir le guide illustré » ouvre le navigateur, sans que le libellé le dise. | 15 | — | « Guide illustré (navigateur) », avec une icône de lien externe. |

---

## 5. Activité

Capture 16 (journal vide). États non capturés, d'après `journal_ui.rs` et `journal.rs` : liste remplie par jour, source « Agents d'IA », plafond de 500 lignes, filtres sur une personne.

| Grav. | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| **B** | Débordement horizontal : la liste « Toutes les sources » est coupée au bord droit, et la carte du tableau dépasse la fenêtre (bordure droite absente). | 16 | Cause probable : la rangée de trois filtres est un `ui.horizontal` qui ne passe pas à la ligne (libellés, trois `ComboBox` et espacements dépassent 600 pt). Elle élargit la zone de contenu, et la carte suit. | Filtres en `horizontal_wrapped`, ou en barre compacte : un menu local « Filtrer ▾ » plus des jetons de filtres actifs. |
| G | Les données sont gardées 6 mois, mais l'interface ne remonte qu'à **7 jours** (« Aujourd'hui et hier », « Aujourd'hui », « 7 derniers jours »), avec un plafond silencieux de 500 lignes. Une partie de l'historique annoncé est inaccessible (H7). | 16 (pied « Gardé 6 mois ») ; *code* (`Period::ALL`, `MAX_ROWS`) | Périodes fixes. | Ajouter « 30 derniers jours » et « Tout », ou un sélecteur de date. « Afficher plus » quand les 500 lignes sont atteintes. |
| G | Colonnes de largeur fixe : « Qui » fait 84 pt, « Depuis » 120 pt. L'exemple même de la doc, « Agent d'IA · Claude Code », sera tronqué, comme un prénom long. Seule la colonne « Quoi » a une infobulle au survol. | *code* (`WHO_W`, `FROM_W`, `line()`) | Largeurs en dur. | Mise en page en deux lignes par entrée : « Quoi » en gras, puis « 14:02 · Hamdi · iPhone » en secondaire. Cela tient à 640 pt sans tronquer. |
| G | La couleur de la pastille (info, appareil, alerte) est le seul porteur de sens, sans légende ni icône (accessibilité : l'information ne doit pas reposer sur la couleur seule). | *code* (`line()`, `Tone`) | `widgets::dot`. | Icône par type (appareil, compte, agent, alerte), ou un mot (« Alerte »), en plus de la couleur. |
| G | Les filtres sont remis à zéro dès qu'on change d'onglet. On perd « Hamdi · 7 jours » pour un aller-retour vers Appareils. | *code* (`open_tab` → `journal.reset()`) | Règle « page propre » appliquée aussi à de simples filtres. | Conserver les filtres pendant la session : ce ne sont pas des saisies. |
| G | « Source » ne propose que deux valeurs, présentées dans une liste déroulante. Elle se combine mal avec « Personne », et l'état vide « Aucun agent d'IA de cette personne n'a rien fait » est maladroit (double négation). | 16 ; *code* (`Source::ALL`, `empty_text`) | — | Contrôle segmenté « Tout · Agents d'IA ». « Aucune action d'agent d'IA » pour l'état vide. |
| m | Aucune recherche (par appareil, par mot), aucun export ni copie d'une ligne. | 16 | — | Champ de recherche dans la barre de filtres ; clic droit › « Copier la ligne ». |
| m | Les étiquettes des filtres sont en gras 11 pt, à côté de listes en 13 pt : on dirait du bruit. L'en-tête du tableau vide (Heure, Qui, Depuis, Quoi) est affiché même sans données. | 16 | `.strong().small()`. | Supprimer les étiquettes (le contenu de la liste suffit) et masquer l'en-tête quand c'est vide. Ajouter une illustration ou une phrase d'état vide plus utile (« Les actions faites depuis l'app, le client ou un agent apparaîtront ici »). |
| m | « Activité » (cet onglet) et « Journal (technique) » (Réglages › Dépannage) se confondent. Le pied dit « ne se lit que dans Ostal Server », alors que la doc mentionne aussi `ostal-server audit`. | 16 ; `docs/ux-serveur.md` | Rédaction. | « Historique des actions » pour l'un, « Journal technique » pour l'autre, et un pied exact. |
| m | Rechargement toutes les 2 s sans repère : une nouvelle ligne apparaît sans signal, et la position de défilement peut sauter. | *code* (`RELOAD_EVERY`) | — | Insérer en haut sans bouger la position, avec un « 1 nouvelle action » cliquable si l'utilisateur a défilé. |

---

## 6. Nombre de clics pour les tâches clés

| Tâche | Chemin actuel | Clics | Remarque |
|---|---|---|---|
| Ouvrir Ostal sur l'iPhone hors de la maison, depuis le menu (Tailscale installé, HTTPS autorisé) | Icône → « Connecter un Mac ou un iPhone… » → (le pli « ordinateur » est ouvert) clic sur le pli iPhone → « Activer l'accès à distance » → « Copier » → passer sur l'iPhone, coller dans Safari | 5 clics sur le Mac, plus une saisie sur l'iPhone | Un repli forcé inutile. Avec un code QR et l'arrivée directe sur la bonne section : 3 clics, puis un scan. |
| Même tâche avec `NeedsAuth` | … → « Ouvrir la page d'autorisation » → navigateur, accepter → revenir → « C'est fait, activer » → « Copier » | 8 et plus | Un retour manuel inutile si l'état est relu tout seul. |
| Automatiser le mode à la main (accès distant déjà actif) | Icône → « Connecter… » → clic sur le pli « Changer de mode » (le pli ouvert se ferme) → « Créer le code secret » → « Copier » → ne rien ouvrir d'autre (sinon le code disparaît) → saisir l'URL, la méthode PUT, l'en-tête et le JSON dans Raccourcis sur l'iPhone | 5 clics sur le Mac et ~15 saisies sur l'iPhone, avec un code de 30 et quelques caractères à transférer | Le chemin « Installer mes raccourcis » (app web) supprime tout cela, mais il est caché dans l'aide grise. |
| Voir ce qu'a fait un agent d'IA cette semaine | Onglet Activité → Source › Agents d'IA → Période › 7 derniers jours | 5 clics (deux listes déroulantes) | À refaire après chaque changement d'onglet. |

---

## 7. Les 5 problèmes les plus graves de la zone

1. **On n'arrive jamais au bon endroit.** Tous les accès à Connexion (menu, « Utiliser l'iPhone… », « Terminer l'accès à distance… », « Configurer ») ouvrent le pli « ordinateur » ou le dernier pli ouvert, jamais la section demandée (`connect_open` n'est jamais réglé par la navigation). La tâche clé (l'iPhone hors de la maison) commence par une impasse.
2. **Accordéon exclusif et renvois « ci-dessus ».** Les plis Notifications et Changer de mode dépendent de l'accès à distance et de son adresse, mais les renvois pointent vers des contenus fermés de force. Il faut faire des allers-retours entre les plis.
3. **« Changer de mode » à l'envers.** Le chemin simple (« Installer mes raccourcis ») est en aide grise, le chemin expert (PUT, Bearer, JSON) occupe le corps de la carte, et l'étape 1 « Accès à distance activé » affirme le contraire de la réalité.
4. **Le code secret se perd sans prévenir.** Ouvrir un autre pli ou cacher la fenêtre l'efface. Le recréer casse les automatisations existantes. Il manque une feuille modale « Copiez ce code ».
5. **Activité déborde et tronque.** Les filtres et le tableau sortent de la fenêtre de 640 pt, les colonnes fixes coupent « Agent d'IA · Claude Code », et l'historique de 6 mois n'est consultable que sur 7 jours.

## 8. Ce qui marche et doit être gardé

- **Les étapes numérotées avec leur état** (faite en vert avec coche, en cours en bleu plein, à venir en anneau), dans la carte iPhone. C'est le bon modèle. Il faut seulement l'appliquer partout de façon cohérente.
- **Le résumé d'état à droite de chaque section** (« pas activé », « aucun appareil abonné ») : on sait sans ouvrir. Il faut le garder et le normaliser (casse, pastille).
- **Les messages en clair pour les cas Tailscale difficiles** (`PortBusy`, `Funnel`, `NeedsAuth`) : « Tailscale expose ce Mac à tout Internet… Ostal ne l'active ni ne le coupe jamais ». C'est honnête et précis.
- **Le code secret montré une seule fois**, sa règle expliquée, et la confirmation avant de le remplacer.
- **« Copier » qui devient « Copié »** pendant 2 s, et **« Essayer sur ce Mac »**.
- **La promesse de sécurité** (« Rien n'est ouvert sur Internet ») et le refus d'activer Funnel.
- **Activité** : le regroupement par jour (« Aujourd'hui · samedi 22 novembre »), le modèle Heure / Qui / Depuis / Quoi, les états vides qui suivent le filtre, et la mise à jour automatique.
- Le vocabulaire déjà traduit par la refonte n° 21 (« code de vérification », « accès à distance », « code secret »). Il faut aller au bout de cette logique pour la carte Raccourcis.
