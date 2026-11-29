# Guide d'utilisation

[← Retour au README](../README.md)

L'app **Ostal** pour Mac. Le même guide s'ouvre par **Aide › Aide d'Ostal** (⌘?).

## Se connecter

L'app cherche Ostal Server sur le réseau de la maison : choisissez-le, puis saisissez
l'identifiant et le mot de passe du compte créé sur le serveur. Sans réponse, ou pour une autre
adresse, **Saisir une adresse à la main** (par exemple `192.168.1.20:8443` ou `mac-mini.local` ;
sur le Mac serveur : **Connecter ▸ Un ordinateur…**) et, si vous voulez, une **adresse à
distance** ([Accès à distance](acces-distant.md)).

1. La première fois, l'app montre le **code de vérification** du serveur. Approuvez seulement
   s'il est celui affiché sur le Mac serveur (**Approuver et se connecter**). Seul ce code sera
   accepté ensuite. Un nom de domaine vérifié par une autorité publique n'a pas de code à
   comparer.
2. Les fois suivantes, la connexion est automatique : l'app garde l'adresse, le code et votre
   accès, jamais le mot de passe. Si l'accès a expiré ou a été retiré, l'écran de connexion
   revient avec l'adresse remplie.
3. Si le code change (serveur réinstallé, ou autre appareil qui se fait passer pour lui), la
   connexion est **refusée** et les deux codes sont affichés. Pour approuver le nouveau : cochez
   la case, puis **Retirer l'ancien code**.

**Plus de connexion à la maison** : vérifiez que le Mac serveur est allumé. L'app réessaie seule ;
**Réessayer** force un essai, **Changer de serveur…** revient à l'écran de connexion en gardant
votre accès à celui-ci (**Revenir à ce serveur**). Rien n'est affiché ni commandé tant que le
serveur ne répond pas.

## La fenêtre

600 × 520 par défaut (440 × 400 au minimum), taille et place gardées. Une barre unique :
**Appareils · Plan · Caméras**, le **mode** de la maison à droite et, sur Caméras,
**Événements**. Une ligne orange n'apparaît que s'il y a un point à regarder (**Voir**). Tout le
reste est dans la barre de menus, et ce qu'on trouve au clic droit y est aussi.

| | |
|---|---|
| ⌘1 à ⌘4 | Appareils, Plan, Caméras, Températures |
| ⌘N · ⇧⌘N | Ajouter un appareil · Nouvel automatisme |
| ⌘E · ⌥⌘A | Modifier le plan · Automatismes |
| ⌘I · ⌥⌘E | Afficher la fiche · Événements |
| ⌘0 · ⌘R | Ajuster le plan · Actualiser |
| ⌘, · ⌘W | Réglages · Fermer la fenêtre |

Sur un clavier français, ⌘1 à ⌘4 se tapent sans Maj.

**Réglages** (⌘,) : **Serveur** (compte, version, code de vérification, comment ce Mac joint la
maison, copier l'adresse, Changer de serveur…, Se déconnecter…), **Connexions** (les téléphones
et ordinateurs où votre compte est ouvert, **Couper…**) et **Journal**.

## Ajouter un appareil

1. App **Maison** (iPhone, iPad ou Mac) → appui long sur l'appareil → **Réglages** (roue dentée
   en bas).
2. Faites défiler, puis touchez **Activer le mode jumelage**. Maison affiche un code à
   11 chiffres (par exemple `1234-567-8901`), valable quelques minutes.
3. Dans Ostal : **Fichier › Ajouter un appareil…** (⌘N), collez le code, **Ajouter**. Un code QR
   `MT:…` convient aussi.

L'appareil reste dans l'app Maison : Ostal devient un contrôleur de plus, sur sa propre
« fabric » Matter. Pas de Bluetooth : l'appareil est déjà sur le réseau. Chaque code ne sert
qu'une fois, un seul ajout à la fois.

**Capteurs sur pile** : réveillez-les (appui sur leur bouton) juste avant. Voir
[Dépannage](depannage.md).

## Ponts : volets derrière une TaHoma

Un **pont Matter** (Somfy TaHoma Switch, par exemple) expose plusieurs appareils : ajoutez-le
comme les autres. **Chaque volet devient un appareil**, avec son nom, sa place sur le plan et ses
automatismes. Le pont n'est pas dans la grille : **Présentation › Ponts**, ou « Par … » dans les
informations techniques d'un volet. Seul le pont se supprime d'Ostal, avec tous ses appareils.
Un moteur **RTS** ne connaît pas sa position : la fiche le dit.

## Appareils

Les appareils sont rangés par pièce. Un clic sur une rangée bascule une lampe, ouvre, ferme ou
arrête un volet, et ouvre la fiche d'un capteur ou d'une porte. **Une prise ne se commande que
par son interrupteur.** Le clic droit (ou « ⋯ ») : Renommer…, Réessayer, Informations
techniques…, Exporter en CSV…, Supprimer l'historique…, Supprimer d'Ostal… (l'appareil reste
dans l'app Maison).

La **fiche** montre l'état, la commande, une courbe (15 min, 1 h, 24 h, 7 j) et les derniers
changements. **Renommer…** change le nom (vide : celui de l'appareil) et l'icône, partout.

## Plan, températures, caméras

- **Plan** : mêmes gestes qu'aux appareils ; **Modifier le plan** (⌘E) ouvre sa fenêtre
  ([Plan](plan.md)).
- **Températures** (⌘4, ou un clic sur la température d'une pièce) : une courbe par thermomètre,
  sur 1 h, 24 h ou 7 j. Un clic sur une puce masque sa courbe ; au survol, minimum et maximum.
- **Caméras** : la mosaïque ; un clic ouvre une caméra en grand (« ‹ Caméras » ou Échap pour
  revenir). **Qualité haute** : au clic droit ou dans Présentation.
- **Événements** (⌥⌘E) : à la place de la mosaïque, ou à droite sur une grande fenêtre. Un clic
  sur une capture lit le clip ; au clic droit, **Ouvrir dans QuickTime** et **Lire en boucle**.

## Automatismes

**Maison › Automatismes** (⌥⌘A) : voir [Automatisations](automatisations.md).

## Sauvegarde

**Fichier › Enregistrer une sauvegarde…** et **Reprendre une sauvegarde…** : voir
[Données](donnees.md). Le fichier contient les clés de la maison, les mots de passe des caméras
et les heures d'ouverture des portes : ne le partagez pas.

## Options de lancement

| Commande | Effet |
|---|---|
| `ostal` | lance l'app et se connecte au serveur |
| `ostal --plan`, `--edit-plan` | ouvre le plan ; avec la fenêtre « Modifier le plan » |
| `ostal --rules` | ouvre la fenêtre « Automatismes » |
| `ostal --temperatures [--period 1h\|24h\|1w]` | ouvre les températures |
| `ostal --cameras`, `--camera X` | ouvre la mosaïque, ou la caméra dont le nom contient X |
| `ostal --device X`, `--add` | ouvre la fiche d'un appareil, ou la feuille d'ajout |
| `ostal --import F`, `--import-preview`, `--error-preview` | essais et captures |
| `RUST_LOG=debug ostal` | journaux détaillés |

Les appareils simulés et le diagnostic mDNS sont des options du serveur : `ostal-server --demo`
et `ostal-server --discover`. Avec l'app installée depuis le DMG :

```bash
"/Applications/Ostal.app/Contents/MacOS/ostal" --plan
```
