# Architecture de l'app web Ostal sur iPhone (PWA)

Statut : **proposition de conception**, aucun code touché. Sources : `audit.md` (renvois « M-xx ») et
`inventaire.md` (renvois « § ») de ce dossier, la refonte de l'app de bureau (`docs/refonte-app/archi.md`,
branche `claude/refonte-app-e72f4e`), le lexique validé du 28/11/2026, `design/tokens.json`.
Les maquettes sont décrites dans `GABARIT-MOBILE.md` ; les deux planches de référence sont
`canvas/project/Mob-Maison.dc.html` et `Mob-Temperatures.dc.html`. Tous les px sont des cotes de maquette
(393 × 852), à vérifier sur un iPhone avant d'être pris pour une mesure.

## 0. L'essentiel

| n° | Décision | Pourquoi |
|---|---|---|
| 1 | **4 onglets : Maison · Températures · Caméras · Plan.** « Mode » sort de la barre (M-02) ; « Températures » en toutes lettres (M-03) | contrainte (b) : un toucher ; la barre ne contient plus que des vues |
| 2 | **Grand titre** par onglet, sans logo (M-07). Sur la même rangée : la **pastille de mode** à droite ; sur Maison, **« ⋯ »** (Réglages) | pas de barre vide au-dessus du titre : 52 px, pas 96 |
| 3 | **Une tuile par pièce**, une colonne pleine largeur (361 px), qui porte **tous les capteurs dans son en-tête** (pile faible, porte, humidité, puis la température en grand) et **les appareils commandables** en rangées (M-29, M-30) | contrainte (a) |
| 4 | **Rien avant la première pièce**, sauf **une ligne d'alerte** de 44 px quand il y a un point (M-28, M-26) | 0 px permanents au lieu de 250 à 625 |
| 5 | **Fiche d'appareil = feuille à la hauteur de son contenu** ; **une seule règle : toucher la rangée ouvre la fiche, le contrôle à droite commande** ; plus de chevron, plus d'appui long (M-05, M-10, C-02, C-03) | un geste, partout |
| 6 | **Réglages = une feuille en liste groupée** derrière « ⋯ » ; le contenu de poste de travail part sur le Mac (M-04, M-11) | 7 boutons × 3 lignes → 1 bouton |
| 7 | **« Plus de connexion à la maison » dès 3 s** au démarrage à froid, avec « Réessayer » ; jamais de « Chargement… » sans fin (M-01) | seul bloquant de l'audit |
| 8 | **Dynamic Type** : tout en styles de texte iOS, rien sous 12 px (sauf libellé d'onglet 10 px) (M-14) | décidé avant la grille |

Orientation de l'orchestrateur : **suivie telle quelle**. Deux affinages justifiés : (1) la nav bar à grand titre
est **fusionnée** avec la rangée des boutons (pastille et « ⋯ » sur la rangée du titre) ; (2) le lexique donne
« Plus de connexion à la maison » (pas « Le serveur ne répond pas ») : voir § 12.

## 1. Principes

1. **Le coup d'œil d'abord** : à l'ouverture, les pièces, sans rien devant, sans défiler pour une maison de 4 pièces.
2. **Un toucher pour le quotidien** : lampe, volet, prise, mode, toutes les températures.
3. **L'anormal seulement** : tout va bien = aucune phrase. Une alerte = une ligne, qui mène à la cause.
4. **L'espace coûte cher** : chaque texte, bouton, élément a été remis en cause ; rien de décoratif, pas de logo.
5. **Rien de caché** : un geste fréquent a un contrôle visible (interrupteur, bouton), la rangée ouvre la fiche, jamais un appui long seul.
6. **Le rare hors du principal** : réglages, comptes, tâches de poste de travail renvoyés au Mac en une ligne.
7. **iOS d'abord** : barre d'onglets, grands titres, feuilles à détentes, cibles de 44 pt, Dynamic Type, zones sûres.
8. **Les mots du lexique** : « Ne répond plus », « Retirer l'accès », En direct / Surveillance / Arrêtée,
   « À l'extérieur », « automatismes », « vérifié à ». « Matter » n'apparaît nulle part.

## 2. Carte de navigation

```
                   ┌────────────── barre d'onglets (toujours visible, 4 vues) ──────────────┐
                   │   Maison         Températures        Caméras           Plan            │
                   └───┬────────────────┬───────────────────┬────────────────┬──────────────┘
 Maison ─ pastille ────┼─ Mode (feuille) ◄── pastille présente sur les 4 vues, rend à la vue
 Maison ─ « ⋯ » ───────┼─ Réglages (feuille) ─ Notifications · Mon téléphone · Raccourcis et widget
 │                     │                       · Extensions · Compte (Connexions, Se déconnecter)
 ├ pastille °C ────────┘   → Températures (l'onglet, pas une page à part)
 ├ rangée d'appareil ────── Fiche (feuille à hauteur de contenu) : lampe · volet · prise · capteur · ne répond plus
 ├ pastille de capteur ──── Fiche capteur
 └ ligne d'alerte ───────── Fiche de l'appareil fautif (ou Réessayer si liaison perdue)
 Caméras ─ vignette ─ Caméra en grand (plein écran, « ‹ Caméras »)
 Caméras ─ icône Événements ─ Événements (pile « ‹ Caméras ») ─ Événement (feuille)
 Plan ─ pictogramme ─ Fiche (feuille)      Plan ─ caméra ─ onglet Caméras
 Hors barre : Connexion · Choix du téléphone · Liaison perdue (démarrage à froid) · Alertes (dialogues)
```

Règles : un second toucher sur l'onglet actif remonte en haut (M-06) ; chaque onglet garde son défilement ;
une feuille se ferme par **glisser vers le bas**, par « Fermer » (ou « Annuler ») ou en choisissant, selon
son rôle (Mode se ferme au choix, M-09). Le plein écran caméra se quitte par le geste retour du système.
Pas d'URL par onglet aujourd'hui (§ 0) : à l'implémentation, un `#hash` par onglet pour le retour système.

## 3. La coquille

- **Zones sûres** : haut 54 pt (laissé vide, aucune fausse barre d'état), bas 34 pt sous la barre d'onglets.
  En paysage : `env(safe-area-inset-left/right)` partout, y compris connexion, choix du téléphone, toasts (M-18).
- **Rangée de titre (52 pt)** : grand titre 34/700 à gauche ; à droite la pastille de mode (32 pt visibles,
  44 pt de zone) puis, sur Maison seulement, « ⋯ » (44 × 44). Au défilement, le titre se replie en titre de
  17/600 dans la même rangée (44 pt). Sur Caméras s'ajoute l'icône Événements ; sur Plan, rien d'autre.
- **Pastille de mode** : « Présent » = fond lueur `#ffc35a` texte `#10232d` ; autres modes (Absent, Nuit,
  Vacances) = fond `accent_soft`, bord 1 px `accent`, texte `accent_text`. Liaison perdue : grisée, le toucher
  ouvre quand même la feuille, qui explique « Modifiable quand la maison répond » (M-20).
- **Ligne d'alerte** : une seule, 44 pt, sous le titre, `banner_warn`, triangle warn, texte « Garage ne répond
  plus » + « Voir » ; plusieurs points : « 2 points à regarder » (lexique A2). Toujours un lien vers la cause.
- **Barre d'onglets** : 49 pt (trait haut inclus) + 34 pt ; icône 24 + libellé 10 px (seule exception à « rien
  sous 12 », valeur système d'iOS). Pas de pastille de compteur.
- **Toast / erreur de commande** : posé au-dessus de la barre d'onglets, 44 pt, jamais sur le titre (M-13, § 3.4).
- **Pas de logo** dans l'app, sauf sur la connexion (M-07) ; pas de phrase d'explication permanente.

## 4. Écrans

### 4.1 Maison (`Mob-Maison`)
- **But** : voir la maison pièce par pièce, commander lampes, volets, prises, ouvrir une fiche.
- **Contenu exact** : rangée de titre ; ligne d'alerte (si point) ; une tuile par pièce, dans l'ordre du plan
  (§ 4.6 inventaire) ; « Sans pièce » puis « Ponts » à la fin. Rien d'autre.
- **Retiré** : carte d'état « La maison va bien. » (90 px, M-28), carte Présence (80 px → feuille Mode), carte
  « Dehors » (88 px → rangée « À l'extérieur » de Températures, § 12), carte « Installer sur l'iPhone » (155 px →
  valeur « À installer » dans Réglages › Raccourcis et widget), titre « Pièces » (M-08), note « Dernières valeurs
  connues. Lu à… » (M-20), sept boutons de réglages (M-04), logotype (M-07), étage répété (M-08).
- **Démo** : Salon 140, Cuisine 140, Entrée 50, Chambre 95 : 521 pt avec les écarts et le titre (653 avant la critique C-01), sur 715 : pas de défilement.

### 4.2 Températures (`Mob-Temperatures`) : voir § 6.

### 4.3 Caméras (`Mob-Cameras`, `Mob-Camera-grand`, `Mob-Evenements`)
- **But** : voir les caméras ; ouvrir une caméra en grand ; consulter les événements.
- **Contenu** : grand titre « Caméras » ; une vignette 16:9 par caméra (361 × 203), nom et état posés sur
  l'image (En direct · Surveillance · Arrêtée), un seul flux vivant lu à la fois quand deux sont visibles ;
  icône Événements dans la rangée de titre. Caméra en grand : plein écran paysage possible, « ‹ Caméras ».
  Événements : liste de rangées de 72 pt (miniature 64 × 36, « Personne · Garage », « aujourd'hui 14:05 », gravité
  en mot et icône), 20 chargés puis « Afficher plus » ; la rangée ouvre une feuille (capture, clip, « Supprimer
  l'événement » avec confirmation).
- **Retiré** : « Éteinte en mode Présent » → « Arrêtée » (décision 2) ; 11 messages centraux de `cameras.js` ramenés
  à 4 (« Connexion… », « Reconnexion… », « Ne répond plus », « Arrêtée ») ; « flux » (R5) ; la note « Détection
  {moteur} » ; les 60 vignettes d'un coup (89 px chacune, § 12.2 audit) ; la vignette `div` cliquable sans rôle
  (M-23 : c'est un `<a>` nommé).

### 4.4 Plan (`Mob-Plan`)
- **But** : voir où sont les choses ; ouvrir la fiche d'un appareil.
- **Contenu** : plan plein cadre sous le titre ; pièces teintées par température (5 paliers) ; pictogrammes de
  zone 48 pt avec le **nom seul** (≥ 12 px ; une valeur seulement si l'état est anormal : « Pile faible », « Ne répond plus »). Le segment d'étages n'existe que s'il y a **au moins deux étages** : en haut, sous le titre (jamais au pied du cadre). La démo n'a qu'un niveau : pas de segment, le plan prend toute la hauteur.
  Un toucher sur un appareil ouvre sa fiche (feuille moyenne) ; le plan ne commande rien (§ 5 inventaire).
- **Retiré** : les 3 boutons de zoom (le pincement et le double toucher « recentrer » suffisent, ≈ 90 px, § 12.2),
  la ligne météo, la légende de 3 mots, « application de bureau » (R7). Sans plan : « Dessinez le plan sur le Mac
  pour grouper par pièce » (M-27).

### 4.5 Mode (`Mob-Mode`, feuille moyenne)
- **But** : changer le mode et voir qui est là. **Contenu** : 4 rangées de 44 pt (Présent, Absent, Nuit,
  Vacances) avec coche sur l'actif ; sous l'actif seulement, l'effet en une ligne (« Intérieures arrêtées,
  extérieures en direct ») ; au-dessus, les personnes (« Hamdi est là · Léa est partie à 17:20 »). La feuille **se
  ferme au choix** (2 touchers, pas 3).
- **Retiré** : 4 × 72 px d'explications (≈ 100 px), « Envoi… » qui grise tout (la rangée choisie porte un
  indicateur), « Mode : » devant le nom, la carte Présence (M-09, M-26).

### 4.6 Fiches d'appareil (feuille à la hauteur de son contenu)
Structure commune : poignée fonctionnelle (zone 16), barre de 52 (titre = nom 17/600, « Fermer » à droite), grande valeur
(34/700), ligne « Pièce · détail » (15), commandes en boutons de 50 pt, rangée « Informations techniques » **qui suit
directement le contenu** (12 pt plus bas ; c'est un `<button>` à chevron bas, car elle n'a pas de planche cible), « Exposé
par {pont} » en pied si besoin. **Hauteur de la feuille = bord 1 + poignée 16 + barre 52 + 4 + contenu + 16 + zone sûre 34**, posée en
bas ; plus de bande vide (C-03). Valeurs dessinées : lampe 245, volet 312, prise 308, capteur 435, muette 390.
- **Lampe** : « Allumé/Éteint » (34/700, `lueur_text`) avec, à droite sur la même ligne, l'**interrupteur** 51 × 31 (piste `lueur`) ; puissance si mesurée en ligne 2 ; plus de bouton « Éteindre/Allumer » (C-02).
- **Volet** : « Ouvert / Fermé / 35 % », trois boutons « Ouvrir · Arrêter · Fermer » (volet RTS : deux, « d'après
  le dernier ordre d'Ostal » en 13 px).
- **Prise** : interrupteur 51 × 31 sur une rangée de 44 pt « Allumée » + puissance ; pas de bouton « Allumer ».
- **Capteur** (thermomètre, porte) : valeur, humidité, pile, courbe 24 h de 140 pt avec min/max ; « Voir toutes les
  températures » (→ onglet) sur un thermomètre.
- **Ne répond plus** (`Mob-Fiche-muet`) : « Ne répond plus » (warn) + « depuis 18:02 » au-dessus de tout, **la
  cause probable** en une phrase (« Le thermomètre n'envoie plus rien : sa pile est peut-être vide ou il est trop loin
  du Mac »), **l'action** « Vérifier maintenant » (50 pt) ; plus de commandes. Panne d'ensemble : « Le Mac n'est sans
  doute plus sur le réseau de la maison : vérifiez son Wi-Fi » (texte de `tiles.js`, repris sans « IPv6 »).
- **Retiré** : appui long 500 ms (M-05), poignée décorative (M-10), « Liaison : joignable / injoignable » (R3),
  trois touchers pour la dernière communication (M-21), courbe sur les prises.

### 4.7 Réglages (`Mob-Reglages`, `Mob-Reglages-pages`, feuille grande)
Feuille **à la hauteur de son contenu** (plus une feuille grande), liste groupée iOS, **deux groupes sans titre** (C-04), rangées de
44 pt à chevron, valeur à droite :
1. Notifications (« Activées » / « Inactives »), Mon téléphone (« Léa » ou « Non attribué » ; ligne absente sans box),
   Raccourcis et widget (« À installer » ou « Installés »), Extensions (« 1 active », lecture seule).
2. « Hamdi · 2 connexions » → page Compte (Connexions ouvertes, « Retirer l'accès » par connexion ; cette connexion
   marquée) ; **Se déconnecter** (rouge) → alerte de confirmation.
3. **Pied, une phrase** (Footnote) : « Agents d'IA, journal et plan : dans l'app de bureau. »
Sous-pages (pile dans la feuille, « ‹ Réglages ») : Notifications = un interrupteur « Autoriser » + 4 cases
(Détections de caméra, Pile faible, Un appareil ne répond plus, Demande d'un agent) + « Envoyer un essai » ; Mon
téléphone = la liste de choix (`Mob-Connexion-etats`) ; Raccourcis et widget = une rangée « Installer » par élément ; « Retirer l'accès »
n'apparaît que pour un élément installé (rien de grisé), les étapes sur une seule page de 4 lignes ; Extensions = nom + Actif/Inactif + « Se règle sur le Mac ».
- **Retiré** : « Mes agents » (jeton, `.mcp.json`, commandes de terminal : poste de travail, M-11), les 10 phrases
  et 11 étapes de « Widgets et raccourcis », l'intro de 3 lignes de « Mes connexions », « jeton » (R5 : « accès »),
  « Révoquer » (« Retirer l'accès »), « Activées sur le serveur » (Actif/Inactif).

### 4.8 Connexion et états sans maison
- **Connexion** (`Mob-Connexion`) : seul écran avec logo (64 px), deux champs de 50 pt (Identifiant, Mot de passe),
  bouton principal 50 pt « Se connecter » grisé **avec sa raison** s'il manque un champ (M-22). Erreurs sous le
  champ, jamais en toast. États : `Mob-Connexion-etats` (identifiant incorrect, trop d'essais « Réessayez dans
  30 s », versions différentes, choix du téléphone avec « Choisir ce téléphone » grisé et sa raison).
- **Liaison perdue** (`Mob-Liaison-perdue`) : **après un premier état**, ligne d'alerte « Plus de connexion à la
  maison · Réessayer » (44 pt), les tuiles gardent la dernière valeur, **inertes** (interrupteurs grisés, pas de
  toast d'échec). **Au démarrage à froid** : 3 s de squelettes, puis écran « Plus de connexion à la maison » +
  « Vérifiez que le Mac serveur est allumé. » + « Réessayer » ; la reprise automatique continue (M-01, M-20).
  « Tailscale » n'est jamais écrit.

## 5. La tuile de pièce

Une `<section>` par pièce, largeur 361, rayon 12, fond `surface`, trait 1 px `line`. De haut en bas :

1. **En-tête (48 pt, `min-height`)** : nom (Headline 17/600) à gauche ; à droite la **grappe de capteurs**, dans cet ordre :
   alertes (« Pile faible » en warn : contour 1 px, texte et icône warn), porte (« Fermée » / « Ouverte » avec son icône ;
   le nom de la porte seulement s'il y en a plusieurs), humidité (« 46 % »), puis la **température de la pièce en grand**
   (Title 2 22/600) dans une **pastille teintée** (36 pt visibles, zone de 44 pt). Chaque lecture est une pastille-lien de
   44 pt de haut (32 visibles) : vers la fiche du capteur (`Mob-Fiche-capteur`), la température vers Températures.
   Teinte : le palier de `tokens.json` (temperature.stops, paliers de 2 °C) à 28 % d'opacité (`fill_alpha`) sous le
   texte en couleur `text`, pas une couleur de texte (le palier 20 en clair ferait 2,3:1). La grappe passe sur une
   **deuxième ligne** (`flex-wrap`) seulement si elle ne tient pas à côté du nom (grand texte, beaucoup de capteurs) ;
   l'en-tête grandit alors de la hauteur d'une ligne. Plus de ligne de capteurs séparée (C-01).
2. **Rangées d'appareils (44 pt + trait de 1 px)** : **une seule règle : toucher la rangée ouvre la fiche, le contrôle à
   droite commande** ; plus aucun chevron dans la tuile (C-02). La partie gauche est un `<a>` (icône 24, nom Body 17, valeur
   Subheadline 15 `text_secondary` à droite) ; le contrôle est un `<button>` ou un `<input type="checkbox" role="switch">`
   frère, **jamais dans le lien**.
   - Lampe : interrupteur 51 × 31 (piste `lueur`, éteinte `surface_alt` + bord `control_line`) dans un `<label>` de 71 × 44.
     Aucun texte « Allumé » : l'icône `lueur`, le fond et le bord de la tuile le disent.
   - Prise : valeur « 86 W » + interrupteur (piste `ok`).
   - Volet : valeur (« Ouvert », « 35 % », « Fermé ») + bouton 44 × 44 (visible 36 × 32, fond `surface_alt`, bord `line`,
     rayon 8) avec flèche vers le bas « Fermer » si ouvert, vers le haut « Ouvrir » si fermé.
   - Appareil qui ne répond plus : valeur « Ne répond plus » en warn (600), pas de contrôle ; la rangée ouvre `Mob-Fiche-muet`.
   - Aucun `<button>` ni `<input>` dans un `<a>`.
4. **Aspect de la tuile** : une lampe allumée → fond teinté lueur (`surface` mêlé à 16 % de `lueur` : `#383a32`
   sombre, `#fdf3e0` clair) et bord 1 px `lueur` ; un appareil qui ne répond plus → bord 2 px `warn` ; les deux :
   le bord warn l'emporte. L'alerte n'est jamais la couleur seule : mot et icône.

**Variantes**

| Cas | Ce qu'on voit | Hauteur |
|---|---|---|
| Salon (lampe allumée, 1 thermomètre, 1 volet) | en-tête avec « 46 % » et 21,8 °C + 2 rangées, fond lueur | 140 |
| Pièce sans capteur (Cuisine) | en-tête sans température ni capteur + rangées | 140 |
| Pièce sans appareil commandable (Entrée) | en-tête avec la pastille « Fermée », rien d'autre | 50 |
| Plusieurs thermomètres | pastille d'en-tête = **moyenne** (0,1 °C) ; une pastille nommée par thermomètre (« Salon : 21,4 °C · 46 % ») | +0 ou +44 (grappe à la ligne) |
| Deux portes | une pastille par porte avec son nom (« Fenêtre · Ouverte » en warn si ouverte) | +0 |
| Pile faible (Chambre) | pastille warn avant la température ; pas d'alerte globale, pas de bord warn | 95 |
| Ne répond plus | rangée ou pastille « Ne répond plus » warn + bord 2 px warn ; la rangée ouvre la fiche muette | + 2 |
| Thermomètre qui ne répond plus, seul | pas de température d'en-tête (pas de valeur périmée) ; pastille « Thermomètre · Ne répond plus » dans l'en-tête | 50 |
| Sans pièce | tuile « Sans pièce » : pas de température ; rangées seules ; placée avant « Ponts » | 48 + 45 n |
| Ponts | tuile « Ponts » : une rangée par pont (« 3 appareils » en valeur), lien sans contrôle | 48 + 45 n |
| Appareils d'un pont | dans leur pièce ; « Exposé par {pont} » dans la fiche | |

Ordre des rangées : par type (lampes, prises, volets : les interrupteurs groupés, comme la Cuisine de `Mob-Maison`) puis par nom ; plus de tri alphabétique mêlant capteurs et
commandes (M-30). L'étage n'est jamais écrit sur la tuile (M-08).
**Dynamic Type** : la tuile **grandit**, rien ne se tronque : nom sur plusieurs lignes, état à la ligne sous le nom
dès que le nom ne tient plus, grappe de capteurs sur une deuxième ligne dès qu'elle ne tient plus à côté du nom (planche « grand texte » : Chambre à xxxLarge, en-tête 108 au lieu de 56 ; rangées de 61, bouton de volet 52 × 60).

## 6. La page Températures

- **Rangée de titre** : « Températures » 34/700, pastille de mode. **Segment** 1 h · 24 h · 7 j (**36 pt visibles**, zone de toucher 44 pt), défaut 24 h, mémorisé (le libellé « 1 semaine » devient « 7 j », M-31).
- **Graphique** 361 × 300 : une courbe par pièce (`series_1…8`, une couleur par pièce, tirets au-delà de 8), axes à
  12 px (**nombres seuls : 24, 22, 20, 18, 16**, l'unité °C est dans le titre et la liste), point final plein. Une pièce = une courbe : la moyenne des thermomètres de la pièce.
- **Curseur** : toucher ou glisser fait apparaître une ligne verticale et une feuille d'infos de 2 lignes au-dessus
  du graphique (heure ; « Salon 21,4 °C · Chambre 19,3 °C ») ; relâcher la laisse ; VoiceOver : ajustable par
  incréments (M-23). `touch-action: pan-y` pour ne pas bloquer le défilement.
- **Liste par pièce**, groupée iOS, **une rangée de 64 pt par pièce qui a un thermomètre** : ligne 1 pastille de
  couleur + nom + température actuelle (20/600, teintée comme la tuile) ; ligne 2 « min 18,2 °C · max 23,1 °C · 46 % »
  (15). Toucher une rangée **masque ou affiche la courbe** (`aria-pressed`, pastille creuse si masquée, texte grisé).
  Une pièce dont tous les thermomètres ne répondent plus : « Ne répond plus » en warn à la place de la valeur.
- **Retiré** : tableau Capteur · Actuel · Min · Max à 4 colonnes (illisible à 361 px en Body 17), tri par identifiant,
  libellé « Nom (Pièce) », les cases à cocher de 18 px, l'infobulle muette (M-31, M-14).
- **Ajouté** : moyenne par pièce, humidité, regroupement par pièce. Aucune courbe d'humidité.

## 7. Dynamic Type, zones sûres, clair et sombre

- **Dynamic Type** : en CSS, `font: -apple-system-body` et des `rem` dérivés (Body = 1 rem = 17 px à « Large »). La
  maquette est dessinée à « Large » ; `Mob-Maison-etats` montre xxxLarge (Body 23 px). Rien ne passe sous 12 px
  (Caption 1 = 12). Les cibles sont des `min-height` : elles grandissent avec le texte. Les libellés d'onglet restent à
  10 px (iOS les plafonne aussi). À partir des tailles d'accessibilité, la pastille de mode se met sous le titre.
- **Zones sûres** : `padding-top: max(env(safe-area-inset-top), 0)` ; la barre d'onglets ajoute
  `env(safe-area-inset-bottom)` ; `viewport-fit=cover` ; manifeste : fond de lancement sombre (M-16).
- **Clair et sombre** : suit le système ; thème de référence sombre, thème clair complet dans le gabarit. Pastilles de
  température et tuile lueur calculées dans les deux thèmes. Texte `text_faint` jamais lu (2,4:1 en clair, M-17).
- **Mouvement** : transitions de 120 ms seulement hors `prefers-reduced-motion`.

## 8. Ancien → nouveau

| Aujourd'hui | Demain |
|---|---|
| Logotype 100 × 32 sur 4 vues | grand titre ; logo seulement sur la connexion |
| 5 onglets dont « Mode » qui change de nom | 4 onglets fixes ; mode = pastille |
| « Temp. » | « Températures » |
| Carte d'état (90), Présence (80), Dehors (88), Installer (158), « Pièces » | rien ; ligne d'alerte (44) si point |
| 2 colonnes de pièces, noms tronqués à 17 caractères | 1 colonne, noms entiers |
| Rangée de pièce = un thermomètre parmi les appareils | capteurs et température en grand dans l'en-tête |
| Pastille de température inerte, grise | lien vers Températures, teintée |
| Fiche par appui long de 500 ms | toucher la rangée |
| Prise : 3 touchers | interrupteur sur la rangée |
| Feuille de 80 dvh, poignée décorative, « Fermer » | feuille à hauteur de contenu, glisser, « Fermer » |
| 7 boutons de réglages au bas de Maison | « ⋯ » → liste groupée |
| « Mes agents », jeton, `.mcp.json` | « dans l'app de bureau » |
| Feuille de mode 4 × 72 px, ne se ferme pas | 4 × 44 px, se ferme au choix |
| « Chargement… » sans fin au démarrage à froid | squelettes 3 s, puis « Plus de connexion à la maison » |
| Bandeau de liaison perdue 150-190 px | ligne de 44 pt |
| « injoignable » / « Révoquer » / « jeton » / « Dehors » | « ne répond plus » / « Retirer l'accès » / « accès » / « À l'extérieur » |
| Tableau de températures 4 colonnes | liste par pièce à 2 lignes |
| Événements : 60 cartes de 89 px | 20 rangées de 72 pt |
| Plan : zoom ± et légende | pincement, double toucher |
| Se déconnecter sans confirmation | alerte « Se déconnecter » / « Annuler » |

## 9. Touchers avant et après (depuis l'app ouverte sur Maison)

| Parcours (inventaire § 12) | Avant | Après |
|---|---|---|
| Allumer une lampe | 1 | 1 |
| Allumer une prise | 3 (ligne, Allumer, Fermer) | **1** (interrupteur) |
| Ouvrir ou fermer un volet | 1 | 1 (arrêter : 1) |
| Voir la température d'une pièce | 0 + défilement | **0**, sans défilement (4 pièces tiennent) |
| Voir toutes les températures | 1 | 1 |
| Courbe d'un capteur précis | 1 à 2, courbes mêlées | 1 (onglet) + 1 (masquer les autres), ou 1 depuis la pastille de la pièce |
| Voir une caméra / en grand | 1 / 2 | 1 / 2 |
| Changer de mode | 2 (+1 pour fermer) | **2**, la feuille se ferme |
| Voir pourquoi un appareil ne répond plus | 0 le fait, 2 l'heure, jamais la cause | **1** (ligne d'alerte ou rangée) : heure, cause, action |
| Se déconnecter | 1 + long défilement | 3 (« ⋯ », « Se déconnecter », confirmer), sans défilement : **+ 2 voulus** |
| Un réglage quelconque | 1 + long défilement | 2 (« ⋯ », la ligne), sans défilement |
| Activer les notifications | 3 + défilement | 3 (« ⋯ », Notifications, interrupteur) |

Cinq parcours choisis pour la décision : prise (3 → 1), mode (3 → 2), réglages (défilement → 2), pourquoi
(sans issue → 1), voir une température (0 → 0 sans défilement). Un seul parcours s'allonge : se déconnecter, voulu.

## 10. Les deux contraintes

**(a) Une tuile par pièce avec tous les capteurs et les appareils commandables.** Chaque pièce est **une seule**
tuile (§ 5). Les capteurs ne sont plus des rangées mêlées aux lampes (M-30, § 14.1 de l'audit) : ils forment le
bloc haut de la tuile (température de pièce en grand, ligne de pastilles humidité, porte, pile faible, « ne répond
plus »). Les appareils commandables restent en rangées de 44 pt. Les 8 points « à ne pas perdre » de l'audit sont
tenus : regroupement par pièce (plan), moyenne visible sans toucher, tuile qui change d'aspect (lueur, bord warn),
valeur directe, commande d'un toucher (prise : par l'interrupteur), humidité, rangées de 44 pt, mots d'exception.

**(b) Toutes les températures, directement.** « Températures » est un **onglet** de la barre : 1 toucher depuis
n'importe quelle vue, jamais dans un sous-menu (au contraire du bureau). La pastille de pièce y mène aussi. La page
garde tout ce que l'audit veut préserver (§ 14.2) : tous les capteurs sur un graphique, période, curseur, courbes
masquables, actuel · min · max, équivalent vocal ; et gagne moyenne par pièce, regroupement par pièce, humidité.

## 11. Budget de hauteur (Maison, 393 × 852)

715 pt utiles = 852 − 54 (zone sûre haute) − 83 (barre d'onglets et zone basse). Rangée de titre 52 + marge 8 = 60 ;
tuiles 140 + 140 + 50 + 95 = 425 ; trois écarts de 12 = 36 : **521 pt** (653 avant la critique), il reste 194. Avec la ligne
d'alerte (44 + 12) et la tuile Chambre à bord 2 px (97) : 577, ça tient. Grand texte (xxxLarge) : 8 + 180 + 12 + 180 + 12 + 58 +
12 + 171 = 633 sur 655 : tout tient. Une 5e pièce passerait sous la barre : coupée par le défilement, la marge basse de 16 pt
garde la dernière tuile entière au bout de la course. Températures : 52 + 8 + 36 + 12 + 300 + 12 + 131 = 551, reste 164.
Feuilles : hauteur du contenu + 103 (bord 1, poignée 16, barre 52, 4 de tête, 16 + 34 de pied).

## 12. Points à trancher par Hamdi

1. **Lampe** : interrupteur à droite (règle unique, retenue) ou toucher toute la rangée pour basculer (plus rapide, mais la
   fiche redevient cachée).
2. **Couper la prise du frigo** : interrupteur direct ou confirmation.
3. **Météo** : une rangée « À l'extérieur » en tête de Températures si l'extension Météo est active, ou rien.
4. **Ordre des pièces** : celui du plan, ou pièces à problème d'abord.
5. **Grand titre de 34 pt** : il se replie en titre de 17 pt au défilement (comportement iOS standard, non dessiné).
