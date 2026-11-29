# Plan de la maison

[← Retour au README](../README.md)

Vue **Plan** de l'app Mac (⌘2).

## Consultation

Mode par défaut. Les pièces affichent leur température moyenne et le nombre d'ouvertures ;
chaque appareil placé montre son état en direct :

| Couleur | Signification |
|---|---|
| vert / orange | porte ou fenêtre fermée / ouverte |
| bleu, vert, orange | température < 18 °C, 18–24 °C, > 24 °C |
| jaune / gris foncé | prise allumée / éteinte, avec sa puissance |
| bleu / gris foncé | volet ouvert (avec son ouverture en %) / fermé ; ▲ ▼ pendant un mouvement |
| gris | appareil qui ne répond plus ou pas encore connu |
| point rouge | pile faible |

Survolez un appareil pour un résumé ; cliquez pour ouvrir sa fiche.

## Modification

**Maison › Modifier le plan** (⌘E, ou au clic droit sur le plan) ouvre la fenêtre du plan :

- **« + Étage »** ajoute un étage ; il se renomme et se supprime au clic droit ou par le menu
  **Maison**.
- **« + Pièce »** ajoute un rectangle de 4 × 3 m sur une grille magnétique de 50 cm. Déplacez-le
  en le faisant glisser, redimensionnez-le par son coin bas-droit, renommez-le dans la colonne.
  Les objets posés dans une pièce se déplacent avec elle.
- **Colonne** : glissez sur le plan les appareils et les caméras pas encore placés, ou un décor
  (porte, fenêtre, volet, lumière, prise, thermomètre, bouton).
- **Objet sélectionné** : ses réglages sont dans la colonne ; ⌫ le retire, ⌘Z annule.

La fenêtre enregistre seule ; fermez-la quand vous avez fini.

## Vue

Molette ou pincement pour zoomer, glisser dans le vide pour se déplacer, double-clic dans le vide
ou ⌘0 pour ajuster.

## Sauvegarde

Automatique dans `maison.json` (voir [Données](donnees.md)), à la fin de chaque geste. Le
mode démo utilise `maison-demo.json`, qui part d'un plan d'exemple à deux étages.

## Pièces d'Apple Maison

Elles ne peuvent pas être récupérées automatiquement : Matter ne transporte pas les pièces,
et la base HomeKit n'est accessible qu'à une application native Swift signée avec
l'autorisation HomeKit. Il faut donc dessiner les pièces une fois dans l'application.
