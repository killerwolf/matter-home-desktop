# Règles d'écriture d'un artboard (.dc.html) pour le canevas « Refonte d'Ostal Server »

Chaque écran = UN fichier `project/<Nom>.dc.html` sous la racine
`/private/tmp/claude-501/-Users-killerwolf-git-matter-home-desktop/bc2ae816-3d93-486e-b604-874b9075cead/scratchpad/refonte/canvas/`.
Écris chaque fichier avec l'outil Write directement (jamais par un script shell).

## Squelette obligatoire

```html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>P2 Appareils</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<style>
body{margin:0}
a{color:#5fb6de}a:hover{color:#8fd0ee}
</style>
</helmet>
<div style="width: 780px; height: 640px; box-sizing: border-box; ...">
  ... le contenu ...
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":780,"height":640}}'>
class Component extends DCLogic {
renderVals() { return {}; }
}
</script>
</body>
</html>
```

## Règles qui cassent en silence
- Garder EXACTEMENT la ligne `<script src="./support.js"></script>`.
- Fermer tout élément non vide, mettre des guillemets à tous les attributs.
- Racine de taille FIXE (largeur × hauteur en px) = la fenêtre ; `$preview` = la même taille.
  Une page longue : dessine-la en entier (hauteur plus grande, 640 à 1400 px), « trop haut vaut mieux que coupé ».
- Les styles en `style="…"` inline ; `<helmet><style>` seulement pour body et a/a:hover.
- Mise en page avec flex ou grid + `gap`.
- `{{trou}}` = simple lecture d'un nom renvoyé par `renderVals()`, jamais une expression. Le plus simple : n'en utilise pas, écris le texte en dur.
- Toujours le bloc `<script type="text/x-dc" data-dc-script>`, en JS classique, `class Component extends DCLogic`.
- Aucun script qui construit l'UI (pas d'innerHTML), pas d'iframe, pas d'emoji, pas d'image externe.
- Icônes : SVG inline en trait (style Lucide, stroke 1.75, 16 px), `aria-hidden="true"`.
- Police : `-apple-system, "SF Pro Text", system-ui, sans-serif` (c'est une app macOS). Pas de lien Google Fonts.
- Vrais éléments : `<button>`, `<a href>`, `<input>` + `<label>`, même en maquette statique.

## Liens entre écrans (le prototype cliquable = l'enchaînement)
- `<a href="P2-appareils.dc.html">Appareils</a>` : un clic en mode Play mène à cet artboard.
  Style l'`<a>` lui-même comme un bouton ou une entrée de barre latérale (jamais un `<button>` dans un `<a>`).
- Tous les fichiers sont dans le même dossier `project/`, donc href = le nom du fichier seul.
- Utilise UNIQUEMENT les noms de fichiers de la table ci-dessous. Chaque entrée de la barre latérale,
  chaque bouton qui ouvre une page, une fiche ou une feuille, chaque « Annuler » / « Terminé » de feuille
  (retour à la page d'origine) doit être un lien vers le bon fichier.

## Charte : tokens Ostal, thème SOMBRE (design/tokens.json)
bg #0b151b · surface #12202a · surface_alt #192a35 · line #2a3c47 · text #e8eef1 ·
text_secondary #9aacb5 · text_faint #6a8190 (jamais pour du texte à lire) · accent #0b5f86 ·
accent_hover #0e729f · accent_soft #12303d · accent_text #5fb6de · on_accent #ffffff ·
lueur #ffc35a (= allumé, mode Présent, agents IA allumés ; jamais « attention ») · on_lueur #10232d ·
ok #4cc07e · warn #f08a3c (attention) · on_warn #10232d · error #f27066 · banner_warn #552a12 · banner_info #14374a.
Lis aussi /Users/killerwolf/git/matter-home-desktop/design/tokens.json pour les espacements, rayons et tailles de texte,
et /Users/killerwolf/git/matter-home-desktop/docs/design-system.md.
Pas d'ombre, pas de dégradé, pas d'animation ; cartes en aplat à trait fin de 1 px `line`.
Contrastes : texte 4,5:1 minimum. Les bordures de champs et de cases doivent se voir (3:1 contre le fond) — c'est un défaut majeur de l'existant.
Cibles cliquables ≥ 28 px de haut (app Mac), boutons principaux 32 px.

## Gabarit commun
Le gabarit (fenêtre, barre de titre macOS, barre latérale, en-tête de page, cartes, feuille) est fixé par
`project/P1-va-bien.dc.html` et décrit dans `GABARIT.md` (même dossier que ce fichier). Copie-le à l'identique
pour la chrome (barre de titre, barre latérale, bande démo éventuelle) et change seulement la sélection et le contenu.

## Langue
Tout le texte en français, vouvoiement, mots de l'utilisateur (voir le lexique dans archi-recommandee.md § 1).
« Matter » ne désigne que le protocole ; le produit s'appelle Ostal. Données de démonstration réalistes
(appareils : Salon, Chambre, Cuisine, Garage, Entrée… ; comptes : Hamdi, Léa, Invité), jamais de vrai secret,
jamais d'adresse e-mail réelle, mots de passe et clés masqués (••••).

## Noms de fichiers (table fixe ; ne pas en inventer d'autres)
Carte et synthèse : Main (carte des enchaînements), Synthese-audit, Correspondance
Menu de la barre de menus : M-va-bien, M-un-point, M-arret, M-mode
MAISON : P1-va-bien, P1-un-point, P1-plusieurs-points, P1-arret, P2-appareils, P2-injoignable, F1-ajouter-appareil,
  P3-cameras, P3-1-fiche-camera, F2-ajouter-camera-1, F2-ajouter-camera-2, P3-2-descriptions-ia, F3-cle-anthropic, P4-historique
ACCÈS : P5-ordinateurs, P6-acces-distance, F4-activer-acces, F11-relais, P7-notifications, P8-raccourcis, F5-code-secret
FOYER : P9-comptes, P9-1-fiche-compte, P9-2-connexions, F6-ajouter-compte, F7-mot-de-passe, F8-telephone,
  P10-presence, F9-relier-box, P11-agents-ia, F10-listes-agents, P12-extensions
CE MAC : P13-ce-mac, F12-demo
Installation : I1-maison, I1b-reprendre, I2-compte, I3-ce-mac, I4-pret
Alertes natives : A-alertes (une planche regroupant les alertes macOS)
(chaque nom + `.dc.html`)
