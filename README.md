# PlayMario

Classic 2D side-scrolling platformer recreating all **8 Worlds (32 stages, 1-1 through 8-4)** in Rust using `macroquad`.

## Features

- **All 8 Worlds (32 Stages)**:
  - **Overworld** (`1-1`, `2-1`, `4-1`, `5-1`, `5-2`, `6-2`, `7-1`, `8-1`, `8-2`, `8-3`): classic pipes, pits, `?` blocks, stairs, cannons, and flagpole castles.
  - **Underground** (`1-2`, `4-2`): blue brick caverns, brick ceilings, Buzzy Beetles, and vertical moving platforms.
  - **Athletic / Bridges** (`1-3`, `2-3`, `3-3`, `4-3`, `5-3`, `7-3`): elevated treetop platforms, moving lifts, and Cheep-Cheep bridges.
  - **Underwater** (`2-2`, `7-2`): swimming physics (continuous midair swim strokes), coral reefs, Cheep-Cheeps, and Bloopers.
  - **Night** (`3-1`, `3-2`, `6-1`, `6-3`): night-sky stages with Hammer Bros, Spinies, and Paratroopas.
  - **Castles** (`1-4` through `8-4`): lava pits, rotating Fire Bars, Bowser boss fights, Axe bridge collapse, Toad rescues (`1-4` to `7-4`), and Princess rescue in `8-4`.
- **Stage Select & Continuity**: Select any World (`1-8`) and Stage (`1-4`) on the title screen, or play sequentially carrying lives, score, coins, and power-ups across stages.
- **Classic Physics & Power-ups**:
  - Acceleration, friction, skidding, variable jump height, running momentum, coyote time, and underwater swimming.
  - **Super Mushroom** (Super Mario) and **Fire Flower** (Fire Mario with bouncing fireballs).
- **Enemies**: Goomba, Koopa Troopa, Paratroopa, Buzzy Beetle (fireball-immune), Spiny (stomp-proof), Piranha Plant, Cheep-Cheep, Blooper, Hammer Bro (throws hammers), Bullet Bill (fired from cannons), and Bowser.
- **Procedural Pixel Art & 3-Channel Chiptune Audio**: Embedded 8-bit sprites and in-memory synthesized NES-style SFX plus 4 BGM tracks (Overworld, Underground, Underwater 3/4 waltz, Castle).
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
| `Left` / `Right` or `A` / `D` | Move (or select stage 1-4 on Title screen) |
| `Up` / `Down` or `W` / `S` | Select world 1-8 on Title screen |
| `Shift` or `X` | Run |
| `Shift` / `X` / `F` | Shoot fireball (Fire Mario) |
| `Space` / `Z` / `Up` / `W` | Jump / Swim (hold for higher jump) |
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
  audio.rs            # Procedural PCM WAV synthesizer (SFX + 4 BGM tracks)
  i18n.rs             # Embedded JSON text catalog loader
  game/               # Headless simulation (physics, enemies, boss, level_builder, worlds 1..8)
  render/             # Procedural pixel-art atlas, themed world renderer, and HUD
tests/
  world_1_1_tests.rs  # Unit and integration tests covering all 32 stages and mechanics
```
