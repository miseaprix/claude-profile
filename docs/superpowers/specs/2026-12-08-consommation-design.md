# Consommation et fenêtre de réglages (v0.1.1) — design

Date : 2026-12-08 · Statut : validé le 2026-12-08 · Complète le § 7 « Consommation » de `2026-12-08-claude-profile-design.md`, qu'il remplace sur les sources.

## Intention

Voir d'un coup d'œil ce qu'il reste sur chaque profil (compte claude.ai et passerelle), sans dépendre d'Agent Burn **[U]**, et régler l'app dans une vraie fenêtre à onglets comme celle d'Agent Burn **[U]**.

## Approches pour les comptes claude.ai

| Approche | Pour | Contre |
|---|---|---|
| **Demander à Claude Code (`get_usage`) — retenue [U]** | Requête de contrôle documentée du SDK, aucun token consommé, réponse en 1 s ; l'app ne lit jamais les identifiants | Claude Code doit être connecté une fois par profil |
| Ligne d'état de Claude Code | Documentée | À jour seulement quand on travaille dans le terminal ; modifie les réglages de l'utilisateur |
| Jeton de connexion + `api/oauth/usage` | Rien à lancer | Non documenté, peut déconnecter le compte |

Constaté le 8 décembre : `claude -p --input-format stream-json --output-format stream-json --verbose`, avec les requêtes `initialize` puis `get_usage`, renvoie `rate_limits.five_hour` et `seven_day` (`utilization`, `resets_at`), sans créer de session. Hors connexion : `subscription_type: null` et `rate_limits_available: false`.

## Ce qui est construit

**Sources**
- Compte claude.ai (y compris `default`) : `get_usage` via `claude`, avec le `CLAUDE_CONFIG_DIR` du profil, l'environnement nettoyé comme pour le terminal, `--no-session-persistence --strict-mcp-config --setting-sources ""`. Délai maximal 20 s, puis le processus est arrêté.
- Non connecté : la carte propose **Connecter Claude Code**, qui ouvre le terminal sur `claude auth login` pour ce profil.
- Passerelle : dépense du mois via `GET <ANTHROPIC_BASE_URL>/user/daily/activity?start_date=<1er du mois>&end_date=<aujourd'hui>&page_size=100&page=N`, somme de `metrics.spend`. Appel fait par `/usr/bin/curl` (magasin de certificats du système, vérification toujours active) ; l'en-tête `Authorization` passe par l'entrée standard (`-K -`), jamais dans les arguments.
- Budget de la passerelle : champ du profil, en dollars. À l'import, repris d'une variable `*_BUDGET` numérique du `.env` si elle existe.

**Fréquence** : toutes les 5 minutes par défaut (1, 5 ou 15 au choix), fenêtre ouverte ou non, plus un relevé immédiat au démarrage et sur demande. La consommation peut être désactivée profil par profil.

**Affichage**
- Comptes : deux jauges `5 h` et `7 j`, en **% restant**, avec l'heure de remise à zéro. Passerelle : une jauge `mois`, montant restant en dollars sur le budget (sans budget : montant dépensé seulement).
- Rythme : écart entre le temps écoulé de la période et la part consommée (« 12 % d'avance » / « 8 % de retard »). Vert si en avance, ambre si en retard, rouge sous 10 % restant ; toujours écrit.
- Relevé de plus de 15 minutes : jauge grisée avec l'heure. Remise à zéro passée sans nouveau relevé, ou aucun relevé : « Indisponible », jamais 0 % ni 100 %.
- Barre des menus : le % restant d'une jauge choisie (profil + période) à côté de l'icône, ou rien.
- Panneau : les mêmes jauges, en compact.

**Historique** : un fichier CSV par profil dans `claude-profile/usage/`, relevés gardés 35 jours, aucune clé. Sert à la courbe d'une prochaine version ; rien d'affiché maintenant.

**Fenêtre de réglages** (fenêtre à part, onglets en haut, style sombre de l'app)

| Onglet | Contenu |
|---|---|
| Général | Ouverture au démarrage, langue, terminal, % dans la barre des menus |
| Consommation | Fréquence ; par profil : activé, état de connexion (compte) ou budget (passerelle) |
| Mises à jour | Version installée, **Vérifier**, vérification automatique au démarrage (désactivable). Source : dernière release GitHub de `miseaprix/claude-profile` ; si plus récente, bouton qui ouvre sa page |
| À propos | Logo, version, liens dépôt et README, licence MIT, « non affilié à Anthropic » |

## Non-objectifs

Courbe de la période, détail par usage (Claude Code / Chats / Cowork), installation automatique des mises à jour (pas de certificat Apple), Windows et Linux.

## Ce qui serait un échec

- Un chiffre faux présenté comme sûr (0 % ou 100 % à la place d'« Indisponible »).
- Une clé ou un jeton dans une ligne de commande, un journal ou le CSV.
- L'interface bloquée pendant un relevé ; un relevé qui crée une session Claude Code ou consomme des tokens.
- Une dépendance à Agent Burn.

## Réseau

Deux appels sortants, en plus de ceux de Claude Code lui-même : la passerelle configurée dans un profil, et l'API GitHub pour les mises à jour (désactivable). Rien d'autre.

## Laissé au constructeur

Découpage du code, format exact du CSV, mise en page de détail, textes.
