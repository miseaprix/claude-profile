# Essai macOS — 2026-12-08

Claude Desktop 18.35363.2, macOS 27, Apple Silicon. Profil jetable en mode passerelle.

| Question | Constat | Conséquence |
|---|---|---|
| Copie | `cp -cR` : 0,1 s, aucune demande d'autorisation depuis le terminal | À revérifier depuis `claude-profile.app` (recette) |
| Signature après l'icône | `codesign --verify --deep` et `spctl` acceptent ; `--strict` refuse l'icône Finder | Vérifier sans `--strict` |
| Icône dans le Dock | Couleur visible, confirmé par l'utilisateur | Approche retenue |
| `--user-data-dir` | Respecté par la version signée | — |
| Onglet Code | Session dans `CLAUDE_CONFIG_DIR/projects`, aucune trace dans `~/.claude` | **Isolation validée** |
| Copie ouverte sans options, perso ouvert | Elle reste ouverte, **en double sur le profil perso** : Claude n'empêche pas deux instances sur le même dossier | Surveillance indispensable ; ne jamais faire `open -n` sur un profil déjà ouvert ou en cours d'ouverture (verrou) |
| Arrêt propre | De 2 à 10 s | Attendre 20 s au plus |
| Mise à jour puis fermeture | 6.28899.6 → 18.57950.0, sans redémarrage, icône et signature conservées | Une copie peut devenir plus récente que `Claude.app` : on la garde |
| Mise à jour avec « Redémarrer » | Non observé (README d'odahcam : redémarre sans options) | Surveillance |
| `disableAutoUpdates` dans `configLibrary` | Respecté, pour ce profil seulement | Ajouté aux configurations passerelle créées, et lors de « Mettre à jour la clé » |
| Équivalent pour un compte claude.ai | Aucun trouvé sans réglage global | Surveillance |
| Lien `claude://` de connexion | Non testé : oblige à quitter le Claude perso | Testé pendant la recette |
