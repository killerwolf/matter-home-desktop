# Gabarit des maquettes de l'app « Ostal »

Référence dessinée : `canvas/project/App-Appareils.dc.html`. On en copie à l'identique le squelette,
la racine, la barre et les rangées-tuiles. Sources de vérité : `archi.md` (comportement),
`lexique.md` (textes), `inventaire-*.md` (textes et états actuels à ne pas oublier).

## Règles de fichier

- Un écran = un fichier `canvas/project/App-<Nom>.dc.html`, écrit avec l'outil Write (jamais par un
  script shell). Noms : seulement ceux de la table.
- Même squelette que la référence : `<!doctype html>`, ligne exacte `<script src="./support.js"></script>`,
  `<x-dc>`, bloc `<script type="text/x-dc" data-dc-script data-props='{"$preview":{...}}'>` avec la
  classe `Component extends DCLogic`. Racine de taille fixe = `$preview`. Trop haut vaut mieux que
  coupé.
- Styles inline ; `<helmet>` seulement body et a / a:hover. Flex ou grid avec `gap`. Aucun `{{ }}`.
- Pas d'emoji, d'image externe, d'iframe, de script qui construit l'interface. Icônes SVG en trait
  (style Lucide, 1,75), `aria-hidden="true"`. Police système.
- Vrais `<button>`, `<a href>`, `<input>` + `<label>` ; jamais un bouton dans un lien ; tous les
  éléments fermés, tous les attributs entre guillemets.
- Un bouton qui ouvre un autre écran est un `<a href="App-….dc.html">` stylé en bouton.

## Charte (thème sombre, `design/tokens.json`)

bg #0b151b · surface #12202a · surface_alt #192a35 · line #2a3c47 · control_line #6a8190 ·
text #e8eef1 · text_secondary #9aacb5 · accent #0b5f86 · accent_soft #12303d · accent_text #5fb6de ·
lueur #ffc35a (allumé, jamais « attention ») · on_lueur #10232d · ok #4cc07e · warn #f08a3c ·
error #f27066 · banner_warn #552a12. #6a8190 ne sert jamais à un texte. Ni ombre, ni dégradé.

Texte 13 px ; valeurs et aides 12 px ; titres de feuille 15 px / 600 ; grande valeur de fiche 26 px.
Contrôles 24 à 28 px de haut, boutons principaux 28 px. Rayons : boutons 6, rangées et cartes 10.

## Tailles de fenêtre

| Fenêtre | Taille |
|---|---|
| Principale (et connexion) | 600 × 520 |
| Principale élargie (fiche à droite) | 900 × 520 |
| Modifier le plan | 900 × 600 |
| Automatismes | 760 × 520 |
| Réglages | 520 × 420 |

## Barres

- **Fenêtre principale** : `<header>` de 44 px de la référence (feux, segments centrés, pastille de
  mode). La pastille hors « Présent » : fond #12303d, bord 1 px #0b5f86, texte #5fb6de.
- **Vue sans segment** (fiche, caméra en grand, Températures, événements) : à la place des segments,
  à gauche après les feux, un lien « ‹ Appareils » (ou « ‹ Caméras ») 28 px, texte #5fb6de, puis le
  titre 13 px / 600 centré.
- **Fenêtres secondaires** : barre de titre de 28 px, fond #192a35, titre centré 13 px / 600
  #9aacb5. Réglages : sous elle, 3 volets en segments (Serveur, Connexions, Journal).
- **Sans connexion** (connexion, certificat, liaison perdue) : barre de 28 px sans titre ni segments.

## Composants

- **Rangée-tuile** : 52 px, rayon 10, icône 22, nom 13 sur une ligne, valeur 12. Allumée : fond
  #36362b, bord #ffc35a, valeur #ffc35a. Ne répond plus : bord #f08a3c, « Ne répond plus » en
  #f08a3c. Sélectionnée : fond #12303d, bord 2 px #5fb6de. Au survol : « ⋯ » (28 × 28) à droite.
  Prise : interrupteur 34 × 20 à droite (seul lui commande).
- **Ligne d'alerte** (sous la barre, 30 px) : fond #552a12, triangle #f08a3c, texte #e8eef1, lien
  « Voir » à droite.
- **Message d'erreur** : posé en bas de la fenêtre, à 10 px des bords, fond #12202a, bord 1 px
  #f27066, rayon 8, « texte » + [Réessayer] + ×.
- **Feuille** : voile rgba(4,10,13,0.6) sur la fenêtre ; carte #12202a, bord #2a3c47, rayon 10,
  400 px de large au plus, marges 18 ; boutons en bas à droite [Annuler] [Action] ; principal
  #0b5f86 blanc 28 px ; secondaire #192a35, bord #2a3c47.
- **Alerte native** : 260 px, rayon 10, fond #192a35, titre 13 / 600 centré, une phrase 12,
  boutons empilés : action (destructive en #f27066) puis « Annuler » (par défaut, fond #0b5f86).
- **Menu** (barre de menus, contextuel) : fond #192a35, bord #2a3c47, rayon 8, rangées de 22 px,
  raccourci à droite #9aacb5, séparateurs 1 px, élément grisé #6a8190 (seule exception), élément
  survolé fond #0b5f86.
- **Champ** : 28 px, fond #0b151b, bord 1 px #6a8190, rayon 6.
- **Segments** : comme dans la barre de la référence.

## Données de démonstration

Salon (Plafonnier allumé, Thermomètre 21,8 °C · 46 %, Volet ouvert), Cuisine (Frigo 86 W, Volet
35 %), Entrée (Porte d'entrée fermée), Chambre (Thermomètre 19,3 °C pile faible, Volet ouvert).
Caméras : Entrée, Garage, Jardin. Compte : Hamdi ; autres : Léa. Serveur : « Mac de la maison »,
adresse 192.168.1.20:8443. Jamais de vrai secret, d'adresse e-mail ni de nom de machine réel.
