# Lexique proposé : textes de l'interface d'Ostal Server (refonte)

Relu : les 47 maquettes (texte visible) et `archi-recommandee.md` (§ 1 principe 5, § 3, § 8). Les identifiants P/F/I/A/M sont ceux des maquettes. Les textes déjà bons ne sont pas touchés.

## 1. Règles

| # | Règle | Exemple |
|---|---|---|
| R1 | Un service, un réglage ou une fonction est **Actif / Inactif** (verbes : Activer / Désactiver). **Allumé / Éteint** ne vaut que pour une vraie lumière, prise ou appareil physique (historique inclus : « Lampe du salon allumée »). | Agents IA : actif ; Météo active ; Descriptions par IA : inactives |
| R2 | Les états de présence et de lieu s'écrivent en mots complets : **À l'intérieur / À l'extérieur**, jamais Dedans / Dehors. | Emplacement : À l'extérieur |
| R3 | Un appareil ou une caméra qui ne réagit pas **« ne répond plus »** (jamais « injoignable », « pas de réponse » mélangés). Tout va bien = « répondent ». | 7 appareils sur 8 répondent |
| R4 | Un geste, un verbe. **Ajouter** (nouvel objet), **Relier / Délier** (la box), **Modifier** (ajuster un réglage), **Changer** (remplacer un mot de passe ou un choix), **Supprimer** (objet entier), **Retirer** (clé, mot de passe enregistré, accès), **Couper** (connexion ouverte). « Régler… » ne sert plus de bouton. | « Régler… » → « Modifier… » |
| R5 | Pas de mot technique : jeton, relais, flux, empreinte, relevé, URL, cloud, appairer, appel (API). On dit ce que la chose fait pour la personne : accès, adresse, code de vérification, vérifier, service en ligne. Les noms propres (Tailscale, Open-Meteo, Somfy, Anthropic) restent, expliqués une fois. | « Jeton de lecture » → « Accès du widget » |
| R6 | « Matter » désigne le protocole seulement ; le produit est Ostal. Pas de « identité Matter ». « Matter Home Server » reste le nom de l'ancienne app. | |
| R7 | Un mot pour un concept : « adresse » (pas URL), « automatismes » (pas automatisations), « app » (pas application), « vérifier » (pas relever), « droits » des agents. | |
| R8 | Boutons : verbe à l'infinitif qui dit ce qui arrive ; « … » seulement si une feuille ou une alerte suit. Jamais « Terminer » seul (ambigu : finir ou arrêter). | « Terminer l'accès à distance… » → « Configurer l'accès à distance… » |
| R9 | Phrases courtes, vouvoiement, sans négation inutile ; l'ancienne app « tient » / « garde » les données → elle **utilise encore** les données. | |

## 2. Changements, du plus d'impact au moins

| Actuel | Proposé | Écrans | Pourquoi |
|---|---|---|---|
| Allumé / Éteint, Allumés / Éteints, allumée (état d'un service) | **Actif / Inactif** (Actifs, Active…) | M-mode, M-va-bien, M-un-point, P1 (3 variantes), P10, P11, P12, F10, P3-cameras, P3-2, F3, F9, P7 | Valait pour un service, pas un appareil (R1). Ex. : « Agents IA : actifs · 2 agents », « 3 extensions actives », « Envoyer les notifications : Actif », « Descriptions par IA : inactives ». Garder « allumée » dans P4 pour la lampe et la prise. |
| activé / Activé (accès à distance) | **actif / Actif** | M-mode, M-va-bien, M-un-point, P1-un-point | Même état, deux mots (« activé » ici, « allumé » ailleurs). |
| joignable(s), injoignable, « pas de réponse » | **répond / répondent / ne répond plus** | M-*, P1 (4), P2 (2), I3, F1, P7 | Un seul langage : « Appareils : 8 sur 8 répondent », « La caméra Garage ne répond plus », section « Ne répondent plus en ce moment ». Déjà le cas du titre « Chambre ne répond plus ». |
| Dehors / Dedans | **À l'extérieur / À l'intérieur** | P3, P3.1, F2-1, F2-2 | Demande du propriétaire. S'accorde avec « intérieures / extérieures » déjà utilisé dans les modes. |
| Terminer l'accès à distance… | **Configurer l'accès à distance…** | P1-va-bien, P6, F4, F11, P7 | « Terminer » peut se lire « arrêter ». Garder « À terminer » comme libellé de carte. |
| Révoquer… (accès, appareil, agent, jeton) | **Retirer l'accès…** (voir « À trancher » n° 1) | P7, P8, P11, F10, F5, A03, A05, A10 | « Révoquer » est administratif. Pour un iPhone de notifications : « Retirer… ». |
| Jeton de lecture / son jeton / nouveau jeton | **Accès du widget** (A03 : « Retirer l'accès du widget ? ») ; pour les agents : « son accès », « un nouvel accès » | P8, F5, A03, A10, A12 | « Jeton » est du jargon. Dans P8 : « Accès du widget : en lecture seule, actif. » |
| Relais de confiance | **Intermédiaire de confiance** (avec : « un ordinateur qui transmet les connexions à Ostal ») | P6, F4, F11, A16 | « Relais » ne dit rien. À placer sous « Avancé » comme prévu (voir « À trancher » n° 3). |
| Adresse publique | **Adresse personnalisée** (ligne d'aide : « votre propre nom de domaine, si vous en avez un ») | P6, F4, F11 | « Publique » inquiète à tort : l'adresse reste privée. Titre F11 : « Intermédiaire et adresse personnalisée ». |
| Régler… (Adresse publique, Relais, extensions) | **Modifier…** ; extensions : « Modifier dans l'app web » | P6, F4, F11, P12 | Un seul verbe d'édition (R4). |
| Relever maintenant / relevé à 14:02 / capteurs relevés | **Vérifier maintenant / vérifié à 14:02 / les capteurs ne sont plus lus** | P10, P12, P1 (3), A01 | « Relevé » est un terme de mesure. |
| Dernier appel (il y a 4 min) | **Dernière utilisation** | P11, F10 | « Appel » vient de l'API. |
| Avec accord / Avec votre accord ; Libre(s) | **Avec votre accord** partout ; Libre → **Sans demander** (liste : « Sans demander : Salon, Bureau… ») | P11, F10 | Deux libellés pour le même niveau ; « Libre » est aussi utilisé pour un téléphone non attribué. |
| Libre (téléphone) | **Non attribué** | F8, P10 | Aligne sur « Attribuer… ». « Libre » n'est plus utilisé que par erreur ailleurs. |
| l'ancienne app « tient » les données | **utilise encore les données** | M-arret, P1-arret, I1b, P13, F12 | « Tient » est lourd et flou. |
| URL / Copier l'URL | **Adresse / Copier l'adresse** | P8, F5 | R7 (partie « avancé », mais autant rester cohérent). |
| Tout couper… (A12) | **Retirer tous les agents…** (alerte : « Retirer tous les agents ? », bouton « Tout retirer ») | P11, A12 | « Couper » est réservé aux connexions. Dit ce qui arrive vraiment (accès éteint + agents retirés). |
| Allumer l'accès des agents IA ? / Allumer | **Activer l'accès des agents IA ? / Activer** | A18 | R1. |
| Pas demandée (détection) ; Pas demandée / Basse / Normale / Haute | **Inactive** ; Inactive / Basse / Normale / Haute | P3, P3.1, F2-1 | R1. Reste neutre (pas une panne, principe 3). |
| empreinte (complète du certificat) | **code de vérification** (« Détails : code de vérification complet ») | I4, P5 | « Empreinte » et « certificat » sont techniques. |
| Cloud (« sans passer par un cloud », « cloud TaHoma », « cloud de Somfy ») | **service en ligne** : « sans passer par un service en ligne », « Somfy (TaHoma) », « le service en ligne de Somfy » | I1, P12 | R5. |
| Renoncer à l'import en attente ? / Renoncer | **Abandonner la reprise de sauvegarde ? / Abandonner** | A04 | « Import » n'est pas dans le vocabulaire des écrans (« Reprendre une sauvegarde »). |
| rien à appairer de nouveau | **rien à ajouter de nouveau** | I1b | « Appairer » : jargon. |
| Une nouvelle maison reçoit une nouvelle identité Matter. | **Une nouvelle maison repart de zéro.** | I1 | R6. |
| Adresse légère (facultatif) ; flux principal / flux léger | **Adresse vidéo allégée (facultatif)** ; « la vidéo principale et la vidéo allégée sont lisibles » | F2-1, F2-2 | « Flux » est du jargon ; l'image reste claire. |
| Avancé : seuils par classe et zones | **Réglages avancés : sensibilité par type et zones** | P3.1 | « Classe » ne parle pas. |
| Effacer (mot de passe de la caméra) | **Retirer** | P3.1 | R4. |
| Automatisations | **automatismes** | A02 | R7 (A01 dit déjà « automatismes »). |
| Ancienne application | **Ancienne app** | P13 | R7. |
| Appareils protégés (titre de la feuille, qui liste les 3 niveaux) | **Droits des agents sur vos appareils** | P11, F10 | Le titre dit « protégés » mais la feuille règle aussi « Libre ». |
| Ostal relit l'état de Tailscale | **Ostal vérifie l'état de Tailscale** | F4 | R5. |

## 3. À trancher par Hamdi

1. **Révoquer** (famille entière). Le principe 5 de l'architecture l'a retenu (*Révoquer* un accès). Je recommande **Retirer l'accès** pour les appareils, agents et widget, et de garder **Couper** (connexion), **Supprimer** (objet), **Délier** (box). Cela touche le lexique figé du § 1, d'où la question.
2. **Diffusion / Surveillance / Éteinte** (modes de caméra). « Diffusion » peut se lire « émettre ». Je recommande **En direct / Surveillance / Arrêtée** : en direct = on voit l'image sans détection ni alerte. Le mot « éteinte » reste acceptable pour un appareil physique, mais « arrêtée » évite le conflit avec R1.
3. **Relais de confiance** : « intermédiaire de confiance » est un pis-aller. Je recommande de le **garder tel quel sous « Avancé »** avec une phrase d'explication (« un ordinateur qui transmet les connexions à Ostal »), ou de le masquer derrière « Pour un réseau particulier » seulement.
4. **« Libre » (niveau des agents)** : « Sans demander » est long. Alternative : **Autonome**. Je recommande « Sans demander », qui se comprend sans définition.
5. **« En service » (caméras, jeton)** : pour une caméra, « en service » dit qu'elle surveille en ce moment ; « Actif » le dirait aussi. Je recommande **« en service »** pour les caméras (une caméra « Éteinte » dans un mode n'est pas « inactive » au sens d'un réglage) et **« Actif »** partout ailleurs.
6. **Exporter mes données…** (menu de l'app Ostal, cité en P13, F12) : le reste de l'interface parle de **sauvegarde**. Je recommande **« Enregistrer une sauvegarde… »** côté client, mais c'est un autre écran que ceux de cette refonte.

## Décisions (validées par Hamdi le 28/11/2026)
Lexique validé en entier, avec ces choix pour les points à trancher :
1. « Révoquer » → « Retirer l'accès » (appareils, agents, widget). Couper, Supprimer, Délier restent.
2. Modes de caméra : En direct / Surveillance / Arrêtée.
3. « Relais de confiance » est gardé, sous « Avancé », avec une phrase d'explication (pas « intermédiaire »).
4. Niveau « Libre » des agents → « Sans demander ».
5. « En service » reste pour les caméras ; Actif/Inactif ailleurs.
6. « Exporter mes données… » (app cliente) : hors refonte, non traité.
