# claude-profile — document de design

Date : 2026-12-08 · Statut : validé le 2026-12-08

Légende : **[U]** décidé par l'utilisateur · **[P]** proposition de Claude, à corriger si besoin · **[V]** hypothèse technique à vérifier avant de construire dessus

## 1. Intention

Utiliser plusieurs Claude côte à côte sur la même machine (compte perso, passerelle d'entreprise, clients), comme [codex-profiles](https://github.com/Ducksss/codex-profiles) le fait pour Codex, et voir d'un coup d'œil lequel est ouvert.

Déclencheur : les scripts `setup-claude-gateway.sh` fonctionnent, mais une copie ouverte sans ses options retombe sur le profil perso sans que rien ne le signale.

Les outils existants ne suffisent pas : les bons sont réservés à macOS, ceux qui visent Windows et Linux sont fragiles, et aucun de ceux examinés ne documente la passerelle API.

## 2. Objectifs

1. **[U]** Lancer ou afficher un profil depuis une icône de la barre des menus (macOS) ou près de l'horloge (Windows).
2. **[U]** Reconnaître chaque profil à son icône Claude, avec un badge ou une couleur différente.
3. **[U]** Fonctionner sur macOS, Windows et Linux.
4. **[U]** Interface multilingue.
5. **[U]** Gérer les profils passerelle (entreprise) autant que les comptes claude.ai.
6. **[U]** Voir la consommation de chaque profil : jauges, avance ou retard, courbe de la période.
7. **[P]** Isoler aussi Claude Code, dans l'onglet Code comme dans le terminal.

### Hors périmètre de la v1

- Thème clair.
- Choix automatique du profil selon le dossier courant.
- Synchronisation entre machines.
- Publication sur GitHub, signature et notarisation de l'app.

### Ce qui serait un échec

- Ouvrir un profil et se retrouver sur le compte d'un autre.
- Modifier ou endommager `/Applications/Claude.app`, `~/.claude` ou le profil Claude par défaut.
- Afficher, journaliser ou copier une clé API ailleurs que là où Claude en a besoin.
- Perdre des conversations en supprimant un profil.

## 3. Approches

| Approche | Pour | Contre |
|---|---|---|
| **Tauri 2 — retenue [U]** | Une interface pour trois systèmes, app légère, style HTML/CSS fidèle à la maquette | Finitions à régler par système |
| Natif (SwiftUI + WinUI) | Meilleur rendu | Deux ou trois apps à maintenir |
| Electron | Un seul code | Trop lourd pour un outil toujours ouvert |

Forker odahcam/claude-desktop-profiles a été écarté : c'est un outil macOS en shell et Swift.

## 4. Un profil

| Champ | Exemple | Remarque |
|---|---|---|
| `id` | `entreprise` | `[a-z0-9-]+`, fixe, sert aux chemins. `default` est réservé |
| `name` | `Entreprise` | Libre, modifiable |
| `kind` | `account` ou `gateway` | Compte claude.ai, ou passerelle API |
| `env_file` | `~/.claude-entreprise.env` | Passerelle seulement : on garde le chemin, jamais la clé |
| `icon` | couleur, ou couleur + badge | Voir § 6 |
| `desktop_dir` | `…/Claude-Gateway` | Dossier de données de Claude Desktop |
| `config_dir` | `~/.claude-entreprise` | `CLAUDE_CONFIG_DIR` de Claude Code |

- La liste est dans un fichier `profiles.json`, dans le dossier de configuration standard du système. **[P]** Les profils ne sont pas devinés d'après les noms de dossiers : `~/.claude-secrets`, par exemple, n'est pas un profil.
- `default` représente l'installation habituelle (`/Applications/Claude.app`, `~/.claude`). Il est toujours affiché, peut être lancé et renommé, mais jamais supprimé. Il se lance sans option ni variable, et son icône n'est pas modifiée.
- Un nouveau profil démarre vide. **[P]** Option « Reprendre mes réglages » : copie `CLAUDE.md`, ses fichiers importés, `settings.json`, `rules/`, `skills/`, `agents/` et `commands/` depuis `~/.claude`. Jamais les identifiants, l'historique ni les sessions. Une copie, pas des liens : modifier un profil ne change pas les autres. L'interface prévient que `settings.json` peut contenir des secrets ou des variables `ANTHROPIC_*`, et retire ces dernières de la copie.

### Reprise de l'existant

Au premier lancement, l'app propose d'importer ce qu'elle trouve, sans rien déplacer :

- `Claude-Gateway` → profil `entreprise`, avec `desktop_dir` = `…/Application Support/Claude-Gateway`, `config_dir` = `~/.claude-entreprise` et `env_file` = `~/.claude-entreprise.env`.
- `Claude-Gateway-Test` → proposé, décoché par défaut.
- `~/.claude-lmstudio.env` et `~/.claude-ollama-*.env` → proposés comme profils passerelle **terminal seulement**, décochés par défaut.

Les commandes `cca` et `ccp` continuent de fonctionner : l'app ne touche pas à `.bashrc`. Les anciens lanceurs et copies restent en place ; aucun message n'invite à les retirer tant que `uninstall-claude-gateway.sh` n'a pas d'option `--keep-data`, car il met aujourd'hui les profils à la corbeille. **[P]** Ajouter cette option fait partie de la v0.1. L'icône badgée est copiée dans les données de `claude-profile` dès l'import, pour survivre au retrait de l'ancien lanceur.

**Historique de l'onglet Code d'Entreprise [U]** : l'ancien lanceur ne définit pas `CLAUDE_CONFIG_DIR`, donc ces sessions sont probablement dans `~/.claude`, mélangées aux sessions perso. Le profil `entreprise` repart de `~/.claude-entreprise` (l'historique terminal de `cca`/`ccp`). Les anciennes sessions restent dans `~/.claude` : rien n'est supprimé, mais elles peuvent ne plus s'ouvrir depuis Entreprise. L'import le signale. Les trier et les copier serait un ajout à la v0.1.

## 5. Lancer un profil

### Terminal (trois systèmes)

Ouvre le terminal par défaut et lance `claude` avec `CLAUDE_CONFIG_DIR`. Pour une passerelle, ajoute `ANTHROPIC_BASE_URL` et `ANTHROPIC_AUTH_TOKEN`, lus dans `env_file` au moment du lancement. Si `CLAUDE_MODEL` est présent, il est passé à `--model`. Les variables `ANTHROPIC_*` héritées sont retirées avant.

Le bouton de l'interface ouvre un terminal qui exécute `claude-profile cli <id>` : la clé n'apparaît donc jamais dans une ligne de commande. `env_file` est lu clé par clé, sans être exécuté.

Dossier de départ **[P]** : le dernier utilisé pour ce profil, sinon le dossier personnel.

### Desktop — macOS (v0.1)

1. Chaque profil a sa copie de `Claude.app`, faite par clonage APFS (`cp -c`, presque sans espace disque), dans `~/Library/Application Support/claude-profile/apps/`, hors de l'index Spotlight. La copie est nécessaire pour que chaque profil ait sa propre icône dans le Dock.
2. L'icône est posée comme icône personnalisée du Finder. Elle est hors de la signature, qui reste celle d'Anthropic. **[V]** `codesign --verify --deep` après la pose, et couleur visible dans le Dock.
3. Lancement : `open -n --env CLAUDE_CONFIG_DIR=… <copie> --args --user-data-dir=…`. **[V]** Claude Desktop transmet cette variable au Claude Code de l'onglet Code.
4. Si le profil tourne déjà, sa fenêtre passe au premier plan.
5. **Copie périmée** : au lancement, si le profil est arrêté et que sa copie est plus ancienne que `/Applications/Claude.app`, elle est refaite. Jamais de retour à une version plus ancienne.
6. **Copie égarée** : après une mise à jour, une copie peut redémarrer sans ses options, donc sur le profil par défaut. L'app surveille les processus toutes les quelques secondes. Si elle voit une copie sans `--user-data-dir`, elle la ferme proprement, la relance sur le bon profil et affiche une notification. Elle ne touche jamais à `/Applications/Claude.app`, ni aux copies de l'ancien script.
   - **Prévention d'abord [V]** : l'essai cherche comment empêcher une copie de se mettre à jour seule, puisque l'app la refait au lancement. Si c'est possible sans modifier la copie, la surveillance n'est plus qu'un filet de sécurité.
   - L'essai vérifie aussi ce qui se passe quand une copie est ouverte sans options alors que le Claude perso tourne déjà : elle peut se fermer aussitôt et échapper à la surveillance.
   - Niveau visé **[P]** : jamais d'erreur en passant par `claude-profile` ; détection et correction en quelques secondes dans les autres cas.
7. Chaque profil a un petit lanceur dans `~/Applications`, trouvable dans Spotlight sous le nom « Claude <Nom> ».

**Première connexion** (profils `account`) : le lien `claude://` de connexion arrive dans n'importe quel Claude ouvert. L'app demande donc de quitter les autres Claude avant la première connexion d'un profil ; elle ne les ferme pas elle-même. Une action **Reconnecter** dans le menu de la carte refait ce parcours quand une session expire. La v1 n'aiguille pas les liens `claude://` entre profils ; l'essai note où ils arrivent, y compris quand aucun Claude n'est ouvert.

### Desktop — configuration passerelle

Écrit `_meta.json` et `<uuid>.json` dans `<desktop_dir>-3p/configLibrary/`, en `600`, dossier en `700`, au format du script actuel. Le format est [documenté par Anthropic](https://claude.com/docs/third-party/claude-desktop/data-storage). Claude peut chiffrer la clé ensuite.

Une configuration déjà appliquée n'est pas écrasée. L'action « Mettre à jour la clé » la remplace depuis `env_file`, profil arrêté, et conserve les autres réglages. Si l'organisation impose une configuration gérée, Claude ignore celle-ci : l'app l'indique dans le README, sans chercher à la contourner.

### Desktop — Linux (v0.3) et Windows (v0.2)

- **Windows** : pas de copie ; un raccourci avec sa propre icône. **[V]** Le paquet `.msix` accepte-t-il `--user-data-dir` et les variables d'environnement, où va la configuration passerelle, et peut-on avoir une icône par profil dans la barre des tâches ? À tester sur une vraie machine avant tout développement. Si c'est non, Windows n'a que les profils terminal et l'interface le dit.
- **Linux** (Ubuntu et Debian, app officielle en bêta) : pas de copie ; un fichier `.desktop` par profil. **[V]** Mêmes vérifications, dans une VM. Ne jamais lancer la commande `claude` pour ouvrir Desktop : c'est Claude Code.

## 6. Icônes **[U]**

Deux styles au choix pour chaque profil :

- **Couleur** : l'icône Claude recolorée. 8 couleurs : orange, rouge, ambre, vert, cyan, bleu, violet, rose.
- **Badge** : l'icône Claude d'origine avec une pastille en bas à droite, contenant une image (comme le logo Entreprise), une initiale ou un emoji.

La couleur du profil sert aussi dans l'interface, quel que soit le style.

**[P]** L'icône Claude est lue dans l'app installée sur la machine, et les variantes sont générées sur place. Le projet n'embarque aucun logo d'Anthropic ni d'Entreprise : c'est plus sûr si le code est publié un jour. L'app `claude-profile` a son propre logo, et son README précise qu'elle n'est pas affiliée à Anthropic.

Pour `entreprise`, l'import reprend l'icône badgée existante du lanceur `Claude-Gateway.app`.

Si l'icône Claude est introuvable (profils terminal sans Claude Desktop), l'interface affiche l'initiale sur fond coloré.

## 7. Interface **[U]**

### Panneau de la barre

S'ouvre au clic sur l'icône de la barre, se ferme au clic à l'extérieur ou avec Échap. Une ligne par profil : icône, nom, état, bouton terminal, bouton **Lancer** ou **Afficher**. En haut, un bouton ouvre la fenêtre principale. Un clic droit donne un menu : ouvrir la fenêtre, quitter.

Sous Linux, selon le bureau, l'icône ouvre un simple menu avec les mêmes actions.

### Fenêtre principale

- Une carte par profil : icône, nom, type, état, **Lancer** / **Afficher**, terminal.
- Menu de la carte : modifier, changer l'icône, mettre à jour la clé, reconnecter, ouvrir les dossiers, supprimer.
- **Nouveau profil** : nom, type, fichier `.env` pour une passerelle, icône avec aperçu, « Reprendre mes réglages ».
- **Réglages** : langue, ouverture au démarrage de la session (proposée, déjà cochée, à la création du premier profil Desktop, car la surveillance en dépend), terminal à utiliser.

Fermer la fenêtre laisse l'app dans la barre. Quitter `claude-profile` ne ferme aucun Claude, mais arrête la surveillance des copies égarées.

### Style

- Fond bleu nuit `#070b18`, trame de points `#18213a` ; cartes `#0d1426`, bordures `#1f2a44`.
- Dégradé cyan `#22d3ee` → bleu `#6096ff` → violet `#a974f8`, réservé au titre.
- Space Grotesk pour les titres, JetBrains Mono pour les étiquettes et les états, police système pour le reste. Polices embarquées, aucun appel réseau.
- Vert `#34d399` pour « ouvert », gris pour « arrêté » ; l'état est toujours écrit, pas seulement coloré.
- Utilisable entièrement au clavier, focus visible, animations réduites si le système le demande.

### Langues

- **[P]** Français et anglais dans la v0.1. Langue du système par défaut, anglais si elle n'est pas disponible, choix manuel dans les réglages.
- Un fichier JSON par langue : ajouter une langue ne demande aucun code. Un test échoue si une clé manque dans une langue.
- Couvre la fenêtre, le panneau, les menus natifs, les notifications et les erreurs. Les noms de profils ne sont pas traduits. La ligne de commande est en anglais.
- Prévoir des textes 30 % plus longs. Les langues de droite à gauche ne sont pas dans la v1, mais la mise en page utilise les propriétés CSS logiques.

### Consommation **[U]**

Affichée en **pourcentage restant**.

- **Panneau et cartes** : compte claude.ai, deux jauges `5h` et `7j` ; passerelle, une jauge `mois` avec le montant restant en dollars.
- **Profil déplié** : grand pourcentage restant, date de remise à zéro, courbe de la période, ligne de rythme régulier, projection, et écart (« +37,5 % d'avance » ou « de retard »).
- Vert si en avance, ambre si en retard, rouge sous 10 % ; toujours avec un texte.
- L'heure du relevé est affichée. Après 15 minutes, la jauge est grisée. Une fois la remise à zéro passée, ou sans donnée : « Indisponible », jamais 0 % ni 100 %.

| Profil | Source **[P]** | Limite |
|---|---|---|
| `default` | Historique local d'Agent Burn : `~/Library/Application Support/Agent Burn/quota-readings.csv`, lignes `claude` (7 j) et `claude-session` (5 h), en lecture seule | Agent Burn doit tourner ; macOS |
| Autres comptes claude.ai, et `default` sans Agent Burn | Champ officiel [`rate_limits`](https://code.claude.com/docs/en/statusline) de la ligne d'état de Claude Code, enregistré par `claude-profile` | Mis à jour seulement quand Claude Code est utilisé dans un terminal. **[V]** Onglet Code |
| Passerelle | Dépense du mois lue sur la passerelle avec la clé du profil, comme `backend/src/integrations/enterprise.js` de `ia-burn-dashboard` ; budget dans `ENTREPRISE_BUDGET`, sinon saisi dans le profil | Passerelles compatibles seulement ; rien pour LM Studio et Ollama |

- Le CSV d'Agent Burn n'identifie pas le compte : il n'est utilisé que pour `default`, et le profil l'indique.
- La capture par la ligne d'état est activée profil par profil. Une ligne d'état existante est conservée : `claude-profile` relaie son entrée et sa sortie.
- Historique conservé par profil, 35 jours, sans aucune clé.
- **[P]** L'app n'utilise pas les jetons de connexion claude.ai et n'appelle pas `api/oauth/usage` : ce point d'accès n'est pas documenté, et renouveler un jeton à la place de Claude peut déconnecter un compte.
- Passerelle : un appel toutes les 5 minutes au plus, quand l'interface est visible. Certificat TLS toujours vérifié.

## 8. Ligne de commande

Même exécutable et même moteur que l'interface.

```text
claude-profile list
claude-profile add <id> [--name <nom>] [--gateway <fichier.env>] [--color <couleur>] [--badge <image>]
claude-profile app <id>
claude-profile cli <id> [-- args de claude…]
claude-profile remove <id>
```

## 9. Supprimer un profil

Demande une confirmation qui liste les dossiers concernés. Le profil doit être arrêté. Le lanceur et la copie de l'app sont supprimés ; `desktop_dir`, son dossier `-3p` et `config_dir` vont à la corbeille. **[P]** Pour un profil importé, ces dossiers sont conservés par défaut. `env_file` n'est jamais touché.

## 10. Erreurs à traiter

Chaque message dit quoi faire : Claude Desktop absent, `claude` introuvable dans le `PATH`, `env_file` absent ou incomplet, identifiant déjà pris, copie impossible, signature invalide après la pose de l'icône (l'icône est alors retirée et l'icône d'origine conservée).

Si `env_file` est lisible par d'autres utilisateurs, l'app avertit et propose de le passer en `600`.

## 11. Étapes

| Version | Contenu | Terminé quand |
|---|---|---|
| **Essai** | Les points [V] de macOS, avec un profil jetable | Signature valide, icône colorée dans le Dock, onglet Code isolé, comportement des copies sans options et des liens `claude://` connu |
| **v0.1** | macOS complet, FR/EN, import d'une passerelle d'entreprise | `perso` et `entreprise` ouverts ensemble, chacun sur son compte, avec son icône et son historique Code |
| **v0.1.1** | Consommation : jauges, puis courbe | `perso` affiche les mêmes valeurs qu'Agent Burn, `entreprise` les mêmes qu'ia-burn-dashboard |
| **v0.2** | Windows : essai du `.msix`, puis terminal, icône près de l'horloge et Desktop si possible | Même scénario sur une vraie machine Windows |
| **v0.3** | Linux : même démarche | Même scénario sur Ubuntu |

Si l'essai macOS échoue sur l'icône, on garde la copie avec l'icône d'origine, et la couleur reste dans le lanceur et l'interface. S'il échoue sur l'isolation de l'onglet Code, on s'arrête et on en reparle : c'est un objectif central.

## 12. Contraintes

- macOS 14 ou plus. Poste de développement : macOS 27, Apple Silicon. Node 26 et pnpm 10 sont installés ; Rust est installé via rustup, hors du `PATH` (`/opt/homebrew/opt/rustup/bin`).
- Aucune télémétrie. Un seul appel réseau : la dépense du mois, vers l'URL de passerelle configurée dans le profil. Pas de droits administrateur.
- Tests automatiques pour la lecture des `.env`, le choix « refaire la copie ou non », la détection des copies égarées, le calcul de la consommation (avance, relevé ancien, remise à zéro passée) et la complétude des langues. Les tests utilisent des dossiers temporaires, jamais les vrais profils.

## 13. Laissé au constructeur

Framework d'interface (le plus léger possible), découpage du code, méthode de recoloration, format des lanceurs, intervalle exact de surveillance, mise en page de détail.
