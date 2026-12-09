# claude-profile

[Français](README.fr.md)

Run several Claudes side by side on the same computer: personal account, API gateway, clients. Each profile has its own icon, conversations and Claude Code history.

Personal project, not affiliated with Anthropic. Requires macOS 14 or later, or Windows 11 with Claude Desktop from the Microsoft Store or claude.ai. Linux is planned.

## On Windows

The profiles window: your usual Claude, a gateway profile with its monthly budget, a stopped test profile.

![claude-profile on Windows](docs/images/windows-profiles.png)

A gateway profile opens its own Claude, next to your usual one, with its own button in the taskbar.

![A gateway profile in Claude Desktop](docs/images/windows-gateway.png)

Install with `claude-profile_0.2.0_x64-setup.exe` (current user only, no admin rights). The installer is not signed: SmartScreen asks you to confirm. Run it from File Explorer, not from Claude Desktop's terminal.

## Install

You need Claude Desktop in `/Applications`, Rust ≥ 1.94, Node and pnpm.

```bash
pnpm install
pnpm tauri build --bundles app
cp -R src-tauri/target/release/bundle/macos/claude-profile.app ~/Applications/
```

## Use

The menu bar icon lists your profiles. Each profile is also in Spotlight, as "Claude <Name>".

From the command line, with `~/Applications/claude-profile.app/Contents/MacOS/claude-profile`:

```text
claude-profile list
claude-profile add <id> [--name <name>] [--gateway <file.env>] [--color <color>] [--badge <image>]
claude-profile app <id>
claude-profile cli <id> [-- claude arguments]
claude-profile remove <id>
```

A gateway `.env` file contains `ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN` and, optionally, `CLAUDE_MODEL`. It is read, never executed.

## Usage

Cards, the menu bar panel and, if you choose, the menu bar itself show what is left:

- **claude.ai accounts**: the 5-hour and 7-day limits, asked from Claude Code (`get_usage`). No tokens are used and no session is created. Claude Code must be signed in once per profile: the card offers it.
- **Gateways**: this month's spending, for gateways that answer `/user/daily/activity` (LiteLLM). The budget comes from the settings, or from a `<SOMETHING>_BUDGET` variable in the `.env` file.

The app only contacts your gateways and, once a day, GitHub to look for a new version. Both can be turned off in the settings.

## How it works

- Each profile has a clone of `Claude.app` (APFS, almost no disk space), opened with its own `--user-data-dir` and its own `CLAUDE_CONFIG_DIR`. `Claude.app` itself is never modified.
- The icon is a Finder icon, outside Anthropic's signature.
- After an update, a copy may reopen without its options, and so on the default profile. If `claude-profile` is running, it closes the copy and reopens it correctly.
- Data lives in `~/Library/Application Support/claude-profile/`. A gateway key is only copied into that profile's Claude Desktop configuration.

## Limitations

- The `claude://` sign-in link goes to any open Claude: quit the others before signing in to a new account.
- If an organization enforces a managed configuration, Claude ignores the profile's own.
- To add a language, copy `ui/i18n/en.json` and translate it.

## Develop

```bash
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri dev
```

The design documents in `docs/` are in French.

## License

MIT, see `LICENSE`. Fonts: Space Grotesk and JetBrains Mono, OFL license (`ui/fonts/`).
