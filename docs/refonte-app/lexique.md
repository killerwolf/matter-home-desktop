# Lexique de l'app « Ostal »

Il reprend le lexique validé du serveur (`docs/refonte/lexique-propose.md`, règles R1 à R9 et
décisions du 28/11/2026) et le prolonge vers moins de mots. En cas de doute, le serveur fait foi.

## 1. Règles ajoutées pour l'app

| # | Règle | Exemple |
|---|---|---|
| A1 | **Pas de texte pour dire que tout va bien.** On ne signale que l'anormal. | « La maison va bien. » disparaît de la fenêtre |
| A2 | **Une phrase au plus** dans un état vide, une erreur ou une alerte (deux si un risque l'exige). | « Aucun appareil » + bouton |
| A3 | **Pas de consigne permanente** : l'aide est dans le menu Aide ou en info-bulle. | paragraphe du plan retiré |
| A4 | Le nom suffit : pas de « : », pas d'étiquette redondante à côté d'un contrôle clair. | « Allumer ou éteindre » retiré |
| A5 | Menus : majuscule au premier mot seulement ; « … » si une feuille ou une alerte suit (R8). | « Ajouter un appareil… » |
| A6 | Nombres courts à l'écran : une décimale pour une température, entier pour % et W (≥ 10 W) ; « 7 j ». | « 19,8 °C » partout |

## 2. Changements

| Actuel | Proposé | Où | Règle |
|---|---|---|---|
| injoignable, « Appareil injoignable », « Injoignable depuis… » | **ne répond plus** (« depuis 18:02 ») | tuiles, fiche, caméras, plan, automatismes | R3 |
| joignable | **répond** | Réglages, connexion | R3 |
| Une chose à regarder : « X » est injoignable depuis 18:02. | **X ne répond plus** (plusieurs : « 2 points à regarder ») | ligne d'alerte | A2 |
| Voir l'appareil / Voir la caméra | **Voir** | ligne d'alerte | A4 |
| Mode : Présent ▾ · automatique | **Présent ▾** (« Mode automatique » dans le menu) | barre d'outils | A4 |
| + Ajouter | **Ajouter un appareil…** (menu et état vide) | | R8 |
| Appairer, Appairage en cours…, est appairé | **Ajouter**, Ajout en cours…, est ajouté | feuille d'ajout | R5 |
| Code de l'app Maison : 11 chiffres, ou code QR « MT:… ». | **Code de l'app Maison (11 chiffres ou « MT:… »)** | feuille d'ajout | A2 |
| Aucun appareil appairé pour l'instant. (+ 1 phrase) | **Aucun appareil** | état vide | A2 |
| Nom et icône | **Renommer…** (nom et icône dans la feuille) | menu, clic droit | R4 |
| Effacer l'historique | **Supprimer l'historique…** | menu | R4 |
| Oublier | **Supprimer d'Ostal…** (alerte : « Il reste dans l'app Maison. ») | menu | R4 |
| Reconnecter | **Réessayer** | fiche, clic droit | R4 |
| Infos techniques | **Informations techniques…** | menu | |
| Exporter en CSV | **Exporter en CSV…** | menu | A5 |
| Allumer ou éteindre | *(retiré)* | fiche | A4 |
| Mesure reçue il y a… | *(seulement au-delà de 10 min)* « Mesure de 14:02 » | fiche | A1 |
| Énergie consommée (compteur de la prise) : … — relevé il y a … | **Compteur : 12,4 kWh** | fiche | A2, R5 |
| via TaHoma (démo) | *(fiche seulement)* « Par TaHoma » | | A1 |
| Volet Somfy (RTS) : … (2 phrases) | **État d'après le dernier ordre d'Ostal.** | fiche | A2 |
| Ouverture : [curseur] Aller à cette position · 0 % = fermé… | curseur « Fermé — Ouvert » | fiche | A3 |
| Automatisations, règle | **Automatismes**, automatisme | partout | R7 |
| + Nouvelle règle | **Nouvel automatisme** | menu, liste | |
| Essayer maintenant | **Essayer** | éditeur | A4 |
| Activée | *(interrupteur seul)* | éditeur | A4 |
| Seulement si / Alors / Quand | **Quand · Si · Alors** | éditeur | A4 |
| Pas plus d'une exécution toutes les | **Au plus une fois toutes les** | éditeur | |
| Appeler une adresse web | **Envoyer à une adresse web** | action | R5 |
| ✏ Modifier le plan / ✔ Terminer | **Modifier le plan** (menu) / **Terminé** | plan | R8 |
| Recentrer | **Ajuster le plan** (⌘0) | menu | |
| Ce plan est vide. Cliquez sur… | **Plan vide** + « Dessiner le plan » | état vide | A2 |
| Appareils à placer / Caméras à placer / Objets non connectés | **Appareils · Caméras · Décor** | plan, modifier | A4 |
| Qualité : Fluide / Haute ; Flux réduit / Flux principal | **Qualité haute** (coche) | menu, clic droit | R5 |
| flux | **vidéo** (« vidéo allégée ») | caméras | R5 |
| Éteinte en mode X, Caméra éteinte en mode X., Éteinte dans ce mode | **Arrêtée en mode X** | caméras | décision 2 |
| (caméra sans détection) | **En direct** ; **Surveillance** | caméras | décision 2 |
| Événements + Actualiser + Détection : N caméra(s) analysée(s) | **Événements** | colonne | A1 |
| Aucun événement ces 7 derniers jours. | **Rien depuis 7 jours** | colonne | A2 |
| Lire le clip / Ouvrir dans QuickTime | clic sur la vignette / **Ouvrir dans QuickTime** | événement | A4 |
| 1 h · 24 h · 1 semaine | **1 h · 24 h · 7 j** | températures, fiche | A6 |
| Exporter mes données… / Importer des données… | **Enregistrer une sauvegarde… / Reprendre une sauvegarde…** | menu Fichier | Validé le 29/11/2026 (décision 6 du serveur : hors refonte alors) |
| Mes connexions…, page « Mes connexions » | **Réglages › Connexions** | | |
| Couper « X » ? Il devra se reconnecter avec… | **Couper « X » ?** « Il faudra se reconnecter avec le mot de passe. » | alerte | A2 |
| Se déconnecter / changer de serveur | **Se déconnecter…** et **Changer de serveur…** | Réglages › Serveur | R4 |
| Maison + Connexion à votre serveur Ostal | **Ostal** | connexion | A2 |
| Recherche d'Ostal Server sur le réseau de la maison… | **Recherche de la maison…** | connexion | A4 |
| Trouvé sur ce réseau · joignable · ✓ Serveur trouvé | le nom du Mac, coché | connexion | A1 |
| empreinte SHA-256 | **code de vérification** | certificat | R5 |
| jeton de session | **accès** | détails | R5 |
| Plus de connexion à la maison (+ 3 phrases) | **Plus de connexion à la maison** + « Vérifiez que le Mac serveur est allumé. » | liaison perdue | A2 |
| Réessayer maintenant | **Réessayer** | liaison perdue | A4 |
| Journal (barre) | **Journal** (menu Aide) | | |
| Un autre client a modifié… | **Modifié ailleurs** | bandeaux | R5, A2 |
| Revenir à la version du serveur / Afficher sa version / Garder la mienne | **Annuler mes changements / Voir l'autre / Garder la mienne** | bandeaux | R5 |
| Modifications non enregistrées · Quitter sans enregistrer | gardés | fermeture | |
| identité Matter, « Remplacer l'identité du serveur » | **Cette sauvegarde vient d'une autre maison.** · « Remplacer ma maison actuelle » | reprise | R6 |
| Import accepté | **Reprise acceptée** | reprise | |
| certificat | **code de vérification** | connexion, certificat | R5 |
| Informations, Infos | **Afficher la fiche** ; « Informations techniques… » | menus | |
| Réduire ; Plein écran | **Placer dans le Dock** ; **Activer le mode plein écran** | menus | mots de macOS |
