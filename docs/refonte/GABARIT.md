# Gabarit commun des artboards « Refonte d'Ostal Server »

Référence dessinée : `canvas/project/P1-va-bien.dc.html`. Tout ce qui suit se copie **à l'identique**
(styles inline). On ne change que la sélection de la barre latérale, l'état en tête, et le contenu
de `<main>`. Lire aussi `REGLES-ARTBOARD.md` (squelette du fichier, liens, table des noms).

## 0. Le langage visuel en dix règles

1. **Trois plans, pas plus** : fond de fenêtre `#0b151b` (bg), barre latérale et cartes `#12202a`
   (surface), survol, sélection et boutons secondaires `#192a35` (surface_alt). Traits fins
   `#2a3c47` (line). Ni ombre, ni dégradé.
2. **Texte** : 13 px partout. Titre de page 18 px / 600. Titre de carte 13 px / 600. Légendes et
   phrases d'aide 12 px en `#9aacb5` (text_secondary). Étiquettes de groupe 11 px / 600 en capitales.
   `#6a8190` (text_faint) ne sert **jamais** à du texte : seulement aux contours de contrôles.
3. **Contour de contrôle** (`control_line`) = `#6a8190`, 3:1 sur surface et sur bg : champs, cases,
   interrupteur éteint, contrôle segmenté. Les boutons secondaires gardent un trait `line` (leur
   libellé les identifie).
4. **Un seul bouton principal par écran** (fond `#0b5f86`, texte blanc, 32 px), dans l'en-tête de
   page, ou dans le pied d'une feuille quand une feuille est ouverte. Tout le reste est secondaire
   (28 px).
5. **Sélection de barre latérale** = fond surface_alt + trait de 2 px à gauche en `#5fb6de`
   (accent_text : l'accent lisible sur fond sombre ; `#0b5f86` n'y atteint que 2:1) + libellé en 600.
6. **Les états se lisent par la forme et la couleur** : ok = cercle coché vert ; attention =
   triangle orange ; erreur = cercle « ! » rouge ; neutre = anneau gris vide ; lueur = point plein
   jaune (allumé, jamais « attention »). Jamais de cercle barré. Le texte de l'état reste en couleur
   normale `#e8eef1` : seule l'icône est colorée.
7. **Cartes** : rayon 10 px, trait 1 px, en-tête de 32 px, rangées de 30 px (une ligne) ou 44 px
   (deux lignes) séparées par un trait. Une rangée qui mène ailleurs est un `<a>` entier, avec un
   chevron ; pas de bouton « Voir ».
8. **Rythme** : `<main>` a 20 px en haut, 24 px sur les côtés, 12 px entre cartes ; 14 px de marge
   intérieure horizontale dans les cartes. Largeur utile : 548 px.
9. **Boutons en bas à droite**, ordre [Annuler] [Action principale]. Un bouton destructif est à
   gauche du pied, ou seul dans sa rangée.
10. **Une erreur s'écrit sous le champ en faute**, en `#f27066` avec une icône ; le contour du
    champ passe en `#f27066`.

Tokens utilisés (thème sombre) : bg `#0b151b` · surface `#12202a` · surface_alt `#192a35` ·
line `#2a3c47` · control_line `#6a8190` · text `#e8eef1` · text_secondary `#9aacb5` ·
accent `#0b5f86` · accent_soft `#12303d` · accent_text `#5fb6de` · lueur `#ffc35a` · on_lueur `#10232d` ·
ok `#4cc07e` · warn `#f08a3c` · error `#f27066` · banner_warn `#552a12` · banner_info `#14374a`.
Hors tokens, seulement les trois pastilles de la barre de titre macOS.

Hauteurs disponibles : fenêtre 640 = barre de titre 28 + corps 612 (588 avec la bande de
démonstration). Si le contenu dépasse, agrandir la racine **et** `$preview` (ex. 780 × 860) ; ne
jamais couper.

---

## 1. Racine de la fenêtre + barre de titre

La racine est en `position: relative` (la feuille s'y pose) et en colonne.

```html
<div style="width: 780px; height: 640px; box-sizing: border-box; position: relative; display: flex; flex-direction: column; overflow: hidden; border-radius: 10px; background: #0b151b; color: #e8eef1; font-family: -apple-system, 'SF Pro Text', system-ui, sans-serif; font-size: 13px; line-height: 1.4;">

  <header style="flex: none; height: 28px; box-sizing: border-box; display: flex; align-items: center; padding: 0 10px; background: #192a35; border-bottom: 1px solid #2a3c47;">
    <div style="width: 60px; display: flex; align-items: center; gap: 8px;">
      <span style="width: 12px; height: 12px; border-radius: 50%; background: #ff5f57;"></span>
      <span style="width: 12px; height: 12px; border-radius: 50%; background: #febc2e;"></span>
      <span style="width: 12px; height: 12px; border-radius: 50%; background: #28c840;"></span>
    </div>
    <div style="flex: 1; text-align: center; font-size: 13px; font-weight: 600; color: #9aacb5;">Ostal Server</div>
    <div style="width: 60px;"></div>
  </header>

  <!-- (bande de démonstration éventuelle, § 12) -->

  <div style="flex: 1; min-height: 0; display: flex;">
    <!-- barre latérale, § 2 -->
    <main style="flex: none; width: 596px; box-sizing: border-box; display: flex; flex-direction: column; gap: 12px; padding: 20px 24px 12px 24px;">
      <!-- en-tête de page (§ 3) puis cartes (§ 4) -->
    </main>
  </div>

  <!-- (feuille éventuelle, § 14 : dernier enfant de la racine) -->
</div>
```

Installation (I1 à I4) : même racine et même barre de titre, sans barre latérale ; `<main>` fait
780 px de large.

## 2. Barre latérale

Copier le bloc `<nav>…</nav>` de `P1-va-bien.dc.html` **en entier** (13 entrées, 4 groupes, icônes).
Table des liens, à ne pas changer :

| entrée | href |
|---|---|
| état en tête | `P1-va-bien.dc.html` |
| Vue d'ensemble | `P1-va-bien.dc.html` |
| Appareils | `P2-appareils.dc.html` |
| Caméras | `P3-cameras.dc.html` |
| Historique | `P4-historique.dc.html` |
| Ordinateurs | `P5-ordinateurs.dc.html` |
| Accès à distance | `P6-acces-distance.dc.html` |
| Notifications | `P7-notifications.dc.html` |
| Raccourcis du mode | `P8-raccourcis.dc.html` |
| Comptes | `P9-comptes.dc.html` |
| Présence et box | `P10-presence.dc.html` |
| Agents IA | `P11-agents-ia.dc.html` |
| Extensions | `P12-extensions.dc.html` |
| Ce Mac | `P13-ce-mac.dc.html` |

Le libellé de P6 dans la barre est « Accès à distance » (« iPhone et accès à distance » ne tient pas
dans 184 px) ; le titre de la page P6 garde le nom long.

### Entrée normale

```html
<a href="P2-appareils.dc.html" style="display: flex; align-items: center; gap: 8px; height: 28px; padding: 0 6px 0 8px; border-left: 2px solid transparent; border-radius: 6px; color: #e8eef1; text-decoration: none; font-size: 13px;">
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #9aacb5;"><path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5"></path><path d="M9 18h6"></path><path d="M10 22h4"></path></svg>
  <span style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">Appareils</span>
</a>
```

### Entrée sélectionnée

```html
<a href="P2-appareils.dc.html" aria-current="page" style="display: flex; align-items: center; gap: 8px; height: 28px; padding: 0 6px 0 8px; border-left: 2px solid #5fb6de; border-radius: 6px; background: #192a35; color: #e8eef1; text-decoration: none; font-size: 13px; font-weight: 600;">
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #5fb6de;"><path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5"></path><path d="M9 18h6"></path><path d="M10 22h4"></path></svg>
  <span style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">Appareils</span>
</a>
```

### Règle pour changer la sélection (5 gestes, rien d'autre)

1. Sur l'entrée « Vue d'ensemble » copiée de P1 : retirer `aria-current="page"`, `background: #192a35;`
   et `font-weight: 600;` ; remettre `border-left: 2px solid transparent` ; remettre l'icône en
   `color: #9aacb5`.
2. Sur l'entrée de la page : ajouter `aria-current="page"`, `background: #192a35;`,
   `font-weight: 600;`, `border-left: 2px solid #5fb6de`, et l'icône en `color: #5fb6de`.
3. Une seule entrée sélectionnée. Une **fiche** (P3-1, P3-2, P9-1, P9-2) et une **feuille** (F…)
   gardent l'entrée de leur page parente sélectionnée.
4. L'état en tête n'est jamais « sélectionné ».
5. Ne pas toucher aux href.

### Pastilles d'alerte dans une entrée

À placer en **dernier enfant** de l'`<a>`, après le `<span>` du libellé. Une seule par entrée.

Point à regarder (triangle orange) :

```html
<svg role="img" aria-label="Un point à regarder" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="flex: none; margin-right: 2px; color: #f08a3c;"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"></path><path d="M12 9v4"></path><path d="M12 17h.01"></path></svg>
```

Erreur (Funnel actif sur P6 : cercle « ! » rouge) :

```html
<svg role="img" aria-label="À corriger" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="flex: none; margin-right: 2px; color: #f27066;"><circle cx="12" cy="12" r="10"></circle><path d="M12 8v4"></path><path d="M12 16h.01"></path></svg>
```

Agents IA allumés (point lueur ; seulement sur l'entrée Agents IA, présent dans P1) :

```html
<span title="Les agents IA sont allumés" style="flex: none; width: 8px; height: 8px; margin-right: 4px; border-radius: 50%; background: #ffc35a;"></span>
```

### État en tête (4 variantes)

Seuls l'icône et le texte changent. Le texte est le titre du résumé, 22 caractères au plus (au-delà
il est coupé par « … ») : « La maison va bien », « Chambre ne répond plus », « 2 points à regarder »,
« Serveur à l'arrêt ».

```html
<a href="P1-va-bien.dc.html" style="display: flex; align-items: center; gap: 8px; height: 36px; padding: 0 8px 0 10px; border-radius: 6px; color: #e8eef1; text-decoration: none; font-size: 13px; font-weight: 600;">
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #4cc07e;"><circle cx="12" cy="12" r="10"></circle><path d="m9 12 2 2 4-4"></path></svg>
  <span style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">La maison va bien</span>
</a>
```

- Un ou plusieurs points : remplacer le contenu du `<svg>` par le triangle (voir § 11) et
  `color: #f08a3c`. Le href reste `P1-va-bien.dc.html` dans tous les écrans (c'est l'entrée du
  prototype), sauf dans les écrans P1-un-point, P1-plusieurs-points et P1-arret, où il pointe vers
  eux-mêmes.
- Serveur à l'arrêt : cercle « ! » (§ 11) et `color: #f27066`.

### Entrée grisée (serveur à l'arrêt)

Toutes les entrées sauf Vue d'ensemble, Historique et Ce Mac. Le lien reste (prototype), le style
change :

```html
<a href="P2-appareils.dc.html" aria-disabled="true" title="Disponible quand le serveur tourne" style="display: flex; align-items: center; gap: 8px; height: 28px; padding: 0 6px 0 8px; border-left: 2px solid transparent; border-radius: 6px; color: #9aacb5; opacity: 0.55; text-decoration: none; font-size: 13px;">
  …même icône et même libellé…
</a>
```

## 3. En-tête de page

Titre, phrase d'état, **une** action principale à droite (ou aucune : retirer l'`<a>`).

```html
<div style="display: flex; align-items: center; gap: 16px; min-height: 44px; padding-bottom: 4px;">
  <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px;">
    <h1 style="margin: 0; font-size: 18px; line-height: 24px; font-weight: 600; color: #e8eef1;">Appareils</h1>
    <p style="margin: 0; font-size: 13px; line-height: 18px; color: #9aacb5;">8 appareils, tous joignables.</p>
  </div>
  <a href="F1-ajouter-appareil.dc.html" style="flex: none; display: inline-flex; align-items: center; height: 32px; box-sizing: border-box; padding: 0 14px; border-radius: 6px; background: #0b5f86; color: #ffffff; text-decoration: none; font-size: 13px; font-weight: 600; white-space: nowrap;">Ajouter un appareil…</a>
</div>
```

La phrase d'état d'un problème garde `#9aacb5` ; c'est une pastille (§ 11) devant elle, ou une carte
dédiée, qui porte la couleur.

## 4. Carte

```html
<section style="display: flex; flex-direction: column; background: #12202a; border: 1px solid #2a3c47; border-radius: 10px; overflow: hidden;">
  <div style="display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 14px;">
    <h2 style="flex: 1; margin: 0; font-size: 13px; font-weight: 600; color: #e8eef1;">Titre de la carte</h2>
    <span style="font-size: 12px; color: #9aacb5;">Valeur ou précision</span>
  </div>
  <!-- rangées (§ 5), chacune avec border-top -->
</section>
```

Carte à contenu libre (texte, contrôle segmenté, formulaire) : après l'en-tête, un seul bloc

```html
<div style="display: flex; flex-direction: column; gap: 8px; padding: 0 14px 12px 14px;">
  <p style="margin: 0; font-size: 12px; line-height: 18px; color: #9aacb5;">Phrase d'aide, une seule.</p>
</div>
```

Bandeau dans une page (avertissement `warn`, erreur) : même boîte que la carte, avec
`background: #552a12; border: 1px solid #f08a3c;` (attention) ou
`background: #12202a; border: 1px solid #f27066;` (erreur), une icône § 11 et le texte en `#e8eef1`.

## 5. Ligne de réglage (libellé / valeur / action)

Rangée de lecture avec action à droite (36 px, pour loger un bouton de 28 px) :

```html
<div style="display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 10px 0 14px; border-top: 1px solid #2a3c47; font-size: 13px;">
  <span style="flex: none; width: 140px; color: #9aacb5;">Mot de passe</span>
  <span style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: #e8eef1;">Enregistré</span>
  <button type="button" style="flex: none; height: 28px; padding: 0 12px; border-radius: 6px; background: #192a35; border: 1px solid #2a3c47; color: #e8eef1; font-family: inherit; font-size: 13px; white-space: nowrap;">Changer…</button>
</div>
```

Rangée cliquable entière (mène à une page ou à une fiche ; pas de bouton, un chevron) :

```html
<a href="P2-appareils.dc.html" style="display: flex; align-items: center; gap: 8px; height: 30px; padding: 0 12px 0 14px; border-top: 1px solid #2a3c47; color: #e8eef1; text-decoration: none; font-size: 13px;">
  <span style="flex: none; width: 140px; color: #9aacb5;">Appareils</span>
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #4cc07e;"><circle cx="12" cy="12" r="10"></circle><path d="m9 12 2 2 4-4"></path></svg>
  <span style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">8 appareils, tous joignables</span>
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #9aacb5;"><path d="m9 18 6-6-6-6"></path></svg>
</a>
```

Rangée à deux lignes (44 px : nom en 600, précision en 12 px), avec étiquette de niveau facultative
(carte « À faire ») :

```html
<div style="display: flex; align-items: center; gap: 6px; height: 44px; padding: 0 6px 0 14px; border-top: 1px solid #2a3c47;">
  <a href="F9-relier-box.dc.html" style="flex: 1; min-width: 0; display: flex; align-items: center; gap: 12px; height: 44px; color: #e8eef1; text-decoration: none;">
    <span style="flex: none; width: 82px; height: 20px; box-sizing: border-box; display: flex; align-items: center; justify-content: center; border-radius: 4px; background: #192a35; color: #9aacb5; font-size: 11px; font-weight: 600;">Suggestion</span>
    <span style="flex: 1; min-width: 0; display: flex; flex-direction: column;">
      <span style="font-size: 13px; line-height: 17px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">Relier la box de la maison</span>
      <span style="font-size: 12px; line-height: 16px; color: #9aacb5; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">Pour savoir qui est là et changer de mode tout seul.</span>
    </span>
  </a>
  <button type="button" style="flex: none; height: 28px; padding: 0 10px; border-radius: 6px; background: transparent; border: 1px solid #2a3c47; color: #9aacb5; font-family: inherit; font-size: 12px; white-space: nowrap;">Plus tard</button>
  <a href="F9-relier-box.dc.html" aria-label="Relier la box" style="flex: none; width: 28px; height: 28px; display: flex; align-items: center; justify-content: center; border-radius: 6px; color: #9aacb5; text-decoration: none;">
    <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"></path></svg>
  </a>
</div>
```

Les trois étiquettes de niveau d'« À faire » (même boîte de 82 × 20 px, seules les couleurs changent) :

| niveau | background | color | « Plus tard » |
|---|---|---|---|
| À régler | `#552a12` | `#f08a3c` | non |
| À régler (grave : Funnel, arrêt) | `#12202a` + `border: 1px solid #f27066` | `#f27066` | non |
| À terminer | `#12303d` | `#5fb6de` | non |
| Suggestion | `#192a35` | `#9aacb5` | oui |

## 6. Boutons

Un `<a>` quand le bouton mène à un autre écran, un `<button type="button">` sinon. Jamais l'un dans
l'autre. Les mêmes styles marchent sur les deux ; sur un `<a>`, ajouter
`display: inline-flex; align-items: center; box-sizing: border-box; text-decoration: none;`.

Bouton principal (un seul par écran, 32 px) :

```html
<button type="button" style="height: 32px; padding: 0 14px; border-radius: 6px; background: #0b5f86; border: 0; color: #ffffff; font-family: inherit; font-size: 13px; font-weight: 600; white-space: nowrap;">Enregistrer</button>
```
```html
<a href="F2-ajouter-camera-1.dc.html" style="display: inline-flex; align-items: center; height: 32px; box-sizing: border-box; padding: 0 14px; border-radius: 6px; background: #0b5f86; color: #ffffff; text-decoration: none; font-size: 13px; font-weight: 600; white-space: nowrap;">Ajouter une caméra…</a>
```

Bouton principal grisé (dire pourquoi à côté, en 12 px `#9aacb5`) :

```html
<button type="button" disabled style="height: 32px; padding: 0 14px; border-radius: 6px; background: #192a35; border: 1px solid #2a3c47; color: #9aacb5; font-family: inherit; font-size: 13px; font-weight: 600; white-space: nowrap;">Continuer</button>
```

Bouton secondaire (28 px dans une rangée ; 32 px dans un pied de feuille, à côté du principal) :

```html
<button type="button" style="height: 28px; padding: 0 12px; border-radius: 6px; background: #192a35; border: 1px solid #2a3c47; color: #e8eef1; font-family: inherit; font-size: 13px; white-space: nowrap;">Réessayer</button>
```
```html
<a href="P3-cameras.dc.html" style="display: inline-flex; align-items: center; height: 32px; box-sizing: border-box; padding: 0 14px; border-radius: 6px; background: #192a35; border: 1px solid #2a3c47; color: #e8eef1; text-decoration: none; font-size: 13px; white-space: nowrap;">Annuler</a>
```

Bouton destructif (Supprimer, Révoquer, Délier, Couper, Désactiver ; ouvre une alerte native →
`A-alertes.dc.html`) :

```html
<a href="A-alertes.dc.html" style="display: inline-flex; align-items: center; height: 28px; box-sizing: border-box; padding: 0 12px; border-radius: 6px; background: #192a35; border: 1px solid #2a3c47; color: #f27066; text-decoration: none; font-size: 13px; white-space: nowrap;">Supprimer cette caméra…</a>
```

Lien dans un texte : un `<a href>` nu (bleu `#5fb6de` par le helmet), sans style de bouton.

Contrôle segmenté (mode de la maison, filtres) :

```html
<div role="group" aria-label="Mode de la maison" style="display: grid; grid-template-columns: repeat(4, 1fr); height: 30px; box-sizing: border-box; border: 1px solid #6a8190; border-radius: 6px; overflow: hidden; background: #0b151b;">
  <button type="button" aria-pressed="true" style="margin: 0; padding: 0; border: 0; background: #ffc35a; color: #10232d; font-family: inherit; font-size: 13px; font-weight: 600;">Présent</button>
  <button type="button" aria-pressed="false" style="margin: 0; padding: 0; border: 0; border-left: 1px solid #2a3c47; background: transparent; color: #e8eef1; font-family: inherit; font-size: 13px;">Absent</button>
  <button type="button" aria-pressed="false" style="margin: 0; padding: 0; border: 0; border-left: 1px solid #2a3c47; background: transparent; color: #e8eef1; font-family: inherit; font-size: 13px;">Nuit</button>
  <button type="button" aria-pressed="false" style="margin: 0; padding: 0; border: 0; border-left: 1px solid #2a3c47; background: transparent; color: #e8eef1; font-family: inherit; font-size: 13px;">Vacances</button>
</div>
```

Segment choisi : `#ffc35a` / `#10232d` **seulement pour le mode Présent**. Pour Absent, Nuit,
Vacances et tout autre contrôle segmenté, le segment choisi est `background: #0b5f86; color: #ffffff`.

## 7. Champ avec libellé, aide et erreur

Champ normal (30 px, contour `#6a8190`) :

```html
<div style="display: flex; flex-direction: column; gap: 4px;">
  <label for="cam-nom" style="font-size: 13px; font-weight: 600; color: #e8eef1;">Nom de la caméra</label>
  <input id="cam-nom" type="text" value="Garage" style="height: 30px; box-sizing: border-box; padding: 0 8px; border-radius: 6px; background: #0b151b; border: 1px solid #6a8190; color: #e8eef1; font-family: inherit; font-size: 13px;">
  <span style="font-size: 12px; line-height: 16px; color: #9aacb5;">Exemple : Entrée, Jardin, Garage.</span>
</div>
```

Champ en faute (contour rouge de 1 px + message avec icône, sous le champ) :

```html
<div style="display: flex; flex-direction: column; gap: 4px;">
  <label for="cam-adresse" style="font-size: 13px; font-weight: 600; color: #e8eef1;">Adresse vidéo</label>
  <input id="cam-adresse" type="text" value="rtsp://192.168.1" aria-invalid="true" aria-describedby="cam-adresse-err" style="height: 30px; box-sizing: border-box; padding: 0 8px; border-radius: 6px; background: #0b151b; border: 1px solid #f27066; color: #e8eef1; font-family: inherit; font-size: 13px;">
  <span id="cam-adresse-err" style="display: flex; align-items: center; gap: 6px; font-size: 12px; line-height: 16px; color: #f27066;">
    <svg aria-hidden="true" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="flex: none;"><circle cx="12" cy="12" r="10"></circle><path d="M12 8v4"></path><path d="M12 16h.01"></path></svg>
    <span>L'adresse est incomplète : il manque le chemin après l'adresse IP.</span>
  </span>
</div>
```

Champ ayant le focus : `border: 2px solid #5fb6de` (et `padding: 0 7px`). Mot de passe :
`type="password" value="••••••••"`. Liste déroulante : même boîte que le champ, avec un
chevron bas à droite. Champs empilés : `gap: 12px` entre deux blocs.

## 8. Case à cocher et interrupteur

Case cochée, puis case vide (16 px, contour `#6a8190`) :

```html
<label style="display: flex; align-items: center; gap: 8px; min-height: 28px; font-size: 13px; color: #e8eef1;">
  <span style="position: relative; flex: none; width: 16px; height: 16px;">
    <input type="checkbox" checked style="position: absolute; inset: 0; margin: 0; opacity: 0;">
    <span aria-hidden="true" style="position: absolute; inset: 0; box-sizing: border-box; display: flex; align-items: center; justify-content: center; border-radius: 4px; background: #0b5f86; border: 1px solid #5fb6de; color: #ffffff;">
      <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"></path></svg>
    </span>
  </span>
  <span>Lancer Ostal Server à l'ouverture de session</span>
</label>
```
```html
<label style="display: flex; align-items: center; gap: 8px; min-height: 28px; font-size: 13px; color: #e8eef1;">
  <span style="position: relative; flex: none; width: 16px; height: 16px;">
    <input type="checkbox" style="position: absolute; inset: 0; margin: 0; opacity: 0;">
    <span aria-hidden="true" style="position: absolute; inset: 0; box-sizing: border-box; border-radius: 4px; background: #0b151b; border: 1px solid #6a8190;"></span>
  </span>
  <span>Je veux bien remplacer la maison actuelle</span>
</label>
```

Interrupteur allumé, puis éteint (36 × 20 px ; le mot « Allumé » / « Éteint » est toujours écrit) :

```html
<div style="display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 14px; border-top: 1px solid #2a3c47; font-size: 13px;">
  <span style="flex: 1; color: #e8eef1;">Envoyer les notifications</span>
  <span style="color: #9aacb5;">Allumé</span>
  <button type="button" role="switch" aria-checked="true" aria-label="Envoyer les notifications" style="flex: none; width: 36px; height: 20px; box-sizing: border-box; padding: 2px; display: flex; justify-content: flex-end; align-items: center; border-radius: 10px; background: #0b5f86; border: 1px solid #5fb6de;">
    <span style="width: 14px; height: 14px; border-radius: 50%; background: #ffffff;"></span>
  </button>
</div>
```
```html
<div style="display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 14px; border-top: 1px solid #2a3c47; font-size: 13px;">
  <span style="flex: 1; color: #e8eef1;">Changer le mode selon la présence</span>
  <span style="color: #9aacb5;">Éteint</span>
  <button type="button" role="switch" aria-checked="false" aria-label="Changer le mode selon la présence" style="flex: none; width: 36px; height: 20px; box-sizing: border-box; padding: 2px; display: flex; justify-content: flex-start; align-items: center; border-radius: 10px; background: #0b151b; border: 1px solid #6a8190;">
    <span style="width: 14px; height: 14px; border-radius: 50%; background: #9aacb5;"></span>
  </button>
</div>
```

Le grand interrupteur d'Agents IA (P11) est le même, allumé ; seul le point d'état à côté passe en
lueur.

## 9. Pied de notice de page

Dernier enfant de `<main>`, poussé en bas par `margin-top: auto`. Succès (une ligne) :

```html
<div role="status" style="margin-top: auto; display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 8px 0 12px; border-radius: 6px; background: #12202a; border: 1px solid #2a3c47; font-size: 13px; color: #e8eef1;">
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #4cc07e;"><circle cx="12" cy="12" r="10"></circle><path d="m9 12 2 2 4-4"></path></svg>
  <span style="flex: 1;">La caméra « Garage » est enregistrée.</span>
</div>
```

Erreur : `border: 1px solid #f27066`, icône cercle « ! » en `#f27066`, puis un bouton secondaire
[Réessayer] et un bouton fermer de 28 × 28 px (icône ✕ : `<path d="M18 6 6 18"></path><path d="m6 6 12 12"></path>`, `aria-label="Fermer"`).

## 10. En-tête de fiche « ‹ Parent  Nom »

Remplace l'en-tête de page dans une fiche (P3-1, P3-2, P9-1, P9-2). L'entrée parente reste
sélectionnée dans la barre latérale.

```html
<div style="display: flex; align-items: center; gap: 16px; min-height: 44px; padding-bottom: 4px;">
  <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px;">
    <div style="display: flex; align-items: center; gap: 10px;">
      <a href="P3-cameras.dc.html" style="display: inline-flex; align-items: center; gap: 2px; height: 28px; margin-left: -6px; padding: 0 8px 0 4px; border-radius: 6px; color: #5fb6de; text-decoration: none; font-size: 13px;">
        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none;"><path d="m15 18-6-6 6-6"></path></svg>
        <span>Caméras</span>
      </a>
      <h1 style="margin: 0; font-size: 18px; line-height: 24px; font-weight: 600; color: #e8eef1;">Garage</h1>
    </div>
    <p style="margin: 0; font-size: 13px; line-height: 18px; color: #9aacb5;">En service, dehors.</p>
  </div>
  <!-- action principale de la fiche, s'il y en a une hors du pied (même bouton qu'au § 3) -->
</div>
```

Pied fixe d'une fiche modifiable (dernier enfant de `<main>`) : destructif à gauche, [Annuler les
changements] [Enregistrer] à droite.

```html
<div style="margin-top: auto; display: flex; align-items: center; gap: 8px; padding-top: 12px; border-top: 1px solid #2a3c47;">
  <a href="A-alertes.dc.html" style="display: inline-flex; align-items: center; height: 32px; box-sizing: border-box; padding: 0 14px; border-radius: 6px; background: #192a35; border: 1px solid #2a3c47; color: #f27066; text-decoration: none; font-size: 13px; white-space: nowrap;">Supprimer cette caméra…</a>
  <span style="flex: 1;"></span>
  <a href="P3-cameras.dc.html" style="display: inline-flex; align-items: center; height: 32px; box-sizing: border-box; padding: 0 14px; border-radius: 6px; background: #192a35; border: 1px solid #2a3c47; color: #e8eef1; text-decoration: none; font-size: 13px; white-space: nowrap;">Annuler les changements</a>
  <a href="P3-cameras.dc.html" style="display: inline-flex; align-items: center; height: 32px; box-sizing: border-box; padding: 0 14px; border-radius: 6px; background: #0b5f86; color: #ffffff; text-decoration: none; font-size: 13px; font-weight: 600; white-space: nowrap;">Enregistrer</a>
</div>
```

## 11. Pastilles d'état (icône de 16 px + texte en couleur normale)

Toujours `display: flex; align-items: center; gap: 8px;` autour, texte en `#e8eef1`.

OK :

```html
<span style="display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: #e8eef1;">
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #4cc07e;"><circle cx="12" cy="12" r="10"></circle><path d="m9 12 2 2 4-4"></path></svg>
  <span>8 appareils, tous joignables</span>
</span>
```

Attention (à regarder ; triangle, plus jamais de cercle barré) :

```html
<span style="display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: #e8eef1;">
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #f08a3c;"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"></path><path d="M12 9v4"></path><path d="M12 17h.01"></path></svg>
  <span>Garage ne répond plus depuis 2 h</span>
</span>
```

Erreur (arrêt, Funnel actif) :

```html
<span style="display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: #e8eef1;">
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #f27066;"><circle cx="12" cy="12" r="10"></circle><path d="M12 8v4"></path><path d="M12 16h.01"></path></svg>
  <span>Le serveur est à l'arrêt</span>
</span>
```

Neutre (pas configuré, pas reliée, à terminer, facultatif : ce n'est pas une panne) :

```html
<span style="display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: #e8eef1;">
  <span style="flex: none; width: 16px; height: 16px; display: flex; align-items: center; justify-content: center;"><span style="width: 10px; height: 10px; box-sizing: border-box; border-radius: 50%; border: 1.75px solid #9aacb5;"></span></span>
  <span>Box pas reliée</span>
</span>
```

Lueur (allumé : agents IA allumés, mode Présent ; jamais « attention ») :

```html
<span style="display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: #e8eef1;">
  <span style="flex: none; width: 16px; height: 16px; display: flex; align-items: center; justify-content: center;"><span style="width: 8px; height: 8px; border-radius: 50%; background: #ffc35a;"></span></span>
  <span>Allumés · 2 agents</span>
</span>
```

En cours (essai, test, démarrage : pas d'animation, un anneau entamé) :

```html
<span style="display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: #9aacb5;">
  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #5fb6de;"><path d="M21 12a9 9 0 1 1-6.219-8.56"></path></svg>
  <span>Essai en cours…</span>
</span>
```

## 12. Bande de démonstration (24 px)

Entre la barre de titre et le corps (le corps passe à 588 px de haut). Sur **tous** les écrans d'un
parcours en démonstration, ou sur aucun.

```html
<div style="flex: none; height: 24px; box-sizing: border-box; display: flex; align-items: center; gap: 12px; padding: 0 10px 0 12px; background: #14374a; border-bottom: 1px solid #2a3c47; font-size: 12px; color: #e8eef1;">
  <span style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">Démonstration · appareils simulés</span>
  <a href="F12-demo.dc.html" style="color: #e8eef1; text-decoration: underline; font-size: 12px;">Accès…</a>
  <button type="button" style="margin: 0; padding: 0; border: 0; background: transparent; color: #e8eef1; text-decoration: underline; font-family: inherit; font-size: 12px;">Quitter la démonstration</button>
</div>
```

(La bande ne fait que 24 px : c'est la seule exception à la règle des cibles de 28 px, comme une
barre d'état.)

## 13. Icônes

Toujours ce gabarit ; ne changer que le contenu et la couleur :

```html
<svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; color: #9aacb5;">…</svg>
```

| icône | contenu |
|---|---|
| chevron droit | `<path d="m9 18 6-6-6-6"></path>` |
| chevron gauche | `<path d="m15 18-6-6 6-6"></path>` |
| chevron bas | `<path d="m6 9 6 6 6-6"></path>` |
| coche | `<path d="M20 6 9 17l-5-5"></path>` |
| fermer | `<path d="M18 6 6 18"></path><path d="m6 6 12 12"></path>` |
| plus | `<path d="M5 12h14"></path><path d="M12 5v14"></path>` |
| copier | `<rect x="8" y="8" width="14" height="14" rx="2" ry="2"></rect><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"></path>` |
| lien externe | `<path d="M15 3h6v6"></path><path d="M10 14 21 3"></path><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"></path>` |
| recherche | `<circle cx="11" cy="11" r="8"></circle><path d="m21 21-4.3-4.3"></path>` |
| ok | `<circle cx="12" cy="12" r="10"></circle><path d="m9 12 2 2 4-4"></path>` |
| attention | `<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"></path><path d="M12 9v4"></path><path d="M12 17h.01"></path>` |
| erreur | `<circle cx="12" cy="12" r="10"></circle><path d="M12 8v4"></path><path d="M12 16h.01"></path>` |
| en cours | `<path d="M21 12a9 9 0 1 1-6.219-8.56"></path>` |

Les 13 icônes de la barre latérale sont dans `P1-va-bien.dc.html` (maison, ampoule, caméra,
historique, ordinateur portable, téléphone, cloche, éclair, personnes, routeur, robot, blocs, écran).

## 14. Feuille complète

Fichier d'une feuille (F…) = **la page d'origine copiée en entier** (barre de titre, barre latérale
avec l'entrée parente sélectionnée, `<main>` de la page), plus ce bloc en **dernier enfant de la
racine**. Le voile couvre toute la fenêtre sous la barre de titre (`top: 28px` ; `52px` avec la
bande de démonstration) : la page se devine derrière mais n'est plus cliquable.

- Panneau de 520 px, centré, à 40 px du haut du voile, hauteur selon le contenu (460 px au plus ;
  au-delà, agrandir la racine et `$preview`).
- « Étape n sur m » seulement si la feuille a plusieurs étapes.
- Pied fixe : [Annuler] puis **le** bouton principal, à droite. Un lien d'aide ou « Précédent » va à
  gauche du pied.
- **« Annuler » = `<a href>` vers la page d'origine** (ici `P3-cameras.dc.html`). « Terminé »,
  « Fermer », « Enregistrer », « Ajouter » aussi, sauf si l'action mène à l'étape suivante
  (`F2-ajouter-camera-2.dc.html`).
- L'erreur de la feuille s'affiche **dans la feuille**, au-dessus du pied ; l'erreur d'un champ,
  sous le champ (§ 7). Jamais dans le pied de notice de la page.
- Pas de ✕ dans le titre : une feuille ne se ferme que par ses boutons.

```html
<div style="position: absolute; left: 0; right: 0; top: 28px; bottom: 0; display: flex; justify-content: center; align-items: flex-start; padding-top: 40px; box-sizing: border-box; background: rgba(11, 21, 27, 0.78);">
  <div role="dialog" aria-modal="true" aria-labelledby="feuille-titre" style="width: 520px; box-sizing: border-box; display: flex; flex-direction: column; background: #12202a; border: 1px solid #6a8190; border-radius: 10px; overflow: hidden;">

    <div style="display: flex; align-items: baseline; gap: 12px; padding: 16px 20px 12px 20px;">
      <h2 id="feuille-titre" style="flex: 1; margin: 0; font-size: 15px; line-height: 20px; font-weight: 600; color: #e8eef1;">Ajouter une caméra</h2>
      <span style="font-size: 12px; color: #9aacb5;">Étape 1 sur 2</span>
    </div>

    <div style="display: flex; flex-direction: column; gap: 12px; padding: 4px 20px 16px 20px;">
      <p style="margin: 0; font-size: 13px; line-height: 18px; color: #9aacb5;">Donnez l'adresse vidéo de la caméra. Ostal la teste avant de continuer.</p>

      <div style="display: flex; flex-direction: column; gap: 4px;">
        <label for="f-nom" style="font-size: 13px; font-weight: 600; color: #e8eef1;">Nom de la caméra</label>
        <input id="f-nom" type="text" value="Jardin" style="height: 30px; box-sizing: border-box; padding: 0 8px; border-radius: 6px; background: #0b151b; border: 1px solid #6a8190; color: #e8eef1; font-family: inherit; font-size: 13px;">
      </div>

      <div style="display: flex; flex-direction: column; gap: 4px;">
        <label for="f-adresse" style="font-size: 13px; font-weight: 600; color: #e8eef1;">Adresse vidéo</label>
        <input id="f-adresse" type="text" value="rtsp://192.168.1.52/flux1" style="height: 30px; box-sizing: border-box; padding: 0 8px; border-radius: 6px; background: #0b151b; border: 1px solid #6a8190; color: #e8eef1; font-family: inherit; font-size: 13px;">
        <span style="font-size: 12px; line-height: 16px; color: #9aacb5;">Exemple : rtsp://192.168.1.50/stream1 · <a href="F2-ajouter-camera-1.dc.html">Où trouver l'adresse de ma caméra ?</a></span>
      </div>

      <!-- Erreur de la feuille : seulement quand il y en a une -->
      <div role="alert" style="display: flex; align-items: flex-start; gap: 8px; padding: 8px 10px; border-radius: 6px; background: #0b151b; border: 1px solid #f27066; font-size: 13px; line-height: 18px; color: #e8eef1;">
        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" style="flex: none; margin-top: 1px; color: #f27066;"><circle cx="12" cy="12" r="10"></circle><path d="M12 8v4"></path><path d="M12 16h.01"></path></svg>
        <span style="flex: 1;">La caméra n'a pas répondu. Vérifiez qu'elle est allumée et sur le réseau de la maison.</span>
      </div>
    </div>

    <div style="display: flex; align-items: center; gap: 8px; padding: 12px 20px; border-top: 1px solid #2a3c47; background: #12202a;">
      <span style="flex: 1;"></span>
      <a href="P3-cameras.dc.html" style="display: inline-flex; align-items: center; height: 32px; box-sizing: border-box; padding: 0 14px; border-radius: 6px; background: #192a35; border: 1px solid #2a3c47; color: #e8eef1; text-decoration: none; font-size: 13px; white-space: nowrap;">Annuler</a>
      <a href="F2-ajouter-camera-2.dc.html" style="display: inline-flex; align-items: center; height: 32px; box-sizing: border-box; padding: 0 14px; border-radius: 6px; background: #0b5f86; color: #ffffff; text-decoration: none; font-size: 13px; font-weight: 600; white-space: nowrap;">Tester et continuer</a>
    </div>
  </div>
</div>
```

Quand une feuille est ouverte, le bouton principal de l'en-tête de la page derrière reste dessiné
tel quel (il est sous le voile) : le seul bouton principal actif est celui de la feuille.

## 15. Avant de rendre un écran

- La barre de titre et la `<nav>` sont identiques à P1, à la sélection et aux pastilles près.
- Un seul bouton principal visible (hors voile).
- Tout ce qui mène ailleurs est un `<a href>` vers un nom de la table de `REGLES-ARTBOARD.md`.
- Aucun texte en `#6a8190` ; tout champ, case et interrupteur a un contour `#6a8190` (ou `#5fb6de`
  allumé, `#f27066` en faute).
- Les couleurs d'état ne portent que sur l'icône, l'étiquette de niveau ou un contour ; le texte
  reste `#e8eef1` ou `#9aacb5`.
- Rien n'est coupé : sinon agrandir la hauteur de la racine et de `$preview`.
