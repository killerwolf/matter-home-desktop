# Écarts avec les maquettes et l'architecture

Quand une maquette contredisait le code, le code a fait foi.

## Hors périmètre (reporté, § 7 et § 8)
- Grille caméras × modes : les modes se règlent dans la fiche de chaque caméra.
- Troisième niveau « Suggestion » et « Plus tard » d'« À faire » (donc pas de « Pour commencer » après l'installation).
- Cause par famille pour un arrêt après erreur.
- Code QR, relecture de Tailscale en boucle (F4 n'avance pas seule), « Ouvrir l'app Ostal », notifications système.

## Le code contredit la maquette
- Menu : macOS referme le menu à chaque clic ; « Réessayer » agit sans ouvrir la fenêtre, le résultat se lit à la réouverture (« Dernier essai à … »).
- Détection : pas de sensibilité Basse / Normale / Haute côté serveur ; types suivis et certitude par type sont gardés.
- Descriptions par IA : plafond en nombre par jour (pas en dollars) ; le modèle par défaut reste celui du serveur (Opus), non changé.
- Code de vérification : empreinte complète (le client montre la même ; un code court ne serait pas comparable).
- Raccourcis : méthode PUT (la maquette dit POST).
- Appairage : le bouton de l'app Ostal s'appelle toujours « Appairer ».
- Ordinateurs connectés : les connexions ouvertes « App Mac », pas un historique.
- Relais de confiance : confirmation pour un réseau de plus d'une adresse ; le sous-réseau du Mac n'est pas détecté.
- Extensions : **inverse l'architecture** (§ 8, « À valider aussi », point 4, et P12) sur décision d'Hamdi du 29/11/2026 : Météo extérieure, Volets Somfy et Bbox s'activent et se règlent **sur le Mac** (interrupteur, feuilles « Météo extérieure » et « Volets Somfy », « Délier » par alerte native), plus dans l'app web, qui ne fait que les montrer ; le serveur refuse tout réglage par l'API. L'échec de la météo et un compte Somfy refusé restent visibles sur la page ; pas d'alerte Somfy dans « À faire » ni le menu. Les textes sur ce qui sort viennent du serveur (ils disent encore « cloud »).
- Installation : le premier compte n'a pas de nom affiché (la commande ne le prend pas).
- Caméra injoignable : pas de « Réessayer » dans la liste, « Tester » est dans la fiche.
- Icônes de la barre latérale : dessinées au peintre (Lucide n'est pas dans `ostal-theme`).
- Icône de barre de menus : inchangée (le cercle barré était celui de la fenêtre).
- Textes venant du serveur ou de `protocol` (résultats de test, conseil d'appareil, effets des modes) : repris tels quels ou retouchés à l'affichage.
- `overview.rs` garde ses anciens mots (« injoignable ») : ses phrases ne s'affichent plus, sauf l'alerte de l'ancienne application de bureau.
- `confirm.rs` : en plus des ajouts (A14 à A18), des textes existants changent pour le lexique ; aucune logique modifiée.

- Historique : la recherche ne porte que sur les entrées chargées (500, puis « Afficher plus »).
- Appareils : « Réessayer » dit l'heure de l'essai demandé, pas « essai en cours » (le serveur ne rend pas le résultat).
- Thème, textes : les phrases venant du serveur gardent leurs anciens mots.

## À faire hors de cette refonte
- L'app web et le serveur renvoient encore aux anciens écrans (`crates/server/web/app.js` : « Réglages › Présence » ; messages de `crates/server/src/net/agents.rs`).
- `docs/` (installation-serveur, notifications, modes, comptes-presence, acces-distant, agents-ia, web-app, depannage, descriptions, detection, utilisation) et `README.md` décrivent encore les onglets et « Réglages › … ».

## Relecture : points non refermés
- Les feuilles qu'une page ouvre elle-même (téléphone, « À qui est… », mot de passe) ne passent pas par `Dest` ; le menu est bien grisé.
- Historique en « Tout » après « Afficher plus » : relecture toutes les 2 s sur le fil principal, coût non mesuré.

## Non vérifié
- Aucun clic réel : les gestes (feuilles, alertes natives, A15, Entrée et Échap, menu) ne sont pas essayés à la souris ; seules les captures et les tests les couvrent.
- Thème clair non capturé.
