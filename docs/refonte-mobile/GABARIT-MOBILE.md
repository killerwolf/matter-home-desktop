# Gabarit des maquettes mobiles d'Ostal (iPhone, PWA)

Références dessinées : `canvas/project/Mob-Maison.dc.html` (tuiles, barre d'onglets, nav bar) et
`Mob-Temperatures.dc.html` (segment, graphique, liste). On en **copie à l'identique** le squelette, la racine, la
nav bar, la barre d'onglets et les rangées. Comportement : `archi.md`. Mots : lexique validé (28/11/2026).
Règles d'artboard générales : `docs/refonte/REGLES-ARTBOARD.md` (le présent gabarit les précise pour iPhone).

## Règles de fichier

- Un écran = un fichier `canvas/project/Mob-<Nom>.dc.html`, écrit avec l'outil Write. Noms : ceux de la table.
- Squelette de la référence : `<!doctype html>`, ligne exacte `<script src="./support.js"></script>`, `<x-dc>`,
  `<helmet>` avec seulement `body{margin:0}` et `a{color:#5fb6de}a:hover{color:#8fd0ee}`, bloc
  `<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":393,"height":852}}'>` avec
  `class Component extends DCLogic { renderVals() { return {}; } }`. Aucun `{{ }}`.
- Styles inline ; flex ou grid avec `gap` ; tous les éléments fermés (`<input … />`), attributs entre guillemets.
- Pas d'emoji, d'image, d'iframe, de script qui construit l'interface. Icônes SVG en trait (Lucide, 1,75),
  `aria-hidden="true"`. Espace insécable `&#160;` avant `°C`, `%`, `W`.
- Vrais `<button>`, `<a href>`, `<input>` + `<label>`. **Jamais un `<button>` ni un `<input>` dans un `<a>`.**
  Un contrôle qui ouvre un autre écran est un `<a href="Mob-….dc.html">` (nom de fichier seul, de la table).
- « Fermer », « Annuler », la pastille de mode, « ⋯ », chaque onglet et la partie gauche de chaque rangée d'appareil :
  des liens vers la table. Une commande (bascule, interrupteur, flèche de volet) est un `<button>` ou un `<input>`.
  Une rangée sans planche cible (« Informations techniques ») est un `<button>`, jamais un lien vers soi-même.
- Trop haut vaut mieux que coupé ; **rien ne déborde** : vérifier les hauteurs (voir « Budget »).

## Cadre iPhone (racine fixe)

Racine : `width: 393px; height: 852px; box-sizing: border-box; position: relative; display: flex;
flex-direction: column; overflow: hidden; border-radius: 40px; background: bg; color: text; font-family:
-apple-system, 'SF Pro Text', system-ui, sans-serif; font-size: 17px; line-height: 22px;`.
**Pas de fausse barre d'état** (ni heure, ni batterie, ni encoche, ni barre d'accueil) : zone sûre haute 54 px vide,
zone sûre basse 34 px comprise dans la barre d'onglets. Utile = 852 − 54 − 83 = **715 px**.
Ordre : cale 54 → rangée de titre 52 → `<main>` (flex 1, `overflow: hidden`, padding 8 16 16, gap 12) → barre d'onglets 83.
Planche multi-téléphones : racine fixe de `80 + n × 393 + (n − 1) × 40` de large (2 : 906 ; 3 : 1339 ; 4 : 1772)
et **960** de haut ; fond `#060d11`, marges 40 ; chaque téléphone sous une légende 13 px `#9aacb5` (hauteur 18, écart 10).

## Charte (design/tokens.json)

| Jeton | Sombre (référence) | Clair |
|---|---|---|
| bg | #0b151b | #f3f5f6 |
| surface | #12202a | #ffffff |
| surface_alt | #192a35 | #e9eef0 |
| line | #2a3c47 | #d3dce0 |
| control_line (contour de contrôle ; jamais un texte) | #6a8190 | #6a7a83 |
| text | #e8eef1 | #10232d |
| text_secondary | #9aacb5 | #50626b |
| text_faint (icône seulement) | #6a8190 | #9aa8ae |
| accent (fond de bouton) | #0b5f86 | #0b6a94 |
| accent_soft | #12303d | #e2f0f6 |
| accent_text | #5fb6de | #0b6a94 |
| on_accent | #ffffff | #ffffff |
| lueur (allumé, mode Présent) | #ffc35a | #f5b33f |
| on_lueur | #10232d | #10232d |
| lueur_text | #ffc35a | #8a5a00 |
| ok | #4cc07e | #1f7a46 |
| warn | #f08a3c | #b4500e |
| error | #f27066 | #b42318 |
| banner_warn | #552a12 | #fbdcc8 |
| tuile allumée (surface + 16 % lueur) | #383a32 | #fdf3e0 |
| voile de feuille | rgba(4,10,13,0.6) | rgba(16,35,45,0.35) |
| séries 1 à 4 (courbes) | #e65a32 #3c8cdc #2fb260 #aa5ac8 | #c8431a #1f6fc0 #1f8f4e #8a3fb0 |

**Pastille de température** : fond = le palier de `temperature.stops` à 28 % (`rgba`), texte `text`, jamais
en couleur de texte. Paliers : ≤ 16 : 59,127,196 · 18 : 79,159,192 · 20 : 201,169,74 · 22 : 224,112,58 · ≥ 24 : 208,72,58
(palier le plus proche : 21,8 → 22 ; 19,3 → 20). Pas de température : aucune pastille. Ni ombre, ni dégradé.

## Échelle typographique (Dynamic Type, « Large » par défaut)

| Style | px / interligne | Graisse | Emploi |
|---|---|---|---|
| Large Title | 34 / 41 | 700 | grand titre d'onglet |
| Title 2 | 22 / 28 | 600 | température de pièce (pastille) |
| Title 3 | 20 / 25 | 600 | température d'une liste |
| Headline | 17 / 22 | 600 | nom de pièce, titre de feuille |
| Body | 17 / 22 | 400 | noms d'appareils, boutons (600) |
| Subheadline | 15 / 20 | 400 | états, pastilles de capteur, ligne 2 |
| Footnote | 13 / 18 | 400 | note, légende de maquette |
| Caption 1 | 12 / 16 | 400 | axes de graphique, plan (plancher) |
| Étiquette d'onglet | 10 / 12 | 400 (600 actif) | **seule exception** sous 12 |

Grande valeur de fiche : 34 / 41 / 700. À xxxLarge (planche « grand texte ») : Body 23, Headline 23, Subheadline 19,
Title 2 28, Large Title 40 ; hauteurs de rangée = `min-height`, rien ne se tronque.

## Composants (cotes exactes)

- **Rangée de titre** : 52 px, `padding: 0 4px 0 16px`. `h1` Large Title ; pastille de mode (lien, zone 44 px,
  forme 32 px, rayon 16, `padding 0 12`, Subheadline 600, chevron bas 14) ; « ⋯ » lien 44 × 44, icône 24 `accent_text`
  (Maison seulement). Présent : fond lueur, texte on_lueur. Autres : fond accent_soft, bord 1 px accent, texte accent_text.
- **Ligne d'alerte** : lien de 44 px, marge 0 16, rayon 12, fond banner_warn, triangle warn 20, texte Subheadline 600
  « Volet de la chambre ne répond plus », « Voir › » à droite en accent_text. Posée entre le titre et `<main>` (+ 52 px avec son écart).
- **Tuile de pièce** (`<section>`) : largeur 361, rayon 12, fond surface, bord 1 px line, `overflow: hidden`.
  Allumée : fond tuile allumée, bord 1 px lueur. Ne répond plus : bord 2 px warn (`box-sizing`, hauteur +2).
  - **En-tête** `min-height` 48 (`padding 2 8 2 12`, `flex-wrap`, `gap 0 4`) : nom Headline (`flex: 1 0 auto`, hauteur
    mini 44) puis la **grappe de capteurs**, dans cet ordre : alerte (« Pile faible » : fond transparent, bord 1 px warn,
    texte warn), porte (« Fermée » / « Ouverte » avec icône ; le nom de la porte seulement s'il y en a plusieurs),
    humidité, puis la **température** (lien zone 44, forme 36, rayon 18, `padding 0 12`, Title 2). Pastille de capteur =
    lien 44 de haut, forme 32, rayon 16, `padding 0 12`, icône 18, Subheadline, fond surface_alt. La grappe passe sur
    une 2e ligne seulement si elle ne tient pas à côté du nom (l'en-tête grandit d'une ligne). Plus de ligne de capteurs.
  - **Rangée d'appareil** 45 (bord haut 1 px line + 44) : **toucher la rangée ouvre la fiche, le contrôle à droite
    commande ; aucun chevron.** Partie gauche = `<a>` flex 1 (icône 24 à 12 du bord, `gap 12`, nom Body, valeur
    Subheadline text_secondary à droite) ; contrôle = frère `<button>` ou `<input role="switch">`, jamais dans le lien.
    - Lampe : `label` 71 × 44 + interrupteur 51 × 31 (rayon 16, `padding 2`, pouce 27 blanc), piste lueur si allumée,
      surface_alt + bord control_line si éteinte ; **pas de texte « Allumé »**.
    - Prise : valeur « 86 W » + même interrupteur, piste ok.
    - Volet : valeur (« Ouvert », « 35 % », « Fermé ») + `button` 44 × 44 (visible 36 × 32, fond surface_alt, bord 1 px
      line, rayon 8, marge `0 13 0 8`) : flèche bas (« Fermer ») si ouvert, haut (« Ouvrir ») si fermé.
    - Ne répond plus : valeur « Ne répond plus » warn 600, aucun contrôle, la rangée ouvre `Mob-Fiche-muet`.
  - Hauteurs : 48 (+ 48 par ligne de grappe en plus) + 45 × rangées + 2 de bord ; entre tuiles 12.
    Démo : Salon 140, Cuisine 140, Entrée 50, Chambre 95.
- **Barre d'onglets** : 83 = trait haut 1 px line + 48 + 34 de zone sûre, fond surface. 4 liens `flex: 1` (98 px),
  icône 24 + libellé 10, gap 2. Actif `aria-current="page"` : accent_text, 600 ; inactif text_secondary. Ordre et liens :
  Maison (`Mob-Maison`), Températures (`Mob-Temperatures`), Caméras (`Mob-Cameras`), Plan (`Mob-Plan`).
- **Feuille** : voile sur la racine ; carte surface, bord haut 1 px line, rayon haut 20 ; poignée 36 × 5, rayon 3,
  text_faint, à 6 px du bord (zone 16) ; en-tête 52 : titre Headline centré, « Fermer » (lien 44, Body accent_text 600)
  à droite ; **hauteur de son contenu**, posée en bas de la racine : bord 1 + poignée 16 + barre 52 + 4 + contenu + 16 + zone
  sûre 34 (vide) ; jamais de bande vide ; « Informations techniques » suit le contenu à 12 pt (`<button>`, chevron bas) ;
  marges de contenu 16 ; un seul bouton principal par feuille. Réglages et Mode sont aussi à hauteur de contenu.
- **Liste groupée** : carte surface, rayon 12, bord 1 px line ; rangées min 44 (52 avec 2 lignes), `padding 0 16`,
  séparateur 1 px line inset de 16 ; valeur à droite text_secondary 15, chevron 16 ; entre groupes 16 ; **pas de titre
  de groupe** sauf s'il aide vraiment (Footnote 13, text_secondary). Réglages : deux groupes sans titre.
- **Bouton principal** : 50 px, pleine largeur, rayon 12, fond accent, texte blanc Body 600 ; secondaire : fond
  surface_alt, bord 1 px line, texte text ; destructif : texte error sur surface_alt ; grisé : 45 % d'opacité **et sa
  raison** en Footnote dessous.
- **Champ** : libellé Subheadline au-dessus ; champ 50 px, rayon 10, fond bg, bord 1 px control_line, texte Body ; erreur :
  bord error + icône ✕ 16 + message Subheadline error dessous.
- **Segment** : **36 px visibles** dans une zone de toucher de 44 (boutons 34 + `padding 1`), rayon 9, bord 1 px
  control_line, fond bg ; actif : fond accent_soft, texte accent_text 600. Il n'existe que s'il y a au moins deux choix
  (étages du plan : en haut, sous le titre).
- **Toast / erreur de commande** : lien ou `div` de 44 px, marge 0 16 à 8 px au-dessus de la barre d'onglets, rayon 12, fond
  surface_alt, bord 1 px line (error : bord error), texte Subheadline, [Réessayer] à droite en accent_text 600.
- **Alerte (dialogue)** : carte de 270 px centrée, rayon 14, fond surface_alt, titre Headline centré, message Footnote ;
  boutons empilés 44 px séparés d'un trait : « Annuler » puis l'action (error si destructive) ; voile.
- **Vignette de caméra** : lien 361 × 203 (16:9), rayon 12, fond `#141414`, nom Headline blanc en bas à gauche sur fond
  rgba(0,0,0,0.45), état (En direct · Surveillance · Arrêtée) en Subheadline à droite.
- **Squelette** : tuile de 361 × 94 en surface avec deux barres surface_alt (200 × 17 et 120 × 15), aucune animation.

## Données de démonstration

Salon (Plafonnier allumé, Thermomètre 21,8 °C · 46 %, Volet ouvert), Cuisine (Frigo 86 W, Volet 35 %), Entrée (Porte
d'entrée fermée), Chambre (Thermomètre 19,3 °C pile faible, Volet ouvert). Températures : Salon min 18,2 max 23,1,
Chambre min 16,1 max 20,4. Caméras : Entrée (Arrêtée), Garage (En direct), Jardin (En direct), mode Présent.
Compte : Hamdi ; autre : Léa (partie à 17:20). Serveur « Mac de la maison ». Modes : Présent, Absent, Nuit, Vacances.
Jamais de vrai secret, d'adresse e-mail ni de nom de machine réel ; mots de passe en ••••.

## Table des planches (noms exacts, `canvas/project/…dc.html`)

| Fichier | Taille | Contenu |
|---|---|---|
| Mob-Main | 1440 × 1500 | carte de l'architecture (4 onglets, feuilles), décisions, 5 constats majeurs (M-01, M-28, M-04, M-02, M-14), touchers avant/après, modèle : App-Main |
| **Mob-Maison** | 393 × 852 | **fait** : référence sombre, 4 tuiles |
| Mob-Maison-clair | 393 × 852 | même écran, jetons clairs |
| Mob-Maison-alerte | 393 × 852 | ligne d'alerte « Volet de la chambre ne répond plus », tuile Chambre au bord warn, le volet en « Ne répond plus » |
| Mob-Maison-etats | 1339 × 960 | 3 téléphones : sans plan (« Sans pièce » + « Dessinez le plan sur le Mac »), squelettes, xxxLarge (grappe de la Chambre à la ligne) |
| Mob-Fiche-lampe | 393 × 852 | Maison grisée sous voile + feuille à hauteur de contenu (245) : Plafonnier, interrupteur |
| Mob-Fiche-volet | 393 × 852 | idem (312) : Volet 35 %, trois boutons |
| Mob-Fiche-prise | 393 × 852 | idem (308) : Frigo, interrupteur, 86 W |
| Mob-Fiche-capteur | 393 × 852 | idem (435) : Thermomètre, courbe 24 h, pile faible, humidité |
| Mob-Fiche-muet | 393 × 852 | idem (390) : ne répond plus depuis 18:02, cause, « Vérifier maintenant » |
| **Mob-Temperatures** | 393 × 852 | **fait** : référence sombre |
| Mob-Temperatures-etats | 1772 × 960 | 4 téléphones : curseur au toucher, 7 j, courbe masquée, aucun capteur |
| Mob-Cameras | 393 × 852 | 3 vignettes, icône Événements |
| Mob-Camera-grand | 852 × 393 | plein écran paysage, « ‹ Caméras », sans zone de titre |
| Mob-Evenements | 393 × 852 | liste de rangées de 72, « ‹ Caméras » |
| Mob-Cameras-etats | 1339 × 960 | connexion, ne répond plus, vidéo non prise en charge |
| Mob-Plan | 393 × 852 | plan plein cadre, sans segment (un seul étage), fiche fermée |
| Mob-Mode | 393 × 852 | Maison sous voile + feuille à hauteur de contenu : présence + 4 modes |
| Mob-Reglages | 393 × 852 | feuille à hauteur de contenu, 2 groupes sans titre |
| Mob-Reglages-pages | 1339 × 960 | Notifications · Raccourcis et widget · Compte (connexions) |
| Mob-Connexion | 393 × 852 | logo, champs, « Se connecter » |
| Mob-Connexion-etats | 1339 × 960 | identifiant incorrect, trop d'essais, choix du téléphone |
| Mob-Liaison-perdue | 1339 × 960 | ligne d'alerte avec tuiles inertes ; démarrage à froid : squelettes puis écran « Plus de connexion à la maison » |
| Mob-Alertes | 1772 × 960 | confirmations (Se déconnecter, Retirer l'accès, Supprimer l'événement), toast d'erreur de commande, erreur de champ |

Aucune planche ajoutée à la liste du brief.

## Budget de hauteur (à refaire pour chaque planche)

Maison de démo : 52 (titre) + 8 + 140 + 12 + 140 + 12 + 50 + 12 + 95 = **521** ≤ 715 (653 avant la critique C-01) ; avec ligne
d'alerte (56) et Chambre à bord 2 px (97) : 577 ≤ 715. Grand texte (xxxLarge) : 8 + 180 + 12 + 180 + 12 + 58 + 12 + 171 =
633 ≤ 655. Températures : 52 + 8 + 36 + 12 + 300 + 12 + 131 = 551. Feuille : hauteur = contenu + 103 (bord 1, poignée 16,
barre 52, 4, 16, zone sûre 34). Si une planche dépasse 715, la dernière tuile est coupée proprement par la barre
d'onglets (`overflow: hidden` sur `<main>`), comme un vrai défilement : jamais de contenu qui passe sous la barre ni de
texte coupé à mi-ligne.
