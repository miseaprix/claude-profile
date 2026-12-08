# claude-profile macOS (essai + v0.1) — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** ouvrir `perso` et `entreprise` côte à côte sur macOS, chacun avec son compte, son icône et son historique Claude Code, depuis la barre des menus.

**Architecture:** un seul exécutable Tauri 2. Avec une sous-commande (`list`, `add`, `app`, `cli`, `remove`), il agit en ligne de commande ; sinon il ouvre l'interface. Le moteur Rust ne dépend pas de l'interface. L'interface est en HTML/CSS/JS sans framework ni bundler.

**Tech Stack:** Rust ≥ 1.94, Tauri 2 (`tray-icon`, `image-png`), plugins Tauri `single-instance`, `autostart`, `notification`, `dialog` ; crates `serde`, `serde_json`, `dirs`, `image`, `trash`, `uuid`, `objc2-app-kit` ; `tempfile` en test. `@tauri-apps/cli` via pnpm.

**Spec:** `docs/superpowers/specs/2026-12-08-claude-profile-design.md`

**Périmètre :** l'essai et la v0.1. La consommation (v0.1.1), Windows (v0.2) et Linux (v0.3) auront chacun leur plan : leur contenu dépend de ce qui sera constaté ici.

## Global Constraints

- macOS 14 ou plus. Aucun droit administrateur, aucune télémétrie, aucun appel réseau en v0.1.
- Ne jamais modifier `/Applications/Claude.app`, `~/.claude`, `~/.claude.json`, `~/Library/Application Support/Claude` ni `Claude-3p`, `.bashrc`, ou les copies de l'ancien script.
- Ne jamais écrire dans le domaine de préférences `com.anthropic.claudefordesktop` : il est partagé avec le Claude perso.
- Une clé API n'apparaît ni dans un argument de commande, ni dans un journal, ni dans une erreur, ni dans `profiles.json`. Seule copie permise : `<desktop_dir>-3p/configLibrary/<uuid>.json`, en `600`, dossier en `700`.
- Arrêter un Claude se fait toujours proprement (`terminate`), jamais avec `kill -9`, et seulement pour une copie gérée par `claude-profile`.
- Les tests automatiques n'utilisent que des dossiers temporaires. Toutes les fonctions reçoivent leurs chemins par `Paths`.
- Interface FR et EN ; ligne de commande en anglais ; aucun logo d'Anthropic ou d'Entreprise dans le dépôt.
- Dans chaque terminal de travail : `export PATH="/opt/homebrew/opt/rustup/bin:$PATH"`.
- Les commits restent locaux. Aucun `git push`.

## Review Focus

1. **Profils aux noms proches** (`Claude-Gateway` et `Claude-Gateway-Test`) : l'un ouvert ne doit pas faire croire que l'autre l'est. → Tâche 3
2. **`.env` avec d'anciennes clés commentées** : la clé active est utilisée, jamais une ligne `#export …`. C'est le cas du vrai fichier. → Tâche 2
3. **Commande lancée depuis une session Claude Code** : les variables héritées ne doivent pas faire basculer le profil sur un autre compte. → Tâche 7
4. **`profiles.json` abîmé** : erreur claire et fichier conservé, jamais remplacé par une liste vide. → Tâche 2
5. **Suppression d'un profil dont un dossier est `~/.claude`, le dossier personnel, ou partagé avec un autre profil** : refus. → Tâche 8

## Structure des fichiers

```text
package.json                 @tauri-apps/cli seulement
spike/                       scripts jetables de la tâche 1, supprimés en tâche 2
docs/essai-macos.md          résultats de l'essai
ui/                          index.html (fenêtre), panel.html (barre), app.js, style.css
ui/i18n/{fr,en}.json         un fichier par langue
ui/fonts/                    Space Grotesk, JetBrains Mono (woff2 + licences OFL)
src-tauri/src/main.rs        aiguillage ligne de commande / interface
src-tauri/src/lib.rs         déclaration des modules
src-tauri/src/error.rs       Error { code, detail }
src-tauri/src/profile.rs     Paths, Profile, Store, validation
src-tauri/src/envfile.rs     lecture des .env
src-tauri/src/procs.rs       processus Claude ouverts, copies égarées
src-tauri/src/gateway.rs     configLibrary
src-tauri/src/icon.rs        couleur et badge
src-tauri/src/mac.rs         copies, icône Finder, lanceurs, activation, arrêt
src-tauri/src/launch.rs      ouvrir un profil (Desktop, terminal)
src-tauri/src/manage.rs      créer, modifier, supprimer, reprendre les réglages
src-tauri/src/import.rs      reprise de l'existant
src-tauri/src/cli.rs         sous-commandes
src-tauri/src/gui.rs         barre, fenêtres, commandes Tauri, surveillance
```

---

### Task 1: Essai macOS avec un profil jetable

Aucun code gardé. **Porte d'arrêt : si l'onglet Code n'est pas isolé, on s'arrête et on en parle.**

**Files:**
- Create: `spike/*.sh`, `spike/seticon.swift`, `docs/essai-macos.md`

Données jetables : `SPIKE="$HOME/Library/Application Support/claude-profile-spike"`, avec `apps.noindex/`, `data/`, `data-3p/`, `config/`.

Déjà lu dans Claude Desktop 18.35363.2 : `CLAUDE_USER_DATA_DIR` est ignoré par les versions signées, donc seul `--user-data-dir` convient ; `CLAUDE_CONFIG_DIR` est lu ; un réglage `disableAutoUpdates` existe.

- [ ] **Step 1: Initialiser le dépôt**

`git init`, `.gitignore` (`node_modules/`, `src-tauri/target/`, `spike/out/`), puis commit du design et du plan : `docs: design et plan`.

- [ ] **Step 2: Copie et icône**

`cp -cR /Applications/Claude.app "$SPIKE/apps.noindex/Claude Essai.app"`. Teinter `electron.icns` en violet, la poser avec `NSWorkspace.setIcon(_:forFile:options:)` depuis `seticon.swift`.

Run: `codesign --verify --deep --verbose=2 "$SPIKE/apps.noindex/Claude Essai.app"; codesign --verify --deep --strict "$SPIKE/apps.noindex/Claude Essai.app"; spctl -a -vv "$SPIKE/apps.noindex/Claude Essai.app"`
Expected: `valid on disk` pour la première commande. Noter les deux autres, et si macOS demande l'autorisation « Gestion des apps ».

- [ ] **Step 3: Lancement en mode passerelle**

Écrire `data-3p/configLibrary/` au format de `setup-claude-gateway.sh`, depuis `~/.claude-entreprise.env`, sans afficher la clé. Aucun compte claude.ai n'est donc nécessaire. Puis :

```bash
open -n --env CLAUDE_CONFIG_DIR="$SPIKE/config" "$SPIKE/apps.noindex/Claude Essai.app" --args --user-data-dir="$SPIKE/data"
```

Expected: une seconde fenêtre Claude en mode passerelle, icône violette dans le Dock, perso toujours ouvert. Vérifier aussi que `data/` se remplit : `--user-data-dir` doit être respecté par la version 18. Relever le texte exact de `ps -axww -o pid=,command=` pour le processus principal : il sert de donnée de test en tâche 3.

- [ ] **Step 4: Isolation de l'onglet Code**

L'utilisateur envoie « bonjour » dans l'onglet Code de l'essai, dossier `$SPIKE/work`.

Run: `find "$SPIKE/config/projects" -name '*.jsonl' -mmin -10; find ~/.claude/projects -path '*spike-work*' -name '*.jsonl' -mmin -10`
Expected: un fichier dans la première liste, aucun dans la seconde. Sinon : **arrêt**.

- [ ] **Step 5: Copie ouverte sans options**

Prévenir l'utilisateur, puis quitter l'essai et lancer `open -n "$SPIKE/apps.noindex/Claude Essai.app"`, perso ouvert. Noter : se ferme seule, ou reste ouverte sur le profil perso ? Durée de vie du processus ?

- [ ] **Step 6: Mise à jour automatique**

Cloner l'ancienne copie `/Applications/Claude-Gateway.noindex/Claude-Gateway.app` (6.28899.6) dans `apps.noindex/`, la lancer avec un second dossier de données jetable, et observer une mise à jour réelle : redémarrage avec ou sans options, icône conservée ou non. Recommencer avec `disableAutoUpdates: true` dans le JSON de `configLibrary`. Chercher ensuite dans la documentation d'Anthropic un équivalent par profil pour les comptes claude.ai. Aucun réglage global.

- [ ] **Step 7: Connexion claude.ai (faite par l'utilisateur)**

À faire en dernier : il faut quitter le Claude perso, donc interrompre cette session, puis la reprendre. Avec un profil jetable de type compte : le lien `claude://` arrive-t-il dans le bon Claude quand il est seul ouvert ? Où arrive-t-il quand aucun n'est ouvert ?

- [ ] **Step 8: Consigner et nettoyer**

Écrire `docs/essai-macos.md` : un tableau « question / constat / conséquence pour le plan ». Corriger les tâches 3 à 10 si un constat les contredit. Si l'icône invalide la signature, les copies gardent l'icône d'origine (repli prévu par le design). Mettre `$SPIKE` à la corbeille après accord. Commit : `docs: résultats de l'essai macOS`.

---

### Task 2: Projet, profils et lecture des `.env`

**Files:**
- Create: `package.json`, `src-tauri/` (Cargo.toml, build.rs, tauri.conf.json, capabilities, icônes), `error.rs`, `profile.rs`, `envfile.rs`, `lib.rs`, `main.rs`
- Delete: `spike/`

**Interfaces:**
- Produces:

```rust
pub struct Error { pub code: &'static str, pub detail: String } // Display en anglais, Serialize ; detail ne contient jamais de clé
pub type Result<T> = std::result::Result<T, Error>;

pub struct Paths { pub home: PathBuf, pub app_support: PathBuf, pub applications: PathBuf /* ~/Applications */, pub claude_app: PathBuf }
impl Paths { pub fn system() -> Self; pub fn root(&self) -> PathBuf /* app_support/claude-profile */;
             pub fn apps(&self, id: &str) -> PathBuf /* root/apps.noindex/<id> */; pub fn icon(&self, id: &str) -> PathBuf /* root/icons/<id>.png */ }

pub enum Kind { Account, Gateway }                      // serde lowercase
pub enum Color { Orange, Red, Amber, Green, Cyan, Blue, Violet, Pink } // serde lowercase
pub enum IconStyle { Color, Badge }
pub struct Profile { pub id: String, pub name: String, pub kind: Kind, pub env_file: Option<PathBuf>,
    pub color: Color, pub icon_style: IconStyle, pub desktop_dir: Option<PathBuf> /* None = terminal seul */,
    pub config_dir: PathBuf, pub imported: bool, pub last_dir: Option<PathBuf> }
pub struct Settings { pub lang: Option<String>, pub terminal: Option<String> }
pub struct Store { pub profiles: Vec<Profile>, pub settings: Settings }
impl Store { pub fn load(&Paths) -> Result<Store>; pub fn save(&self, &Paths) -> Result<()>;
             pub fn get(&self, id: &str) -> Result<&Profile>; pub fn insert(&mut self, Profile) -> Result<()> }

pub struct GatewayEnv { pub base_url: String, pub token: String, pub model: Option<String> } // pas de Debug
pub fn read_gateway_env(path: &Path) -> Result<GatewayEnv>;
pub fn readable_by_others(path: &Path) -> bool;
```

- [ ] **Step 1: Créer le projet.** Tauri 2, identifiant `local.claude-profile`, produit `claude-profile`, `frontendDist: "../ui"`, `withGlobalTauri: true`, CSP `default-src 'self'; img-src 'self' data: blob:; style-src 'self'`. Logo provisoire : trois cartes superposées en dégradé cyan → violet, dessiné en SVG puis `pnpm tauri icon`.

- [ ] **Step 2: Écrire les tests**

```rust
// envfile.rs — écrit dans un fichier temporaire
"#export ANTHROPIC_AUTH_TOKEN=old\nexport ANTHROPIC_AUTH_TOKEN=\"new\"\n# x\nANTHROPIC_BASE_URL='https://gw.test'\nCLAUDE_MODEL=m1\n"
// → token "new", base_url "https://gw.test", model Some("m1")
commented_only_token  // → Err code "env_incomplete", detail "ANTHROPIC_AUTH_TOKEN"
last_assignment_wins  // TOKEN=a puis TOKEN=b → "b"
shell_is_not_run      // ANTHROPIC_AUTH_TOKEN=$(touch X) → X n'existe pas, valeur littérale
bad_url               // ANTHROPIC_BASE_URL=ftp://x → "env_bad_url"
missing_file          // → "env_missing"
// profile.rs
load_without_file     // → un seul profil, "default", config_dir = home/.claude
corrupt_file_is_kept  // "{oops" → Err "store_corrupt", contenu inchangé
insert_rejects        // ids "default", "Entreprise", "a/b", "" → "bad_id" ; id existant → "id_taken"
                      // noms "", "a/b", "a:b", 41 caractères → "bad_name" ; "entreprise" si "Entreprise" existe → "name_taken"
roundtrip             // save puis load → égal, fichier en 600
```

- [ ] **Step 3: Vérifier l'échec.** Run: `cargo test --manifest-path src-tauri/Cargo.toml` · Expected: FAIL.
- [ ] **Step 4: Implémenter.** `default` est toujours présent dans `profiles`. `save` écrit un fichier temporaire dans le même dossier puis le renomme. Une version inconnue du format (`version != 1`) donne `store_corrupt`.
- [ ] **Step 5: Vérifier.** Même commande · Expected: PASS.
- [ ] **Step 6: Commit** `feat: profils et lecture des .env`

---

### Task 3: Claude ouverts et copies égarées

**Files:** Create `procs.rs`

**Interfaces:**
- Produces:

```rust
pub struct Proc { pub pid: i32, pub app: PathBuf /* …/X.app */, pub data_dir: Option<PathBuf> }
pub fn parse(ps: &str) -> Vec<Proc>;      // processus principaux seulement
pub fn list() -> Result<Vec<Proc>>;       // ps -axww -o pid=,command=
pub fn running<'a>(procs: &'a [Proc], p: &Profile, paths: &Paths) -> Option<&'a Proc>;
pub fn strays<'a>(procs: &'a [Proc], store: &Store, paths: &Paths) -> Vec<(&'a Proc, String /* id */)>;
```

- [ ] **Step 1: Écrire les tests**, avec les lignes relevées pendant l'essai

```text
1 /Applications/Claude.app/Contents/MacOS/Claude
2 /Applications/Claude.app/Contents/Frameworks/Claude Helper.app/Contents/MacOS/Claude Helper --type=gpu-process --user-data-dir=/U/Library/Application Support/Claude
3 /Applications/Claude-Gateway-Test.noindex/Claude-Gateway-Test.app/Contents/MacOS/Claude --user-data-dir=/U/Library/Application Support/Claude-Gateway-Test
4 <root>/apps.noindex/entreprise/Claude Entreprise.app/Contents/MacOS/Claude
```

Assertions : `parse` garde 1, 3 et 4. `running(default)` = 1. `running` d'un profil sur `Claude-Gateway` = `None` ; sur `Claude-Gateway-Test` = 3, bien que la copie soit celle de l'ancien script. `strays` = `[(4, "entreprise")]`, jamais 1 ni 3. Avec `--user-data-dir=… --autre` à la fin, le dossier s'arrête avant ` --`.

- [ ] **Step 2: Vérifier l'échec**, **Step 3: implémenter**, **Step 4: vérifier** avec `cargo test --manifest-path src-tauri/Cargo.toml procs` (FAIL puis PASS). `default` = processus de `paths.claude_app` sans `--user-data-dir`.
- [ ] **Step 5: Commit** `feat: détection des Claude ouverts`

---

### Task 4: Configuration passerelle

**Files:** Create `gateway.rs`

**Interfaces:**
- Consumes: `GatewayEnv`
- Produces: `pub fn ensure(desktop_dir: &Path, env: &GatewayEnv) -> Result<bool /* écrit */>` ; `pub fn update_key(desktop_dir: &Path, env: &GatewayEnv) -> Result<()>`

- [ ] **Step 1: Écrire les tests**

```rust
fresh        // ensure → true ; _meta.json {appliedId:id, entries:[{id, name:"Default"}]} ; <id>.json avec
             // inferenceProvider "gateway", inferenceGatewayBaseUrl, inferenceGatewayApiKey, inferenceCredentialKind "static"
             // fichiers 0o600, dossiers -3p et configLibrary 0o700
existing     // appliedId valide → false, octets inchangés
update_keeps // <id>.json avec "autre":1 → URL et clé remplacées, "autre" conservé, toujours 0o600
bad_id       // appliedId "../x" → Err "gateway_config_invalid", rien d'écrit
```

- [ ] **Step 2–4:** FAIL, implémenter, PASS avec `cargo test --manifest-path src-tauri/Cargo.toml gateway`. Les fichiers sont créés directement en `600`, pas corrigés après coup. Si l'essai a validé `disableAutoUpdates`, `ensure` l'ajoute aux nouvelles configurations.
- [ ] **Step 5: Commit** `feat: configuration passerelle de Claude Desktop`

---

### Task 5: Icônes

**Files:** Create `icon.rs`

**Interfaces:**
- Produces: `pub fn compose(base: &RgbaImage, color: Color, badge: Option<&RgbaImage>) -> RgbaImage` (1024 × 1024) ; `pub fn claude_icon(paths: &Paths) -> Result<RgbaImage>` (`sips` sur `Contents/Resources/electron.icns`) ; `pub fn to_icns(png: &Path, out: &Path) -> Result<()>`

Avec `badge`, l'icône d'origine est conservée et la pastille ajoutée. Sans `badge`, l'icône est recolorée. Teintes : orange = origine, rouge 0°, ambre 42°, vert 155°, cyan 188°, bleu 218°, violet 265°, rose 330°.

- [ ] **Step 1: Écrire les tests** sur une image synthétique (fond orange `#d97757`, centre blanc, coins transparents) : en violet, le fond a une teinte de 265° ± 3, le centre reste blanc, les coins restent transparents ; en orange, l'image est identique ; avec un badge rouge, le pixel (814, 814) est rouge, (814, 640) est blanc (bord de la pastille) et (200, 200) inchangé.
- [ ] **Step 2–4:** FAIL, implémenter, PASS avec `cargo test --manifest-path src-tauri/Cargo.toml icon`. Pastille comme dans l'ancien script : cercle blanc de 360 px, marge intérieure 40, décalage 30 du bord. Seuls les pixels de saturation > 0,15 changent de teinte.
- [ ] **Step 5:** Produire les 8 couleurs depuis le vrai Claude dans une planche hors dépôt et la montrer à l'utilisateur. Ajuster les teintes si besoin.
- [ ] **Step 6: Commit** `feat: icônes colorées et badges`

---

### Task 6: Copies de l'app et lanceurs

**Files:** Create `mac.rs`

**Interfaces:**
- Consumes: `Paths`, `Profile`, `icon::*`
- Produces:

```rust
pub fn needs_refresh(copy: Option<&str>, source: &str) -> bool;
pub fn ensure_copy(paths: &Paths, p: &Profile) -> Result<(PathBuf, bool /* icône d'origine gardée */)>; // profil arrêté
pub fn apply_icon(paths: &Paths, p: &Profile) -> Result<()>;
pub fn write_launcher(paths: &Paths, p: &Profile, exe: &Path) -> Result<()>;
pub fn remove_launcher(paths: &Paths, p: &Profile) -> Result<()>;
pub fn activate(pid: i32) -> bool;   // NSRunningApplication
pub fn terminate(pid: i32) -> bool;  // NSRunningApplication, arrêt propre
```

- [ ] **Step 1: Écrire les tests**

```rust
needs_refresh(None, "18.2") == true
needs_refresh(Some("6.28899.6"), "18.35363.2") == true
needs_refresh(Some("18.9.0"), "18.10.0") == true     // comparaison numérique
needs_refresh(Some("18.35363.2"), "18.35363.2") == false
needs_refresh(Some("19.0.0"), "18.35363.2") == false // jamais de retour en arrière
launcher_escapes     // nom `R&D "x"` → Info.plist accepté par plutil -lint, bash -n accepte le script
launcher_not_ours    // "Claude X.app" existant, autre identifiant → Err "launcher_exists", intact
launcher_rename      // nom changé → l'ancien lanceur du même id disparaît
```

- [ ] **Step 2: Vérifier l'échec.** `cargo test --manifest-path src-tauri/Cargo.toml mac` · Expected: FAIL.
- [ ] **Step 3: Implémenter.**
  - Copie : `cp -cR` vers `apps(id)/.new/Claude <Nom>.app`, pose de l'icône, `codesign --verify --deep`. Si invalide : retirer l'icône, revérifier ; toujours invalide → `copy_failed`. L'ancienne copie n'est remplacée qu'après succès. Si seul le nom a changé, renommer la copie.
  - Lanceur : `~/Applications/Claude <Nom>.app`, identifiant `local.claude-profile.launcher.<id>`, `LSUIElement` à `true`, icône en `.icns`. Son script lance `<exe> app <id>` et, en cas d'échec, affiche l'erreur avec `osascript … display alert`, le message étant passé en argument.
- [ ] **Step 4: Vérifier.** Même commande · Expected: PASS.
- [ ] **Step 5: Commit** `feat: copies de Claude et lanceurs`

---

### Task 7: Ouvrir un profil et ligne de commande

**Files:** Create `launch.rs`, `cli.rs` ; Modify `main.rs`

**Interfaces:**
- Consumes: tâches 2 à 6
- Produces:

```rust
pub enum Opened { Launched, Activated }
pub fn desktop(paths: &Paths, store: &Store, id: &str) -> Result<Opened>;
pub fn desktop_command(paths: &Paths, p: &Profile, app: &Path) -> Command;
pub fn cli_command(p: &Profile, env: Option<&GatewayEnv>, args: &[OsString]) -> Command;
pub fn terminal(paths: &Paths, store: &Store, id: &str) -> Result<()>;
pub fn clean_env(c: &mut Command);
```

- [ ] **Step 1: Écrire les tests** en inspectant `Command::get_args` et `get_envs`

```rust
// clean_env retire : toute ANTHROPIC_*, CLAUDE_CONFIG_DIR, CLAUDECODE, CLAUDE_CODE_OAUTH_TOKEN,
// CLAUDE_CODE_USE_BEDROCK, CLAUDE_CODE_USE_VERTEX, CLAUDE_CODE_USE_FOUNDRY, CLAUDE_CODE_ENTRYPOINT
// et garde CLAUDE_CODE_MAX_OUTPUT_TOKENS
desktop_default  // open -n <claude_app>, sans --env, sans --args
                 // -n obligatoire : même identifiant que les copies, sinon macOS peut afficher Entreprise à la place de perso
desktop_profile  // open -n --env CLAUDE_CONFIG_DIR=<config_dir> <copie> --args --user-data-dir=<desktop_dir>
cli_default      // claude ; aucune variable ajoutée, même pas CLAUDE_CONFIG_DIR
cli_gateway      // CLAUDE_CONFIG_DIR, ANTHROPIC_BASE_URL, ANTHROPIC_AUTH_TOKEN dans l'environnement ;
                 // args ["--model","m1","-p","x"] ; le jeton n'est dans aucun argument
terminal_script  // last_dir "/tmp/l'été" → bash -n accepte le script, qui ne contient pas la clé
```

- [ ] **Step 2: Vérifier l'échec.** `cargo test --manifest-path src-tauri/Cargo.toml launch` · Expected: FAIL.
- [ ] **Step 3: Implémenter.**
  - `desktop` : déjà ouvert → `activate`. Sinon, dans l'ordre : `gateway::ensure` si passerelle, `ensure_copy`, `open`. Si `gateway::ensure` échoue, ne rien ouvrir. `desktop_dir` absent → `terminal_only`.
  - `terminal` : écrit `root/run/<id>.command` en `700` (`cd` vers `last_dir` s'il existe, puis `exec <exe> cli <id>`), et l'ouvre avec `open`, ou `open -a <terminal>` selon les réglages.
  - `cli <id>` enregistre le dossier courant dans `last_dir`, puis remplace le processus par `claude` (`exec`). `claude` absent → `claude_not_found`.
  - Codes de sortie : 0 succès, 1 erreur, 2 mauvais usage. `add` et `remove` sont branchés en tâche 8.
- [ ] **Step 4: Vérifier.** Même commande : PASS. Puis `cargo run --manifest-path src-tauri/Cargo.toml -- list` : une ligne `default`.
- [ ] **Step 5: Commit** `feat: ouverture des profils et ligne de commande`

---

### Task 8: Créer, modifier et supprimer

**Files:** Create `manage.rs` ; Modify `cli.rs`

**Interfaces:**
- Produces:

```rust
pub struct NewProfile { pub id: Option<String> /* sinon déduit du nom */, pub name: String, pub kind: Kind,
    pub env_file: Option<PathBuf>, pub color: Color, pub badge_png: Option<Vec<u8>>, pub copy_settings: bool }
pub fn create(paths: &Paths, store: &mut Store, n: NewProfile) -> Result<String>;
pub fn edit(paths: &Paths, store: &mut Store, id: &str, name: &str, color: Color, badge_png: Option<Vec<u8>>) -> Result<()>;
pub fn copy_settings(from: &Path, to: &Path) -> Result<()>;
pub struct Removal { pub delete: Vec<PathBuf>, pub trash: Vec<PathBuf>, pub keep: Vec<PathBuf> }
pub fn plan_removal(paths: &Paths, store: &Store, id: &str, keep_data: bool) -> Result<Removal>;
pub fn remove(paths: &Paths, store: &mut Store, id: &str, keep_data: bool) -> Result<()>;
```

Nouveau profil : `desktop_dir` = `app_support/Claude-Profile-<id>`, `config_dir` = `~/.claude-<id>`. Si l'un des deux existe déjà : `dir_exists`, rien n'est adopté en silence.

- [ ] **Step 1: Écrire les tests**

```rust
slug               // "Client Été 1" → "client-ete-1"
create_dir_exists  // ~/.claude-secrets présent, id "secrets" → "dir_exists", magasin inchangé
settings_copied    // CLAUDE.md, RTK.md importé par "@RTK.md", settings.json, rules/, skills/, agents/, commands/ copiés
settings_excluded  // .credentials.json, projects/, history.jsonl absents ; import "@../secret" hors de ~/.claude non copié
settings_stripped  // env.ANTHROPIC_* et apiKeyHelper retirés ; env.FOO conservé
settings_links     // lien dans skills/ → vraie copie ; lien cassé ou circulaire ignoré sans erreur
remove_refuses     // "default" → "default_protected" ; profil ouvert → "running"
                   // dossier = home, ~/.claude, app_support/Claude, ou utilisé par un autre profil → "dir_protected"
remove_plan        // profil créé : desktop_dir, -3p, config_dir dans trash ; keep_data : dans keep ; env_file nulle part
```

- [ ] **Step 2–4:** FAIL, implémenter, PASS avec `cargo test --manifest-path src-tauri/Cargo.toml manage`. `trash` avec la méthode `NsFileManager`, pour éviter une demande d'autorisation du Finder. La corbeille passe en premier : si elle échoue, le profil reste dans la liste. `claude-profile remove` affiche le plan et demande `y/N` ; `imported` implique `keep_data`.
- [ ] **Step 5: Commit** `feat: création et suppression des profils`

---

### Task 9: Reprise de l'existant et `--keep-data`

**Files:** Create `import.rs` ; Modify `~/dev/perso/configuration-claude-desktop-api-key/uninstall-claude-gateway.sh`

**Interfaces:**
- Produces: `pub struct Candidate { pub profile: Profile, pub checked: bool, pub icon: Option<PathBuf>, pub history_notice: bool }` ; `pub fn scan(paths: &Paths, store: &Store) -> Vec<Candidate>` ; `pub fn import(paths: &Paths, store: &mut Store, ids: &[String]) -> Result<()>`

| Trouvé | id | Coché | `desktop_dir` | `config_dir` |
|---|---|---|---|---|
| `Claude-Gateway` | `entreprise` | oui | `Claude-Gateway` | `~/.claude-entreprise` |
| `Claude-Gateway-Test` | `gateway-test` | non | `Claude-Gateway-Test` | `~/.claude-gateway-test` |
| `~/.claude-lmstudio.env` | `lmstudio` | non | aucun | `~/.claude-lmstudio` |
| `~/.claude-ollama-X.env` | `ollama-X` | non | aucun | `~/.claude-ollama-X` |

- [ ] **Step 1: Écrire les tests** : `scan` rend exactement ce tableau dans un dossier temporaire qui contient aussi `~/.claude-secrets` et `~/.claude-entreprise.env` ; `history_notice` vrai pour les profils avec `desktop_dir` ; un profil déjà importé n'est plus proposé ; `import` ne modifie ni ne déplace aucun fichier source et copie l'icône du lanceur (`entreprise.icns`) dans `icons/entreprise.png`.
- [ ] **Step 2–4:** FAIL, implémenter, PASS avec `cargo test --manifest-path src-tauri/Cargo.toml import`.
- [ ] **Step 5: Ajouter `--keep-data` au script.** Options acceptées dans n'importe quel ordre, option inconnue refusée avant toute action. Avec `--keep-data` : lanceur et copies retirés, les deux dossiers de profil gardés, et le texte de confirmation le dit. Les processus visés ne sont alors que ceux des copies de l'ancien script, pas ceux ouverts par `claude-profile` sur le même dossier.
- [ ] **Step 6: Vérifier** `bash -n`, puis sur une instance factice `GW_NAME=Claude-Gateway-Essai` (dossiers vides créés pour l'occasion) avec `--yes --keep-data`. Expected: les deux dossiers de données existent toujours.
- [ ] **Step 7: Commit** `feat: reprise des profils existants` (le script est hors de ce dépôt, sans git).

---

### Task 10: Barre des menus, commandes et surveillance

**Files:** Create `gui.rs`, `ui/i18n/{fr,en}.json`, `ui/panel.html`, `ui/index.html` (pages minimales)

**Interfaces:**
- Produces, pour l'interface :

```text
state() -> { profiles: [Profile + { running, icon /* data URL ou null */, env_warning }], settings, candidates, claude_installed, autostart }
open_desktop(id) · open_terminal(id) · create(new) · edit(id, …) · update_key(id) · fix_env_permissions(id)
removal_plan(id, keepData) · remove(id, keepData) · import_profiles(ids) · reveal(id) · set_settings(settings, autostart)
preview_icon(color, badgePng?) -> data URL · other_claudes(id) -> [nom] · i18n() -> { lang, strings } · languages() -> [code]
événement "changed" : liste ou état modifié
```

- [ ] **Step 1: Écrire les tests**

```rust
languages_complete // chaque ui/i18n/*.json a exactement les clés de en.json, aucune valeur vide, mêmes {paramètres}
errors_translated  // chaque code d'erreur du moteur a sa clé "error.<code>"
pick_lang          // "fr-FR" → fr ; "de-DE" → en ; réglage "en" prioritaire sur le système
stray_guard        // 3 relances du même profil en 5 min permises, la 4e refusée
```

- [ ] **Step 2: Vérifier l'échec.** `cargo test --manifest-path src-tauri/Cargo.toml gui` · Expected: FAIL.
- [ ] **Step 3: Implémenter.**
  - Langues lues par `asset_resolver()`, pour qu'un nouveau fichier JSON suffise.
  - `single-instance` enregistré en premier plugin ; un second lancement montre la fenêtre. Politique d'activation `Accessory`.
  - Barre : icône monochrome (template), clic gauche = panneau de 340 px sous l'icône, fermé à la perte du focus ; clic droit = menu natif traduit (`show_menu_on_left_click(false)`). Un clic sur l'icône quand le panneau est ouvert le ferme sans le rouvrir.
  - Fermer la fenêtre la cache. Au démarrage, réécrire les lanceurs si l'emplacement de l'exécutable a changé.
  - `update_key` refuse un profil ouvert (`running`).
  - Surveillance toutes les 3 s : copie égarée → `terminate`, attente de 10 s au plus, `launch::desktop`, notification. Si elle ne se ferme pas, ou à la 4e fois : notification seule, sans forcer.
- [ ] **Step 4: Vérifier.** Même commande : PASS. Puis `pnpm tauri dev` : icône dans la barre, panneau, menu, pas d'icône dans le Dock.
- [ ] **Step 5: Commit** `feat: barre des menus et surveillance`

---

### Task 11: Interface

**REQUIRED SUB-SKILL:** `frontend-design:frontend-design`. Style : design § 7, valeurs exactes.

**Files:** Modify `ui/index.html`, `ui/panel.html` ; Create `ui/app.js`, `ui/style.css`, `ui/fonts/`

- [ ] **Step 1: Base.** Variables CSS : `#070b18`, trame `#18213a`, cartes `#0d1426`, bordures `#1f2a44`, vert `#34d399`, dégradé `#22d3ee → #6096ff → #a974f8` sur le titre seul. Propriétés logiques (`margin-inline`…), focus visible, `prefers-reduced-motion`. Les noms de profils sont insérés avec `textContent`, jamais `innerHTML`.
- [ ] **Step 2: Panneau.** Une ligne par profil : icône, nom, état écrit, bouton terminal, **Lancer** ou **Afficher**. Échap ferme.
- [ ] **Step 3: Fenêtre.** Cartes et menu (modifier, changer l'icône, mettre à jour la clé, reconnecter, ouvrir les dossiers, supprimer). Pour `default` : lancer, terminal, renommer, ouvrir les dossiers. Sans icône : initiale sur fond coloré.
- [ ] **Step 4: Dialogues** (`<dialog>` natif).
  - Nouveau profil : nom, type, `.env`, 8 couleurs ou badge (image, initiale, emoji dessinés en PNG dans un `<canvas>`), aperçu, « Reprendre mes réglages » avec son avertissement. Pour le premier profil Desktop, « Ouvrir au démarrage » est coché.
  - Import au premier lancement, avec la note sur l'historique de l'onglet Code.
  - Première connexion et Reconnecter : liste des Claude à quitter, actualisée ; **Continuer** actif quand elle est vide.
  - Suppression : dossiers mis à la corbeille et dossiers gardés. Réglages : langue, démarrage, terminal.
- [ ] **Step 5: Vérifier** avec `pnpm tauri dev` : tout le parcours au clavier, FR puis EN, noms de 40 caractères, 1 puis 8 profils, erreur `.env` manquant, animations réduites. Captures du panneau et de la fenêtre montrées à l'utilisateur **avant** de continuer.
- [ ] **Step 6: Commit** `feat: interface`

---

### Task 12: Installation et recette avec les vrais profils

**Files:** Create `README.md` (installation, commandes, limites, configuration gérée par une organisation, « non affilié à Anthropic »)

- [ ] **Step 1:** `cargo test` et `cargo clippy -- -D warnings` sur `src-tauri/Cargo.toml` (Expected: aucun échec), puis `pnpm tauri build --bundles app`.
- [ ] **Step 2: Après accord de l'utilisateur**, copier `claude-profile.app` dans `~/Applications`.
- [ ] **Step 3: Sauvegarde avant migration.** `entreprise` passe de Claude 6.x à 18.x, sans retour possible. Claude-Gateway fermé, cloner `Claude-Gateway` et `Claude-Gateway-3p` (`cp -cR`) dans `~/Library/Application Support/claude-profile/backups/`, puis retirer `configLibrary/` de la sauvegarde pour ne pas dupliquer la clé.
- [ ] **Step 4: Recette avec l'utilisateur**

| Action | Attendu |
|---|---|
| Importer `entreprise`, puis le lancer, perso ouvert | Deux Claude ouverts, deux icônes, Entreprise en mode passerelle, conversations présentes |
| Message dans l'onglet Code d'Entreprise | Session dans `~/.claude-entreprise/projects`, rien de nouveau dans `~/.claude/projects` |
| Terminal depuis la carte Entreprise | `claude` sur la passerelle ; `ps` ne montre pas la clé |
| Spotlight « Claude Entreprise » | Le lanceur affiche Entreprise, sans seconde instance |
| Ouvrir la copie d'Entreprise directement dans le Finder | Corrigée en quelques secondes, ou fermée d'elle-même ; perso intact |
| Créer un profil compte, puis le supprimer | Guidé pour la connexion ; dossiers à la corbeille |
| `cca`, `ccp` | Inchangés |
| `codesign --verify --deep /Applications/Claude.app` | Valide |

- [ ] **Step 5: Commit** `docs: README`, puis `git tag v0.1.0`. L'utilisateur décide ensuite du retrait de l'ancien Claude-Gateway (`--keep-data`) et de la sauvegarde.
