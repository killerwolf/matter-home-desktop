# Ostal (app egui) : inventaire de l'interface « Appareils » et abords

Sources : `crates/client/src/ui/` (`devices.rs`, `tile_icons.rs`, `thermometer.rs`, `sensors.rs`, `customize.rs`, `mod.rs`, `shell.rs`), `crates/theme/src/lib.rs`, `design/tokens.json`. Lecture du code seulement : rien n'a été lancé ni vu à l'écran. Tailles en px (« t. » = valeur de `tokens.json`, sinon fixée dans le code).

## 0. Cadre autour de la vue

| Élément | Texte / contrôle | Taille | Effet / apparition |
|---|---|---|---|
| Fenêtre | | 1280×800 (t.) ; marges de page 24 × 16 | |
| Barre du haut | logo + « Ostal », « Mode : … ▾ », présence | h 52 ; logo 28 | hors périmètre détaillé |
| Bouton principal | « + Ajouter » | | ouvre « Ajouter un appareil » ; seulement connecté |
| Appairage en fond | spinner + « Appairage en cours… » | | tant qu'un appairage court, fenêtre ouverte ou non |
| Adresse | « ● adresse · version [· à distance] » ; menu « Copier l'adresse », « Se déconnecter / changer de serveur » | 12 | autres états : « ● resynchronisation… », « ● adresse · injoignable », « … · connexion… » |
| Phrase d'état | « La maison va bien. » / « Une chose à regarder : » / « Deux choses… » / « N choses… » + « « X » est injoignable depuis 18:02. », « « A » et « B » sont injoignables. », « « A », « B » et N autre(s)… », « Tous les / La plupart des appareils ont décroché en même temps : … Vérifiez le Wi-Fi du Mac. », phrases caméras | h 36 ; icône 16 | coche, triangle ou « i » ; ponts sans mesure non comptés |
| Bouton de la phrase | « Voir l'appareil » / « Voir la caméra » | h min 24 | ouvre la fiche du 1er injoignable / l'onglet Caméras |
| Onglets | « Appareils », « Plan », « Températures », « Caméras », « Automatisations » | h 42 | changer d'onglet ferme la fiche ; grisés hors liaison |

## 1. Grille Appareils

| Élément | Détail | Taille |
|---|---|---|
| Vide | « Aucun appareil appairé pour l'instant. » / « Le bouton « + Ajouter » en haut à droite ouvre l'appairage. » (centré, secondaire, sans bouton) | marge haute 24 |
| Chargement | pas d'état propre à la grille : carte « Connexion au serveur… » (ci-dessous) ; en resynchronisation l'affichage reste | |
| Liaison perdue | carte à la place de la vue : « Connexion au serveur… » + « Ostal essaie de joindre {adresse}. » ; ou « Plus de connexion à la maison », « Liaison perdue : le serveur ne répond plus. » / « Aucun serveur n'a répondu [à {adresse}]. », « Le Mac serveur est peut-être en veille ou éteint : vérifiez qu'il est allumé et qu'Ostal Server est ouvert. », « Nouvel essai automatique dans {s} s au plus. », boutons « Changer de serveur », « Réessayer maintenant », « Aucune donnée n'est affichée ni modifiable tant que le serveur n'est pas joint. » | 480 de large |
| Pièces | côte à côte, à la ligne quand ça ne tient plus ; défilement vertical ; pièces vides masquées ; « Sans pièce » en dernier ; tuiles triées par nom | écarts 16 ; marge basse 16 |
| En-tête de pièce | nom (gras), étage (si plusieurs étages), pastille température moyenne « 21,5 °C » (si capteur joignable) | bloc h 30 ; nom 15 ; étage 11 ; pastille texte 12, rayon 8 |
| Colonnes | 6 max ; 4 avec la fiche ouverte | tuile 192 (t.) |
| Ponts | à la fin, sans titre | tuiles 192×56 |

### 1.1 Anatomie d'une tuile (bouton, curseur main, sans infobulle)

| Élément | Détail | Taille |
|---|---|---|
| Carte | clic = action selon le type | 192×112, rayon 10 (t.), marges 14×12 |
| Icône (haut gauche) | dessinée | 28 (t.) |
| « ⋯ » (haut droit, toujours visible, `text_faint`) | ouvre la fiche ; fond au survol | 28×28 |
| Nom | 1 ligne, « … » | 15 |
| Valeur | 1 ligne ; parties jointes par « · » | 13 |
| 3e ligne | « via {pont} » (volets de pont) ou « depuis HH:MM » (injoignable) | 12 / 13 |
| Badge pile | rond orange au coin de l'icône | rayon 4 |
| Point « allumée » | rond jaune devant la valeur | Ø 7 (t.) |
| Nom accessible | « {nom}, {valeur} » ; « Plus d'options pour {nom} » | |

### 1.2 Types de tuile

Priorité de la valeur : température > contact > volet > marche/arrêt > puissance > bouton.

| Type | Icône | Valeur | Clic |
|---|---|---|---|
| Lumière | ampoule éteinte / allumée avec rayons | « Allumée » (ou watts si mesurés) / « Éteinte » / « — » | bascule |
| Prise | prise (corps accent si allumée) | watts « 86 W », « 8,5 W », « 1,20 kW » ou « Allumée » / « Éteinte » | ouvre la fiche (jamais de bascule) |
| Porte / fenêtre | icônes du plan, ouvert/fermé | « Ouverte » (orange) / « Fermée » ; rien si inconnu | fiche |
| Volet avec position | cadre à lames, rempli selon fermeture | « 35 % » / « Ouvert » / « Fermé » + « ▲ » ou « ▼ » ; « — » si pas encore lue | en mouvement : stop ; ouvert : fermer ; fermé : ouvrir |
| Volet sans position (RTS) | idem | dernier mouvement « ▲ » / « ▼ », ou « ▲ ▼ » | idem |
| Volet d'extension (Somfy) | idem | « Ouvert » / « Fermé » / « Inconnu » + « d'après le dernier ordre d'Ostal » | ouvrir ou fermer, jamais stop |
| Volet via pont | idem | idem + « via {pont} » | idem |
| Capteur température | thermomètre | « 19,8 °C · 48 % » | fiche |
| Puissance seule | selon icône | watts | fiche |
| Télécommande / bouton | cercle + point | « Bouton » | fiche |
| Sans type reconnu | cercle | aucune | fiche |
| Pont | cercle (toujours) | « N appareil(s) » (y compris « 0 appareil ») ; aucun état injoignable ni pile ; nom accessible « {nom}, pont, {note} » | fiche |

L'icône choisie par l'utilisateur (Porte, Fenêtre, Volet, Lumière, Prise, Thermomètre, Bouton) remplace l'icône déduite ; seule l'icône Lumière donne le fond jaune et la bascule au clic.

### 1.3 États d'une tuile

| État | Rendu | Comportement |
|---|---|---|
| Normal | surface, bord `line` 1 | |
| Survol | fond `surface_alt` (sauf allumée) | |
| Focus clavier | contour extérieur 2 | |
| Sélectionnée (fiche ouverte) | fond `accent_soft`, bord accent 2 | |
| Allumée | voile jaune 16 % (t.), bord `lueur` 1, texte jaune + point | |
| Commande en attente | état demandé affiché tout de suite, bord accent 1,5 ; 5 s max | clic ignoré jusqu'à la réponse et 400 ms ; double-clic ignoré |
| Commande refusée | retour à l'état réel + bandeau d'erreur | |
| Jamais joint | « connexion… » (gris) | clic = fiche |
| Injoignable | bord orange 1,5, cercle barré + « injoignable », « depuis HH:MM » ; contraste plein | clic = fiche |
| Pile faible | badge + « pile faible » (remplace l'humidité ; toute la ligne passe orange, sauf allumée) | |

## 2. Fiche (panneau de détail)

| Élément | Détail | Taille |
|---|---|---|
| Panneau droit | fixe, non redimensionnable (le commentaire dit « redimensionnable » ; t. `detail_panel_min/max` 300/520 inutilisés) | 360 (t.), marges 18×16, contenu 324 |
| Fenêtre < 800 (t.) | la fiche remplace la vue | pleine largeur |
| Ouverture | tuile, « ⋯ », clic droit, « Voir l'appareil », appareil du plan (hors mode Modifier), lien d'enfant de pont, « Voir le pont » (option `--device` pour les essais) | |
| Fermeture | « Fermer », Échap, changement d'onglet, disparition de l'appareil, perte de liaison, passage du plan en Modifier ; jamais ouverte toute seule | |

### 2.1 En-tête (fixe ; le reste défile)

| Élément | Détail | Taille |
|---|---|---|
| Icône | estompée à 50 % si injoignable / jamais joint | zone 46, dessin 40 |
| Nom | gras | 20 |
| Pièce | « Salon », « Sans pièce », « Pont » | 11 |
| Bouton « Fermer » | texte (ailleurs : « × ») | |
| Grande valeur | seulement si l'appareil n'a **aucune** section courbe (température, contact, puissance, énergie, volet) ; un appareil « énergie seule » n'a donc ni valeur d'en-tête ni courbe | 26 |
| Petit texte | « pile faible », « injoignable » ; « connexion… » et autres textes neutres seulement sans courbe | 13 |
| Interrupteur + « Allumer ou éteindre » | lumière et prise ; masqué si injoignable / jamais joint ; nom accessible « Allumée » ; sans confirmation | 26×14 (t.) |

### 2.2 Bandeau injoignable (fond `banner_warn`)

| Ligne | Texte |
|---|---|
| Titre | « Appareil injoignable » |
| Raison | « L'appareil est injoignable ({détail}) » ; détails : « pas d'adresse sur le réseau », « occupé », « le pont ne le voit plus », « ne répond pas » |
| Reprise | « Nouvel essai automatique sous {n} s. » (si n > 0) |

La fiche ne reprend pas « depuis HH:MM ». Les sections et leurs dernières valeurs restent affichées, boutons de volet actifs.

### 2.3 Éléments communs aux sections (chacune suivie d'un séparateur)

| Élément | Détail |
|---|---|
| Chargement | spinner + « Lecture de l'historique sur le serveur… » |
| Erreur | « Historique indisponible : {erreur} » + petit bouton « Réessayer » |
| Tronqué | « Le serveur n'a renvoyé que les mesures les plus récentes de cette période. » |
| Périodes | pastilles « 15 min », « 1 h », « 24 h », « 7 jours » (h 26, rayon 4, écart 4). Un seul réglage partagé par toutes les sections et tous les appareils : deux sections = deux rangées liées |
| Graphiques | axe en heures, infobulle « HH:MM:SS » + valeur, légende cliquable, pas de défilement à la molette |

### 2.4 Section température (sans titre)

| Élément | Texte | Taille / état |
|---|---|---|
| Valeur | « 19,84 °C » / « — °C » | 26 gras (t. display) |
| Humidité | « Humidité 48,2 % » / « Humidité — % » | |
| Fraîcheur | « Mesure reçue il y a … » / « En attente de la première mesure… » | 12 |
| Périodes | voir 2.3 | |
| Statistiques | « Min … · Max … · Moyenne … » / « Aucune mesure sur cette période. » | 12 |
| Courbe | température seule ; légende « Température (°C) » | h 200 |
| Bouton | « Exporter en CSV » (grisé sans mesure ou pendant la lecture) ; infobulle « Fichier produit par le serveur pour la période choisie. » | dialogue « Exporter en CSV », nom « matter-{nom}-{AAAAMMJJ-HHMMSS}.csv » |
| Retour | « Export en cours… », « CSV enregistré dans {chemin} » (vert), « Export impossible : … » (rouge) | reste jusqu'à fermeture ou autre appareil |

### 2.5 Section ouverture

| Élément | Texte | Taille |
|---|---|---|
| Titre | « Ouverture » | titre egui |
| État | « Ouvert » (orange) / « Fermé » (vert) + « depuis HH:MM (il y a …) » ; « État inconnu » | 26 / 18 |
| Historique, périodes | voir 2.3 | |
| Compte | « Ouvertures sur la fenêtre : N » | |
| Liste | « Derniers changements » : 12 max, « HH:MM:SS » + « ouverture » / « fermeture » ; vide : « Aucun changement sur la période lue. » | 2 colonnes, écart 24 |

### 2.6 Section puissance / énergie (sans titre)

| Élément | Texte | Taille / condition |
|---|---|---|
| Puissance | « 85,7 W » / « — W » | 26 |
| État | « Allumée » / « Éteinte » | 24 |
| Compteur | « Énergie consommée (compteur de la prise) : 0,000 kWh — relevé il y a … » | |
| Suite | seulement si mesure de puissance : historique, périodes | |
| Stats | « Min … · Max … · Moyenne … · N points » ; « Énergie estimée sur la fenêtre : 0,0 Wh » (2 points ou plus) ; rien de dit si vide | |
| Courbe | escalier, « Puissance (W) » ; pas d'export | h 240 |

### 2.7 Section volet (sans titre)

| Élément | Texte | Condition / taille |
|---|---|---|
| Position | « Ouvert » / « Fermé » / « Ouvert à 35 % » ; « Position inconnue » ; extension : « État inconnu » | 26 / 18 |
| Mouvement | « ▲ Ouverture en cours », « ▼ Fermeture en cours », « ■ À l'arrêt » | 13 |
| Note extension | « Volet Somfy (RTS) : l'état affiché est le dernier ordre qu'Ostal lui a donné (d'après le dernier ordre d'Ostal), pas son état réel. Ouvrir et fermer seulement : si vous le bougez à la télécommande, Ostal ne le sait pas. » | petit |
| Note RTS Matter | « Moteur sans retour de position (radio à sens unique, type RTS) : seules les commandes sont possibles. » | sans position |
| Boutons | « ▲ Ouvrir », « ■ Stop » (absent pour extension), « ▼ Fermer » | |
| Curseur | « Ouverture : » 0–100 « % » + « Aller à cette position » (grisé tant que le curseur n'a pas bougé) ; « 0 % = fermé, 100 % = tout ouvert. » | avec position |
| Historique | périodes ; « Ouvertures depuis fermé sur la fenêtre : N » ; courbe « Ouverture (%) », infobulle « … % ouvert » | avec position ; h 180 |

### 2.8 Pont et appareils sans mesure

| Cas | Texte |
|---|---|
| Pont avec enfants | titre « Appareils exposés par ce pont » ; une ligne par enfant : lien « {émoji} {nom} » (ouvre sa fiche) + résumé « 19,84 °C · Ouvert · 85,7 W · Allumé · Ouvert à 35 % ▲ ouverture · pile 80 % (faible) » |
| Aucune capacité, description lue | « Cet appareil n'expose aucune mesure suivie par cette application. » |
| Description pas lue | « Description de l'appareil pas encore lue (il est peut-être endormi). » |

### 2.9 Actions (rangée qui passe à la ligne)

| Bouton | Infobulle | Condition / suite |
|---|---|---|
| « Reconnecter » | | toujours, même joignable ; aucun retour de réussite |
| « Nom et icône » | « Personnaliser le nom et l'icône » | masqué pendant l'édition |
| « Effacer l'historique » | « Supprime les mesures enregistrées sur le serveur pour cet appareil. » | toujours ; en ligne : « Effacer tout l'historique de cet appareil ? » « Oui, effacer » (rouge) « Annuler » ; réussite : ligne de journal « Historique effacé. » |
| « Oublier » | « Retire l'appareil de cette application (il reste dans Apple Home). » | masqué pour un appareil de pont ; « Oublier cet appareil ? » « Oui, oublier » (rouge) « Annuler » ; ferme la fiche. Sur un pont, la question ne cite pas ses enfants |

Les deux confirmations peuvent être ouvertes en même temps.

### 2.10 Éditeur nom et icône (en ligne, sous les actions)

| Élément | Texte | Taille |
|---|---|---|
| Champ | « Nom : » ; texte d'attente = nom annoncé ; Entrée enregistre | 200 |
| Liste d'icônes | « Automatique », « 🚪 Porte », « ▦ Fenêtre », « ▤ Volet », « 💡 Lumière », « 🔌 Prise », « 🌡 Thermomètre », « 🔘 Bouton » | |
| Boutons | « Enregistrer », « Annuler » | |
| Aide | « Nom vide : nom annoncé par l'appareil. Icône « Automatique » : déduite de ce qu'il mesure. » | petit |

### 2.11 « Infos techniques » (repliées par défaut ; grille 2 colonnes, écarts 12×3)

| Clé | Valeur |
|---|---|
| « État » | « ● Joignable » (vert) / « ● Connexion… » (orange) / « ● Injoignable » (rouge) ; « — nouvel essai automatique sous N s » ; raison en petit dessous |
| « Pile » | « 80 % » [+ « — pile faible, à remplacer »] ; rouge si pile faible ou < 20 % (le badge de tuile suit seulement « pile faible ») ; ligne absente sans pile |
| « Type » | types joints / « Type inconnu » |
| « Nœud » | 16 chiffres hexadécimaux |
| « Dernière communication » | « il y a N s / min / h » (pas de jours) / « jamais » |
| « Fabricant » | « fabricant — produit » (si connu) |
| « Nom de l'appareil » | si renommé |
| « Exposé par » | « {pont} (endpoint N) » (ou identifiant hexadécimal) + « Voir le pont » |

## 3. Fenêtre « Ajouter un appareil »

| Élément | Détail | Taille / état |
|---|---|---|
| Voile | sombre, avale les clics (cliquer dehors ne ferme pas) | plein écran |
| Carte | centrée, ombre | 380, marges 22, écart 10 |
| Titre | « Ajouter un appareil » | 18 gras |
| « × » | infobulle « Fermer » ; seule fermeture manuelle (Échap sans effet) | |
| Consigne | « Code de l'app Maison : 11 chiffres, ou code QR « MT:… ». » (saisie du texte, pas de lecture de QR) | |
| Champ | texte d'attente « 1234-567-8901 » ; Entrée valide ; grisé pendant l'appairage | pleine largeur |
| Bouton | « Appairer » ; grisé si champ vide ou occupé | |
| Champ vide | « Saisissez le code pour continuer. » | 12 |
| En cours | spinner + « Démarrage… » puis messages du serveur tels quels : « Recherche de l'appareil en mode appairage (mDNS _matterc._udp)… », « Aucune annonce ne correspond au code ; essai direct sur N appareil(s)… », « Appareil trouvé (…). Authentification par code (PASE) et installation des certificats sur {adresse}… » ; sans message : « Appairage en cours… » ; pas d'annulation | |
| Réussite | coche + « « {nom} » est appairé. Lecture de sa description en cours… » + toast ; champ vidé | |
| Échec | croix + message + toast ; champ vidé. Messages : « L'appairage a échoué (…) », « Un appairage est déjà en cours. », « Appareil introuvable : … Vérifiez que le mode appairage est toujours actif dans l'app Maison (le code expire au bout de quelques minutes) et que le Mac est sur le même réseau. », etc. | |
| Fermeture automatique | à tout changement d'état de la liaison (sauf resynchronisation) | |
| Réouverture | réussite et échec remis à zéro ; un appairage en cours reste affiché | |

## 4. Bandeau d'erreur (sous les onglets)

| Élément | Détail | Taille |
|---|---|---|
| Cadre | trait rouge à gauche, fond surface ; un seul à la fois (le dernier remplace) ; reste jusqu'à « × », réessai ou perte de liaison | marges 24×8 ; trait 4 ; rayon 8 |
| Icône | croix cerclée | 14 |
| Texte | « {Quoi} : » en gras rouge puis la cause (sans « : », tout en gras) | |
| « × » | infobulle « Fermer le message » | |
| « Réessayer » | seulement pour une commande, et si connecté ; renvoie la même requête | |

| Préfixe / message | « Réessayer » |
|---|---|
| « Changement de mode : … », « Reconnexion de l'appareil : … », « Oubli de l'appareil : … », « Personnalisation de l'appareil : … », « Commande du volet : … », « Commande de l'appareil : … », « Test de la règle : … » | oui |
| « Effacement de l'historique : … » | non |
| « Le plan n'a pas été enregistré [(brouillon gardé)] : … » | non |
| « Les règles n'ont pas été enregistrées [(brouillon gardé)] : … » | non |
| « Test impossible : les modifications ne sont pas enregistrées ({pourquoi}). » | non |

Causes (`net/error.rs`) : « Le serveur n'a pas répondu à temps. », « Serveur injoignable : … », « L'appareil est injoignable (…) », « Votre session n'est plus valable : reconnectez-vous. », « Ce compte n'a pas le droit de faire cela. », « Introuvable sur le serveur (appareil ou règle peut-être supprimé). », « Le serveur a refusé la demande (…) », « Erreur interne du serveur. », « Réponse inattendue du serveur (HTTP N). », etc. Les erreurs d'appairage vont au toast et à la fenêtre, pas ici.

## 5. Journal (bas de fenêtre)

| Élément | Détail | Taille |
|---|---|---|
| Replié (défaut) | « ▸ Journal · HH:MM:SS  {dernière ligne} » ; vide : « ▸ Journal » | h 28 ; texte 12 |
| Déplié | « ▾ Journal » + liste défilante collée en bas | h 180 ; lignes 12 |
| Contrôle | clic sur le texte ; infobulle « Montrer ou replier le journal » ; ni copie dédiée, ni filtre, ni effacement | |
| Contenu | 50 lignes max, en mémoire ; vidé à la perte de liaison, déconnexion ou autre serveur ; affiché aussi hors liaison (pas sur l'écran de connexion) | |

| Source | Texte |
|---|---|
| Liaison | « Connecté au serveur (version X). », « Liaison perdue : {raison} Nouvel essai dans N s. », « Autre serveur : Vos modifications non enregistrées … ont été abandonnées. » |
| Commande hors liaison | « Plus de connexion : commande non envoyée. » |
| Appareils | « {nom} injoignable[ : {détail}] », « {nom} de nouveau joignable » |
| Appairage | « Appairé : {nom} », « Échec d'appairage : … » |
| Règles | « Notification : {titre} — {message} », « Règle « {nom} » exécutée / en échec : {détail} » |
| Mode, caméras | « Mode : {mode}[ ({origine})] », « Détection ({classe}) : {caméra} » |
| Actions | « Historique effacé. », « Export enregistré dans {chemin} » |
| Erreurs | tout texte du bandeau |
| Adresse, session | « Adresse à distance utilisée : … », « Retour à l'adresse principale (…). », « Session fermée : le jeton a été révoqué sur le serveur. » et variantes ; avis libres du serveur |

## 6. Toasts

| Élément | Détail | Taille |
|---|---|---|
| Position | haut droite, décalage 24 ; haut fixé à 142 (52+36+42+12), pas de 76 entre toasts (ne tient pas compte du bandeau d'erreur ni de la rangée menu hors macOS) | largeur 296, texte 236, marges 12×10, ombre |
| Contenu | « 🔔 », titre gras, message secondaire, « × » (infobulle « Fermer ») | |
| Durée / nombre | 20 s ; 5 max (le plus ancien part) ; pas d'action au clic ; même icône pour un échec | |
| Sources | « Appairage terminé » / « « {nom} » est appairé. » ; « Appairage échoué » / {erreur} ; notification de règle (titre et message libres) | |
| Notification macOS | en plus, pour les règles ; titre 120 car., message 500 ; surplus : « Ostal » / « N autre(s) notification(s) non affichée(s) : voir le journal de l'application. » | |

## 7. Alertes de brouillon (à droite des onglets)

| Texte (orange, gras, bouton sans cadre) | Quand | Infobulle |
|---|---|---|
| « ⚠ Plan modifié ailleurs » / « ⚠ Règles modifiées ailleurs » | conflit | « Un autre client a modifié cette partie pendant votre édition : choisissez quelle version garder (onglet « Plan » / « Automatisations »). » |
| « ⚠ Plan non enregistré » / « ⚠ Règles non enregistrées » | refus serveur | « Le serveur a refusé cette version : {pourquoi} Elle reste ici, non enregistrée : corrigez-la. » |
| idem | brouillon incomplet | « Brouillon non envoyé : {pourquoi}. » |
| idem | échec passager | « Pas encore enregistré ({pourquoi}) : nouvel essai automatique. » |
| idem | liaison coupée | « La liaison avec le serveur est coupée : vos modifications sont gardées et repartiront à la reconnexion. » |

Clic : va à l'onglet (sans effet hors liaison). Absentes de la page « Mes connexions ». `{pourquoi}` des règles : `rules.rs`.

| Fenêtre à la fermeture | Détail |
|---|---|
| Titre « Modifications non enregistrées » | centrée, non redimensionnable, max 420, sans voile |
| « Ces modifications seraient perdues : {le plan / les règles (raison)}. » | si perte certaine |
| « Rester », « Quitter sans enregistrer » | une 2e demande de fermeture passe ; disparaît si plus rien à perdre ; ⌘Q quitte sans question (trace au journal technique) |

## 8. Gestes cachés

| Geste | Effet |
|---|---|
| Clic droit sur une tuile, son « ⋯ » ou un pont | ouvre la fiche (aucun menu contextuel) |
| Double-clic sur une tuile | le second clic est ignoré |
| Tab puis Espace / Entrée | activation du contrôle qui a le focus (comportement egui, lu dans `egui-0.37.0/src/context.rs`) |
| Échap | annule l'édition du nom et les confirmations ; sinon ferme la fiche ; laisse d'abord la main aux menus et fenêtres |
| Entrée | valide le code d'appairage ; enregistre le nom |
| Graphiques (réglages par défaut d'egui_plot 0.38, non essayés) | glisser pour déplacer, glisser sur un axe, zoom (pincement / ⌘ + molette), rectangle de zoom au clic droit glissé, double-clic pour réinitialiser ; clic sur la légende masque la série |
| Clic sur « ● adresse » | menu copier / se déconnecter |
| Menu Mac | Fichier : « Compte : … », « Exporter mes données… », « Importer des données… », « Mes connexions… », « Se déconnecter » ; Édition : ⌘Z, ⌘X, ⌘C, ⌘V, ⌘A ; ⌘M, ⌘H, ⌘Q |

## 9. Écarts de mots avec `docs/refonte/lexique-propose.md`

| Règle | Mots à l'écran | Lexique |
|---|---|---|
| R3 | « injoignable » (tuile, bandeau, fiche, phrase d'état, adresse, journal, erreurs), « Joignable », « de nouveau joignable », « Serveur injoignable : … » ; « ne répond pas » entre parenthèses | « ne répond plus » / « répondent » |
| R5 | « appairé », « Appairer », « Appairage en cours… », « ouvre l'appairage », « Appairé : », « Appairage terminé / échoué » | « Ajouter » ; pas d'« appairer » |
| R5 | « relevé il y a » (puissance) | « vérifié » ; pas de « relevé » |
| R5 | « Nœud », « endpoint », « mDNS _matterc._udp », « PASE », « certificats », « jeton » (journal), « CSV » | pas de mot technique (« CSV », « endpoint », « mDNS », « PASE » non listés nommément) |
| R4 | « Oublier » (infobulle « Retire… ») | verbes retenus : Retirer, Supprimer, Délier |
| R4 | « Effacer l'historique » (infobulle « Supprime… ») | Supprimer / Retirer |
| R4 | « Nom et icône », « Personnaliser » | « Modifier » |
| R4 | « Reconnecter » | verbe non prévu par la liste |
| R6 | fichier « matter-…csv » | produit = Ostal |
| R7 | onglet et infobulles « Automatisations » ; « Règles », « Test de la règle » | « automatismes » |
| R7 | « cette application » (2 fois), « journal de l'application » | « app » |
| R8 | « Oui, effacer », « Oui, oublier » ; « Oublier » et « Effacer l'historique » suivis d'une confirmation sans « … » | infinitif ; « … » si une confirmation suit |
| R5 (esprit) | « Un autre client a modifié… », « resynchronisation… », « Réponse inattendue du serveur (HTTP N) » | termes non listés |

R1 : « Allumée / Éteinte » désigne bien des lumières et prises (conforme).

## 10. Écarts internes (même chose, deux formes)

| Sujet | Formes |
|---|---|
| Température | tuile et pastille « 19,8 °C » ; fiche, stats, infobulle « 19,84 °C » ; axe à 1 décimale |
| Humidité | tuile « 48 % » ; fiche « Humidité 48,2 % » |
| Puissance | tuile « 86 W » ; fiche « 85,7 W » |
| Volet | tuile « 35 % » ; fiche « Ouvert à 35 % » |
| Genre | tuile « Ouverte / Fermée », « Allumée » ; section ouverture « Ouvert / Fermé » ; résumé des enfants « Allumé / Éteint » |
| Connexion | tuile « connexion… » gris ; Infos techniques « Connexion… » orange |
| Couleur injoignable | tuile et bandeau orange ; Infos techniques rouge |
| Fermer | « Fermer » (fiche) ; « × » (ajout, erreur, toast) |
| Confirmations | fiche : en ligne « Oui, … » puis « Annuler » ; ailleurs (`mac_confirm`) : bouton destructif à gauche, « Annuler » plein et par défaut |
| Doublons dans la fiche | « injoignable » (en-tête), bandeau, Infos techniques (état, délai, raison) |
| Glyphes de police | « 🔔 », « ⚠ », « ● », « ▲ ▼ ■ », émojis de la liste d'icônes et des enfants de pont, alors que les icônes de tuile sont dessinées |
