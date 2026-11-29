# Audit de l'app de bureau « Ostal » (v2.1.0-beta.6)

Base : lecture de `crates/client/src/ui/` et captures de l'app branchée sur un serveur de
démonstration isolé (127.0.0.1:18443, HOME factice), thème sombre, 1280 × 800 : `captures/`.
Détail élément par élément (textes exacts, états, gestes cachés) : `inventaire-appareils.md`,
`inventaire-plan.md`, `inventaire-cameras.md`.

Usage visé : ouvrir, voir, allumer ou éteindre, fermer.

Verdicts : **G** garder, **R** raccourcir, **D** déplacer, **X** retirer.

## 0. Constats

1. **La fenêtre est immense** : 1280 × 800, et c'est aussi le minimum. Impossible de la poser dans
   un coin.
2. **158 px de cadre permanent** (20 % de la hauteur), sans la barre de titre (28 px) : barre du haut
   52, phrase d'état 36, onglets 42, journal 28. Le premier appareil commence à environ 205 px du haut.
3. **La place dit peu** : « La maison va bien. » occupe 36 px quand tout va bien ; l'adresse du
   serveur et sa version sont affichées en permanence ; le journal technique aussi.
4. **Le rare est au premier plan** : « + Ajouter » (bouton principal), Automatisations (onglet),
   « Modifier le plan », « Oublier », « Effacer l'historique ».
5. **Des gestes quotidiens sont cachés ou longs** : une prise se bascule en deux clics (fiche puis
   interrupteur) ; clic droit = même chose que clic sur « ⋯ ».
6. **Barre de menus incomplète** : pas de Réglages (⌘,), de Présentation, d'Aide, de « Fermer »
   (⌘W), de « Rétablir » ; aucun raccourci de navigation ; aucun menu contextuel.
7. **Textes longs** : jusqu'à 3 phrases dans les états vides, d'erreur et d'aide.
8. **Mots d'avant le lexique** : « injoignable », « appairer », « Automatisations », « Oublier »,
   « flux », « Activé », « relevé ».

## 1. Cadre commun (toutes les vues)

| Élément | Place | Verdict | Pourquoi |
|---|---|---|---|
| Barre de titre « Ostal » | 28 px | R | fusionner avec la barre d'outils |
| Logo + « Ostal » | ~110 px de large | X | le nom est déjà dans le Dock et la barre de menus |
| Pastille « Mode : Présent ▾ » | barre 52 | G, R | geste fréquent ; « Présent ▾ » suffit |
| Présence (« À la maison : … ») | 2 à 3 lignes dans la barre | D | dans le menu du mode |
| « ● adresse · version » | ~190 px | D | Réglages › Serveur |
| « + Ajouter » (bouton principal) | ~75 px | D | rare : Fichier ⌘N, état vide |
| « Appairage en cours… » | barre | D | dans la feuille d'ajout ; rappel dans la barre seulement pendant l'ajout |
| Phrase d'état, tout va bien | 36 px | X | l'absence d'alerte suffit |
| Phrase d'état, à regarder | 36 px | G, R | « Garage ne répond plus · Voir » |
| Onglets (5) | 42 px | D, R | 3 vues dans la barre d'outils |
| Alertes « ⚠ Plan non enregistré » | onglets | D | bandeau dans la vue concernée ; un triangle dans la barre ailleurs |
| Bandeau d'erreur | ~40 px quand présent | R | posé par-dessus le bas, sans décaler la page |
| Journal replié | 28 px | D | Fenêtre › Journal |
| Notifications internes (toasts) | 296 px, par-dessus | G | n'apparaissent que sur événement |
| Barre de menus : Ostal, Fichier, Édition, Fenêtre | hors fenêtre | à compléter | voir `archi.md` |
| Marges de page 24 × 16 | | R | 14 × 12 |

## 2. Appareils (`captures/appareils.png`)

| Élément | Place | Verdict | Pourquoi |
|---|---|---|---|
| Tuile 192 × 112 | 1 information utile pour 21 500 px² | R | rangée-tuile d'environ 176 × 52 |
| « ⋯ » sur chaque tuile | 28 × 28, toujours visible | D | au survol et au focus ; clic droit ; menu Appareil |
| En-tête de pièce : nom | 30 px | R | 20 px |
| Étage (« Rez-de-chaussée ») | répété à chaque pièce | X | l'étage se lit sur le plan ; en info-bulle |
| Pastille de température de pièce | ~50 px | G | un clic ouvre Températures |
| « via TaHoma (démo) » sur chaque volet | 1 ligne par tuile | D | fiche |
| « (démo) » et noms coupés | | G | contenu de la démo ; nom sur 1 ligne, complet en info-bulle |
| Tuile du pont « 3 appareils » | 192 × 56 | D | menu Présentation › Ponts, et fiche d'un appareil du pont |
| « 21,8 °C · 46 % » | | G | |
| « 19,2 °C · pile faible » | | G | |
| Volet « ▲ ▼ » sans position | | R | « Volet » ; commandes au clic droit et au survol |
| Prise : clic = fiche | 2 clics pour couper | à changer | interrupteur sur la tuile |
| État vide (2 phrases) | | R | « Aucun appareil » + bouton « Ajouter un appareil… » |

## 3. Fiche d'un appareil (`captures/fiche-*.png`)

Panneau fixe de 360 px, soit 28 % de la largeur.

| Élément | Verdict | Pourquoi |
|---|---|---|
| Nom, pièce, icône | G, R | une ligne et demie |
| Bouton « Fermer » | R | « × » + Échap + ⌘I |
| « Allumer ou éteindre » à côté de l'interrupteur | X | l'interrupteur et l'état suffisent |
| Valeur en grand | G | |
| Humidité, « Mesure reçue il y a… » | R | humidité à côté de la valeur ; date seulement si ancienne (> 10 min) |
| Périodes 15 min / 1 h / 24 h / 7 jours | G, R | contrôle segmenté ; « 7 j » |
| « Min · Max · Moyenne », énergie estimée, nombre de points | R | min et max sur une ligne ; le reste au survol |
| Courbe 200 à 240 px | R | 130 px |
| « Exporter en CSV » | D | menu Appareil et clic droit |
| « Derniers changements » (12 lignes) | R | 4 lignes puis « Plus… » |
| Notes « Volet Somfy (RTS)… » (3 phrases) | R | « État d'après le dernier ordre d'Ostal. » |
| Curseur « Aller à cette position » + aide | R | curseur qui agit au relâchement, sans bouton ni aide |
| « Reconnecter » | D | seulement quand il ne répond plus ; sinon menu |
| « Nom et icône », « Effacer l'historique », « Oublier » | D | menu Appareil et clic droit |
| « Infos techniques » | D | feuille « Informations techniques… » du menu Appareil |
| Bandeau injoignable (3 lignes) | R | « Ne répond plus depuis 18:02 » + « Réessayer » |

## 4. Plan (`captures/plan.png`, `plan-modifier.png`)

| Élément | Place | Verdict | Pourquoi |
|---|---|---|---|
| Barre d'outils du plan | ~50 px | X | étages posés sur le plan ; le reste en menus |
| Étages | | G | segmenté en bas à gauche, seulement s'il y en a 2 |
| « ✏ Modifier le plan » | | D | Présentation ⌘E et clic droit |
| « Recentrer » | | D | Présentation ⌘0 et double-clic |
| Légende des températures | 280 × 22 | X | la température est écrite dans la pièce |
| Noms et valeurs sous chaque objet | | G, R | valeur seule ; nom au survol |
| Modifier : 2 rangées d'outils | ~80 px | R | une barre de 36 px |
| Modifier : colonne 250 px | | G, R | 200 px |
| Modifier : paragraphe d'aide (6 lignes) | | X | menu Aide ; info-bulles |
| Modifier : « Nom de l'étage », « Supprimer l'étage » | | D | clic droit sur l'étage |
| Suppression d'une pièce sans annulation | | à corriger | ⌘Z |
| Fenêtre flottante de direct | 480 × 300 | X | ouvre la caméra en grand, comme dans Caméras |
| État vide (2 phrases) | | R | « Plan vide » + « Dessiner le plan » |

## 5. Caméras (`captures/cameras.png`, `camera.png`)

| Élément | Place | Verdict | Pourquoi |
|---|---|---|---|
| Panneau « Événements » permanent | 360 px (28 %) | D | affiché à la demande (⌥⌘E) |
| « Actualiser » | | D | ⌘R ; la liste se met à jour seule |
| « Détection absente en démo » / « N caméras analysées » | 1 ligne | R | seulement si la détection est suspendue ou absente |
| Nom et pièce sous la vignette | 26 px | R | posés sur l'image |
| « injoignable » (pastille + texte dans l'image) | doublon | R | une fois, dans l'image |
| Caméra en grand : « ‹ Mosaïque », nom, pièce | 30 px | G, R | « ‹ » dans la barre ; Échap |
| « Qualité : Fluide / Haute » | | D | Présentation et clic droit (« Qualité haute ») |
| « H264 · 1920×1080 » | | D | info-bulle |
| Texte d'erreur (2 lignes) répété sous l'image | | R | « Ne répond plus depuis hier 23:54 » |

## 6. Températures (`captures/temperatures.png`)

| Élément | Verdict | Pourquoi |
|---|---|---|
| Onglet dédié | D | on y va en cliquant une température, ou ⌘4 |
| Valeurs par pièce (légende cliquable) | G, R | puces d'une ligne |
| « min · max » sous chaque valeur | D | au survol |
| Périodes | G, R | « 1 h · 24 h · 7 j » |
| Graphique | G | |

## 7. Automatisations (`captures/automatisations.png`)

Écran de réglage, utilisé rarement : il sort de la navigation quotidienne.

| Élément | Verdict | Pourquoi |
|---|---|---|
| Onglet | D | fenêtre « Automatismes » (⌥⌘A) |
| « + Nouvelle règle » + « Les règles s'exécutent sur le serveur… » | R | « + » en bas de liste ; phrase retirée |
| Carte de règle (≈ 98 px : nom, phrase, dernière exécution) | R | 2 lignes ; la phrase seule dans l'éditeur ; échec signalé par un triangle |
| « Essayer maintenant », « Supprimer » | D | « Essayer » reste ; « Supprimer » au clic droit et ⌫ |
| « Activée » | R | interrupteur seul |
| Aide des variables (3 lignes) | D | bouton « ? » et info-bulle des champs |
| Barre « Dernière exécution » + « Historique ▸ » | D | historique à la demande, dans la fenêtre |
| Brouillon, conflit, test | G | états à garder |

## 8. Connexion, liaison perdue, données, connexions

| Écran | Constat | Verdict |
|---|---|---|
| Connexion | carte 420 px ; titre « Maison », 2 sous-titres, « ✓ Serveur trouvé » en double, 2 phrases de réassurance | R : un titre, le serveur, identifiant, mot de passe |
| Certificat (3 états) | longs paragraphes, « empreinte SHA-256 » | R : « code de vérification » ; détail replié |
| Liaison perdue (`captures/perdue.png`) | titre répété 2 fois, 4 phrases | R : titre, 1 phrase, 2 boutons |
| Ajouter (`captures/ajouter.png`) | bouton « × » ; « Appairer » | R : feuille avec « Annuler » / « Ajouter » |
| Données (export / import) | carte « Données » sur voile | R : feuilles et alertes natives |
| Mes connexions | page cachée derrière Fichier, qui remplace les onglets | D : Réglages › Connexions |
| « Comment ce Mac joint la maison » | carte sous la liste | D : Réglages › Serveur |
| « Se déconnecter » | sans confirmation | G, avec alerte |

## 9. Oublis à éviter dans la refonte

Fonctions peu visibles qui doivent toutes garder un chemin : copier l'adresse ; changer de serveur
(en gardant ou non la session) ; adresse à distance ; approbation et changement de certificat ;
versions incompatibles ; export CSV ; effacer l'historique ; oublier un appareil ; nom et icône ;
appareils d'un pont ; type Porte / Fenêtre et volet rattaché sur le plan ; champ des caméras
(orientation, ouverture, portée, forme) ; décors du plan ; étages ; 7 déclencheurs, 5 conditions,
6 actions, jours, délai ; test d'une règle ; brouillon refusé, conflit, coupure ; question à la
fermeture ; clips (lire, boucle, ouvrir dans QuickTime) ; descriptions par IA ; sauvegarde et
reprise avec remplacement d'identité ; couper une connexion.
