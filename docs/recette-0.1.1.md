# Recette 0.1.1 (macOS, 8 décembre 2026)

## Vérifié sur l'application installée

- Ouverte avec le PATH court du Finder : le compte claude.ai (5 h, 7 j) et la passerelle (mois) sont lus, jauges, rythme et remise à zéro affichés.
- Pendant un relevé, la clé n'est dans aucune ligne de commande, ni dans l'environnement de `curl`. Historique en 600, sans clé.
- Aucune session Claude Code créée par les relevés ; les Claude déjà ouverts ne sont pas touchés.
- Réglages : les quatre onglets s'affichent, « Actualiser » relance un relevé, « Vérifier maintenant » répond « Aucune nouvelle version » (aucune release publiée).

## Pas vérifié

- Pourcentage dans la barre des menus, et jauges dans le panneau de la barre.
- Modification des réglages dans la fenêtre installée (listes, interrupteurs, budget).
- Bouton « Connecter Claude Code » ; connexion expirée ou par clé Console.
- Annonce d'une version plus récente : il faut une release GitHub.

## Limites connues

- `claude` lancé par un script intermédiaire peut survivre au délai de 20 s.
- Dates de la passerelle en heure locale, pas en UTC.
- Le focus clavier bouge après la connexion ; un relevé en cours pendant la suppression d'un profil n'est pas annulé.
- Dans le panneau, le rythme n'apparaît qu'au survol.
