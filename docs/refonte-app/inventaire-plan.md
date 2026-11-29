# Inventaire : Plan, Températures, Automatisations (app de bureau « Ostal », egui)

Sources : `crates/client/src/ui/` (plan.rs, plan/, temperatures.rs, thermometer.rs, rules.rs, notify.rs, et ce qui les entoure : mod.rs, shell.rs, sync.rs, customize.rs, player.rs, sensors.rs), `design/tokens.json`. Lecture de code seule, rien lancé.
Notation : `{x}` = valeur variable. Une taille non indiquée = défaut egui ou taille selon le contenu.

## 0. Cadre commun

| Élément | Taille | Détail |
|---|---|---|
| Fenêtre « Ostal » | 1280 × 800 par défaut et minimum | tokens `size.window_desktop_*` |
| Barres du haut | 52 + 36 + 42 px | la dernière = onglets |
| Onglets | 42 px | « Appareils », « Plan », « Températures », « Caméras », « Automatisations » ; changer d'onglet ferme le panneau de détail ; grisés sans liaison |
| Marge de page | 24 × 16 px | fond `bg` |
| Polices | légende 11, corps 13, titre 15, heading 18, display 26 | tokens `font.size` |
| Contrôles | hauteur 24, écart vertical 6, padding bouton 10 × 3, interrupteur 26 × 14 | tokens `size` ; sans animation ni ombre |
| Thème | clair / sombre selon le système | `OSTAL_THEME=light|dark` pour les essais |
| Options de lancement | — | `--edit-plan` (Plan en mode Modifier), `--temperatures`, `--rules` |

### Liaison, chargement

| État | Ce qu'on voit |
|---|---|
| Liaison perdue / en cours | La vue entière est remplacée par un panneau (shell.rs) : « Connexion au serveur… » / « Ostal essaie de joindre {adresse}. » ou « Plus de connexion à la maison » / « Le Mac serveur est peut-être en veille ou éteint : vérifiez qu'il est allumé et qu'Ostal Server est ouvert. » / « Nouvel essai automatique dans {s} s au plus. », bouton « Changer de serveur » |
| Déconnecté, certificat changé, version incompatible | Écran de connexion |
| Chargement du plan / des règles | Aucun indicateur propre à ces écrans (document vide par défaut jusqu'à réception) |

## 1. Enregistrement (commun au plan et aux règles)

Aucun bouton « Enregistrer » pour le plan ni pour les règles : envoi automatique du document entier après 400 ms de calme ; rien ne part tant que la souris est enfoncée ; un seul envoi en vol. À la fermeture de la fenêtre, l'envoi part sans délai (attente bornée).

| État | Texte exact | Où / contrôles |
|---|---|---|
| Refus du serveur (400) | « Le serveur a refusé cette version : {cause} Elle reste ici, non enregistrée : corrigez-la. » | bandeau orange en haut de la vue ; repart à la prochaine modification |
| Brouillon incomplet | « Brouillon non envoyé : {raison}. » | bandeau orange |
| Panne passagère | « Pas encore enregistré ({cause}) : nouvel essai automatique. » | bandeau orange ; essais à 3 s, doublés, 30 s max |
| Bouton des bandeaux orange | « Revenir à la version du serveur » | survol : « Abandonne vos modifications non enregistrées du plan. » / « … des règles. » ; grisé pendant un envoi : « Un envoi est en cours : réessayez dans un instant. » ; agit sans confirmation |
| Conflit | « Le plan a été modifié par un autre client pendant votre édition. » / « Les règles ont été modifiées par un autre client pendant votre édition. » | bandeau bleu ; « Afficher sa version », « Garder la mienne » ; rien n'est envoyé avant le choix ; peut coexister avec le bandeau orange |
| Autre refus définitif (4xx) | « Le plan n'a pas été enregistré : {msg} » / « Les règles n'ont pas été enregistrées : {msg} » | bandeau d'erreur global ; retour à la version du serveur |
| Échec avec brouillon gardé | « Le plan n'a pas été enregistré (brouillon gardé) : {msg} » / « Les règles n'ont pas été enregistrées (brouillon gardé) : {msg} » | bandeau d'erreur global, « × » |
| Coupure | brouillon gardé, repart à la reprise si le serveur n'a pas changé, sinon conflit | — |
| Alerte à droite des onglets | « ⚠ Plan modifié ailleurs », « ⚠ Plan non enregistré », « ⚠ Règles modifiées ailleurs », « ⚠ Règles non enregistrées » | texte `warn` ; clic = va à l'onglet (si connecté) ; absente de la page « Mes connexions » |
| Survol de l'alerte, conflit | « Un autre client a modifié cette partie pendant votre édition : choisissez quelle version garder (onglet « {Plan|Automatisations} »). » | |
| Survol, coupure | « La liaison avec le serveur est coupée : vos modifications sont gardées et repartiront à la reconnexion. » | (sinon : le texte du bandeau orange) |
| Fermeture avec perte | Fenêtre « Modifications non enregistrées » (largeur max 420) : « Ces modifications seraient perdues : {le plan (raison) ; les règles (raison)}. » | « Rester », « Quitter sans enregistrer » ; une 2e demande de fermeture passe ; ⌘Q « terminate » peut arriver sans question (journal seul) |
| Raisons citées | « la liaison avec le serveur est coupée », « un autre client a modifié ce document : choisissez quelle version garder », motif du refus ou du brouillon | |
| Retour à l'écran de connexion (jeton expiré, certificat, autre serveur, déconnexion) | « Vos modifications non enregistrées {du plan|des règles|du plan et des règles} ont été abandonnées. » | écran de connexion |

## 2. Vue « Plan »

### 2.1 Barre d'outils

| Élément | Quand | Effet |
|---|---|---|
| Onglets d'étage « {nom} » | toujours | choisit l'étage, désélectionne, recadre |
| « + Étage » | Modifier | ajoute « Étage {n} » (n = nombre d'étages) et l'affiche |
| « ✏ Modifier le plan » / « ✔ Terminer » (bouton à bascule) | toujours | entre / sort du mode ; désélectionne ; entrer ferme le panneau de détail |
| « Recentrer » | toujours | recadre sur le contenu (marge 1,5 m) |
| Séparateur horizontal | toujours | sous la barre |
| « + Pièce » | Modifier (2e ligne) | pièce 4 × 3 m « Pièce {n} » près du coin haut-gauche visible, sélectionnée |
| « Nom de l'étage : » + champ (140 px) | Modifier | renomme à la frappe |
| « Supprimer l'étage » | Modifier, ≥ 2 étages | demande « Supprimer l'étage et son contenu ? » (rouge), « Oui, supprimer », « Annuler » |

États particuliers : plan sans étage → « Le plan n'a aucun étage. » (rouge) + « Créer un étage ». Bandeaux conflit puis brouillon au-dessus de la barre.

### 2.2 Canevas

| Élément | Taille / valeurs | Détail |
|---|---|---|
| Canevas | min 200 × 200 ; échelle 10–250 px/m (50 au départ) | recadré si l'étage ou la largeur change |
| Texte vide, consultation | 16 px, centré | « Ce plan est vide. Cliquez sur « ✏ Modifier le plan » pour le dessiner. » |
| Texte vide, Modifier | 16 px | « Cliquez sur « + Pièce » pour dessiner une première pièce, / puis glissez vos appareils depuis la colonne de droite. » |
| Grille | 1 m | Modifier seulement |
| Pièce | mur 3 px, coins 2 px | teinte = température moyenne des capteurs répondants (5 paliers 16/18/20/22/24 °C, alpha 0,28 ; gris `no_sensor` sinon) ; surcouche si sélectionnée |
| Nom de pièce | 15 px | haut-gauche |
| Température de pièce « 21,5 °C » | 22 px | si capteur |
| « {n} ouverte » / « {n} ouvertes » | 12 px, `warn`, sur pastille | portes/fenêtres ouvertes |
| Carré de redimensionnement | 10 px, coin bas-droit | Modifier |
| Objet (disque) | rayon 15 px ; 10,5 px pour caméras et volets | contour 1,5 (3 si sélectionné) |
| Point de pile faible | rayon 5 px, rouge | en haut à droite du disque |
| Nom d'objet | 11 px, coupé à 22 caractères (« … ») | caméras et volets : seulement au survol, à la sélection ou en Modifier |
| Valeur sous le nom | 12 px (11 pour caméras/volets) | voir 2.3 |
| Légende (bas-gauche) | hauteur 22, pastilles 22 × 10, texte 11 | « 16 » … « 24 °C », « Sans capteur » ; aux deux modes |
| Cadre accent | 3 px | pendant un glisser depuis la colonne |

### 2.3 Objets : apparence

| Type | Pictogramme / couleur | Texte(s) |
|---|---|---|
| Défauts d'icône | 🚪 contact, ▤ volet, 🌡 température, 🔌 prise, 💡 lampe, 🔘 interrupteur, ▦ fenêtre, ● autre | icône choisie par l'utilisateur prioritaire |
| Porte / fenêtre (capteur) | dessin porte ou fenêtre ouverte / fermée / inconnue ; disque `warn` si ouverte, gris sinon, pâle si inconnu | « Ouverte » / « Fermée » |
| Thermomètre | couleur du palier | « 19,8 °C · 45 % » |
| Volet | discret, gris | position formatée, suffixe « ▲ » / « ▼ » en mouvement |
| Prise / lampe | `accent` si allumée, gris sinon | puissance, sinon « Allumée » / « Éteinte » |
| Appareil ne répondant pas | gris | « injoignable » (couleur erreur) |
| En connexion, jamais vu | gris | — |
| Appareil inconnu du serveur | gris | « Nœud {16 hex} » + « inconnu » |
| Décor (non connecté) | gris, contour gris | libellé ou nom du pictogramme |
| Ouverture avec volet rattaché | — | suffixe « · Volet ouvert » / « Volet fermé » / « Volet : état inconnu » |
| Caméra | disque gris si elle répond, rouge + barre oblique sinon ; pâle sans objectif si supprimée ; museau orienté | « {nom} » ou « Caméra supprimée » ; « injoignable » / « état inconnu » (une caméra `Off` d'un mode est montrée « état inconnu ») |
| Champ filmé | cône ou rectangle translucide à la couleur d'état (alpha selon l'état, absent si supprimée) | visible au survol, à la sélection ou en Modifier |

### 2.4 Consultation

| Geste | Résultat |
|---|---|
| Survol d'un objet | bulle 13 px : nom, valeur, « Cliquer pour le détail » (appareil). Décor : nom seul |
| Survol d'une caméra | « {nom} / Joignable|Injoignable|État inconnu ({cause}) / Injoignable depuis {…} » + « Cliquer pour le direct » ; supprimée : « Caméra supprimée du serveur » |
| Clic sur un appareil connu | ouvre le panneau de détail (§ 2.7) |
| Clic sur une caméra connue | fenêtre du direct (§ 2.8) |
| Clic sur décor, appareil inconnu, caméra supprimée, pièce, vide | rien |
| Glisser (n'importe où) | déplace la vue |
| Molette / pincement | zoom autour du pointeur |

### 2.5 Mode Modifier : colonne de droite (250 px fixe, défilante)

| Bloc | Éléments (dans l'ordre) |
|---|---|
| Inspecteur pièce | « Pièce sélectionnée », champ nom, « {l} × {h} m », « Supprimer la pièce » (sans confirmation ; les objets restent) |
| Inspecteur objet, titre | « Objet sélectionné » |
| … caméra | « 📹 {nom} » / « 📹 Caméra supprimée » ; état « Joignable » / « Injoignable » / « État inconnu » / « Supprimée du serveur » ; aide « Le serveur ne connaît plus cette caméra. Retirez-la du plan. » ou « Orientation : tirez la poignée ronde (Maj : sans aimantation). Portée : tirez la poignée carrée au bout du champ. » ; valeur glissable « {n} ° » (survol « Orientation (0 ° = vers le haut du plan) ») ; curseur « Ouverture » 10–180 ° (défaut 90) ; curseur « Portée » 0,5–50 m, logarithmique, pas 0,25 (défaut 3) ; choix « Cône » / « Rectangle » |
| … appareil | « {glyphe} {nom} » ; liste « Porte / Fenêtre » (capteur d'ouverture : « Porte », « Fenêtre ») ; éditeur nom/icône (ci-dessous) |
| Éditeur nom et icône | « Nom : » champ (200 px, indication = nom d'origine) ; liste « Automatique » + 🚪 Porte, ▦ Fenêtre, ▤ Volet, 💡 Lumière, 🔌 Prise, 🌡 Thermomètre, 🔘 Bouton ; « Enregistrer », « Annuler » ; « Nom vide : nom annoncé par l'appareil. Icône « Automatique » : déduite de ce qu'il mesure. » ; **seul enregistrement explicite**, vaut partout (commande à part, hors brouillon du plan ; échec : « Personnalisation de l'appareil : {msg} ») |
| … appareil inconnu | « Nœud {16 hex} (inconnu) » |
| … décor | champ libellé ; liste « Pictogramme » (les 7 ci-dessus) |
| Porte/fenêtre seulement | liste « Volet roulant » : « Aucun », volets des extensions, « Volet absent (extension éteinte ?) » ; sans volet : « Aucun volet : activez l'extension « Volets Somfy » dans les réglages du serveur (Extensions). » |
| Fin d'inspecteur | « Retirer du plan » (sans confirmation) |
| « Appareils à placer » | lignes « ⠿ {glyphe} {nom} » à glisser ; vide : « Tous les appareils sont placés. » (icône par défaut, pas l'icône choisie) |
| « Caméras à placer » | « ⠿ 📹 {nom} » + « ● » d'état ; vide : « Aucune caméra : ajoutez-en dans l'application du serveur. » ou « Toutes les caméras sont placées. » |
| « Objets non connectés » | les 7 pictogrammes « ⠿ {glyphe} {nom} », réutilisables |
| Aide en bas | « Glissez un élément sur le plan. Déplacez une pièce en la faisant glisser ; redimensionnez-la par son coin bas-droit. Les objets posés dans une pièce la suivent. Suppr retire la sélection. Molette ou pincement : zoom ; glisser dans le vide : déplacer la vue. » |

### 2.6 Mode Modifier : gestes (dont cachés)

| Geste | Résultat |
|---|---|
| Glisser-déposer depuis la colonne | pose et sélectionne (aimant 0,25 m) ; une caméra déjà placée est ignorée ; un appareil ou une caméra = un seul objet |
| Clic | sélectionne objet (rayon 18 px), sinon pièce, sinon désélectionne |
| Glisser un objet | déplace (aimant 0,25 m) |
| Glisser une pièce | déplace avec ses objets (aimant 0,5 m) |
| Glisser le coin bas-droit (10 px) | redimensionne (aimant 0,5 m, mini 1 m) |
| Poignée ronde caméra (à 40 px, rayon 7) | oriente par pas de 5° ; **Maj** : libre |
| Poignée carrée caméra (≈ 11 px, au bout du champ) | portée, pas 0,25 m ; absente si champ < 54 px à l'écran |
| **Suppr ou retour arrière** | retire pièce ou objet sélectionné, sans confirmation, hors champ de saisie actif (marque le plan modifié même sans sélection) |
| Glisser dans le vide / molette / pincement | vue / zoom |
| Entrée dans le champ Nom de l'éditeur | enregistre |
| Annulation (undo) du plan | aucune fonction |
| Clic droit | aucun menu sur le plan |

Validations avant envoi (texte dans « Brouillon non envoyé : … ») : « le plan doit avoir au moins un étage », « l'ouverture d'une caméra doit être entre 10 et 180 ° », « la portée d'une caméra doit être entre 0.5 et 50 m », « l'orientation d'un objet doit être entre 0 et 360 ° ».

### 2.7 Panneau de détail (clic sur un appareil du plan, consultation ; le même que dans Appareils)

360 px fixes à droite, fond `surface` (remplace la vue sous 800 px de large). **Échap** : annule d'abord l'édition du nom / la confirmation, puis ferme (ignoré si menu, fenêtre ou direct ouvert).

| Élément | Détail |
|---|---|
| En-tête | icône 40 px, nom (20 px), pièce (11), « Fermer » ; valeur en 26 px si pas de courbe ; petit texte (humidité, pile, anomalie) ; interrupteur « Allumer ou éteindre » |
| Non-réponse | « Appareil injoignable », cause, « Nouvel essai automatique sous {s} s. » |
| Thermomètre (thermometer.rs) | température 26 px ou « — °C » ; « Humidité {x} » / « — % » ; « Mesure reçue {il y a …} » ou « En attente de la première mesure… » (12) ; périodes en pastilles « 15 min » (défaut), « 1 h », « 24 h », « 7 jours » (hauteur 26, coins 4) ; « Min {} · Max {} · Moyenne {} » ou « Aucune mesure sur cette période. » ; graphique 200 px avec légende « Température (°C) », survol heure + valeur (glisser et zoom restent actifs, seul le défilement est coupé) ; « Exporter en CSV » (survol « Fichier produit par le serveur pour la période choisie. » ; grisé sans mesure ou en lecture ; dialogue macOS « Exporter en CSV », fichier `matter-{nom}-{date}.csv`) ; « CSV enregistré dans {chemin} » / « Export impossible : {msg} » |
| Lecture d'historique | « Lecture de l'historique sur le serveur… » (spinner) ; « Historique indisponible : {msg} » + « Réessayer » ; « Le serveur n'a renvoyé que les mesures les plus récentes de cette période. » |
| Ouverture (sensors.rs) | « Ouverture » ; « Ouvert » / « Fermé » (26) + « depuis {hh:mm} ({il y a}) » ou « État inconnu » ; périodes ; « Ouvertures sur la fenêtre : {n} » ; « Derniers changements » (12 max, « ouverture » / « fermeture ») ou « Aucun changement sur la période lue. » |
| Puissance | « {W} » / « — W », « Allumée » / « Éteinte » ; « Énergie consommée (compteur de la prise) : {} — relevé {il y a} » ; périodes ; « Min · Max · Moyenne · {n} points » ; « Énergie estimée sur la fenêtre : {} Wh » ; graphique 240 px « Puissance (W) » |
| Volet | position ou « Position inconnue » / « État inconnu » ; « ▲ Ouverture en cours », « ▼ Fermeture en cours », « ■ À l'arrêt » ; avertissements RTS (2 textes) ; « ▲ Ouvrir », « ■ Stop » (pas pour Somfy RTS), « ▼ Fermer » ; si position : « Ouverture : » curseur 0–100 %, « Aller à cette position », « 0 % = fermé, 100 % = tout ouvert. », périodes, « Ouvertures depuis fermé sur la fenêtre : {n} », graphique 180 px « Ouverture (%) » |
| Pont | « Appareils exposés par ce pont » : liens + résumé |
| Sans mesure | « Cet appareil n'expose aucune mesure suivie par cette application. » / « Description de l'appareil pas encore lue (il est peut-être endormi). » |
| Actions | « Reconnecter » ; « Nom et icône » (survol « Personnaliser le nom et l'icône ») ; « Effacer l'historique » (survol « Supprime les mesures enregistrées sur le serveur pour cet appareil. ») → « Effacer tout l'historique de cet appareil ? » « Oui, effacer » / « Annuler » ; « Oublier » (survol « Retire l'appareil de cette application (il reste dans Apple Home). », absent pour un appareil de pont) → « Oublier cet appareil ? » « Oui, oublier » / « Annuler » |
| « Infos techniques » (replié) | « État » (« Joignable », « Connexion… », « Injoignable », délai, cause), « Pile » (« — pile faible, à remplacer »), « Type » / « Type inconnu », « Nœud », « Dernière communication » / « jamais », « Fabricant », « Nom de l'appareil », « Exposé par {pont} (endpoint {n}) » + « Voir le pont » |

### 2.8 Fenêtre du direct (clic sur une caméra)

Fenêtre egui déplaçable, 480 × 300 par défaut, titre = nom (ou « Caméra »), fermeture par la croix ; une seule à la fois.

| Élément / état | Texte |
|---|---|
| Choix du flux (si flux réduit) | nom en gras, « Flux réduit » (défaut) / « Flux principal » |
| Pas de flux réduit | « Cette caméra n'a pas de flux réduit. » (le choix n'est alors pas affiché) |
| Éteinte par le mode | « Caméra éteinte en mode {mode}. » |
| Disparue | « Cette caméra n'existe plus. » / « Cette caméra n'existe plus sur le serveur. » |
| Chargement (spinner) | « Connexion au serveur… », « Connexion à la caméra… » |
| Pannes (fond vidéo, texte 15 px, image figée assombrie) | « Caméra injoignable : {cause}. {depuis} Nouvelle tentative automatique… », « Flux interrompu : {cause}. Reprise automatique… », codec non lu (« Cette caméra envoie du {codec}… H.264… »), « Le serveur est trop ancien pour la lecture vidéo : mettez à jour Ostal Server. », « Cette caméra n'a pas ce flux. », refus de flux, « Votre session a expiré : reconnectez-vous. », « Pas de connexion avec le serveur. », « Le décodage vidéo n'est pas disponible sur ce Mac ({cause}). » |
| « Réessayer » | sur un état définitif (sauf session expirée) |

## 3. Page « Températures » (temperatures.rs)

Un seul graphique, une courbe par appareil mesurant la température. thermometer.rs sert au panneau de détail (§ 2.7), pas à cette page (hors fonction d'heure).

| Élément | Taille | Détail / quand |
|---|---|---|
| « Historique indisponible : {msg} » (rouge, 1 par cause) | — | erreurs de lecture |
| « Réessayer » (petit) | — | s'il y a une erreur ; relit |
| « Le serveur n'a renvoyé que les mesures les plus récentes de certains thermomètres (serveur plus ancien) : la période affichée peut être incomplète. » | 11 | historique tronqué |
| En-tête : une colonne par thermomètre | écart 24 | triées par nom ; libellé = pièce, sinon nom raccourci (sans « ( » ni « — ») ; doublons : « {nom} ({pièce}) » |
| Nom (bouton sans cadre, couleur de la courbe) | corps | survol « Cliquer pour masquer ou afficher cette courbe. » ; masquée = barré gris |
| Valeur actuelle « 19,8 °C » | 26 | « — » si inconnue ou capteur ne répondant pas (gris) |
| « min {} · max {} » | 11 | sur la période, si points |
| Périodes « 1 h », « 24 h » (défaut), « 1 semaine » | — | à la suite des colonnes, retour à la ligne |
| Spinner | — | pendant une lecture |
| « Aucun thermomètre sur ce serveur. » | — | vide ; pas de graphique |
| « Aucune mesure sur cette période. » | — | courbes visibles sans point et pas de lecture (aussi si toutes masquées) |
| Graphique | hauteur restante − 8, min 260 | sans légende intégrée, sans zoom ni glisser ni défilement ; axe temps = période choisie |
| Axes | — | « 18 h », « 14:15 », « lun. 04/11 » ; « 21 °C » / « 20,5 °C » |
| Courbe | trait 2 px, bande min–max (alpha 0,16), point isolé rayon 2,5 | coupée sur les trous de données (≥ 20 min) ; 8 couleurs stables `series_1`…`_8`, au-delà calculées |
| Survol | ligne verticale 1 px | infobulle : « jj/mm hh:mm:ss » ; sur 1 semaine « Sur 1 semaine, une valeur peut être le minimum ou le maximum de sa tranche. » ; « ● nom valeur » triées de la plus chaude à la plus froide, « — » dans un trou |

Fonctions de fond : une lecture par thermomètre, relue si la période change ou si le graphique s'élargit (ou devient deux fois plus étroit) ; complétée en direct. Pas d'export sur cette page.

## 4. « Automatisations » : liste (rules.rs)

| Élément | Taille | Détail / quand |
|---|---|---|
| « + Nouvelle règle » | — | crée et sélectionne : « Nouvelle règle », activée, « À une heure donnée » 07:00 tous les jours, notification « {regle} » / « Déclenchée à {heure} », délai 60 s |
| « Les règles s'exécutent sur le serveur, tant qu'il tourne. » | 11 | à droite du bouton |
| Bandeaux conflit / brouillon | — | § 1 |
| Colonne liste | 420 px fixe, défilante, écart 10 | cartes (marge 14 × 12, coins 10) ; choisie = `accent_soft` + contour |
| Vide | — | « Aucune règle. Cliquez sur « + Nouvelle règle ». » |
| Interrupteur de carte | 26 × 14 | survol « Activée » ; bascule **sans** sélectionner la carte |
| Nom (gras ; gris si désactivée) | — | — |
| Résumé en phrase | corps | voir ci-dessous |
| « Dernière exécution : {aujourd'hui hh:mm | hier hh:mm | jj/mm hh:mm} » | 12 | succès |
| « ✖ Dernière exécution {quand} : {détail} » + « Réessayer » (petit) | 12, rouge | échec ; « Réessayer » = même test que « Essayer maintenant » |
| « Pas encore exécutée » | 12 | jamais |
| Clic sur la carte | — | sélectionne, annule la confirmation de suppression |
| Sélection automatique | — | 1re règle si la sélection n'existe plus |
| Barre d'état (bas) | — | « ● Dernière exécution : {nom} ({il y a …}) » (vert/rouge) ou « Aucune exécution depuis le démarrage du serveur. » |
| « Historique ▸ » / « Historique ▾ » (petit, à droite) | liste max 160 | « ✔|✖ {nom} — {détail} ({il y a}) », plus récente en haut ; vide : même phrase que ci-dessus |

Résumé : « Quand {déclencheur}[, seulement si {c1} et {c2}], {actions séparées par des virgules}. » ; heure fixe : « À 23:00, … » ; sans action : « ne rien faire ». Fragments : « {appareil} s'ouvre / se ferme / s'allume / s'éteint », « {appareil} injoignable {n} min », « {appareil} : {mesure} > {v} pendant {n} min », « le mode devient {mode} », « {caméra|une caméra} détecte {personne, chat ou …|quelque chose} », « il est entre hh:mm et hh:mm », « {a} est ouverte / fermée / allumée / éteinte », « le mode est {A, B ou C} », « envoyer une notification », « allumer / éteindre / inverser {a} », « ouvrir / fermer / arrêter / ouvrir à {n} % {a} », « appeler une adresse web », « attendre {n} s », « passer en mode {m} », « un déclencheur inconnu », « une condition inconnue », « une action inconnue » ; nom introuvable « ? ». Les jours et le délai n'y figurent pas.

## 5. « Automatisations » : éditeur

Zone centrale défilante. Sans sélection : « Sélectionnez ou créez une règle. ».

### 5.1 En-tête

| Élément | Détail |
|---|---|
| « Nom : » + champ | 260 px |
| Interrupteur + « Activée » | 26 × 14 |
| « Essayer maintenant » | survol « Exécute les actions tout de suite, sans vérifier « Quand » ni « Seulement si ». » |
| « Supprimer » → « Oui, supprimer » (rouge) / « Annuler » | confirmation en ligne |

### 5.2 « Quand » (titre 18 px ; un seul déclencheur, liste 260 px)

Changer de type remet les paramètres par défaut.

| Choix | Paramètres (défaut) |
|---|---|
| « Une porte / fenêtre change » | appareil à contact ; « s'ouvre » (déf.) / « se ferme » |
| « Une mesure franchit un seuil » | mesure : « température (°C) » (déf.), « humidité (%) », « puissance (W) », « pile (%) », « ouverture du volet (%) » ; « de » ; appareil ; « dépasse » / « descend sous » ; valeur glissable (26) ; « pendant au moins » {0–1440} min (0). Changer de mesure change l'appareil |
| « Une prise / lampe change » | appareil ; « s'allume » / « s'éteint » |
| « Un appareil reste injoignable » | appareil ; « depuis au moins » {1–10080} min (60) |
| « À une heure donnée » (déf. nouvelle règle) | champ hh:mm (52 px, indication « hh:mm ») ; 7 bascules « L M M J V S D » |
| « Le mode de la maison change » | « Le mode devient » : « Présent », « Absent » (déf.), « Nuit », « Vacances » |
| « Une caméra détecte quelqu'un ou quelque chose » | « Caméra » : « toutes » (déf.) ou une caméra ; « détecte » ; bascules « Personne » (déf.), « Chat », « Chien », « Véhicule » ; aucune cochée : « (aucune case : n'importe quoi) » |
| « Inconnu (version plus récente du serveur) » (non choisissable) | « Déclencheur d'une version plus récente du serveur : choisissez-en un autre. » |

Sélecteur d'appareil (220 px, filtré par capacité) : « {glyphe} {nom} », « — choisir — », « Appareil inconnu ({16 hex}) ».
Heure invalide : contour rouge, survol « Heure invalide : écrivez hh:mm, par exemple 22:00. » ; la règle ne change pas ; en quittant le champ, l'ancienne valeur revient.

### 5.3 « Seulement si » (0 à n conditions, toutes requises)

| Menu « + Condition » | Ligne affichée |
|---|---|
| « Plage horaire » | « entre » hh:mm « et » hh:mm (22:00–07:00) |
| « Porte / fenêtre ouverte ou fermée » | appareil ; « est ouverte » / « est fermée » |
| « Prise / lampe allumée ou éteinte » | appareil ; « est allumée » / « est éteinte » |
| « Mode de la maison » | « le mode est » + 4 bascules (Absent par défaut ; le dernier coché ne se décoche pas) |
| « Mesure au-dessus / en dessous » | mesure ; « de » ; appareil ; « est au-dessus de » / « est sous » ; valeur (20) |
| (version plus récente) | « Condition d'une version plus récente du serveur » |

Chaque ligne : « ✖ » (survol « Retirer la condition »), sans confirmation.

### 5.4 « Alors » (actions encadrées, dans l'ordre)

| Menu « + Action » | Ligne affichée (défaut) |
|---|---|
| « Notification macOS » | « Notifier : » titre (160 px, « titre », « {regle} ») ; message (260 px, « message », « {appareil} : {valeur} à {heure} ») |
| « Allumer / éteindre une prise ou lampe » | « Allumer » (déf.) / « Éteindre » / « Inverser » ; appareil |
| « Ouvrir / fermer un volet » | « Ouvrir » / « Fermer » (déf.) / « Arrêter » / « Ouvrir à… » ({0–100} « % d'ouverture ») ; appareil |
| « Appeler une adresse web » | « Appeler une adresse web : » adresse (260 px, « https://… ») ; corps (200 px, « corps (vide = GET) ») |
| « Changer le mode de la maison » | « Passer en mode » + liste (Nuit) |
| « Attendre » | « Attendre » {1–3600} s (60) |
| (version plus récente) | « Action d'une version plus récente du serveur » |

| Autre élément | Détail |
|---|---|
| « ↑ » (survol « Monter ») | à partir de la 2e action ; pas de bouton pour descendre |
| « ✖ » (survol « Retirer l'action ») | sans confirmation |
| « Aucune action. » | liste vide |
| Aide | « Variables dans les textes : {appareil}, {valeur}, {heure}, {regle} ; pour une détection aussi {description} et {niveau} (la règle attend alors la description) ; pour un changement de mode, {source} (raccourci iPhone, app web…). » |
| « Pas plus d'une exécution toutes les » {0–1440} min | délai (60 s par défaut) |

### 5.5 Validations (brouillon : rien ne part pour l'ensemble des règles)

| Cas | Texte (après « Brouillon non envoyé : ») |
|---|---|
| Adresse web invalide, règle activée | « l'action « Appeler une adresse web » de la règle « {nom} » n'a pas d'adresse valable (http:// ou https://, sans espace) » (désactivée : tolérée) |
| Boucle de mode | « la règle « {nom} » change le mode quand le mode change : son délai entre deux exécutions doit être d'au moins {n} s » |
| Élément inconnu (même désactivée) | « la règle « {nom} » a {un déclencheur|une condition|une action} d'une version plus récente du serveur : {choisissez-en un autre|choisissez-en une autre} » |

### 5.6 Test d'une règle

| Cas | Comportement |
|---|---|
| Hors liaison | journal « Plus de connexion : commande non envoyée. » |
| Modifications bloquées | bandeau « Test impossible : les modifications ne sont pas enregistrées ({raison}). » |
| Modifications en attente | enregistre d'abord, puis teste ; un échec d'enregistrement annule le test |
| Sinon | teste la version enregistrée sur le serveur ; le bouton n'est jamais grisé, règle désactivée comprise |
| Refus de la commande | bandeau « Test de la règle : {msg} » avec « Réessayer » |
| Résultat | pas d'état « en cours » ; apparaît dans la barre d'état, la carte, l'historique et le journal « Règle « {nom} » exécutée|en échec : {détail} » |

### 5.7 Notifications d'une règle (notify.rs, mod.rs ; visibles depuis tous les onglets)

| Élément | Détail |
|---|---|
| Notification dans l'app | haut-droite sous les onglets, 320 px, « 🔔 », titre, message, « × » (survol « Fermer ») ; 20 s ; 5 au plus |
| Notification macOS | en plus, si l'app est ouverte ; titre coupé à 120, message à 500 caractères |
| Rafale | file de 8 ; surplus résumé, titre « Ostal » : « {n} autre(s) notification(s) non affichée(s) : voir le journal de l'application. » |
| Journal | « Notification : {titre} — {message} » |

## 6. Récapitulatif des gestes peu visibles

- Plan : glisser dans le vide et molette/pincement (aux deux modes) ; Maj à la rotation ; Suppr / retour arrière ; aimantation 0,5 / 0,25 m / 5° ; objets emportés avec la pièce ; survol pour champ filmé et noms des caméras/volets ; recadrage automatique ; Échap bloqué quand le direct est ouvert.
- Éditeur de nom : Entrée enregistre. Panneau de détail : Échap.
- Températures : clic sur un nom = masquer.
- Règles : interrupteur de carte sans sélection ; survol du champ heure invalide.
- Aucun menu au clic droit dans ces écrans ; seuls menus : « + Condition », « + Action ».

## 7. Mots à rapprocher de docs/refonte/lexique-propose.md (validé le 28/11/2026)

| Texte actuel | Où | Lexique |
|---|---|---|
| « ✔ Terminer » | barre du plan | R8 (jamais « Terminer » seul) |
| « Automatisations » ; code et textes parlent aussi de « règle(s) » | onglet, alertes | R7 et ligne 50 : « automatismes » ; « règle » n'est pas traité |
| « Joignable », « Injoignable », « injoignable », « Un appareil reste injoignable », « Appareil injoignable », « … injoignable N min » | plan, caméra, détail, règles | R3 : « répond / ne répond plus » |
| « État inconnu » pour une caméra arrêtée par un mode ; « Caméra éteinte en mode … » | plan, direct | R1 ; décision n° 2 (En direct / Surveillance / Arrêtée) |
| « Volet absent (extension éteinte ?) » | plan | R1 : Actif / Inactif |
| « Flux principal », « Flux réduit », « Flux interrompu », « pas ce flux » | direct | R5, ligne 47 : « vidéo allégée » |
| « relevé {il y a} » | détail, puissance | R5, ligne 33 |
| « application du serveur », « cette application », « journal de l'application » | plan, détail, notifications | R7 : « app » |
| « corps (vide = GET) », « Nœud … », « endpoint », « Appareil inconnu (hex) » | règles, plan, détail | R5 |
| « autre client » | bandeaux, alertes | R5 (mot technique, absent du tableau) |
| « Essayer maintenant » et « Réessayer » (même action) ; « Réessayer » sert aussi aux relectures | règles | R4 (un geste, un verbe) |
| « Oublier », « Effacer l'historique » | détail | verbes absents de la liste R4 |
| « Allumée / Éteinte » pour prise ou lampe | plan, détail, règles | conforme à R1 |
| « 1 semaine » (Températures) et « 7 jours » (détail) pour la même période | périodes | un mot par concept (R7) |
| « Ouverte / Fermée » (plan) et « Ouvert / Fermé » (détail) | ouvertures | même état, deux accords |
| « Ouverture » = champ de caméra, porte/fenêtre, position de volet | plan, détail, règles | un même mot pour trois notions |
| « L M M J V S D » (deux « M ») | jours | — |
