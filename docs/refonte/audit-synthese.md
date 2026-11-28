# Ostal Server : les 12 problèmes majeurs de l'existant (beta.4 et main)

Cette synthèse regroupe les quatre audits (`audit-accueil-menu.md`, `audit-appareils-cameras.md`,
`audit-connexion-activite.md` et `audit-reglages-installation.md`) et l'inventaire, tous écrans
confondus. Les captures citées sont celles de `scratchpad/ecrans/` (beta.4, mode démo, fenêtre
640 × 700). Un état qui n'a pas été capturé est noté « non capturé (code : fichier) ». Aucun
secret n'est recopié ici.

## Méthode de classement

Chaque problème est classé d'après trois critères :
- **la gravité** : bloquant (la tâche échoue, la saisie se perd, ou l'écran trompe), puis gênant ;
- **la fréquence** : un problème sur l'écran ou le menu de tous les jours passe devant un problème
  propre à une tâche rare ;
- **le risque** : sécurité, ou perte de données.

Les six défauts qu'Hamdi avait déjà repérés sont tous dans la liste. Ils sont marqués ★ :
débordement d'Activité, débordement de Réglages › Agents IA, formulaire de caméra, nom d'appareil
coupé, étape « Accès à distance activé » trompeuse, et « Terminer » qui cache la fenêtre.

---

## 1. On n'arrive jamais au bon endroit

**Gravité** : bloquant. **Zones** : menu, Vue d'ensemble, Connexion, Réglages.

- **Connexion : toujours le mauvais pli.** « Connecter un Mac ou un iPhone… », « Utiliser l'iPhone
  même hors de la maison », « Terminer l'accès à distance… » et « Configurer » ouvrent Connexion.
  On tombe sur le pli « ordinateur », ou sur le dernier pli ouvert, jamais sur le pli iPhone.
  Cause : `connect_open` n'est jamais réglé par la navigation.
- **Mot de passe : la racine des Réglages au lieu du compte.** « Changer mon mot de passe » mène à
  la racine des Réglages. Il reste trois clics jusqu'au compte.
- **Box : la racine des Réglages au lieu de la page Présence.** Pour « Donner le nouveau mot de
  passe » de la box, le menu ouvre la racine des Réglages. La Vue d'ensemble, elle, ouvre bien la
  page Présence.
- **Renvois sans lien.** Certains textes renvoient ailleurs sans lien : « dans Réglages ›
  Présence », « onglet Activité, filtre Agents d'IA ».
- **Le menu ne mène pas partout.** Il ne mène ni à Appareils, ni à Activité, ni à aucune
  sous-page.

**Captures** : `12-connexion.png` (état d'arrivée, pli ordinateur ouvert),
`03-vue-ensemble-defile-bas-taches.png` (les six raccourcis), `28-menu-barre-de-menus.png`.

**Source** : audit Connexion § 0 et problème 1 ; audit accueil G6, G14 ; inventaire § 3.7.

## 2. Une saisie se perd sans prévenir

**Gravité** : bloquant (perte de données et rupture du principe 8). **Zones** : Caméras, IA,
Connexion, tous les onglets.

- **Les onglets jettent le formulaire.** La barre d'onglets jette sans rien demander tout
  formulaire en cours. Le menu, lui, ignore le clic en silence. Ce sont deux règles opposées.
- **Le retour aux caméras jette les réglages IA.** « ‹ Retour aux caméras » perd les réglages IA
  qui n'ont pas été enregistrés.
- **Le code secret s'efface.** Le code qui vient d'être créé disparaît si l'on ouvre un autre pli
  ou si l'on cache la fenêtre. Pour le retrouver, il faut en créer un nouveau, ce qui casse les
  automatisations qui utilisaient l'ancien.

**Captures** : `11-cameras-descriptions-ia.png`, `15-connexion-changer-de-mode.png` ; non capturé
(code : `ui.rs` `open_tab`, `open_from_menu`).

**Source** : audit Caméras problème 1 ; audit Connexion problème 4 ; inventaire, point saillant 1.

## 3. Les contrôles sont presque invisibles, y compris l'interrupteur de sécurité

**Gravité** : bloquant (sécurité). **Zones** : toute l'app.

- **Contraste trop faible.** Les champs, les cases et les boutons radio sont dessinés en
  `surface_alt` sur `surface`, soit un contraste de 1,12:1. La règle WCAG 1.4.11 en demande 3:1.
- **On ne voit pas si les agents IA sont allumés.** La case « Autoriser les agents IA » ne se voit
  ni allumée ni éteinte. Elle se trouve sous environ 14 lignes de texte.

**Captures** : `24-reglages-agents-ia.png`, `26-agents-ia-allumes.png`,
`11a-cameras-descriptions-ia-milieu.png`, `32-installation-compte.png`.

**Source** : audit Réglages T1 et problème 1 ; audit Caméras § 0.

## 4. La Vue d'ensemble n'a pas de hiérarchie

**Gravité** : bloquant. **Zones** : le premier écran de l'app.

- **Le titre ne dit pas quoi regarder.** Il dit « Une chose à regarder » sans nommer la chose.
- **Le bouton utile se perd.** La carte État aligne quatre boutons « Voir » ou « Configurer » de
  même poids, en zigzag. Le seul bouton qui compte n'y ressort pas.
- **Le mode et les raccourcis sont hors de vue.** La carte Mode est coupée en bas de l'écran, et
  « Que voulez-vous faire ? » est replié dès qu'il y a une alerte.

**Captures** : `01-vue-ensemble.png`, `04-vue-ensemble-deux-choses-a-regarder.png`.

**Source** : audit accueil B1, B2, G3, G5 et problème 1.

## 5. Le menu de la barre de menus est illisible et incomplet

**Gravité** : bloquant. **Zones** : menu, la surface la plus utilisée.

- **L'état est la partie la plus pâle.** Il est écrit en éléments désactivés, donc grisés.
- **Le détail efface une ligne.** La phrase de détail remplace la ligne du sujet concerné, et
  l'information de cette ligne disparaît.
- **Une seule action, même avec deux problèmes.** Le second problème n'a aucune entrée.
- **Un échec de mode passe inaperçu.** Si le changement de mode échoue, l'erreur ne s'affiche que
  dans la fenêtre. Or la fenêtre est cachée.
- **Les modes ne disent pas ce qu'ils font.**

**Captures** : `28-menu-barre-de-menus.png`, `29-menu-sous-menu-mode.png` ; menu en alerte : non
capturé (code : `menu.rs`).

**Source** : audit accueil B4, G12, G16, G17, M9 et problème 2 ; inventaire M01.d.

## 6. Le code d'état visuel ment

**Gravité** : bloquant. **Zones** : icône, Vue d'ensemble, Appareils, Caméras.

- **L'icône dit le contraire de son sens.** L'icône « à regarder » est un cercle barré : on la lit
  comme un panneau d'interdiction.
- **Appareils se contredit.** Le titre annonce « 7 sur 8 », alors que les 8 lignes sont vertes.
- **Le neutre passe pour une panne.** « Détection absente en démo » est en rouge, et « Détection
  indisponible » s'affiche sous « La maison va bien ».
- **Le même état change de couleur.** « Injoignable » est orange dans la liste, gris dans le
  formulaire.

**Captures** : `01-vue-ensemble.png`, `04-vue-ensemble-deux-choses-a-regarder.png`,
`05-appareils-bas.png`, `07-cameras.png`, `09-cameras-modifier-garage.png`.

**Source** : audit accueil B3, G1, G2 et problème 4 ; audit Appareils problème 2.

## 7. Le serveur à l'arrêt : une marche à suivre en paragraphe, ou aucune

**Gravité** : bloquant. **Zones** : Vue d'ensemble, onglets, menu à l'arrêt.

- **Un paragraphe au lieu d'étapes.** En cas de blocage, la marche à suivre est un paragraphe, et
  le message est répété trois fois.
- **Aucune cause après une erreur.** L'arrêt après une erreur (Problem) ne donne aucune cause.
- **Trois onglets sur six deviennent des impasses.**
- **Les Réglages perdent leurs sections sans un mot.**
- **Le menu n'offre pas « Réessayer ».**
- **Deux titres pour deux arrêts.** L'utilisateur ne les distingue pas.

**Captures** : `40-arret-vue-ensemble.png`, `41-arret-appareils.png`, `42-arret-reglages.png`,
`43-arret-menu-barre-de-menus.png` ; Problem : non capturé (code : `controller.rs`,
`Phase::Problem`).

**Source** : audit accueil B5, B6, G18 à G24 et problème 3.

## 8. ★ Connexion : un accordéon exclusif, des renvois vers du contenu fermé, une étape qui ment

**Gravité** : bloquant. **Zones** : Connexion (accès à distance, notifications, raccourcis).

- **Les renvois pointent vers du contenu fermé.** Une seule carte s'ouvre à la fois. Or
  Notifications et « Changer de mode » renvoient à « l'accès à distance, juste au-dessus » et à
  « l'étape 4 ci-dessus », que l'accordéon a fermés.
- **★ L'étape « Accès à distance activé » affirme le contraire de l'état réel.**
- **Le chemin expert passe en premier.** PUT, Bearer et JSON occupent le corps de la carte ; le
  chemin simple, « Installer mes raccourcis », n'est qu'une aide grise.
- **Les réglages de l'accès à distance sont ailleurs.** « Adresse publique » et « Relais de
  confiance », qui le modifient, sont rangés dans Réglages.

**Captures** : `14-connexion-notifications.png`, `15-connexion-changer-de-mode.png`,
`12c-connexion-replie.png` ; Relais de confiance : non capturé (code : `relays.rs`,
`ui/pages.rs`).

**Source** : audit Connexion § 0, problèmes 2 et 3.

## 9. ★ La place est mal employée : débordements, troncatures, murs de texte

**Gravité** : bloquant pour Activité, gênant ailleurs. **Zones** : Activité, Agents IA, Appareils,
toutes les pages en démo.

- **★ Activité déborde.** La rangée de filtres et le tableau sortent de la fenêtre (bordure droite
  absente). Les colonnes ont une largeur fixe et coupent « Agent d'IA · Claude Code ». L'historique
  est gardé 6 mois, mais on ne remonte qu'à 7 jours.
- **★ Agents IA déborde.** Le texte d'introduction touche le bord droit de la fenêtre, et le
  tableau Jamais / Sensible déborde.
- **★ Les noms d'appareils sont coupés.** « Chambre — capteur endor… » est tronqué à 168 px dans
  une colonne de 280 px, suivi d'un « joignable » répété sur chaque ligne.
- **Le bandeau de démonstration prend trop de place.** Il occupe 25 à 35 % de la hauteur sur
  chaque page, avec le mot de passe écrit en clair.
- **Des murs de texte.** Les aides de 11 px s'empilent sur 2 à 4 lignes avant chaque contrôle.
- **Rien ne signale qu'il y a une suite.** Le contenu est coupé sans aucun signe de défilement.

**Captures** : `16-activite.png`, `24-reglages-agents-ia.png`, `25-agents-ia-listes.png`,
`25b-agents-ia-listes-bas.png`, `05-appareils.png`, `06c-appareils-un-injoignable.png`,
`19-comptes-ajouter.png` (formulaire coupé par le bandeau).

**Source** : audit Activité (B, débordement) et problème 5 ; audit Agents IA § 4 ; audit Appareils
§ 1 ; audits Réglages T2 et T4, accueil G4 et G5.

## 10. ★ Les formulaires : celui de la caméra est technique et long, aucun ne suit les règles de macOS

**Gravité** : bloquant pour la caméra, gênant ailleurs. **Zones** : caméra, comptes, IA,
installation.

- **★ Le formulaire de caméra trompe et se parcourt mal.**
  - Les exemples ressemblent à des valeurs déjà saisies : « Entrée », une URL complète.
  - Le formulaire fait environ 1 000 px de haut, et les boutons sont tout en bas, dans l'ordre
    inverse du HIG (« Enregistrer · Tester · Annuler »).
  - Les champs débordent sous la barre de défilement.
  - Le jargon arrive avant le besoin : « rtsp:// », « mosaïque ».
  - On peut enregistrer une caméra sans l'avoir testée.
  - Régler les modes coûte une dizaine de clics par caméra.
- **Ailleurs, les formulaires se contredisent.**
  - L'erreur s'affiche sous le dernier champ, et non sous celui qui est en faute.
  - Les boutons changent d'ordre et de style d'un écran à l'autre.
  - « Reprendre cette sauvegarde » est grisé sans en donner la raison.
  - Les confirmations suivent deux grammaires : alertes natives d'un côté, confirmations en ligne
    de l'autre.

**Captures** : `08-cameras-ajouter.png`, `08b-cameras-ajouter-bas.png`,
`09b-cameras-modifier-garage-bas.png`, `19b-comptes-ajouter-bas.png`,
`21-comptes-nouveau-mot-de-passe.png`.

**Source** : audit Caméras § 5, § 6 et problèmes 3 et 4 ; audit Réglages T5, T6 et problème 4.

## 11. Les Réglages sont une longue page de cartes sans état, et les extensions sont muettes

**Gravité** : gênant. **Zones** : Réglages, Présence, extensions.

- **Une page trop longue.** Huit cartes s'étendent sur trois écrans. Aucune ne montre la valeur du
  réglage (« Éteint », « Pas reliée », « 2 comptes »).
- **Des sous-pages qui remplacent la page.** Elles s'ouvrent avec un fil d'Ariane comme sur le
  web.
- **L'expert au même niveau que le reste.** Les réglages d'expert (adresse publique, relais) sont
  posés à côté des comptes. L'avertissement de sécurité des relais est en aide grise, après le
  bouton.
- **Les extensions sont muettes.** Météo (Open-Meteo) et Somfy (cloud Overkiz) appellent des
  services tiers, et l'app du Mac n'en dit rien : ni état, ni confidentialité. La Bbox ne se règle
  que sur le Mac, et ni l'un ni l'autre côté ne le signale.

**Captures** : `17-reglages.png`, `17b-reglages-milieu.png`, `17c-reglages-bas.png`,
`18-reglages-comptes.png`, `23-reglages-presence.png` ; Relais, Météo et Somfy : non capturés
(code : `relays.rs`, `crates/server/web/extensions.js`).

**Source** : audit Réglages § 1, T3 et problèmes 2 et 5 ; inventaire § 4 et point saillant 6.

## 12. ★ L'installation se termine dans le vide

**Gravité** : gênant, mais au pire moment : c'est la première impression.

- **★ « Terminer » cache la fenêtre sans transition.** L'utilisateur ne voit jamais l'app
  installée. Il ne lui reste qu'une icône, décrite en mots (« une arche avec un point »).
- **L'iPhone n'est pas guidé**, alors que l'étape 1 l'annonçait.
- **La case de démarrage n'apparaît pas comme un choix.** « Lancer à l'ouverture de session » est
  cochée par défaut sans qu'on le voie comme un choix fait.
- **Le choix arrive trop tard.** Il faut défiler deux écrans avant de pouvoir choisir entre
  « nouvelle maison » et « sauvegarde ».

**Captures** : `34-installation-terminee.png`, `34c-installation-terminee-bas.png`,
`30-premiere-installation-accueil.png`, `30b-premiere-installation-accueil-bas.png`.

**Source** : audit Installation § 5.1 et § 5.5, problème 5 ; inventaire E06.

---

## Juste en dessous du classement

- L'empreinte du certificat, longue de 95 caractères, est à comparer à la main (`12-connexion.png`).
- Le coût de l'IA est mal cadré : Opus est le modèle par défaut, et le plafond se compte en nombre,
  pas en argent (`11-cameras-descriptions-ia.png`).
- L'alerte de suppression n'est pas marquée destructive (`10-cameras-confirmation-supprimer.png`).
- « Tout couper » reste actif quand il n'y a rien à couper (`27-agents-ia-confirmation-tout-couper.png`).
- Deux icônes presque identiques côte à côte dans la barre de menus : celle du serveur et celle du
  client (`28-menu-barre-de-menus.png`).

## Ce qu'il faut garder (accord des quatre audits)

- **Le modèle de résumé `overview.rs`.** Il est sans interface, partagé par l'icône, le menu et la
  fenêtre, et testé.
- **Le principe 3** : ce qui n'est pas configuré n'est pas une panne.
- **Les confirmations natives.** Elles ont Annuler par défaut, un verbe précis, et disent la
  conséquence en une phrase.
- **Les secrets jamais réaffichés.**
  - Un mot de passe collé dans l'adresse de la caméra passe tout seul dans son champ
    (`absorb_credentials`).
  - Le code secret n'est montré qu'une seule fois.
- **Les étapes numérotées avec leur état**, comme dans la carte iPhone.
- **La raison d'un bouton grisé**, quand elle est écrite.
- **Le vocabulaire grand public**, et les messages honnêtes sur Funnel et Tailscale.
