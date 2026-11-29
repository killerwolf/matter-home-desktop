# Design system

Ce document décrit le langage visuel du client Ostal, issu de la refonte du ticket n° 13.
La source de vérité est **`design/tokens.json`** : le client egui la lit au build, et la future app
web mobile (ticket n° 15) lira `design/tokens.css`, généré depuis ce JSON. On ne copie jamais une
couleur ou une taille ailleurs.

## Principes

1. **Une valeur par appareil.** Une tuile = une icône, un nom et une seule information (19,8 °C,
   Fermée, 86 W).
2. **Le détail à la demande.** L'état et la commande sont dans la fiche, qui ne s'ouvre jamais
   toute seule ; les gestes rares dans « ⋯ », le clic droit et les menus ; le type, l'identifiant et
   la dernière communication dans la feuille « Informations techniques… ».
3. **Rangé par pièce**, avec le même découpage sur tous les écrans (règle unique :
   `HomePlan::room_of`, la première pose d'un appareil qui tombe dans une pièce).
4. **Signaler seulement l'anormal.** On n'écrit pas « En ligne » : seulement « pile faible » ou
   « ne répond plus » (les mêmes mots sur la liste, le plan et la fiche). Un appareil qui ne répond
   plus montre « — » à la place de sa dernière mesure.
5. **Une seule navigation.** Dans l'app de bureau, les segments « Appareils · Plan · Caméras »
   de la barre ; Températures et Automatismes s'ouvrent par les menus (les températures aussi par
   une température de pièce) et se quittent par « ‹ vue d'origine ». L'ajout, rare, est dans le
   menu Fichier et sur la page vide.
6. **Léger.** Des aplats (parfois transparents) et des traits fins. Ni flou, ni ombre, ni texture,
   ni animation : tout doit rester simple à dessiner dans egui comme en CSS.

Aucune information ni commande existante n'est supprimée : elle est déplacée ou cachée derrière un
clic.

## La pièce d'un appareil

Une seule règle, `HomePlan::room_of` (crate `protocol`), pour tous les écrans (liste Appareils,
noms des Températures, teinte des pièces du plan) : on parcourt les étages dans l'ordre, puis les
poses de l'appareil dans l'ordre, et la **première pose qui tombe dans une pièce** donne la pièce.
Une pose hors de toute pièce est ignorée, une seconde pose ne change rien, et un appareil posé
seulement hors des pièces est « Sans pièce ». La température d'une pièce est la moyenne de ses
capteurs joignables, arrondie à la décimale affichée ; la teinte se calcule depuis cette valeur
arrondie.

## La palette « Nuit et Lueur »

Quatre couleurs de marque, celles du logo Seuil : **Nuit** `#10232d` (le texte en clair), **Lueur**
`#f5b33f` (la lumière allumée), **Craie** `#f3efe6` (le trait du logo) et **Ardoise** `#0b6a94`
(l'accent : boutons, onglets choisis, liens). Les neutres sont légèrement bleutés, vers Nuit.

- **Lueur veut dire « allumé, tout va bien », jamais « attention ».** Elle sert à une lampe allumée
  (tuile, plan) et au mode **Présent** (pastille du mode : fond `lueur`, texte `on_lueur`).
  `lueur_text` est la Lueur lisible en texte sur `surface` (plus sombre en clair).
- L'alerte (`warn` : porte ouverte, pile faible, connexion en cours) est un orange plus rouge
  (`#b4500e` en clair), pour ne pas se confondre avec Lueur. Un test vérifie l'écart de teinte.
- Contrastes (clair / sombre) : texte 16,1 / 14,2 ; `on_lueur` sur `lueur` 8,8 / 10,2 ;
  `lueur_text` 5,9 / 10,4 ; `warn` 5,1 / 6,6 ; texte sur tuile allumée 14,7 / 9,9. L'icône d'une
  lampe allumée en clair (Lueur sur fond très pâle) reste sous 3:1, comme l'ancien jaune : elle est
  portée par le fond teinté et le mot « Allumée ».

## Le logotype

`assets/logo/ostal-logotype-clair.svg` (mot en Nuit, pour fond clair) et
`ostal-logotype-sombre.svg` (mot en Craie, pour fond sombre) : le logo Seuil suivi du mot « Ostal »
en **Outfit SemiBold (600)**, converti en tracés (aucune police embarquée ni à installer). Outfit est
sous licence SIL Open Font License 1.1, qui ne s'étend pas aux dessins faits avec la police : le
crédit est en commentaire dans les fichiers. L'interface garde la police du système ; Outfit ne
sert qu'au nom. Le logotype est en haut du README et sur l'écran de connexion de l'app web.

## Les tokens (`design/tokens.json`)

| Groupe | Contenu |
|---|---|
| `meta` | version et commentaires ; ignoré par le client et par le générateur CSS |
| `colors.light`, `colors.dark` | `bg` (fond), `surface`, `surface_alt`, `line`, `text`, `text_secondary`, `text_faint` (⋯ et texte désactivé : `#9aa8ae` en clair, 2,4:1 sur `surface`, jamais pour du texte à lire), `accent`, `accent_hover` (accent survolé), `accent_soft`, `accent_text`, `on_accent`, `lueur` (allumé), `on_lueur`, `lueur_text`, `ok`, `warn` (alerte), `on_warn`, `error`, `banner_warn`, `banner_info` (bandeaux), `no_sensor` (gris « pas de capteur »), `series_*` (courbes) |
| (dans `colors`) | `video_bg` et `video_text` : le fond sombre d'une image vidéo et son texte, les mêmes dans les deux thèmes (voulu) ; `series_1` à `series_8` : les courbes |
| `temperature` | `stops` : cinq paliers de 2 °C, du bleu à 16 °C au rouge à 24 °C ; `step` ; `fill_alpha` (transparence de l'aplat d'une pièce) |
| `space` | `xs` 4, `sm` 8, `md` 12, `lg` 16, `xl` 24 |
| `radius` | `sm` 4, `md` 6, `lg` 8, `card` 10 (cartes et bandeaux) |
| `tile` | `width` (180, repli), `min_width` (170 : les colonnes de l'app de bureau se partagent la largeur), `height`, `radius`, `icon` (taille de l'icône), `on_tint_alpha` (part de `lueur` dans le fond d'une lampe allumée) |
| `size` | `row` (ligne d'appareil, 30, pour la web app), `dot` (point d'état, 7), `control` (24), `item_gap_y`, `button_pad_x`, `button_pad_y`, `detail_narrow` (900 : en dessous, le détail et les événements remplacent la page), `window_desktop_w` / `window_desktop_h` (600 × 520 : app de bureau, par défaut), `window_desktop_min_w` / `window_desktop_min_h` (440 × 400 : son minimum), `window_server_w` / `window_server_h` (780 × 640 : fenêtre du serveur) |
| `font` | `family`, `weight` (`normal`, `strong`), `line_height`, `size` (`caption` 11, `body` 13, `title` 15, `heading` 18, `display` 26) |
| `state` | `hover` et `selected` : le nom d'une couleur de `colors` |

L'échelle de température prend le **palier le plus proche** (16 ou moins = bleu, 24 ou plus =
rouge). Les teintes sont identiques en clair et en sombre : l'aplat est posé en transparence sous
le texte. Une pièce sans capteur est grise (`no_sensor`, propre à chaque thème). Les tests de
`theme.rs` vérifient que le JSON se lit, que les paliers se suivent de 2 en 2 sans trou et que les
textes restent lisibles (contraste d'au moins 4,5 environ) sur leurs fonds en clair comme en sombre.

Le client suit le thème du système (clair ou sombre). Pour les essais : `OSTAL_THEME=light`
ou `dark`.

## Les composants

Dans le client : `crates/theme/src/lib.rs`. Ils sont décrits ici par leurs tokens ; la web
app les redessinera elle-même avec les mêmes variables, il n'y a pas de feuille de style de
composants.

- **Rangée-tuile** (`devices::card`, tokens `tile.*`) : `tile.height` (52 px) de haut, en colonnes
  d'au moins `tile.min_width` (170 px) qui se partagent la largeur (`devices::columns_for`). Une
  icône de `tile.icon` dessinée avec des formes (`tile_icons`), le nom et, dessous, une valeur,
  chacun sur une ligne (« … », le texte entier au survol). Une lampe allumée prend `lueur` ;
  une porte ouverte, une pile faible ou « Ne répond plus » sont en `warn`. La rangée bascule une
  lampe, ouvre, ferme ou arrête un volet, ouvre la fiche pour le reste ; **une prise ne se commande
  que par son interrupteur**. « ⋯ » (et ▲ ▼ d'un volet) au survol et au focus ; le clic droit ouvre
  le même menu (`commands::context_menu`). Tab et les flèches passent d'une tuile à l'autre. Les
  ponts ne sont pas dans la grille (Présentation › Ponts).
- **En-tête de pièce** : 20 px, le nom (clic droit : températures, plan ; l'étage au survol) et la
  pastille de température moyenne, cliquable. Les pièces se suivent et se mettent côte à côte
  quand elles tiennent (`devices::place_rooms`).
- **Fiche** (`ui/fiche.rs`) : elle remplace la page (« ‹ Appareils » ou « ‹ Plan », nom et « ⋯ »
  dans la barre) ; à partir de `size.detail_narrow` (900 px) elle est à droite, sur
  `size.detail_panel` (300 px). L'état en grand et sa commande, les périodes et une courbe de
  130 px s'il y en a une, les quatre derniers changements d'une porte, les appareils d'un pont.
  Aucun geste rare à l'écran. Un appareil qui ne répond plus a un bandeau avec « Réessayer ».
- **Feuilles** (`ui/sheets.rs`) : « Ajouter un appareil », « Renommer » (nom et icône),
  « Informations techniques » et la sauvegarde ; 380 px au plus, [Annuler] [Action] en bas à
  droite, Entrée et Échap. Quand l'action détruit (reprendre une sauvegarde), elle est en rouge,
  « Annuler » est plein et Entrée annule. Les gestes qui détruisent ou ferment sans enregistrer
  sont des alertes natives (`ui/confirm.rs`).
- **Pastille d'état anormal** : un point de `size.dot` et un mot en `caption`, couleur `warn`
  (pile faible) ou `error` (ne répond plus). Jamais de pastille verte « en ligne ».
- **Tuile de caméra** (`ui/cameras.rs`) : l'image 16/9 de rayon `radius.md`, le nom posé dessus
  sur un fond sombre. Une caméra qui ne répond plus est cernée de `warn` (celui du thème sombre,
  le fond vidéo étant sombre) et dit depuis quand. En grand, la vidéo seule : le nom et le retour
  sont dans la barre. (`thumbnail` du thème n'est plus employé par l'app de bureau.)
- **Connexion, certificat, liaison perdue** : sans barre ni carte, une colonne au milieu
  (`ui/connect.rs::centered_page`) de 320 px (380 pour les codes de vérification, 400 pour la
  liaison perdue) ; le code de vérification est en groupes de quatre, huit par ligne.
- **Bouton principal** (`primary_button`) : fond `accent`, texte `on_accent`, rayon `radius.md`. Un
  seul par écran.
- **Barre de l'app de bureau** (`ui/shell.rs`) : 44 px sur `surface`, fondue dans la barre de titre
  du Mac (elle déplace la fenêtre, un double-clic l'agrandit). Segments cerclés de `control_line`,
  le choisi sur `surface_alt` ; à droite la pastille de mode et son menu (modes avec leur effet,
  présence). Dessous, seulement s'il y a un point, la **ligne d'alerte** (30 px, `banner_warn`,
  « Voir »). Le message d'erreur se pose en bas, par-dessus la page, cerclé d'`error`.
- **Onglets** (`tab`, plus employés par l'app de bureau) : texte seul ; l'onglet choisi a le fond
  `accent` et le texte `on_accent`.
- **Bandeau** (`banner_frame`) : fond `banner_warn` (non enregistré) ou `banner_info` (un choix
  attend), texte `text`.

Composants de la refonte (fonctions ajoutées au thème, sans changer l'existant ; `Severity` et
`Banner` n'ont pas de nouvelle variante) :

- **Logo Seuil** (`logo(ui, taille)`) : carré arrondi Nuit, arche Craie et point Lueur, dessinés au
  peintre d'après le viewBox 1024 du kit (aucune crate de rendu SVG). Les couleurs de la marque sont
  les mêmes en clair et en sombre. **`logotype(ui)`** : le logo de 28 px puis « Ostal » en gras 18, dans
  la police d'egui (Outfit n'est pas embarquée).
- **Boutons** : `secondary_button` (fond `surface_alt`, trait `line`) et `destructive_button` (trait et
  texte `error` sur `surface`), à côté de `primary_button`.
- **Cartes** : `card_frame` (fond `surface`, trait `line`, rayon `radius.card`) ; `error_banner_frame` et
  `error_banner` (bandeau d'erreur : `surface`, trait `line`, **bordure gauche de 4 px en `error`**).
- **Mot d'état** (`state_word(ui, StateWord, texte)`) : une icône de 14 px et le mot, la couleur ne
  portant jamais seule l'information. `Ok` (coche, `ok`), `Lit` (point `lueur`, texte `lueur_text`),
  `Neutral` (anneau, `text_secondary`), `Watch` (cercle barré, `warn`), `Error` (croix,
  `error`). `status_pill` reste tel quel.
- **Pastille de mode** (`mode_pill(ui, libellé, présent)`) : Présent en `lueur` (texte `on_lueur`) ; les
  autres modes en `accent_soft`, bordure `accent`, texte `accent_text`.

## La web app consomme `design/tokens.css`

`design/tokens.css` est généré depuis `design/tokens.json` et commité :

```text
cargo run -p ostal --example tokens_css
```

Un test (`tokens_css::tests::committed_css_is_up_to_date`) échoue si le CSS n'est plus à jour. Le
fichier déclare des variables CSS sur `:root`, avec ces préfixes :

| Préfixe | Origine | Exemple |
|---|---|---|
| `--color-*` | `colors.<thème>.<nom>` (`_` devient `-`) ; thème clair par défaut, sombre dans `@media (prefers-color-scheme: dark)` | `--color-text-secondary` |
| `--color-state-*` | `state`, en `var(--color-…)` | `--color-state-hover` |
| `--temp-*` | un palier `at: N` devient `--temp-N` ; `--temp-fill-alpha` | `--temp-18` |
| `--space-*`, `--radius-*`, `--size-*` | groupes du même nom, en `px` | `--space-md` |
| `--font-*` | `--font-family`, `--font-line-height`, `--font-weight-*`, `--font-size-*` | `--font-size-body` |

La web app les utilise telles quelles (`background: var(--color-surface)`) ; on ne modifie jamais
une valeur à la main de ce côté.
