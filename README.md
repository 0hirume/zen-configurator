# zen-configurator

Declarative Zen Browser profiles from TOML.

```text
zen-configurator profiles
zen-configurator import [-o zen-config.toml] [--force]
zen-configurator check [-i <Zen installation>]
zen-configurator diff [PROFILE...] [--to <Zen profile>]
zen-configurator apply [PROFILE...] [--to <Zen profile>]
```

Global options: `-c/--config <file>` (or `ZEN_CONFIGURATOR_CONFIG`) and `-d/--directory <Zen directory>` (or `ZEN_DIRECTORY`).

The configuration is `./zen-config.toml`, falling back to `$XDG_CONFIG_HOME/zen-configurator/config.toml`.

## Commands

- `profiles` lists the Zen profiles, whether each is running or has never been launched, and which configuration profile targets it.
- `import` writes a configuration from the profiles that already exist. Settings shared by every profile move to `[base]`. Volatile and telemetry preferences are filtered out.
- `check` scans the installed Zen (`libxul.so` and both `omni.ja` archives) and reports configured preferences it no longer references and a toolbar `current_version` that differs from the one Zen ships.
- `diff` shows, per profile, the preferences to add, change and remove, the add-ons to install and the theme changes, without touching anything.
- `apply` does it. It refuses to touch a profile while Zen has it open, because Zen rewrites its session on exit.

With no `PROFILE` arguments, `diff` and `apply` use every configuration profile that has a matching Zen profile.

## Configuration

Profiles are named after Zen profiles and matched case-insensitively. A profile can set `zen_profile` to target a differently named Zen profile, and `--to` overrides the target for one run, so any configuration profile can be applied to any Zen profile.

```toml
[base]
addons = ["ublock-origin"]

[base.preferences]
"findbar.highlightAll" = true

[base.toolbar]
current_version = 28

[base.toolbar.placements]
nav-bar = ["back-button", "forward-button", "urlbar-container"]

[profiles.main.theme]
type = "gradient"
opacity = 0.9
texture = 0
colors = ["#000000"]

[profiles.work]
extends = "main"
zen_profile = "Work"
addons = ["user-agent-string-switcher"]
```

Resolution order is `base`, then the `extends` chain, then the profile. Preferences override by name, add-ons by slug or id, toolbar placements by area, and a theme replaces the inherited one.

### Add-ons

An add-on is a Mozilla add-on slug, resolved to its id, download URL and SHA-256 through the addons.mozilla.org API, or an explicit table:

```toml
addons = ["ublock-origin", { id = "example@example.com", url = "https://example.test/example.xpi", sha256 = "..." }]
```

Add-ons are installed per profile as `<profile>/extensions/<id>.xpi`; nothing is written to the Zen installation. The download is checked against the published SHA-256 and the `id` in its `manifest.json`. A sideloaded profile add-on is disabled until approved unless `extensions.autoDisableScopes` excludes the profile scope, so `apply` sets it to `14` whenever a profile has add-ons. An explicit value in your preferences wins.

Installed add-ons that the configuration does not list are left alone, and existing ones are never reinstalled or updated; Zen updates them.

### Preferences and toolbar

`user.js` is owned entirely by the tool: `diff` lists every preference it would remove, so move anything you want to keep into the configuration. The toolbar is written as `browser.uiCustomization.state`.

### Theme

The theme applies to the first workspace of the profile's `zen-sessions.jsonlz4`, or to every workspace with `all_spaces = true`. `colors` replaces the gradient colours by position; `gradient_colors` provides the full entries. The profile must have been launched once so that Zen has created its session.
