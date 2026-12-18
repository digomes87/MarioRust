# PlayMario

Classic 2D side-scrolling platformer recreating all **8 classic Worlds + original bonus World 9: Starlight Realm (36 stages, 1-1 through 9-4)** in Rust using `macroquad`.

**[Play in Browser (GitHub Pages)](https://digomes87.github.io/MarioRust/)** — compiled to WebAssembly (`wasm32-unknown-unknown`), runs directly in modern browsers with WebGL + Web Audio.

## Screenshots

| World 1-1 (Overworld) | World 1-2 (Underground) |
|---|---|
| ![World 1-1](docs/screenshots/world-1-1.png) | ![World 1-2](docs/screenshots/world-1-2.png) |

| World 2-2 (Underwater) | World 1-4 (Castle & Bowser) |
|---|---|
| ![World 2-2](docs/screenshots/world-2-2.png) | ![World 1-4](docs/screenshots/world-1-4.png) |

| World 9-1 (Starlight Realm - Bonus World) |
|---|
| ![World 9-1](docs/screenshots/world-9-1.png) |

## Engine Architecture

PlayMario runs on a custom **headless-first 2D platformer engine** where gameplay simulation is completely decoupled from rendering and audio:

```text
Input (60/120Hz) ─▶ InputState Latch ─▶ Fixed 60Hz Simulation (src/game/)
                                              │
                              ┌───────────────┴───────────────┐
                              ▼                               ▼
                    SoundEvent Queue                   Camera2D Renderer
                 44.1kHz PCM Synth (audio.rs)     Procedural Pixel Art + HUD
```

- **Fixed-Timestep Simulation (`1/60s`) with Input Latching**: Edge-triggered inputs (`jump_pressed`, `fire_pressed`) are latched across sub-step frames so key presses are never dropped on 120Hz/ProMotion displays.
- **Axis-Separated AABB Physics**: Supports variable jump height, skidding, coyote time, jump buffering, underwater swimming, lunar low-gravity, slippery ice traction, moving platforms, and jump pad springs.
- **Declarative Level Builder**: All 36 stages are built via a fluent `LevelBuilder` DSL backed by a contiguous `Vec<TileKind>` grid.
- **Zero External Assets**: All 8-bit sprites (`Texture2D`), 16 SFX, and 5 multi-channel 44.1kHz chiptune BGM tracks are procedurally generated in memory at startup; UI translations are embedded via `include_str!`.

For a deep dive into every subsystem, see **[docs/ENGINE.md](docs/ENGINE.md)**.

## Why Rust?

- **Predictable Frame Pacing (No GC)**: Native performance without garbage collection pauses keeps 60Hz physics and real-time audio consistent.
- **Exhaustive Type Safety**: Modeling stages, themes, tiles, enemies, items, phases, and sound events as Rust `enum`s guarantees at compile time that new mechanics are handled across physics, rendering, and audio.
- **Headless Testability**: Clean ownership boundaries keep `src/game/` independent of the GPU/window layer, enabling 19 deterministic integration tests covering all 36 stages in ~0.1s via `cargo test`.
- **Fast Procedural Synthesis**: Generating 5 full 44.1kHz 3-channel WAV tracks and 16 SFX in memory takes only a few milliseconds with zero-cost abstractions.
- **Single Self-Contained Binary**: Compiles to one native executable with no external runtime or asset directory required.

## Features

- **All 9 Worlds (36 Stages)**:
  - **Overworld** (`1-1`, `2-1`, `4-1`, `5-1`, `5-2`, `6-2`, `7-1`, `8-1`, `8-2`, `8-3`): classic pipes, pits, `?` blocks, stairs, cannons, and flagpole castles.
  - **Underground** (`1-2`, `4-2`): blue brick caverns, brick ceilings, Buzzy Beetles, and vertical moving platforms.
  - **Athletic / Bridges** (`1-3`, `2-3`, `3-3`, `4-3`, `5-3`, `7-3`): elevated treetop platforms, moving lifts, and Cheep-Cheep bridges.
  - **Underwater** (`2-2`, `7-2`): swimming physics (continuous midair swim strokes), coral reefs, Cheep-Cheeps, and Bloopers.
  - **Night** (`3-1`, `3-2`, `6-1`, `6-3`): night-sky stages with Hammer Bros, Spinies, and Paratroopas.
  - **Castles** (`1-4` through `8-4`): lava pits, rotating Fire Bars, Bowser boss fights, Axe bridge collapse, and Toad rescues.
  - **Bonus World 9: Starlight Realm** (`9-1` through `9-4`): cosmic parallax starfield & ringed planets, **low-gravity** lunar stages (`9-1`, `9-3`), **Jump Pad Springs**, slippery **Ice** caverns (`9-2`), **Super Star** rainbow invincibility, **Super Bowser** (8 HP) in `9-4`, Princess rescue finale, and an original 3-channel Lydian space chiptune theme.
- **Stage Select & Continuity**: Select any World (`1-9`) and Stage (`1-4`) on the title screen, or play sequentially carrying lives, score, coins, and power-ups across stages.
- **Power-ups**: **Super Mushroom** (Super Mario), **Fire Flower** (Fire Mario with bouncing fireballs), and **Super Star** (rainbow invincibility that defeats enemies on touch).
- **Enemies**: Goomba, Koopa Troopa, Paratroopa, Buzzy Beetle (fireball-immune), Spiny (stomp-proof), Piranha Plant, Cheep-Cheep, Blooper, Hammer Bro (throws hammers), Bullet Bill (fired from cannons), Bowser, and Super Bowser.
- **i18n**: Runtime language toggle between `pt-BR` and `en` via embedded JSON catalogs (`assets/i18n/`).

## Requirements

- [mise](https://mise.jdx.dev/) (configured via `mise.toml`) or Rust `1.99.1+` / Cargo.

## Running

Native desktop:

```bash
cargo run --release
```

WebAssembly (browser):

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/play-mario.wasm web/
python3 -m http.server 8000 --directory web
```

Then open `http://localhost:8000` in your browser.

## Controls

| Key | Action |
|---|---|
| `Left` / `Right` or `A` / `D` | Move (or select stage 1-4 on Title screen) |
| `Up` / `Down` or `W` / `S` | Select world 1-9 on Title screen |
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

Regenerate README screenshots:

```bash
cargo run --example capture_screenshots
```

## Project Structure

```text
.github/workflows/
  pages.yml                 # Automated WebAssembly build & GitHub Pages deploy
assets/i18n/                # Embedded UI text catalogs (en.json, pt-BR.json)
docs/
  ENGINE.md                 # Detailed engine architecture & Rust design notes
  screenshots/              # Gameplay screenshots captured from the engine
examples/
  capture_screenshots.rs    # Automated screenshot capture tool
web/
  index.html                # WebAssembly host page for GitHub Pages
  mq_js_bundle.js           # Macroquad WebGL & Web Audio JS glue
src/
  audio.rs                  # Procedural 44.1kHz PCM WAV synthesizer (SFX + 5 BGM tracks)
  i18n.rs                   # Embedded JSON text catalog loader
  game/                     # Headless simulation (physics, enemies, boss, level_builder, worlds 1..9)
  render/                   # Procedural pixel-art atlas, themed world renderer, and HUD
tests/
  world_1_1_tests.rs        # Unit and integration tests covering all 36 stages and mechanics
```
