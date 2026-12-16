# PlayMario

Classic 2D side-scrolling platformer recreating the complete **World 1 (Stages 1-1 through 1-4)** in Rust using `macroquad`.

## Features

- **Complete World 1 Progression**:
  - **1-1 (Overworld)**: Classic opening stage with pits, `?` blocks, pipes, stairs, flagpole, and castle.
  - **1-2 (Underground)**: Blue brick cavern palette, brick ceiling, collectible coins, vertical moving platforms, and flagpole exit.
  - **1-3 (Athletic / Treetops)**: Elevated suspended platforms over the abyss, horizontal/vertical moving platforms, and patrolling Koopas/Goombas.
  - **1-4 (Castle & Bowser)**: Gray castle stone, lava pits, rotating Fire Bars, Bowser boss fight on the bridge, collapsing bridge via the Axe, and rescue ending.
- **Stage Select & Continuity**: Select any stage (`1-1` to `1-4`) on the title screen with `Left`/`Right`, or play sequentially carrying lives, score, coins, and power-ups across stages.
- **Classic Physics & Power-ups**:
  - Acceleration, friction, skidding, variable jump height, running momentum, and coyote time.
  - **Super Mushroom** (Super Mario: breaks bricks, absorbs one hit) and **Fire Flower** (Fire Mario: shoots up to 2 bouncing fireballs that defeat enemies and Bowser).
- **Procedural Pixel Art & 3-Channel Chiptune Audio**: Embedded 8-bit sprites and in-memory synthesized NES-style SFX plus three BGM tracks (Overworld, Underground, Castle).
- **i18n**: Runtime language toggle between `pt-BR` and `en` via embedded JSON catalogs (`assets/i18n/`).

## Requirements

- [mise](https://mise.jdx.dev/) (configured via `mise.toml`) or Rust `1.99.1+` / Cargo.

## Running

```bash
cargo run --release
```

## Controls

| Key | Action |
|---|---|
| `Left` / `Right` or `A` / `D` | Move (or select stage on Title screen) |
| `Shift` or `X` | Run |
| `Shift` / `X` / `F` | Shoot fireball (Fire Mario) |
| `Space` / `Z` / `Up` / `W` | Jump (hold for higher jump) |
| `Enter` | Start / Continue / Play again |
| `R` | Restart current stage |
| `M` | Mute / unmute music |
| `L` | Toggle language (`pt-BR` / `en`) |

## Development & Tests

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

## Project Structure

```text
assets/i18n/          # Embedded UI text catalogs (en.json, pt-BR.json)
src/
  audio.rs            # Procedural PCM WAV synthesizer (SFX + Overworld/Underground/Castle BGM)
  i18n.rs             # Embedded JSON text catalog loader
  game/               # Headless simulation (physics, player, enemies, boss, items, stages 1-1..1-4)
  render/             # Procedural pixel-art atlas, themed world renderer, and HUD
tests/
  world_1_1_tests.rs  # Unit and integration tests for all World 1 mechanics
```
