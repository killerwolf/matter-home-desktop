# Audit UX : Réglages et première installation (Ostal Server)

Zone : onglet Réglages (accueil, Comptes, Présence et box, Agents IA, Adresse publique, Relais de
confiance, Démarrage et veille, Sauvegarde, Dépannage) et première installation (3 étapes).
Sources : captures 17 à 27, 30 à 34c et 42 (beta.4, mode démo, fenêtre 640 × 700) ; code de
`crates/server-app/src` (`ui/pages.rs`, `accounts_ui.rs`, `presence_ui.rs`, `agents_ui.rs`,
`relays.rs`, `welcome.rs`, `startup.rs`, `confirm.rs`) ; `docs/ux-serveur.md` ; `design/tokens.json`.
Les états marqués *(non capturé, d'après le code)* ne figurent sur aucune capture. Aucune valeur
secrète (mot de passe, adresse, empreinte, chemin) n'est recopiée ici.

Gravité :
- **Bloquant** : la tâche échoue, ou l'interface pousse à une erreur irréversible ou de sécurité.
- **Gênant** : la tâche aboutit, mais au prix d'un effort, d'un doute ou d'un détour.
- **Mineur** : finition.

---

## 0. Constats transversaux (toute la zone)

| # | Gravité | Constat | Captures | Cause | Piste |
|---|---|---|---|---|---|
| T1 | **Bloquant** | **Les champs, les cases à cocher et les boutons secondaires sont presque invisibles.** Ils sont dessinés en `surface_alt` sur `surface`, soit un contraste de **1,12:1**, alors que la règle WCAG 1.4.11 en demande 3:1. Une case « Autoriser les agents IA » décochée ne se voit pas comme une case. Une fois cochée, le ✓ est fin et sans fond. Ce réglage touche pourtant à la sécurité : impossible de savoir d'un coup d'œil s'il est allumé. | 24, 24b, 26, 25b, 23b, 19, 32 | Le token `surface_alt` sert de fond aux contrôles, sans contour en `line` (1,45:1, lui aussi trop faible). | Contour 1 px d'au moins 3:1 sur les contrôles, et un vrai interrupteur (fond `accent` quand il est allumé) pour les réglages marche/arrêt. |
| T2 | Gênant | **Des murs de texte.** Chaque carte empile un titre, un paragraphe de 2 ou 3 lignes, puis une aide grise de 2 ou 3 lignes, avant le moindre contrôle. Agents IA : environ 14 lignes avant le premier interrupteur (24). Le gris secondaire est **lisible** (`text_secondary` à 7:1) : le problème est la taille réduite, la quantité de texte et l'absence de hiérarchie, pas le contraste. | 17, 17b, 24, 30, 34 | Le principe 4 (« expliquer dans la fenêtre ») est appliqué partout, y compris aux réglages courants. | Une phrase au plus par réglage ; le reste derrière un « En savoir plus » ou un bouton (?) qui ouvre une bulle d'aide. |
| T3 | Gênant | **Une fenêtre unique à onglets en haut, avec des sous-pages et un fil d'Ariane, au lieu d'une fenêtre de réglages macOS.** Réglages est le 6e onglet d'une fenêtre d'état. Ses sous-pages (Comptes, Présence, Agents IA) remplacent la page, avec un fil d'Ariane façon web (« ‹ Réglages › Comptes »). Les onglets du haut ne disent pas qu'on est dans une sous-page. | 18, 20, 23, 24 | La structure à 6 onglets de `docs/ux-serveur.md` est héritée d'une seule page. | Une barre latérale façon Réglages Système, une entrée par sujet. Le panneau de droite s'ouvre directement, sans page d'accueil intermédiaire. |
| T4 | Gênant | **Le bandeau Démonstration prend environ 25 % de la hauteur sur chaque page**, sous-pages comprises. Il affiche en clair le mot de passe de démonstration et l'adresse locale. Le formulaire « Ajouter un compte » est alors coupé (19) et ses boutons poussés hors de la vue. *Ne concerne que le mode démo.* | 17, 18, 19, 20, 23, 24, 30-34 | Le bandeau est rendu en tête de `content()`, sans condition de page. | Une barre fine sur une ligne (« Démonstration · Quitter »), avec les identifiants dans un popover « Comment la voir… ». |
| T5 | Gênant | **Les formulaires ne suivent pas l'ordre des boutons macOS.** Le bouton principal est à gauche, « Annuler » à sa droite ou avant lui, l'ordre change d'un écran à l'autre, et le bouton principal grisé a l'air d'un bouton secondaire. | 19b, 21, 25b, 31, 33 | `ui.horizontal` dans l'ordre du code ; trois styles de bouton (`primary_button`, `secondary_button`, `ui.button`) employés au hasard. | Barre d'actions alignée à droite : [Annuler] [Action principale], la principale toujours `primary_button`, et la touche Entrée qui la déclenche. |
| T6 | Gênant | **Le message de validation s'affiche sous le dernier champ, quel que soit le champ en faute.** « Écrivez le prénom… » apparaît sous *Confirmez le mot de passe* (19b), et « Choisissez un mot de passe. » de même (21). | 19b, 21, 32 | `form.check()` rend une seule erreur, affichée après le dernier champ. | Une erreur par champ, sous ce champ, et seulement après qu'on a quitté le champ. |
| T7 | Mineur | **Le nom du sujet varie** : « Agents IA », « Agents d'IA » (filtre Activité), « agent d'IA » ; « Téléphones reliés » / « Téléphone relié » ; « Couper » / « Révoquer » / « Désactiver » / « Délier » pour des gestes voisins. | 24, 24b, 20, 23b | Textes écrits écran par écran. | Un lexique fixé dans `docs/ux-serveur.md` (§ Vocabulaire) et appliqué partout. |
| T8 | Mineur | Les titres de carte (« Comptes », « Présence »…) ont la même graisse que le corps du texte, juste un peu plus grands. Une carte ne se distingue d'une autre que par son cadre. | 17 | `widgets::section` | Titre en graisse moyenne et un niveau typographique clair (titre de page, titre de groupe, libellé). |

---

## 1. Réglages : page d'accueil (17, 17b, 17c ; 42 serveur arrêté)

Ordre actuel dans le code : Comptes, Présence, Agents IA, **Adresse publique**, **Relais de
confiance**, Démarrage et veille, Sauvegarde, Dépannage. Cela fait huit cartes empilées, soit
environ 3 hauteurs de fenêtre à faire défiler.

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | **Aucune carte ne montre l'état de son réglage.** Présence ne dit pas « Box pas reliée », Agents IA ne dit pas « Éteint », Comptes ne dit pas « 1 compte ». Il faut ouvrir chaque sous-page pour le savoir, à l'inverse des Réglages Système, où chaque ligne affiche sa valeur. | 17 | Les cartes ne contiennent qu'une description et un bouton « Régler… ». | Une ligne par sujet : icône, nom, valeur actuelle (« Pas reliée », « Éteint », « 2 comptes »), chevron. |
| Gênant | **Les réglages d'expert sont au même niveau que les réglages du foyer.** « Adresse publique » et « Relais de confiance » sont posés à plat entre Agents IA et Démarrage *(non capturé, d'après le code, `pages.rs` 166-250)*. On y trouve du jargon (« reverse proxy », « certificat officiel », « 10.0.0.0/24 ») et deux boutons principaux « Enregistrer » sur la même page. | — | Ces réglages ont été ajoutés après la refonte n° 21, à la suite des autres. | Une rubrique « Avancé » (ou « Réseau »), repliée, qui regroupe Adresse publique, Relais de confiance et le dossier des données. |
| Gênant | **Relais de confiance : l'avertissement de sécurité se perd dans une aide grise.** La phrase « jamais le réseau de la maison : tout appareil de cette liste peut se faire passer pour un autre » arrive en fin de paragraphe, en petit, *après* le bouton Enregistrer. Rien ne refuse ni ne signale une saisie risquée comme `192.168.1.0/24` *(non capturé, d'après le code)*. | — | Le texte est dans `widgets::hint` ; `relays::parse_input` accepte tout réseau valide. | L'avertissement en tête, en `warn`. Saisie d'un réseau de plus d'une adresse, ou du sous-réseau du Mac : alerte de confirmation. |
| Gênant | **Serveur arrêté : Comptes, Présence, Agents IA, Adresse publique et Relais disparaissent sans un mot.** La page ne garde que Démarrage, Sauvegarde et Dépannage. On cherche « Comptes » sans savoir qu'il reviendra. | 42 | Des gardes `if st.phase == Phase::Running` sans branche `else`. | Garder les entrées, grisées, avec « Disponible quand le serveur tourne » et un lien vers la vue d'ensemble. |
| Gênant | **Sauvegarde : une carte qui ne sauvegarde rien.** Elle renvoie à une autre app (« l'app Mac Ostal, menu Fichier »), en 4 lignes, sans bouton. | 17b, 17c | La sauvegarde est faite par le client. | Un bouton « Exporter une sauvegarde… » ici (même format `.ostal`), ou au minimum « Ouvrir Ostal » qui lance le client sur la bonne commande. |
| Gênant | **Le Dépannage est un article d'aide.** Trois pannes et « Dans tous les cas » donnent environ 12 lignes de texte au même niveau que les réglages. | 17c | `TROUBLESHOOTING` est rendu à plat. | Le déplacer dans le menu Aide (« Aide Ostal Server », pages d'aide). Ne garder dans les Réglages que « Ouvrir le journal » et la version. |
| Mineur | **Démarrage et veille : en mode démo, un message à la place de la case.** La phrase sur la veille du portable fait 3 lignes grises et revient mot pour mot sur l'écran de fin d'installation (34). | 17b, 42 | `SLEEP_NOTE` est partagé. | Une case et une phrase courte ; le cas du capot fermé dans l'aide. |
| Mineur | **« Données » affiche un chemin brut très long, qui passe sur 2 lignes.** Il double le bouton « Montrer le dossier des données ». | 17c | `Grid` « about » | Retirer le chemin : le bouton suffit. Ou le raccourcir, avec le chemin complet dans une infobulle. |
| Mineur | **L'entrée « Changer mon mot de passe » de la vue d'ensemble ouvre la racine des Réglages**, pas le compte. Le chemin compte 4 clics (Réglages › Gérer les comptes… › Modifier › Nouveau mot de passe…). | — (`pages.rs` 928) | Le raccourci ne connaît que `Tab::Settings`. | Faire aller le raccourci jusqu'à la fiche du compte. |

**Ce qui marche** : ⌘, ouvre les Réglages (`ui.rs` 233) ; les libellés de bouton se terminent par
« … » quand ils ouvrent une page, comme le veut la convention macOS ; les cartes sont lisibles une
par une.

---

## 2. Comptes (18 à 22)

### 2.1 Liste des comptes (18)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | **La ligne d'un compte est mal équilibrée.** Elle aligne : avatar, nom et identifiant (« demo » répété), « ✓ actif » en vert au milieu, « aucune connexion » en gris à droite, puis « Modifier ». Les deux statuts sont éloignés, et « actif » en vert n'apprend rien (c'est le cas normal). | 18 | Ligne libre (`ui.horizontal`). | N'afficher que l'exception (« désactivé ») et rendre toute la ligne cliquable (chevron), sans bouton « Modifier ». |
| Mineur | « Comptes du foyer » (titre de page) contre « Comptes » (fil d'Ariane et carte) : deux noms pour une même page. | 18 | — | Un seul nom. |
| Mineur | « Tout le monde a les mêmes droits pour cette version » : une phrase de note de version dans l'interface. | 18 | — | Retirer, ou la mettre dans l'aide. |
| Mineur | « Voir toutes les connexions (0) › » ressemble à un lien web et mène à une page vide. | 18, 22 | — | Le masquer quand il n'y a aucune connexion, ou en faire une colonne « Connexions » dans la liste. |

### 2.2 Ajouter un compte (19, 19b)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | **Le message de validation est sous le mauvais champ** (voir T6). « Écrivez le prénom… » s'affiche sous *Confirmez le mot de passe*, alors qu'il concerne *Nom affiché*. | 19b | Erreur unique placée en fin de formulaire. | Une erreur par champ, sous ce champ. |
| Gênant | **Le formulaire n'est pas le même qu'à la première installation.** Ici il y a quatre champs, dont « Nom affiché », et la règle « 10 caractères au minimum » est une aide sous le champ. À l'étape 2 (32) il y a trois champs, sans nom affiché, et la règle est dans le libellé. | 19, 32 | Deux implémentations (`accounts_ui.rs` et `account_page`). | Un composant unique « Nouveau compte ». |
| Gênant | Le formulaire est une page au lieu d'une **feuille** (sheet) : le contexte est perdu, et avec le bandeau démo le bouton « Créer le compte » sort de la vue (19). | 19 | Navigation par sous-pages. | Une feuille modale de 3 ou 4 champs, avec Annuler et Créer en bas à droite. |
| Mineur | Aucun moyen de générer un mot de passe, ni de le copier pour le transmettre, alors que le texte dit « vous donnez l'identifiant et le mot de passe à la personne ». | 19 | — | « Proposer un mot de passe » et « Copier les identifiants » une fois le compte créé. |

### 2.3 Fiche d'un compte (20, 20b, 21)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | **Le texte renvoie à un réglage sans y mener.** La carte « Téléphone relié » dit « Reliez-la dans Réglages › Présence » en texte simple : c'est une impasse, il faut 3 clics pour revenir en arrière et trouver l'écran. | 20 | Texte simple dans `presence_ui.rs` 144. | Un bouton « Relier la box… » qui ouvre Présence. |
| Gênant | **Changer le mot de passe se fait dans la page, et allonge la carte.** « Nouveau mot de passe… » fait apparaître deux champs et une phrase sous les boutons (« Ses connexions ouvertes se ferment… »). Le bouton « Enregistrer le mot de passe » est grisé sans raison claire : la raison (« Choisissez un mot de passe. ») est sous le champ de confirmation. | 21 | Édition en place. | Une feuille « Nouveau mot de passe pour demo », avec la conséquence *au-dessus* du bouton. |
| Mineur | **« Désactiver le compte… » est grisé, avec la raison à côté en petit.** C'est correct, mais trois lignes de texte précèdent un bouton qu'on ne peut pas utiliser. | 20b | — | Masquer la zone quand le compte est le seul actif ; une ligne suffit. |
| Mineur | « Identifiant : demo · Tous les droits, comme les autres comptes » : une mention de droits sans objet tant qu'il n'existe pas de rôles. | 20 | — | Retirer. |
| Mineur | Le fil d'Ariane « ‹ Comptes › demo » ne permet pas de remonter jusqu'aux Réglages en un clic. | 20 | `breadcrumb` à un seul niveau. | Supprimé par la barre latérale (T3). |

### 2.4 Toutes les connexions (22)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Mineur | **Page vide, et « Aucune connexion ouverte pour l'instant » apparaît deux fois** (sous le titre et dans la carte). L'aide sous la carte parle de « Couper » et de « connexion inconnue », absents de l'écran. | 22 | État vide non traité. | Un seul état vide, sans l'aide tant que la liste est vide. |

---

## 3. Présence, box et téléphones (23, 23b)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | **L'écran est construit autour de la Bbox, mais il dit « box ».** On lit « Box de la maison », puis « Pour la Bbox : … mabbox.bytel.fr » et une adresse pré-remplie Bouygues. Une Freebox ou une Livebox n'a pas de place ici. *Une fois liée (non capturé, d'après le code)*, une aide dit en plus : « La box est l'extension « Bbox » : … seulement ici, sur le Mac ; l'app web n'en montre que l'état. » | 23 | La Bbox est le seul connecteur ; `presence_ui.rs` 362-400. | Un choix explicite du fournisseur (« Bbox » ; les autres « bientôt »), et un nom qui le dit : « Box Bouygues (Bbox) ». |
| Gênant | **Les extensions sont réparties entre deux applications, sans rien qui l'indique.** La Bbox se règle seulement sur le Mac, Météo et Somfy seulement dans l'app web (`extensions.js`). Dans Ostal Server, rien ne mentionne Météo ni Somfy. Dans l'app web, la Bbox n'est visible qu'en lecture. Pour l'utilisateur, il n'existe pas de lieu unique où gérer ses intégrations. | — | La décision de sécurité (secrets de la box gardés sur le Mac) n'est pas traduite dans l'organisation des écrans. | Une rubrique « Extensions » dans les Réglages du Mac qui liste toutes les extensions avec leur état. Celles qui se règlent dans l'app web ont un bouton « Régler dans l'app web… ». Même liste, inversée, dans l'app web. |
| Gênant | **L'ordre ne suit pas la tâche.** L'automatisme principal (« Changer le mode de la maison selon la présence ») est au 2e rang, sous un formulaire de 6 éléments. Sa case est à peine visible (T1), et ses 3 lignes d'aide grises mélangent quatre règles (Absent, Nuit et Vacances, Je pars, sans box). | 23b | `auto_card` placé après `box_card`. | En tête : interrupteur « Changer le mode selon la présence » et l'état « Personne n'est à la maison ». En dessous, les sources (box, raccourcis). |
| Gênant | **Les deux bandeaux de téléphones se répètent.** « Téléphones reliés » est un tableau à 4 colonnes (Personne, Téléphone, Présence, Action) avec un « Attribuer… » grisé sans explication ; « Téléphones libres sur le Wi-Fi » a lui aussi un « Attribuer… ». Deux chemins pour la même chose. | 23b | `phones_card` et `free_card`. | Une liste par personne (« Hamdi : iPhone-de-Hamdi · à la maison »), et un seul « Choisir le téléphone… » qui propose les téléphones libres. |
| Gênant | **Une fois la box liée, son adresse est verrouillée** : il faut délier puis relier pour la changer. Trois boutons sur une ligne (« Changer le mot de passe… », « Délier la box… », « Relever maintenant ») *(non capturé, d'après le code)*. « Relever maintenant » est du jargon. | — | `add_enabled(!linked)` sur l'adresse. | « Modifier… » ouvre une feuille avec l'adresse et le mot de passe ; « Actualiser » ; « Délier » rangé dans un menu « … ». |
| Mineur | « Pas reliée » en orange (`warn`) : une fonction non réglée est présentée comme une alerte, ce qui contredit le principe 3 (« ce qui n'est pas configuré n'est pas une panne »). | 23 | `link_line` rend `good=false`, donc `warn`. | Gris neutre tant que rien n'est réglé ; l'orange seulement pour une box reliée qui ne répond plus. |
| Mineur | Le titre « Présence, box et téléphones » diffère du libellé de la carte d'accueil (« Présence ») et du fil d'Ariane. | 23 | — | « Présence ». |

---

## 4. Agents IA (24 à 27)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| **Bloquant** | **On ne voit pas si l'accès des agents est allumé.** L'interrupteur de sécurité n'est qu'une case de 1,12:1 (T1), placée au 4e bloc, sous environ 14 lignes de texte (24). Allumé (26), seul un ✓ fin et une phrase grise changent. Le titre de page, le menu et la carte d'accueil n'affichent aucun état. | 24, 26 | `ui.checkbox` ; pas d'état dans le résumé. | En tête de page, un grand interrupteur « Accès des agents : Allumé / Éteint », coloré, avec l'état repris dans la barre latérale et dans la vue d'ensemble. |
| Gênant | **« Tout couper » est un bouton rouge actif alors qu'il n'y a rien à couper.** L'alerte qui suit l'avoue : « Il n'y a aucun agent à révoquer » (27). Une alerte de confirmation pour une action sans effet. | 24b, 27 | Bouton toujours actif. | Le griser quand c'est éteint et qu'il n'y a aucun agent, ou le montrer seulement quand il existe au moins un agent ou une demande. |
| Gênant | **« Tout couper » est à côté de la case « Autoriser ».** Deux gestes très proches (éteindre, et éteindre puis révoquer tout), dans le même bloc ; le geste destructeur a l'air d'un raccourci de l'interrupteur. | 24b | `switch_card` | Mettre « Révoquer tous les agents… » au pied de la liste « Tous les agents ». L'interrupteur seul éteint. |
| Gênant | **Le titre de section contredit son contenu.** « Ce que les agents ne touchent pas » contient « Sensibles », c'est-à-dire des appareils que les agents **peuvent** commander, avec votre accord. | 24b, 25b | — | « Appareils protégés », avec deux niveaux : « Jamais » et « Avec mon accord ». |
| Gênant | **Liste « Jamais / Sensible » : deux cases pour un choix à trois états.** Cocher « Jamais » grise « Sensible » (`agents_ui.rs` 270-290), mais rien ne l'annonce. Les cases sont invisibles (T1). Il n'y a aucune colonne « Libre ». Le bouton « Cocher les propositions » ne dit pas ce qu'il va cocher. | 25b, 26b | Grille de `Checkbox`. | Un sélecteur segmenté par appareil (Libre · Avec accord · Jamais), et la proposition déjà appliquée et visible, avec « Annuler les propositions ». |
| Gênant | **Le texte d'introduction déborde** : la 2e ligne touche le bord droit de la fenêtre (« …ici on décide s'ils existent, » à x≈1232 px sur 1238), au-delà de la marge des cartes. | 24, 25, 26 | `ui.label` hors carte, largeur de la zone et non de la colonne. | Contraindre le texte à la largeur de colonne des cartes (même marge que les cartes). |
| Gênant | **Le bloc « À savoir avant d'allumer » fait 6 lignes en texte plein** sur l'exfiltration vers le fournisseur et le terminal local. C'est important, mais il reste affiché même quand c'est déjà allumé. | 24, 26 | Toujours rendu. | Le montrer dans la feuille de confirmation qui s'ouvre *quand on allume*, puis le replier. |
| Mineur | Aucun lien vers l'app web (« Mes agents ») ni vers l'onglet Activité filtré, alors que le texte en parle deux fois. | 24b | Texte simple. | Les boutons « Ouvrir Mes agents dans l'app web » et « Voir l'activité des agents ». |
| Mineur | La liste des agents *(non capturé, d'après le code)* empile 4 lignes de métadonnées grises par agent (propriétaire · droits, appareils, dernier appel · expiration), avec « Révoquer » centré verticalement : cela devient vite illisible avec plusieurs agents. | — | `agents_ui.rs` 327-375 | Un tableau compact (Agent, Personne, Droits, Dernier appel), le détail dans une feuille. |

**Ce qui marche** : l'alerte native de « Tout couper » (27) suit les règles macOS : icône
d'avertissement, titre en question, bouton par défaut « Annuler », geste destructeur à gauche. Les
confirmations de `confirm.rs` disent toutes la conséquence en une ou deux phrases.

---

## 5. Première installation (30 à 34c)

### 5.1 Étape 1 : Bienvenue (30, 30b)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | **Le choix principal arrive après deux écrans de défilement.** Le texte d'accueil, « Avant de commencer » (4 puces) et le bloc vie privée (4 lignes grises) passent avant « Choisissez votre situation ». Tailscale est cité deux fois. | 30, 30b | `prerequisites()` est rendu avant les choix. | En tête, deux grandes options côte à côte (« Nouvelle maison » / « Reprendre une sauvegarde »). Les prérequis dans une liste à cocher courte ; la vie privée dans un lien « Ce qui sort de ce Mac ». |
| Gênant | **Aucune option n'est mise en avant.** Trois cartes de même poids, avec trois boutons secondaires de styles différents (avec ou sans contour). Le cas le plus courant (première installation) est au milieu. | 30b | `secondary_button` contre `ui.button`. | « Créer une nouvelle maison » en bouton principal, « Reprendre une sauvegarde… » en secondaire, et la démo en simple lien. |
| Mineur | « J'utilisais déjà Ostal (ou Matter Home) » et « .matterhome s'il date d'avant le renommage » : l'historique du produit s'invite dans le premier écran. | 30b | — | « J'ai une sauvegarde » ; l'ancien format est accepté sans qu'on le mentionne. |

### 5.2 Étape 1 bis : Créer une nouvelle maison (31)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | **La confirmation est une page entière.** Le libellé « Créer une nouvelle maison » apparaît trois fois (bouton de l'écran précédent, titre, bouton), avec une mise en garde de 3 lignes et « Retour » à droite du bouton principal. Le compteur reste à « étape 1 sur 3 ». | 31 | `Page::NewHome` | Une alerte native seulement si des données existaient déjà (identité illisible) ; sinon on enchaîne directement sur l'étape 2. |

### 5.3 Reprendre une sauvegarde *(non capturé, d'après le code, `Page::Restore`)*

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| **Bloquant** | **« Reprendre cette sauvegarde » est grisé sans raison affichée.** Il faut avoir coché « L'ancienne application est arrêtée sur tous mes Mac » et, si la maison diffère, « Je veux bien remplacer la maison actuelle ». Rien n'indique quelle case manque. La mise en garde de remplacement est en rouge `error`, comme un échec, juste au-dessus d'une case qui l'accepte. | — | `add_enabled(ready, …)` sans message. | Une ligne sous le bouton : « Cochez … pour continuer ». La mise en garde en `warn`, avec le résumé de la sauvegarde (fichier, contenu, maison) en tête. |
| Gênant | « Renoncer à l'import en attente… » (bouton destructeur) s'affiche dans la carte « J'utilisais déjà Ostal », sans dire ce qui sera perdu. | — | — | Bandeau dédié : « Un import précédent n'est pas terminé » avec [Reprendre] [Abandonner…]. |
| Mineur | **Sur ce chemin, l'étape 2 est probablement sautée** : on passerait de « étape 1 sur 3 » à « étape 3 sur 3 », la sauvegarde contenant déjà les comptes. L'écran Compte n'apparaît que si `SetupNeed::Account`. À vérifier en exécution. | — | `SETUP_STEPS` fixe à 3. | Compteur qui dépend du chemin (« étape 2 sur 2 »), ou indicateur sans numéros. |

### 5.4 Étape 2 : Créez votre compte (32, 33)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | **Pas de « Nom affiché »**, contrairement à « Ajouter un compte » (voir 2.2) : le premier compte s'appelle donc par son identifiant (« demo »). | 32 | `account_page` | Même composant que 2.2. |
| Gênant | **Pas de retour en arrière** : l'étape 1 (« Nouvelle maison créée. », en vert) est déjà irréversible, sans que l'étape 1 l'ait dit. | 32 | La maison est créée avant le compte. | Prévenir à l'étape 1 (« la maison est créée tout de suite ») ou créer les deux d'un coup à la fin. |
| Mineur | Le bouton « Créer le compte » n'est pas en style principal (32, 33), alors que c'est la seule action de l'étape ; à l'étape 1 bis, il l'était. | 33 | `ui.add_enabled(Button::new)` | `primary_button`, et Entrée pour valider. |
| Mineur | « Notez-les » : une consigne papier ; l'app pourrait proposer l'enregistrement dans le trousseau, ou du moins le rappeler à l'étape 3. | 32 | — | Retirer, ou rappeler l'identifiant (sans le mot de passe) à l'étape 3, étape 4. |

### 5.5 Étape 3 : C'est prêt (34, 34c)

| Gravité | Problème | Capture | Cause | Piste |
|---|---|---|---|---|
| Gênant | **« Terminer » ferme la fenêtre sans transition** : l'utilisateur ne voit jamais l'app installée (onglets, vue d'ensemble). La fenêtre disparaît, et la seule trace est une icône dans la barre de menus qu'on lui a décrite en mots (« une arche avec un point »). | 34c | `hide_window` | « Terminer » ouvre la Vue d'ensemble (« Tout va bien »), avec une flèche ou une bulle vers l'icône de la barre de menus. Ou bien deux boutons : [Ouvrir la vue d'ensemble] [Fermer]. |
| Gênant | **L'écran ne guide que le Mac, pas l'iPhone.** « Connecter votre ordinateur » donne 4 étapes avec l'adresse et l'empreinte en hexadécimal sur 2 lignes. L'iPhone (« même hors de la maison ») est absent, alors que l'étape 1 l'annonçait. | 34 | `desktop_steps` | Deux choix : « Sur un Mac » / « Sur l'iPhone », ce dernier menant à Connexion. Empreinte comparée par ses 4 premiers et 4 derniers groupes, avec le texte complet dans une infobulle. |
| Mineur | La case « Lancer à l'ouverture de session » n'est pas affichée en démo, et le bloc « Sur ce Mac » se réduit à la note de veille grise de 3 lignes (34c). En production, cette case est cochée par défaut (`apply_login_default`) sans qu'on le voie comme un choix fait. | 34, 34c | — | « Ostal Server se lancera à l'ouverture de session (modifiable dans Réglages) » : une phrase, un lien. |
| Mineur | Les boutons « Copier » sont alignés à droite, loin de la valeur qu'ils copient (l'adresse est courte, à gauche). | 34 | `copy_field` en `right_to_left`. | Le bouton collé à droite de la valeur, avec une icône de copie et un « Copié » temporaire. |
| Mineur | Aucun indicateur visuel d'étape : seul un texte gris de petite taille (« Première installation · étape 3 sur 3 »). | 30-34 | `setup_header` | Trois pastilles numérotées (faite / en cours / à venir), conformes au principe 4. |

---

## 6. Chemins et nombre de clics (tâches clés de la zone)

| Tâche | Chemin actuel | Clics | Cible |
|---|---|---|---|
| Ajouter une personne | Menu › Réglages… › Gérer les comptes… › + Ajouter un compte › 4 champs › Créer | 4 + saisie | 3 (Réglages › Comptes › +) |
| Changer un mot de passe | Menu › Réglages… › Gérer les comptes… › Modifier › Nouveau mot de passe… › 2 champs › Enregistrer | 5 + saisie | 3 (Comptes › ligne › Changer le mot de passe…) |
| Relier la box | Menu › Réglages… › Régler la présence… › mot de passe › Relier | 3 + saisie | 2 |
| Activer le mode automatique | Réglages › Régler la présence… › défiler › case | 3 + défilement | 2, sans défilement |
| Vérifier si les agents sont allumés | Réglages › Régler les agents IA… › défiler › lire la case | 2 + défilement + lecture | 0 (visible dans la barre latérale et la vue d'ensemble) |
| Couper un agent | Réglages › Agents IA… › défiler › Révoquer › alerte | 3 + défilement | 3 |
| Régler Météo ou Somfy | **Impossible depuis Ostal Server**, et rien ne le dit | — | 2 (Réglages › Extensions › « Régler dans l'app web… ») |
| Ouvrir le journal | Réglages › défiler × 3 › Ouvrir le journal | 2 + défilement | 1 (menu Aide › Ouvrir le journal) |

---

## 7. Les 5 problèmes les plus graves de la zone

1. **Les contrôles sont presque invisibles (1,12:1) et l'état des réglages de sécurité ne se lit
   pas** (T1 ; 4, bloquant). La case « Autoriser les agents IA » ne se voit ni allumée ni éteinte ;
   les champs et cases de Présence, Comptes et installation ont le même défaut. C'est le seul
   défaut qui peut tromper sur la sécurité.
2. **Les Réglages sont une longue page de cartes sans état, avec des sous-pages qui remplacent la
   page** (§ 1, T3). Huit cartes à faire défiler sur 3 écrans ; aucune ne dit « Éteint », « Pas
   reliée » ou « 2 comptes ». Les réglages d'expert (Adresse publique, Relais de confiance) sont
   au même niveau que les comptes. Réglages Système fait l'inverse : barre latérale, valeurs
   visibles, avancé à part.
3. **Des murs de texte à la place des contrôles** (T2). Il faut lire 14 lignes avant l'interrupteur
   des agents, deux écrans avant le choix « Nouvelle maison / Sauvegarde », et un article de
   dépannage s'affiche dans les Réglages. Le gris est lisible ; c'est la quantité qui fatigue.
4. **Formulaires incohérents et validation mal placée** (T5, T6, 2.2, 5.3, 5.4). Le message
   d'erreur s'affiche sous le mauvais champ. Le formulaire de compte n'est pas le même à
   l'installation et dans les Réglages. Les boutons changent d'ordre et de style d'un écran à
   l'autre. « Reprendre cette sauvegarde » est grisé sans raison.
5. **L'installation ne se termine pas proprement, et les extensions sont réparties entre deux
   apps** (5.5, § 3). « Terminer » fait disparaître la fenêtre sans montrer l'app, et l'iPhone
   n'est pas guidé. La Bbox se règle seulement sur le Mac, Météo et Somfy seulement dans l'app
   web, et aucun des deux côtés ne l'indique.

## 8. Ce qui marche et doit être gardé

- **La rédaction en français courant, centrée sur les conséquences** : « Ses connexions ouvertes
  se ferment : elle devra se reconnecter », « Il ne modifie rien sur la box ». Le ton est juste ;
  il faut seulement en dire moins à chaque endroit.
- **Les confirmations natives** (`confirm.rs`, capture 27) : titre en question, conséquence en une
  phrase, Annuler par défaut, verbe d'action précis sur le bouton (« Désactiver », « Délier »,
  « Révoquer »).
- **Les protections contre l'erreur** : « Désactiver le compte » interdit sur le dernier compte
  actif, avec la raison ; les listes des agents qui ne s'écrivent qu'à « Enregistrer » ; une
  proposition automatique des listes *quand on allume* ; le compteur d'étapes de l'installation.
- **La transparence sur la vie privée et la sécurité** (ce qui sort du Mac, le fournisseur des
  agents, le danger d'un agent sur le même Mac). Le fond est à garder ; la forme doit passer en
  « en savoir plus ».
- **Aucun secret réaffiché** (mots de passe de la box et des comptes jamais relus), et la box
  réglée seulement sur le Mac : c'est le bon choix de sécurité ; il ne lui manque qu'une
  signalétique.
- **⌘, pour ouvrir les Réglages**, les « … » sur les boutons qui ouvrent une page, et la
  palette « Nuit et Lueur » sans ombre ni animation : sobre et cohérente avec le client.
- **Les états vides rédigés** (« Aucun agent. Une personne en crée un depuis l'app web ») : il
  faut les garder, et en faire des boutons.
