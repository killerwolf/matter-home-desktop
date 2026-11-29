# Inventaire de l'app « Ostal » (egui) : caméras, événements, connexion, fenêtres, menus

Source : `crates/client/src` au commit `91c3dbf`, lecture du code seule (rien lancé ni compilé).
Chemins relatifs à `crates/client/src/ui/` sauf mention. `—` : taille non fixée par le code (taille egui).

Repères : fenêtre « Ostal » 1280 × 800 par défaut et au minimum (`main.rs`). Police : légende/small 11, corps/bouton 13, titre 15, en-tête 18. Espaces xs 4, sm 8, md 12, lg 16, xl 24. Rayons md 6, lg 8, carte 10.

## 1. Caméras : cadre de l'onglet

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Onglet | « Caméras » | barre 42 | ouvre la page (`shell.rs:497`) | 4e onglet : Appareils, Plan, Températures, Caméras, Automatisations |
| Page | | marge 24 / 16 | mosaïque ou caméra en grand à gauche (`mod.rs`, `View::Cameras`) | connecté |
| Panneau événements | | 360 fixe, à droite | voir § 5 | affiché aussi en caméra en grand et sans caméra |
| Retour aux sources | | | caméra ouverte gardée en mémoire egui : revenir à l'onglet la rouvre (`cameras.rs:250`) | caméra supprimée : retour mosaïque |
| Phrase d'état (au-dessus) | « La maison va bien. » ou « … : » + détail | 36 | issue de `protocol::status` (`shell.rs:60`) | compte appareils et caméras injoignables |
| Bouton de la phrase | « Voir la caméra » | h. min 24 | ouvre l'onglet (`shell.rs:468`) : mosaïque ou dernière caméra ouverte | seulement si aucun appareil injoignable et ≥ 1 caméra injoignable ; singulier même pour plusieurs |

## 2. Mosaïque (`cameras.rs`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Titre vide | « Aucune caméra » | 18, marge haute 24 | `:263` | aucune caméra |
| Texte vide 1 | « Les caméras s'ajoutent depuis Ostal Server, dans l'onglet « Caméras » : adresse de la caméra, identifiant et mot de passe. » | 13 | aucun bouton | idem |
| Texte vide 2 | « Elles apparaîtront ici dès qu'elles seront enregistrées. » | 13 | | idem |
| Grille | pas de titre de pièce | tuile ≥ 260, écart 10, défilement vertical | ordre : pièces alphabétiques (sans accent ni casse), puis nom ; sans pièce en dernier (`:106`) | colonnes selon largeur (3 à 1280 px, calculé) |
| Zone image | | 16:9, rayon 6, fond vidéo | clic sur toute la tuile : caméra en grand, en « Fluide » (`:344`) | survol : trait 1,5 accent + curseur main |
| Nom | nom de la caméra | 13, rangée 26 | | grisé si injoignable |
| Pièce | nom de la pièce (rien si aucune) | 11, à droite | | |
| Pastille | « injoignable » | point 7 + 11, orange | `:286` | statut injoignable seulement |
| Direct | image du lecteur | | flux **réduit** uniquement (`:83`) | 4 tuiles au plus (`MAX_LIVE_TILES`), visibles ; hors écran : rien dessiné, flux coupé |
| Image fixe | | rognée pour remplir | rafraîchie toutes les 20 s, nouvel essai 30 s (`snapshot.rs`) | caméra joignable sans flux réduit ou au-delà de 4 |

### Textes dans la zone image

| Texte exact | Quand |
|---|---|
| « Éteinte en mode {Présent/Absent/Nuit/Vacances} » | éteinte par le mode : ni flux ni image (`:223`) |
| « Éteinte dans ce mode » | statut `Off` non couvert par la ligne précédente |
| « Vérification en cours… » | statut inconnu |
| « Injoignable depuis 14:02 » / « … depuis hier 22:15 » / « … depuis le 03/11 à 14:02 » / « … depuis le 31/12/2025 à 23:59 » | injoignable avec heure (`camera_text.rs:21`) |
| « Caméra injoignable » | injoignable sans heure |
| « Image en cours de chargement… » | image fixe pas encore reçue (`snapshot.rs:101`) |
| « Pas d'image : {raison} » | échec ; raisons : « erreur interne », « ressources épuisées », « image illisible », « réponse inattendue », « le serveur a répondu {code} », détail serveur ou message réseau (§ 12) |
| « Pas de flux réduit : ouvrez la caméra pour voir le direct » | sans flux réduit et image fixe impossible (serveur trop ancien, caméra absente, pas de session) |
| « Trop de flux en même temps (maximum 4) : ouvrez la caméra » | au-delà de 4 et image fixe impossible (mêmes cas) |
| messages du lecteur (§ 4) | tuile qui lit un flux ; elle continue de le lire si la caméra devient injoignable (`:155`) |

Textes présents dans le code mais jamais affichés : « Hors de l'écran » (`:244`, inatteignable), « Sans pièce » (tests seuls), les mots « Joignable », « Injoignable », « Éteinte », « Inconnu » rendus par `status_text().0`.

## 3. Caméra en grand (`cameras.rs:444`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Retour | « ‹ Mosaïque » | — | revient à la mosaïque | toujours |
| Nom | nom de la caméra | 18 gras | | |
| Pièce | nom de la pièce | 13 secondaire | | si posée dans une pièce |
| Libellé | « Qualité » | à droite | | |
| Choix | « Fluide » | — | flux réduit (défaut) | grisé sans flux réduit |
| Info-bulle grisée | « Cette caméra n'a qu'un flux : la qualité haute. » | | | survol de « Fluide » grisé |
| Choix | « Haute » | — | flux principal ; oublié au retour | sélectionné d'office sans flux réduit |
| Rappel | « Connexion à distance : le flux principal est lourd, « Fluide » est conseillé. » | 11 | | à distance + « Haute » + flux réduit existant |
| Zone vidéo | | 832 × 468 max, rétrécit en 16:9, rayon 4 | lecteur sans contrôle ; image au bon rapport, bandes | toujours appelé, même injoignable |
| Format | « H264 · 1920×1080 » ou « H264 » | 11 | `:213` | si connu du serveur |
| État | « Injoignable : {motif} ({détail}) · Injoignable depuis … » | 11, orange | `:186` | injoignable ; détail et heure facultatifs |
| État | « Pas encore vérifiée. » | 11 | | statut inconnu |

Aucun autre contrôle : pas de plein écran, son, capture, zoom, ni Échap.

Motifs (`camera_text.rs:7`) : « ne répond pas (éteinte, hors réseau ou RTSP désactivé) », « identifiant ou mot de passe refusé », « adresse du flux introuvable », « réponse inattendue (pas une caméra RTSP ?) », « échec de la connexion ».

## 4. Lecteur (`player.rs`) et fenêtre de direct du Plan

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Caméra disparue | « Cette caméra n'existe plus. » | | `:95` | supprimée du modèle |
| Éteinte | « Caméra éteinte en mode {mode}. » | | n'ouvre rien | éteinte par le mode |
| Sans flux réduit | « Cette caméra n'a pas de flux réduit. » | | pas de repli | mode sans contrôle, flux réduit demandé |
| Vidéo | | fond rayon 4 | | en direct : aucun texte |
| Voile | | noir alpha 150 | dernière image figée sous le message | message après au moins une image |
| Roue + message | voir table suivante | 15, marge 16 | centré | |
| Bouton | « Réessayer » | — | rouvre la liaison (`:265`) | états définitifs, sauf session expirée |

| État | Texte exact | Roue |
|---|---|---|
| Connexion | « Connexion au serveur… » | oui |
| Attente | « Connexion à la caméra… » | oui |
| Attente, injoignable | « Caméra injoignable : {motif}. {Injoignable depuis …. }Nouvelle tentative automatique… » | oui |
| Caméra perdue | « Flux interrompu : {motif}. Reprise automatique… » | oui |
| Liaison coupée | « Flux interrompu : {raison}. Reprise automatique… » ; raisons : « erreur interne du client », « connexion coupée (…) », « échange websocket refusé », « le serveur ne répond plus », « connexion fermée par le serveur », « flux vidéo invalide », « le serveur a fermé le flux », « le serveur a refusé le flux (code N) » (`../net/stream.rs`) | oui |
| Codec | « Cette caméra envoie du {H.265/MJPEG/…}, que l'application ne sait pas lire (seul le H.264 l'est). Choisissez un flux H.264 dans la configuration de la caméra. » | non |
| Serveur ancien | « Le serveur est trop ancien pour la lecture vidéo : mettez à jour Ostal Server. » | non |
| Absente | « Cette caméra n'existe plus sur le serveur. » | non |
| Flux absent | « Cette caméra n'a pas ce flux. » | non |
| Refus | « Le serveur a refusé cette demande de flux : mettez à jour l'application et le serveur. » | non |
| Session | « Votre session a expiré : reconnectez-vous. » | non |
| Sans serveur | « Pas de connexion avec le serveur. » | non |
| Décodeur | « Le décodage vidéo n'est pas disponible sur ce Mac ({cause}). » | non |

Fenêtre ouverte par un clic sur une caméra du **Plan** (`plan.rs:766`, `:1490`) : seul usage du lecteur **avec** choix.

| Élément | Texte exact | px | Effet / état |
|---|---|---|---|
| Fenêtre flottante egui | titre = nom de la caméra (secours « Caméra ») | 480 × 300 par défaut | déplaçable, redimensionnable, case de fermeture |
| Nom répété | nom, en gras | | |
| Choix | « Flux réduit » / « Flux principal » | | caméra avec flux réduit ; l'ancien flux se ferme aussitôt ; sans flux réduit : principal, pas de choix |

## 5. Panneau des événements et clips (`events.rs`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Panneau vide | rien | 360 | `:77` | serveur trop ancien |
| Titre | « Événements » | 18 | | |
| Bouton | « Actualiser » | petit | relit la liste (`:82`) | aussi relu seul quand un passage apparaît ou change |
| Ligne détection | « Détection : {n} caméra(s) analysée(s) » | 11 | | active |
| idem | « Détection suspendue sur {n} caméra(s) : {raison \| serveur surchargé} » | 11 | | en pause |
| idem | « Détection {moteur} » | 11 | texte du serveur | indisponible |
| Avis | « Événements indisponibles : {message} » | 11 | | échec de lecture |
| Avis | « Clip ouvert dans le lecteur du Mac. » / « Clip indisponible : {cause} » (« ouverture impossible (…) », « aucun lecteur n'a ouvert le clip », « dossier temporaire (…) », message réseau) | 11 | | après « Ouvrir dans QuickTime » |
| Attente | « Chargement… » | marge 8 | | liste vide non lue |
| Vide | « Aucun événement ces 7 derniers jours. » | | | liste vide lue |
| Liste | | défilement | 50 événements au plus, 24 vignettes au plus (`../net/events.rs:23`) ; séparateur entre lignes | |
| Vignette | vide si absente | 112 × 63 | **non cliquable** | |
| Titre | « Personne » / « Chat » / « Chien » / « Véhicule » / « Objet », joints par « , » ; suffixe « · en cours » | gras | | |
| Sous-titre | « {caméra} · 14:05 » ou « {caméra} · 03/11 14:05 » | 11 | `:354` | |
| Description | texte du serveur ; « (menace : suspect) » / « (menace : critique) » | 11, à la ligne ; orange / rouge | `:342` | si décrite |
| Bouton | « Lire le clip » | petit | lit sous la ligne ; un seul clip à la fois | si clip |
| Bouton | « Fermer le clip » | petit | ferme | clip ouvert |
| Bouton | « Ouvrir dans QuickTime » | petit | télécharge puis `/usr/bin/open` (lecteur par défaut du Mac) | si clip |

### Lecteur de clip (`events.rs:224`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Chargement | « Téléchargement du clip… » puis « Décodage… » | 11 | | avant la 1re image |
| Erreur (rouge) | « Lecture impossible : {cause}. » / « Clip illisible : {cause}. » / « Clip indisponible : {cause}. » / « Le clip n'a pas pu être décodé. » / « Lecture impossible : fil d'exécution indisponible. » | | remplace tout le lecteur (`../clip.rs`) | échec |
| Image | | largeur du panneau, rapport conservé | | lecture automatique à l'ouverture |
| Lecture / pause | « ⏸ » / « ▶ », info-bulles « Pause » / « Lecture » | — | bascule | durée connue |
| Barre | sans valeur | reste − 150, min 60 | glisser : saut au relâchement ; clic : saut immédiat | |
| Temps | « 0:07 / 0:30 » | 11 mono | suit le glissement | |
| Case | « Boucle » | — | rejoue en boucle (décochée au départ) | |

Fermeture automatique si l'événement sort de la liste. Clips téléchargés effacés après 24 h, au lancement.

Observation de code (non vérifiée à l'exécution) : après une coupure, la liste est vidée (`clear`) et n'est relue que par « Actualiser » ou une nouvelle détection ; d'ici là « Chargement… » reste.

### Ce qui s'affiche par-dessus

| Élément | Texte exact | px | Quand / état |
|---|---|---|---|
| Toast (haut droite) | « 🔔 » + titre + message, bouton « × » (info-bulle « Fermer ») | 296, pas de 76 | notification de règle, appairage ; 20 s, 5 au plus (`mod.rs:2669`) ; les détections vont au journal, pas en toast |
| Notification macOS | titre et message du serveur | | notification de règle, app ouverte ; surplus : « Ostal » / « {n} autre(s) notification(s) non affichée(s) : voir le journal de l'application. » (`notify.rs`) |

## 6. Écran de connexion : cadre et formulaire (`connect.rs`)

Plein écran quand `LoggedOut`, `CertificateChanged` ou `Incompatible` (ni barre du haut, ni journal). Carte centrée à 122 px du haut : 420 px (marges 28/24) pour le formulaire, 480 px (24/22) pour les écrans de certificat et de versions ; écart vertical 6.

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Message en tête | voir « Messages » | rouge | `:344` | erreur sans champ ou raison du retour |
| Logo | arche Ostal | 32 | | formulaire seulement |
| Titre | « Maison » | 18 gras | | |
| Accroche | « Connexion à votre serveur Ostal » | secondaire | | |
| Recherche | roue + « Recherche d'Ostal Server sur le réseau de la maison… » | 12 | Bonjour (`:417`) | aucun serveur approuvé, pas de saisie manuelle, rien trouvé encore |
| Libellé | « Adresse du serveur » | 12 gras | | aucun serveur trouvé |
| Champ | indice « 192.168.1.20:8443, mac-mini.local ou https://maison.exemple.fr » | toute la largeur (364) | | grisé pendant la connexion |
| Aide | « Elle s'affiche sur le Mac serveur : menu › Connecter un Mac ou un iPhone… Un nom de domaine (https://nom) est vérifié par son certificat public, sans empreinte. » | 12 | | |
| Libellé | « Adresse à distance (facultatif) » | 12 gras | | |
| Champ | indice « https://maison.exemple.fr, mac-mini.exemple.ts.net ou 100.x.y.z » | idem | plusieurs séparées par un espace | prérempli ; vidé si autre serveur sans retouche (`:88`) |
| Aide | « Le même serveur, joint par Tailscale quand vous n'êtes pas chez vous. L'app essaie l'adresse ci-dessus, puis celle-ci. Plusieurs : séparez par un espace. » | 12 | | |
| Note | « Vérifiée par un certificat public, sans empreinte : l'app se connectera à {noms} et refusera tout autre nom. Vérifiez qu'il s'agit bien de votre serveur. » | 11 | `:105` | nom de domaine sur le 443 dans le champ à distance |
| Libellé + champ | « Identifiant » | 364 | | |
| Libellé + champ | « Mot de passe » (masqué) | 364 | Entrée = « Se connecter » | effacé dès l'envoi ou l'échec |
| Erreur sous champ | icône 14 + texte | 12 gras rouge, bordure 1,5 | `:383` | champs adresse, à distance, mot de passe |
| Bouton principal | « Se connecter » | 364 × 30 | serveur approuvé : envoi ; sinon lecture de l'empreinte d'abord (`:644`) | grisé tant qu'adresse, identifiant ou mot de passe vide |
| Roue | | | | pendant lecture d'empreinte ou envoi |
| Bouton | « Revenir à ce serveur » | — | reprend la session quittée (`:513`) | seulement après « Changer de serveur » du panneau perdu |
| Mention | « Autre adresse : son certificat devra être approuvé. » | 11 | | adresse différente de l'approuvée |
| Mention | « Le certificat de ce serveur est déjà approuvé. » | 11 | | adresse approuvée |
| Bouton | « Ce serveur a été réinstallé : oublier son certificat » | petit | oublie empreinte et jeton, **sans confirmation** (`:524`) | sous la mention précédente ; grisé pendant la connexion |
| Note | « La connexion est chiffrée ; le mot de passe n'est jamais conservé. » | 12 | | toujours |
| Lien | « Détails ▸ » / « Détails ▾ » | 12 | déplie | |
| Détail | « Seuls l'adresse, l'empreinte du certificat et un jeton de session sont gardés sur ce Mac. Le mot de passe n'est lu que le temps de la connexion, puis effacé de la mémoire ; il n'est jamais écrit sur le disque ni dans le journal. » | 11 | | déplié |

### Serveur trouvé (remplace les deux champs d'adresse, `:575`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Titre | « Ostal Server trouvé » | 18 gras | | ≥ 1 serveur trouvé |
| Texte | « Ce Mac pilote la maison. Ostal l'a trouvé tout seul. » | | | |
| Carte par serveur | nom + « Trouvé sur ce réseau » + coche « joignable » | marge 10, rayon 8, bord 1,5 si choisie | clic : choisit | 1re choisie d'office |
| Mention | « ✓ Serveur trouvé » | vert | | |
| Lien | « Saisir une adresse à la main » | — | revient aux champs, arrête la recherche ; pas de retour inverse sur l'écran | grisé pendant la connexion |
| Texte | « Puis connectez-vous avec votre compte. » | 12 | | |

D'après le code : en mode « trouvé », les erreurs rattachées à l'adresse ou à l'adresse à distance (serveur injoignable, délai, certificat public refusé) ne sont affichées nulle part, leurs champs étant absents (`:417-477`).

### Messages affichés sur cet écran

| Texte exact | Emplacement |
|---|---|
| « Identifiant ou mot de passe incorrect. » ; « Trop de tentatives de connexion. Réessayez dans {s} s. » / « … Patientez un instant. » | sous le mot de passe |
| « Adresse du serveur invalide : {cause}. » ; « Serveur injoignable : {cause} » ; « Le serveur n'a pas répondu à temps. » ; « Réponse incompréhensible du serveur : {cause} » ; « Le certificat du serveur n'est pas celui que vous aviez approuvé. » | sous l'adresse |
| « Le certificat HTTPS de cette adresse n'est pas reconnu : il doit être délivré par une autorité publique, pour ce nom exact, et être encore valable. Vérifiez le nom saisi et que le relais (« tailscale serve », reverse proxy…) fonctionne, ou utilisez l'adresse directe du serveur (IP ou nom .local, port 8443). » | sous l'adresse |
| « Votre session a expiré ou a été révoquée : reconnectez-vous. » (+ « {erreur} L'ancien jeton, déjà refusé, y est peut-être resté. ») | en tête |
| « Votre session sur l'ancien serveur n'est pas fermée : l'application la reprend au prochain démarrage, sauf si vous vous connectez à un autre serveur. » | en tête, après « Changer de serveur » (panneau perdu) |
| « Impossible de démarrer la connexion (ressources du système). » ; « Le fichier de connexion est incomplet : reconnectez-vous au serveur. » ; « Le fichier de connexion est illisible (…). » ; « … est abîmé : reconnectez-vous au serveur. » ; « Impossible de supprimer le fichier de connexion (…). » ; « Aucun serveur approuvé : saisissez son adresse. » | en tête (fichier de connexion) |
| « Vos modifications non enregistrées du plan [et des règles] ont été abandonnées. » | en tête, ajouté à la raison |

## 7. Approuver le certificat (`connect.rs:683`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Titre | « Approuver ce serveur ? » | 18, carte 480 | | après lecture de l'empreinte |
| Sous-titre | « Première connexion à {hôte:port} » | | | |
| Cas public : hôte | nom | 18 gras | | nom de domaine sur 443 |
| Cas public : texte | « Le certificat de ce nom a été vérifié : il est délivré par une autorité publique pour exactement ce nom, et encore valable. Il n'y a aucune empreinte à comparer. Approuvez seulement si ce nom est bien celui de votre serveur : l'app refusera ensuite tout autre nom ou tout certificat qui ne serait pas valable pour lui. » | | | |
| Cas autosigné : texte | « Le serveur présente un certificat qu'il a fabriqué lui-même. Comparez son empreinte avec celle affichée au lancement du serveur (ou par la commande « ostal-server fingerprint »). Si elles sont identiques, approuvez : seul ce certificat sera accepté ensuite. » | | | |
| Empreinte | « Empreinte SHA-256 reçue : » + valeur mono à la ligne | | | |
| Champ | « Empreinte attendue (facultatif) : » | 240 | compare en direct | |
| Retour | « Identique à l'empreinte saisie. » (vert) / « Cette empreinte est différente de celle que vous avez saisie : n'approuvez pas. » (rouge) | | | champ rempli |
| Bouton | « Annuler » | — | retour formulaire, mot de passe effacé | |
| Bouton | « Approuver et se connecter » | — | envoie les identifiants | grisé si différence |

## 8. Certificat changé (`connect.rs:752`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Message | modifications abandonnées | rouge | | s'il y en avait |
| Titre | « Le certificat du serveur a changé » | 18 rouge, carte 480 | | pas de logo |
| Texte | « Le serveur {url} ne présente plus le certificat que vous aviez approuvé. Rien n'a été envoyé et la connexion est refusée. » | | | |
| Texte | « Cela arrive si le serveur a été réinstallé ou si son dossier de données a été remplacé. Cela peut aussi signaler un autre appareil qui se fait passer pour lui. » | | | |
| Valeurs | « Empreinte approuvée : » / « Empreinte présentée : » | mono | | |
| Case | « Je sais pourquoi le certificat a changé et je veux approuver le nouveau » | | arme le bouton | |
| Bouton | « Oublier l'ancien certificat… » | — | oublie aussitôt, retour au formulaire (aucune feuille ne suit) | grisé sans la case |
| Bouton principal | « Réessayer » | — | relance la connexion | |

## 9. Versions incompatibles (`connect.rs:801`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Message | modifications abandonnées | rouge | | s'il y en avait |
| Titre | « Versions incompatibles » | 18 rouge, carte 480 | | |
| Texte | « Ce client parle la version {a} du protocole, le serveur la version {b} : mettez à jour {l'application/le serveur}. » ou « Ce client et le serveur ne parlent pas la même version du protocole : mettez à jour l'application ou le serveur. » | secondaire | `../net/ws.rs:233` | |
| Bouton | « Changer de serveur » | — | **déconnexion** : jeton révoqué (`backend.logout`) | |
| Bouton principal | « Réessayer » | — | relance | |

## 10. Plus de connexion à la maison (`shell.rs:642`)

Carte 480 px centrée (marges 24/22, écart 10, à 24 px du haut du contenu), à la place de tout onglet, panneau événements compris.

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Connexion : titre | roue + « Connexion au serveur… » | 18 gras | | état `Connecting` |
| Connexion : texte | « Ostal essaie de joindre {adresse}. » | | **aucun bouton** | si adresse connue |
| Perdu : titre | « Plus de connexion à la maison » | 18 gras | | `Reconnecting` |
| Motif | « Liaison perdue : le serveur ne répond plus. » / « Aucun serveur n'a répondu à {adresse}. » / « Aucun serveur n'a répondu. » | | `:741` | déjà joint / jamais |
| Conseil | « Le Mac serveur est peut-être en veille ou éteint : vérifiez qu'il est allumé et qu'Ostal Server est ouvert. » | | | |
| Délai | « Nouvel essai automatique dans {s} s au plus. » | | pas de décompte propre | |
| Bouton | « Changer de serveur » | — | écran de connexion **sans** fermer la session (`leave_server`) | |
| Bouton principal | « Réessayer maintenant » | — | relance | |
| Mention | « Aucune donnée n'est affichée ni modifiable tant que le serveur n'est pas joint. » | 12 | | |

### Cadre autour pendant la coupure (`shell.rs`)

| Élément | Texte exact | px | Effet / état |
|---|---|---|---|
| Barre du haut | logotype « Ostal » ; « Mode : {mode} ▾ » grisé, info-bulle « Mode de la maison : indisponible sans connexion » | 52 | « + Ajouter » absent |
| Adresse | « ● {adresse} · injoignable » (orange) / « · connexion… » | 12, 48 car. max | non cliquable |
| Phrase | « Plus de connexion à la maison » / « Connexion au serveur… » | 36 | |
| Onglets | grisés | 42 | alertes « ⚠ Plan non enregistré » / « ⚠ Règles non enregistrées », info-bulle « La liaison avec le serveur est coupée : vos modifications sont gardées et repartiront à la reconnexion. » |
| Journal | « ▸ Journal · {dernière ligne} » ; « Liaison perdue : {raison} Nouvel essai dans {s} s. » | 28 / 180 déplié | info-bulle « Montrer ou replier le journal » |

Connecté, la même zone d'adresse (« ● adresse · version [· à distance] ») ouvre au clic un menu : « Copier l'adresse », « Se déconnecter / changer de serveur » (déconnexion avec révocation). Info-bulle : « {adresse} / Adresse utilisée (à distance) : … / Serveur {v} / Clic : copier l'adresse ou changer de serveur ». Pendant la resynchronisation : « ● resynchronisation… ».

## 11. Mes connexions (`connections.rs`)

Accès : barre de menus Fichier › « Mes connexions… » uniquement. Les onglets deviennent « ‹ Maison » (mène toujours à Appareils) et « Mes connexions ».

### Carte 1 : la liste (marge 20, pleine largeur)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Titre | « Mes connexions » | 18 gras | | |
| Texte | « Les téléphones et ordinateurs où votre compte est ouvert. Couper ferme la connexion tout de suite. » | secondaire | | |
| Attente | roue + « Chargement… » | | | lecture |
| Erreur | message réseau ; « Ce serveur ne gère pas encore les connexions : mettez-le à jour. » ; « Plus de connexion : la liste n'a pas pu être lue. » + « Réessayer » | rouge | relit | échec |
| Vide | « Aucune connexion ouverte pour l'instant. » | secondaire | | |
| Colonnes | « Téléphone ou ordinateur », « Dernier accès », « Où », (vide) | 11 ; écarts 28 × 10 | cette app d'abord, puis la plus récente ; pas de tri manuel | |
| Nom + type | nom ; « App web / App Mac / App » + « · iPhone / iPad / Android / ordinateur » ; « App pas encore à jour » | gras + 11 | | |
| Dernier accès | « Maintenant » (< 2 min), « 18:31 », « Hier, 22:10 », « 12/11, 21:04 » | | | |
| Où | « Sur place » / « À distance (Tailscale) » | | | |
| Mention | « Cette app » | 11 | pas de bouton | connexion courante |
| Bouton | « Couper » | — | demande confirmation sur place | autres |
| Confirmation | « Couper » (rouge) + « Annuler » | — | coupe / renonce | une ligne à la fois |
| Question | « Couper « {nom} » ? Il devra se reconnecter avec son identifiant et son mot de passe. » | rouge, sous le tableau | | confirmation en cours |
| Note | « Une connexion coupée ne peut plus rien faire : ses raccourcis cessent de marcher. Ce téléphone ou cet ordinateur devra se reconnecter avec son identifiant et son mot de passe. » | 11 | | sinon |
| Résultat | « Connexion « {nom} » coupée. » (vert) ; « Cette connexion était déjà fermée. » ; « Plus de connexion : rien n'a été coupé. » ; message réseau (rouge) | | liste relue (`mod.rs:1689`) | après coupure |

Pas de bouton d'actualisation : lecture à l'ouverture, après une coupure, ou par « Réessayer ».

### Carte 2 : le chemin vers la maison (`:150`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Titre | « Comment ce Mac joint la maison » | 18 gras | | |
| Texte | « Ostal Server se trouve tout seul sur le réseau de la maison. L'adresse Tailscale ne sert que hors de chez vous. » | | | |
| Colonne 1 | « joignable » / « pas en ce moment » ; « Sur le réseau de la maison » ; « Trouvé tout seul sur le réseau de la maison. Rien à taper. » | écart 24 | | selon la route utilisée |
| Colonne 2 | « Activé » / « Pas encore » ; « À distance : par Tailscale » ; « Hors de la maison, Ostal passe par Tailscale. » / « Le serveur donne son adresse Tailscale à la prochaine connexion. » | | | adresse Tailscale connue ou non |
| Lien | « Détails ▸ » / « Détails ▾ » | — | déplie | |
| Lignes | « Adresse locale » (« — » si aucune), « Adresse Tailscale », « Trouvé » {nom · url} | mono | non copiables par bouton | déplié |
| Texte | « Aucun Ostal Server trouvé sur ce réseau. » | 11 | | après recherche vide |
| Bouton | « Chercher à nouveau » + roue | — | recherche Bonjour (affiche seulement) | grisé pendant la recherche |

## 12. Fenêtre « Données » : Exporter / Importer (`mod.rs:1759-2000`)

Carte modale 420 px (marge 22, écart 10), voile sombre qui bloque les clics, ombre.

| Élément | Texte exact | Effet | Quand / état |
|---|---|---|---|
| Sélecteur système (export) | titre « Exporter mes données » ; nom « ostal-AAAAMMJJ.ostal » ; filtre « Sauvegarde Ostal » | annuler : rien | menu |
| Sélecteur système (import) | titre « Importer des données » ; filtre « Sauvegarde Ostal » (.ostal, .matterhome) | | menu |
| Titre carte | « Données » (18 gras) | | tous les états |
| Occupé | roue + « Téléchargement de la sauvegarde… » / « Lecture de la sauvegarde… » / « Vérification de la sauvegarde… » / « Envoi de la sauvegarde… » ; bouton « Fermer » | ferme la carte sans annuler la requête (la réponse la rouvre) | |
| Export réussi (vert) | « Exporté dans {chemin} » puis « Ce fichier contient les clés privées de votre maison, les mots de passe de vos caméras et les heures d'ouverture des portes : transférez-le par AirDrop ou clé USB, ne le partagez pas, et supprimez-le une fois l'import fait. » ; « OK » | ferme | |
| Échec (rouge) | « Export impossible : {m} » / « Import impossible : {m} » ; « OK » | | |
| Confirmation | « Importer {chemin} ? » + résumé « {n} appareils, {n} pièces, {n} règles[, {n} caméras], sauvegarde du JJ/MM/AAAA à HH:MM. » | | sauvegarde validée par le serveur |
| Suite du résumé | « {n} règle(s) désactivée(s) à l'import, adresse de webhook incomplète (contenu conservé, à corriger puis réactiver) : « … ». » | | si concerné |
| Texte | « Les données du serveur seront remplacées. Le serveur redémarre pour appliquer l'import (une copie de secours de ses données est gardée à côté) ; l'application se reconnecte toute seule. » | | |
| Boutons | « Importer » (destructif) · « Annuler » (plein, à droite) | | même identité |
| Avertissement (rouge) | « ATTENTION : cette sauvegarde porte une AUTRE identité Matter (fabric X, n appareil(s)) que celle du serveur (…). Si vous continuez, les appareils appairés avec l'identité du serveur ne seront plus reconnus : il faudra les réappairer un par un. » | « celle du serveur (illisible) » possible | identité différente |
| Case | « Remplacer l'identité du serveur » ; « Cochez la case pour continuer. » (11) | arme le bouton | idem |
| Boutons | « Oui, remplacer l'identité et importer » · « Annuler » | | grisé sans la case |
| Annulations | « Import annulé : l'identité Matter diffère, elle doit être remplacée par une confirmation séparée. » / « Import annulé : le serveur n'est plus celui qui a vérifié cette sauvegarde. Choisissez-la de nouveau. » | « OK » | garde-fous |
| Accepté | « Import accepté. Le serveur redémarre pour l'appliquer : la connexion va se couper puis revenir d'elle-même. » ; « OK » | | survit à la coupure ; les autres états sont fermés par une coupure |

Limite de lecture : 128 Mo (commentaire du code). Autres messages serveur possibles : « Ce fichier n'est pas une sauvegarde Ostal valable (…) », « Rien à exporter pour l'instant : aucun appareil n'est appairé. », « Un import est déjà en attente : le serveur va redémarrer pour l'appliquer. », « Une préparation est déjà en cours : réessayez dans un instant. », « Cette sauvegarde porte une autre identité Matter… », « Le fichier est trop volumineux pour le serveur. », « Ce compte n'a pas le droit de faire cela. », « Erreur interne du serveur. » (`../net/error.rs`).

## 13. Question à la fermeture (`mod.rs:850-966`)

| Élément | Texte exact | px | Effet | Quand / état |
|---|---|---|---|---|
| Fenêtre egui centrée | « Modifications non enregistrées » | ≤ 420, non repliable, non redimensionnable, sans voile | | fermeture avec plan ou règles qui ne peuvent pas partir |
| Texte | « Ces modifications seraient perdues : {liste}. » ; « le plan (…) », « les règles (…) » joints par « ; » ; causes : « la liaison avec le serveur est coupée », « un autre client a modifié ce document : choisissez quelle version garder », refus du serveur, contrôle local (ex. webhook incomplet) | | | |
| Bouton | « Rester » | — | annule | |
| Bouton | « Quitter sans enregistrer » | — | quitte | |

La question disparaît seule s'il n'y a plus rien à perdre. À la fermeture, envoi des brouillons complets (1,5 s au plus). Non dessinée sur l'écran de connexion.

## 14. Barre de menus macOS (`native_menu.rs:376-485`)

| Menu | Élément exact | Raccourci | Effet | Actif |
|---|---|---|---|---|
| Ostal | « À propos de Ostal » | | panneau standard | toujours |
| Ostal | « Masquer Ostal » / « Masquer les autres » / « Tout afficher » | ⌘H / ⌥⌘H / — | standard | toujours |
| Ostal | « Quitter Ostal » | ⌘Q | ramène la fenêtre puis ferme (question si besoin) | toujours |
| Fichier | « Compte : {identifiant} » | | information, grisée | masquée si inconnu |
| Fichier | « Exporter mes données… » | | § 12 | connecté ou resynchronisation |
| Fichier | « Importer des données… » | | § 12 | idem |
| Fichier | « Mes connexions… » | | § 11 | idem |
| Fichier | « Se déconnecter » | | déconnexion avec révocation, **sans confirmation** | session ouverte (aussi pendant une coupure) |
| Édition | « Annuler » | ⌘Z | champ de texte | toujours |
| Édition | « Couper » / « Copier » / « Coller » / « Tout sélectionner » | ⌘X / ⌘C / ⌘V / ⌘A | champ de texte ; actions standard si une fenêtre système a le focus | toujours |
| Fenêtre | « Réduire » / « Zoom » | ⌘M / — | standard | toujours |

Absents : « Rétablir », « Fermer la fenêtre » (⌘W), Présentation, Aide, Réglages. Les éléments grisés n'ont pas d'explication. macOS peut ajouter ses propres entrées (non vérifié).

Menu de repli hors macOS (`shell.rs:146`) : « Fichier » avec compte, « Exporter mes données… », « Importer des données… » (info-bulle grisée « Indisponible : plus de connexion au serveur »), « Se déconnecter » ; **pas de « Mes connexions… »**.

## 15. Gestes et comportements cachés

| Geste / comportement | Détail |
|---|---|
| Tuile entière cliquable | seuls indices : trait et curseur au survol |
| Tuile hors écran | flux coupé ; 4 directs au plus, les autres en image fixe sans indication |
| Reprise automatique | liaison fermée quelques secondes après qu'on cesse d'afficher la caméra |
| Entrée | valide la connexion depuis le champ « Mot de passe » seulement |
| Cartes « trouvé » | cliquables pour choisir un serveur |
| Barre du clip | glisser (saut au relâchement) ou clic |
| Échap | aucun effet en caméra en grand, fenêtre « Données », question de fermeture, écrans de connexion (il sert au panneau d'appareil ailleurs) |
| Clic sur le voile | ne ferme pas la fenêtre « Données » |
| Seconde demande de fermeture | pendant la question : quitte sans enregistrer (`mod.rs:871`) |
| Quitter par le Dock ou le système | d'après le commentaire du code, passe sans question ; seule une ligne de journal |
| Info-bulles seules | « Fluide » grisé, ⏸/▶, adresse de la barre du haut, alertes d'onglets, menu grisé hors macOS |
| Options de lancement | `--cameras`, `--camera NOM` (ouvre en grand), `--import F`, `--import-preview` (`main.rs`) |

## 16. Mots : écarts avec `docs/refonte/lexique-propose.md`

Le lexique vise Ostal Server ; ses règles sont ici appliquées à l'app cliente. La décision 6 laisse « Exporter mes données… » hors refonte.

| Mot actuel | Où | Règle | Mot du lexique |
|---|---|---|---|
| « injoignable », « Injoignable depuis… », « Caméra injoignable », « Serveur injoignable » | mosaïque, grand, lecteur, barre du haut, erreurs | R3, l.25 | ne répond plus |
| « joignable » | serveur trouvé, carte 2 de Mes connexions | R3, l.25 | répond |
| « Éteinte en mode X », « Caméra éteinte en mode X. », « Éteinte dans ce mode » (trois formules) ; effets de mode « éteintes / en diffusion » | caméras, menu Mode | décision 2 | Arrêtée / En direct / Surveillance |
| « direct » / « Fluide », « Haute » d'un côté, « Flux réduit », « Flux principal » de l'autre | grand / fenêtre du Plan | R5, l.47 | vidéo principale / allégée |
| « flux » (« Pas de flux réduit », « Trop de flux », « Flux interrompu », « adresse du flux ») | caméras | R5, l.47 | vidéo |
| « RTSP », « H.264 », « codec » affiché (« H264 · … ») | motifs, lecteur, grand | R5 | sans mot technique |
| « Activé » / « Pas encore » | carte 2 Mes connexions | R1, l.24 | Actif |
| « empreinte », « certificat », « SHA-256 » | connexion, certificat | R5, l.42 | code de vérification |
| « jeton de session », « jeton » | détails de connexion, messages, journal | R5, l.29 | accès |
| « relais », « reverse proxy » | erreur de certificat public | R5 / décision 3 | « Relais de confiance » gardé sous « Avancé » avec explication |
| « https://… », « url » affiché | indices, certificat changé, carte 2 | R5, R7 | adresse |
| « révoquée », « révoqué » | session expirée, journal | l.28, décision 1 | accès retiré |
| « application » à côté de « app » | lecteur, versions, import, notifications | R7 | app |
| « client » (« Ce client parle… », « Un autre client a modifié ») | versions, alertes | R5, R7 | app |
| « protocole » | versions incompatibles | R5 | |
| « identité Matter », « fabric », « appairés », « réappairer » | import | R5, R6, l.45 | ajoutés |
| « Appairage en cours… », « Appairage terminé » | barre du haut, toasts | R5 | ajout |
| « webhook » | résumé d'import | R5 | |
| « Détection suspendue / analysée » | événements | R1 | Active / Inactive |
| « Oublier l'ancien certificat… » (points de suspension sans feuille) | certificat changé | R8 | sans « … » |
| « oublier son certificat » | connexion | R4 | Retirer |
| « Couper » = connexion (conforme) et aussi Édition › Couper | menus, Mes connexions | R4 | |
| « Annuler » = renoncer (dialogues) et défaire (Édition ⌘Z) | | R4 | |
| « Importer / Exporter des données » alors que le reste dit « sauvegarde » | menus, fenêtre | l.44, point 6 | Reprendre / Enregistrer une sauvegarde |
| « Maison » (titre de connexion) vs « Ostal » (barre du haut, menus) | connexion | R6 | |
| « Changer de serveur » : garde la session (panneau perdu) ou la révoque (versions, menu d'adresse) | | R4 | |
| « Réessayer » / « Réessayer maintenant » / « Actualiser » / « Chercher à nouveau » | divers | R4 | |
| « À propos de Ostal » (élision absente) | menu | typographie | À propos d'Ostal |
