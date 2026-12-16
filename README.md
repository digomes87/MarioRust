# PlayMario

Classic 2D side-scrolling platformer recreating World 1-1 in Rust using `macroquad`.

## Features

- **World 1-1 Layout**: Full 212x15 tile stage with pits, `?` blocks (coins, multi-coin, Super Mushroom, Fire Flower), breakable bricks, pipes, stairs, flagpole height bonus, and castle finale.
- **Classic Physics**: Acceleration, ground friction, skidding, variable jump height, running momentum, and coyote time.
- **Power-ups**:
  - **Super Mushroom**: Grows into Super Mario, allowing bricks to be broken and absorbing one hit with temporary invulnerability.
  - **Fire Flower**: Transforms into Fire Mario (spawns from power-up blocks when already Super/Fire) and shoots bouncing fireballs (up to 2 active).
- **Enemies**: Goombas (stomp with score combo) and Koopa Troopas (turn into kickable shells that defeat other enemies).
- **Procedural Pixel Art & Chiptune Audio**: Embedded 8-bit sprites and in-memory synthesized NES-style SFX plus a 3-channel overworld BGM loop.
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
| `Left` / `Right` or `A` / `D` | Move |
| `Shift` or `X` | Run |
| `Shift` / `X` / `F` | Shoot fireball (Fire Mario) |
| `Space` / `Z` / `Up` / `W` | Jump (hold for higher jump) |
| `Enter` | Start / Play again |
| `R` | Restart stage |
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
  audio.rs            # Procedural PCM WAV synthesizer (SFX + 3-channel BGM)
  i18n.rs             # Embedded JSON text catalog loader
  game/               # Headless simulation (physics, player, enemies, items, level)
  render/             # Procedural pixel-art atlas, world renderer, and HUD
tests/
  world_1_1_tests.rs  # Unit and integration tests for stage mechanics
```
