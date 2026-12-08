# Consommation et fenêtre de réglages (v0.1.1) — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** afficher le % restant de chaque profil (compte claude.ai et passerelle) dans les cartes, le panneau et la barre des menus, et remplacer la boîte de réglages par une fenêtre à onglets.

**Architecture:** un module `usage` pur (lecture des réponses, calcul du rythme et de l'état, historique CSV) et un module `fetch` qui lance `claude` ou `curl`. Un fil de relevé dans `gui.rs` garde les derniers relevés en mémoire et prévient l'interface par l'événement `changed`. La fenêtre de réglages est une page `settings.html` à part.

**Tech Stack:** l'existant (Rust, Tauri 2, HTML/CSS/JS sans framework), `/usr/bin/curl`, et une seule nouvelle crate : `chrono` (`default-features = false`, features `clock`, `std`) pour les dates ISO 8601 et le mois local.

**Spec:** `docs/superpowers/specs/2026-12-08-consommation-design.md` (et `2026-12-08-claude-profile-design.md` pour le reste de l'app)

## Global Constraints

- Aucune dépendance à Agent Burn ni à ses fichiers. Aucune autre crate que `chrono`.
- Une clé ou un jeton n'apparaît ni dans un argument de commande, ni dans un journal, ni dans une erreur, ni dans le CSV, ni dans `profiles.json`. Pour `curl`, l'en-tête passe par `-K -` sur l'entrée standard.
- Certificat TLS toujours vérifié : jamais `-k`/`--insecure`, même si le `.env` contient `NODE_TLS_REJECT_UNAUTHORIZED`.
- Un relevé ne crée aucune session et ne consomme aucun token : `--no-session-persistence --strict-mcp-config --setting-sources ""`, et seules les requêtes `initialize` et `get_usage` sont envoyées.
- Les relevés ne tournent jamais sur le fil de l'interface ; délai maximal 20 s par relevé, processus arrêté ensuite.
- « Indisponible » plutôt qu'un chiffre inventé : jamais 0 % ni 100 % par défaut.
- Un `profiles.json` de la v0.1.0 se charge sans perte (nouveaux champs avec `#[serde(default)]`).
- Interface FR et EN, toutes les nouvelles clés dans les deux fichiers.
- Tests dans des dossiers temporaires ; ne jamais lancer le vrai `claude` ni appeler le réseau dans `cargo test` (tests réels marqués `#[ignore]`).
- `export PATH="/opt/homebrew/opt/rustup/bin:$PATH"`. Commits locaux sur la branche `v0.1.1`, aucun `git push` sans accord.

## Review Focus

1. **Claude Code non connecté, absent du `PATH`, ou trop ancien** (pas de `get_usage`) : état « Connecter Claude Code » ou « Indisponible » avec la raison, jamais un plantage ni une jauge à 0. → Tâche 1 (`parse_claude`) et Tâche 2 (`claude_not_found`, délai)
2. **Passerelle en erreur** (401, 500, délai, JSON inattendu, pagination `has_more`) : « Indisponible », jamais 0 $. → Tâche 1 (`parse_gateway_page`) et Tâche 2
3. **Remise à zéro passée** avec un ancien relevé : « Indisponible », pas l'ancien %. → Tâche 1 (`gauge_state`)
4. **Clé visible** dans `ps` pendant l'appel `curl` ou dans un message d'erreur. → Tâche 2 (`gateway_command_keeps_token_off_argv`)
5. **`profiles.json` de la v0.1.0** chargé par la v0.1.1, puis réécrit sans perdre de champ. → Tâche 3

## Structure des fichiers

```text
src-tauri/src/usage.rs     Reading, Gauge, parse_claude, parse_gateway_page, gauge_state, pace, History (CSV)
src-tauri/src/fetch.rs     claude_command, read_claude_usage, gateway_command, read_gateway_spend, latest_release
src-tauri/src/profile.rs   + Profile.budget_usd, Profile.usage ; + Settings.usage_minutes, menubar, update_check
src-tauri/src/import.rs    budget repris de *_BUDGET
src-tauri/src/launch.rs    terminal() accepte des arguments pour claude (auth login)
src-tauri/src/gui.rs       fil de relevé, état exposé, titre de la barre, fenêtre settings, commandes
ui/app.js                  gaugesOf(p) partagé fenêtre / panneau
ui/settings.html, settings.js   fenêtre à onglets
ui/index.html, window.js   cartes avec jauges ; bouton Réglages ouvre la fenêtre ; ancienne boîte retirée
ui/style.css, i18n/*.json
src-tauri/capabilities/main.json   fenêtre "settings"
```

---

### Task 1: Lire les relevés et calculer l'état des jauges

**Files:**
- Create: `src-tauri/src/usage.rs` (+ `mod usage;` dans `lib.rs`)
- Test: dans le même fichier

**Interfaces:**
- Produces:
  - `pub enum Window { FiveHour, SevenDay, Month }` (serde `"5h" | "7d" | "month"`), `fn minutes(self, resets_at: i64) -> i64` (300, 10080, longueur en minutes du mois local qui se termine à `resets_at`)
  - `pub struct Reading { window: Window, used_pct: Option<f64> /* None : passerelle sans budget */, resets_at: i64 /* epoch s */, used_usd: Option<f64>, limit_usd: Option<f64>, at: i64 }`
  - `pub enum Fetched { Ok(Vec<Reading>), LoginNeeded, Unavailable(String) }` (serde, tag `"kind"`)
  - `pub fn parse_claude(json: &serde_json::Value, now: i64) -> Fetched`
  - `pub struct GatewayPage { spend: f64, more: bool }` ; `pub fn parse_gateway_page(json: &Value, page: u32) -> Option<GatewayPage>` (`more` = `metadata.has_more`, ou `metadata.total_pages > page`)
  - `pub fn month_reading(spend: f64, budget: Option<f64>, now: i64) -> Reading` (période = mois civil local, `resets_at` = 1er du mois suivant 00:00 local)
  - `pub enum GaugeState { Fresh, Stale, Unavailable }` ; `pub fn gauge_state(r: &Reading, now: i64) -> GaugeState` (Stale après 15 min ; Unavailable si `now >= resets_at`)
  - `pub fn pace(r: &Reading, now: i64) -> Option<f64>` : `écoulé % − utilisé %` (positif = avance) ; `None` sans `used_pct`
- Dates : `chrono::DateTime::parse_from_rfc3339` pour `resets_at` ; mois local avec `chrono::Local`.

- [ ] **Step 1: Écrire les tests**

```rust
claude_reading_from_real_response   // fixture copiée de la réponse du 8/12 (sans e-mail) :
                                    // 2 relevés, FiveHour used 14 reset 2026-12-08T22:40:00Z, SevenDay used 62.7 (utilization_precise prioritaire)
claude_not_signed_in                // {"subscription_type":null,"rate_limits_available":false,"rate_limits":null} → LoginNeeded
claude_without_limits_field         // {} ou rate_limits sans five_hour/seven_day → Unavailable("no_limits")
claude_window_already_reset         // resets_at < now → fenêtre ignorée
gateway_page                        // {"results":[{"metrics":{"spend":10.5}},{"metrics":{"spend":4.3}}],"metadata":{"has_more":false}} → spend 14.8, more false
gateway_page_more                   // metadata.total_pages 3, page 1 → more true ; page 3 → false
gateway_page_invalid                // spend manquant / non numérique / results absent → None
month_reading_budget                // spend 14.81, budget 300 → used_pct 4.94 (arrondi 2), limit_usd Some(300)
month_reading_without_budget        // used_pct None, limit_usd None, used_usd Some(14.81) ; pace None
state_fresh_stale_unavailable       // at = now-60 → Fresh ; now-16*60 → Stale ; now >= resets_at → Unavailable
pace_ahead_and_behind               // FiveHour, 150 min écoulées sur 300, used 30 → +20 ; used 70 → -20
dates                               // "2026-12-08T22:40:00.923837+00:00", "...Z" et "+01:00" ; Window::Month.minutes sur décembre = 44640
```

- [ ] **Step 2:** `cargo test usage` → Expected: échec à la compilation (module absent).
- [ ] **Step 3:** Ajouter `chrono` à `Cargo.toml`, implémenter `usage.rs` selon les interfaces.
- [ ] **Step 4:** `cargo test usage` → Expected: tous passent.
- [ ] **Step 5: Commit** `feat: lecture des relevés de consommation`

### Task 2: Aller chercher les relevés (claude, curl) et garder l'historique

**Files:**
- Create: `src-tauri/src/fetch.rs`
- Modify: `src-tauri/src/usage.rs` (History), `src-tauri/src/error.rs` (codes), `src-tauri/src/launch.rs` (réutiliser `clean_env`)

**Interfaces:**
- Consumes: Task 1 ; `launch::clean_env`, `launch::gateway_env`, `envfile::GatewayEnv`, `Paths`.
- Produces:
  - `pub fn claude_command(p: &Profile) -> Command` : `claude -p --input-format stream-json --output-format stream-json --verbose --no-session-persistence --strict-mcp-config --setting-sources ""`, `clean_env`, `CLAUDE_CONFIG_DIR` sauf pour `default`, `current_dir` = `paths.run()`.
  - `pub fn read_claude_usage(p: &Profile, paths: &Paths, now: i64) -> Fetched` : écrit `{"type":"control_request","request_id":"i","request":{"subtype":"initialize"}}` puis `...,"request_id":"u","request":{"subtype":"get_usage"}}`, lit stdout ligne à ligne jusqu'à `control_response` de `request_id == "u"`, puis ferme stdin et attend la fin (sinon `kill` après 20 s au total). `claude` introuvable → `Unavailable("claude_not_found")` ; délai → `Unavailable("timeout")` ; réponse `error` (requête inconnue, vieille version) → `Unavailable("claude_too_old")`.
  - `pub fn gateway_command() -> Command` : `/usr/bin/curl -sS --fail-with-body --max-time 15 --proto =https,http -K -` (aucun `-k`) ; `pub fn gateway_config(env: &GatewayEnv, url: &str) -> String` : `url = "…"` et `header = "Authorization: Bearer …"` avec guillemets et `\` échappés.
  - `pub fn read_gateway_spend(env: &GatewayEnv, budget: Option<f64>, now: i64) -> Fetched` : pages 1..=50 jusqu'à `more == false` ; toute erreur → `Unavailable("gateway_http")` ou `("gateway_format")`, détail sans URL complète ni clé.
  - `pub struct History` : `fn append(paths: &Paths, id: &str, readings: &[Reading]) -> Result<()>` dans `root()/usage/<id>.csv` (`at,window,used_pct,resets_at,used_usd,limit_usd`), fichier `600`, lignes de plus de 35 jours retirées à l'écriture ; `fn last(paths, id) -> Vec<Reading>` (dernier relevé de chaque période, pour l'affichage au démarrage).
  - `pub fn latest_release(repo: &str) -> Result<Option<(String, String)>>` (tag, html_url) via `curl … https://api.github.com/repos/<repo>/releases/latest` ; 404 → `None`. `pub fn newer(current: &str, tag: &str) -> bool` (semver simple, `v` facultatif).

- [ ] **Step 1: Écrire les tests**

```rust
claude_command_is_isolated            // args exacts ; CLAUDE_CONFIG_DIR = config_dir pour "entreprise-compte", absent pour default ; ANTHROPIC_* retirés
claude_usage_from_fake_claude         // PATH vers un script tempdir `claude` qui répond aux 2 requêtes (fixture Task 1) → Fetched::Ok(2 relevés)
claude_usage_fake_not_signed_in       // script qui répond rate_limits null → LoginNeeded
claude_usage_fake_hangs               // script `sleep 60` → Unavailable("timeout") en moins de 25 s, processus fini
gateway_command_keeps_token_off_argv  // aucun argument ne contient le jeton ni "Bearer" ; gateway_config contient l'en-tête ; pas de "-k"/"--insecure"
gateway_config_escapes                // jeton avec " et \ → correctement échappé
history_appends_and_prunes            // 2 relevés écrits, un de 36 jours retiré, mode 600, last() rend le plus récent par période
newer_versions                        // ("0.1.1","v0.1.2") true ; ("0.1.1","0.1.1") false ; ("0.1.10","0.1.9") false ; tag illisible false
#[ignore] real_claude_usage           // vrai claude, profil default : Ok ou LoginNeeded, jamais panique
#[ignore] real_gateway                // ~/.claude-entreprise.env s'il existe
```

- [ ] **Step 2:** `cargo test fetch usage::history` → Expected: échec (fonctions absentes).
- [ ] **Step 3:** Implémenter.
- [ ] **Step 4:** `cargo test` → Expected: tous passent ; `cargo test -- --ignored real_claude_usage` → Expected: `Ok` (compte perso connecté le 8/12).
- [ ] **Step 5: Commit** `feat: relevés via Claude Code et la passerelle, historique`

### Task 3: Profils et réglages

**Files:**
- Modify: `src-tauri/src/profile.rs`, `src-tauri/src/import.rs`, `src-tauri/src/manage.rs` (`NewProfile` reçoit `budget_usd`)

**Interfaces:**
- Produces:
  - `Profile { …, #[serde(default)] budget_usd: Option<f64>, #[serde(default = "yes")] usage: bool }`
  - `Settings { …, #[serde(default = "five")] usage_minutes: u32 /* 1|5|15, autre → 5 */, #[serde(default)] menubar: Option<MenuBar>, #[serde(default = "yes")] update_check: bool }`, `pub struct MenuBar { id: String, window: Window }`
  - `import::scan` remplit `budget_usd` depuis la première variable `*_BUDGET` numérique > 0 du `.env` (lecture via `envfile`, nouvelle fonction `envfile::budget(path) -> Option<f64>`).

- [ ] **Step 1: Écrire les tests**

```rust
v010_store_loads_and_keeps_fields   // JSON exact de la v0.1.0 (profiles.json du 8/12, chemins remplacés) → load OK, usage true, budget None, usage_minutes 5, update_check true ; save puis load identique
usage_minutes_out_of_range          // 7 → 5
import_reads_budget                 // .env avec "export ENTREPRISE_GPT_BUDGET=300" → budget_usd Some(300.0) ; "X_BUDGET=abc" → None
```

- [ ] **Step 2:** `cargo test profile import` → Expected: échec.
- [ ] **Step 3:** Implémenter.
- [ ] **Step 4:** `cargo test` → Expected: tous passent.
- [ ] **Step 5: Commit** `feat: budget et réglages de consommation`

### Task 4: Fil de relevé, commandes et barre des menus

**Files:**
- Modify: `src-tauri/src/gui.rs`, `src-tauri/src/launch.rs`, `src-tauri/src/error.rs`, `src-tauri/capabilities/main.json`

**Interfaces:**
- Consumes: Tasks 1–3.
- Produces:
  - État partagé `Usage(Mutex<HashMap<String, (Fetched, i64 /*at*/)>>)`, chargé au démarrage depuis `History::last`.
  - Fil `poll(app)` : au démarrage puis toutes les `usage_minutes` ; réveillé tout de suite par un canal (`refresh_usage`). Profils avec `usage == true` ; comptes → `read_claude_usage`, passerelles → `read_gateway_spend` ; profils terminal seuls sans `.env` ignorés. Les relevés d'un même tour se font en parallèle (un fil par profil, joints). `History::append` si `Ok`. Puis `changed` et mise à jour du titre de la barre.
  - `View` reçoit `usage: Option<UsageView>` : `{ kind: "ok"|"login"|"unavailable", reason, gauges: [{ window, remaining_pct, remaining_usd, limit_usd, resets_at, state, pace }] }` (calculé avec `gauge_state` et `pace`).
  - `fn tray_title(settings, usage, now) -> Option<String>` : `"37 %"` (espace insécable en FR via i18n `percent`), `None` si pas de choix ou état non `Fresh`/`Stale`.
  - Commandes : `refresh_usage()`, `login_claude(id)` → `launch::terminal(paths, id, &["auth", "login"])`, `set_profile_usage(id, usage: bool, budget_usd: Option<f64>)`, `open_settings(tab: Option<String>)`, `check_update() -> Option<(String, String)>`, `app_info() -> { version, repo }`, `open_url(url)` (seulement `https://github.com/miseaprix/claude-profile…`).
  - `launch::terminal(paths, id, claude_args: &[&str])` : le script écrit lance `claude-profile cli <id> -- <args>` ; appel existant avec `&[]`.
  - Au démarrage, si `update_check`, un appel `latest_release` ; si plus récent, notification une fois par version.

- [ ] **Step 1: Écrire les tests**

```rust
tray_title_choices         // aucun choix → None ; Fresh 37.4 → "37 %" ; Unavailable → None ; profil supprimé → None
usage_view_from_fetched    // Ok(2 relevés) → 2 jauges, remaining 86 et 37.3 ; LoginNeeded → kind "login" ; budget absent → remaining_usd None
terminal_script_with_args  // le script contient "cli entreprise -- auth login" et aucun jeton
open_url_only_repo         // "https://github.com/miseaprix/claude-profile/releases/tag/v0.1.2" OK ; "https://evil.example" refusé
```

- [ ] **Step 2:** `cargo test gui launch` → Expected: échec.
- [ ] **Step 3:** Implémenter ; ajouter `"settings"` à `windows` dans `capabilities/main.json`.
- [ ] **Step 4:** `cargo test` et `cargo clippy -- -D warnings` → Expected: aucun échec.
- [ ] **Step 5: Commit** `feat: relevé périodique et titre de la barre des menus`

### Task 5: Jauges dans les cartes et le panneau

**Files:**
- Modify: `ui/app.js` (`gaugesOf(p)`), `ui/window.js`, `ui/panel.js`, `ui/style.css`, `ui/i18n/fr.json`, `ui/i18n/en.json`

**Interfaces:**
- Consumes: `View.usage` (Task 4), commandes `login_claude`, `refresh_usage`.
- Produces: `gaugesOf(p, compact)` → éléments DOM ; carte : `5 h` / `7 j` ou `Mois`, « 86 % restant », heure de remise à zéro (`Intl.DateTimeFormat`, « ce soir 23:00 » non requis : `HH:MM` aujourd'hui, sinon jour court), barre `role="meter"` avec `aria-valuenow`, rythme écrit, couleur vert/ambre/rouge, grisé si `stale` avec « relevé à HH:MM », « Indisponible » sinon. `login` → bouton **Connecter Claude Code**. Passerelle sans budget : « 14,81 $ dépensés ce mois-ci ».

- [ ] **Step 1:** Ajouter les clés i18n (FR et EN) ; `cargo test languages_are_complete` → Expected: passe.
- [ ] **Step 2:** Implémenter ; vérifier dans `pnpm tauri dev` avec le profil perso et un profil passerelle de test (`.env` factice → « Indisponible »).
- [ ] **Step 3:** Contrôle clavier et lecteur d'écran : `meter` annoncé, état écrit, focus visible ; `prefers-reduced-motion` respecté.
- [ ] **Step 4: Commit** `feat: jauges de consommation`

### Task 6: Fenêtre de réglages à onglets

**Files:**
- Create: `ui/settings.html`, `ui/settings.js`
- Modify: `ui/index.html` (retirer `#d-settings`), `ui/window.js` (bouton Réglages → `open_settings`), `ui/style.css`, i18n, `src-tauri/src/gui.rs` (fenêtre `settings` 560×600, non redimensionnable, une seule instance, menu de la barre « Réglages… »)

**Interfaces:**
- Consumes: `state`, `set_settings`, `set_profile_usage`, `check_update`, `app_info`, `open_url`.
- Produces: quatre onglets `role="tablist"` (flèches gauche/droite), contenu selon le design : Général (démarrage, langue, terminal, % dans la barre : liste « Aucun » + profil × période), Consommation (fréquence 1/5/15, par profil : activé, « Connecté » / bouton **Connecter**, budget en $ pour les passerelles), Mises à jour (version, **Vérifier**, case vérification automatique, résultat : « À jour », « Version x disponible » + bouton **Ouvrir la page**, ou erreur), À propos (logo, version, liens, MIT, non affilié). Chaque changement s'enregistre aussitôt (pas de bouton Enregistrer), comme Agent Burn.

- [ ] **Step 1:** Clés i18n ; `cargo test languages_are_complete` → Expected: passe.
- [ ] **Step 2:** Implémenter ; vérifier dans `pnpm tauri dev` chaque réglage relu après redémarrage de l'app.
- [ ] **Step 3: Commit** `feat: fenêtre de réglages`

### Task 7: Installation et recette

- [ ] **Step 1:** `cargo test`, `cargo clippy -- -D warnings`, version `0.1.1` dans `tauri.conf.json` et `Cargo.toml`, `pnpm tauri build --bundles app`.
- [ ] **Step 2: Après accord de l'utilisateur**, remplacer `~/Applications/claude-profile.app` (quitter l'ancienne d'abord ; les Claude ouverts restent ouverts).
- [ ] **Step 3: Recette avec l'utilisateur**

| Action | Attendu |
|---|---|
| Ouvrir la fenêtre | Claude : 5 h et 7 j proches de `/usage` dans le terminal (±1 %) ; Entreprise : dépense du mois et budget |
| `ps -axww` pendant un relevé | Ni clé, ni jeton |
| `~/.claude/projects` avant / après 3 relevés | Aucun nouveau fichier |
| Réglages → Général → % dans la barre : Claude 7 j | Le % s'affiche à côté de l'icône |
| Couper le réseau, attendre 16 min | Jauges grisées avec l'heure du relevé |
| Réglages → Mises à jour → Vérifier | « À jour » (ou aucune release publiée : message clair) |
| Fréquence 1 min, fenêtre fermée | Le titre de la barre change en moins de 2 min après une utilisation |

- [ ] **Step 4:** README (FR et EN) : section Consommation, Connecter Claude Code, réseau. Commit `docs: consommation`, puis `git tag v0.1.1`. Publication sur GitHub (push, release) : seulement après accord.
