# claude-profile

[English](README.md)

Plusieurs Claude côte à côte sur le même ordinateur : compte perso, passerelle API, clients. Chaque profil a son icône, ses conversations et son historique Claude Code.

Projet personnel, non affilié à Anthropic. macOS 14 ou plus, ou Windows 11 avec Claude Desktop du Microsoft Store ou de claude.ai. Linux est prévu.

## Sous Windows

La fenêtre des profils : ton Claude habituel, un profil passerelle avec son budget du mois, un profil d'essai arrêté.

![claude-profile sous Windows](docs/images/windows-profiles.png)

Un profil passerelle ouvre son propre Claude, à côté de ton Claude habituel, avec son propre bouton dans la barre des tâches.

![Un profil passerelle dans Claude Desktop](docs/images/windows-gateway.png)

Installation avec `claude-profile_0.2.0_x64-setup.exe` (pour toi seul, sans droits administrateur). L'installeur n'est pas signé : SmartScreen demande de confirmer. Lance-le depuis l'Explorateur de fichiers, pas depuis le terminal de Claude Desktop.

## Installer

Prérequis : Claude Desktop dans `/Applications`, Rust ≥ 1.94, Node et pnpm.

```bash
pnpm install
pnpm tauri build --bundles app
cp -R src-tauri/target/release/bundle/macos/claude-profile.app ~/Applications/
```

## Utiliser

L'icône de la barre des menus liste les profils. Chaque profil est aussi dans Spotlight, sous « Claude <Nom> ».

En ligne de commande, avec `~/Applications/claude-profile.app/Contents/MacOS/claude-profile` :

```text
claude-profile list
claude-profile add <id> [--name <nom>] [--gateway <fichier.env>] [--color <couleur>] [--badge <image>]
claude-profile app <id>
claude-profile cli <id> [-- arguments de claude]
claude-profile remove <id>
```

Un fichier `.env` de passerelle contient `ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN` et, au choix, `CLAUDE_MODEL`. Il est lu, jamais exécuté.

## Consommation

Les cartes, le panneau et, au choix, la barre des menus montrent ce qu'il reste :

- **Comptes claude.ai** : les limites de 5 heures et de 7 jours, demandées à Claude Code (`get_usage`). Aucun token consommé, aucune session créée. Claude Code doit être connecté une fois par profil : la carte le propose.
- **Passerelles** : la dépense du mois, si la passerelle répond à `/user/daily/activity` (LiteLLM). Le budget vient des réglages, ou d'une variable `<QUELQUE_CHOSE>_BUDGET` du fichier `.env`.

L'app contacte seulement tes passerelles et, une fois par jour, GitHub pour chercher une nouvelle version. Les deux se désactivent dans les réglages.

## Comment ça marche

- Chaque profil a un clone de `Claude.app` (APFS, presque sans espace disque), ouvert avec son propre `--user-data-dir` et son propre `CLAUDE_CONFIG_DIR`. `Claude.app` n'est jamais modifié.
- L'icône est une icône Finder, hors de la signature d'Anthropic.
- Une copie peut se rouvrir sans ses options après une mise à jour, donc sur le profil par défaut. `claude-profile` la ferme et la rouvre correctement, s'il est lancé.
- Données : `~/Library/Application Support/claude-profile/`. La clé d'une passerelle n'est copiée que dans la configuration de Claude Desktop du profil.

## Limites

- Le lien de connexion `claude://` arrive dans n'importe quel Claude ouvert : quitte les autres pour connecter un nouveau compte.
- Si une organisation impose une configuration gérée, Claude ignore celle du profil.
- Ajouter une langue : copier `ui/i18n/en.json` et traduire.

## Développer

```bash
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri dev
```

## Licence

MIT, voir `LICENSE`. Polices : Space Grotesk et JetBrains Mono, licence OFL (`ui/fonts/`).
