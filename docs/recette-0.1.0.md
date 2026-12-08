# Recette 0.1.0 (macOS, 8 décembre 2026)

## Vérifié

- 43 tests passent, clippy sans avertissement, signatures de Claude.app et de la copie Entreprise valides.
- Import d'Entreprise puis lancement depuis la fenêtre : deux Claude ouverts, perso non redémarré, Entreprise sur `Claude-Gateway`.
- Confirmé par l'utilisateur (« ok ») : conversations présentes, réponse dans l'onglet Code, badge dans le Dock, icône de la barre des menus.

## Pas vérifié

- Connexion d'un second compte claude.ai (lien `claude://`) : demande de quitter le Claude perso.
- Copie importée ouverte directement depuis le Finder : touche le profil perso pendant quelques secondes.
- Notifications de l'application installée, bouton Terminal et lanceur Spotlight sur le vrai profil Entreprise.

## Limites connues

- Profil supprimé pendant son ouverture ; import partiel non annulé ; sessions de terminal ignorées à la suppression.
- Renommer en changeant seulement la casse est refusé.
- Création impossible si `electron.icns` disparaît de Claude.app ; Claude.app en lien symbolique non géré.
- Collisions possibles entre dossiers `-3p` ; chemins protégés comparés comme du texte.
- `CLAUDE.md` lié hors de `~/.claude` non copié ; `$VAR` pris tel quel dans un `.env`.
- Logo Entreprise remplacé par une initiale si on change sa couleur ; « Ouvrir les dossiers » muet sans dossier ; pid réutilisé ignoré par la surveillance.
- Entreprise importé peut encore se mettre à jour seul tant que « Mettre à jour la clé » n'a pas été utilisé.
