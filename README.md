# Kit

The shared code of ameliiom's mods for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.3 in Rust): one copy of what they all do. Kit adds nothing to the game by itself; Builder, Gathering, Hands, Hits, Jade, Map, Share, Skills, Storage and Team need it installed.

## What is in it
| Module | What it holds |
|---|---|
| `setting` | `Toggle` and `Number`: one const per setting holding its key and default, used to register it and to read it (a value never set, or not this setting's, reads as the default). Labels are `<mod>.config.<key>`. |
| `comforts` | Comforts earned in Skills' trees as vanilla tags: `ALL` (the "All comforts without Skills" setting, one shared label), `read`, `has`, `best`, `is_level`, `tree_tags`. |
| `inventory` | `fill` and `give`: items into the main inventory as a pickup fills it (same stacks first, then empty slots, hotbar first); what doesn't fit drops. |
| `outline` | The game's block outline (`edges`, `lines`). |
| `wear` | `uses_left`: uses before an item breaks. |
| `light` | `monster_dark`: the game's monster-spawn darkness. |
| `near` | `distance`, `within`, `near`. |
| `players` | `by_uuid`. |
| `lang` | `tr` (a line or its fallback) and `item_key`. |
| `rtl` | Whether the player's language reads right to left. |
| `gui` | The game's own GUI pieces as draw ops: `sprite` (vanilla's `blitSprite`), the tooltip `panel`, and `icon_row` for the HUD's hearts, armour and food (`HEARTS`, `WITHERED`, `ARMOR`, `FOOD`). |
| `hud` | HUD places: a reading side (start or end) and an edge become a screen corner, mirrored in Arabic; `place` never gives a top piece the game's corner (`GAME`, top right: effect icons and toasts, in every language) but the free one (`FREE`, top left), so the layout is one in both languages. Pieces in a corner stack: the minimap `take`s the free corner, Team's cards start `below` it. |
| `marker` | One look for a marked place in the world (Team's pings, Map's waypoints): the game's locator-bar dot in the marker's colour, the distance under it, an icon or a name over it, kept on screen. |
| `sneak` | `held`: whether a player holds the sneak key now (the key, not the crouch pose): sneak means "the game's own way, just this once" in every mod. |
| `sync` | `lock`: a mutex read even after a panic poisoned it. |
| `world_file` | `WorldFile`: a mod's data as one file in the world's folder, loaded with the first player and saved with the world; text through `WorldText`, bytes through `WorldData`. |

## Install
1. Copy `kit.hmod` into `%APPDATA%\horizon\horizon-native-mods\`.
2. Add the line `mod.kit:true` to `%APPDATA%\horizon\horizon-mods.txt`.
3. Build: in the launcher's Mods page press **Build**, or run `horizon-launcher native-build --instance horizon --trust-native-code`.

Built for Horizon Nightly `f037744` (2026-11-21).

## Using it in a mod
- `horizon-mod.toml`: `kit = "^0.1"` under `[dependencies]`; the launcher links the installed Kit.
- `src/lib.rs`, before the first `mod` line:
  ```rust
  #[cfg(kit_local)]
  #[allow(dead_code)]
  #[path = "../../kit/src/lib.rs"]
  mod kit;
  #[cfg(not(kit_local))]
  use ::kit;
  ```
  and use it as `crate::kit::…`.
- `Cargo.toml`: `[lints.rust] unexpected_cfgs = { level = "warn", check-cfg = ['cfg(kit_local)'] }`.

Local builds and tests (`cargo test` in a mod folder) set `kit_local` from `horizon-mods/.cargo/config.toml` and include Kit's source in place, because the SDK copy in each mod's `.horizon/` and Kit's own can't share one cargo build. So no file in Kit names `crate::` (`super::` instead). `tools/overlap_gate.py` checks the wiring and fails on any function or file copied between mods.

## Build
```powershell
cargo horizon-mod build
```

## Licence
MIT, see [LICENSE](LICENSE).
