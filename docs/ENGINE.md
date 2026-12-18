# Engine Architecture

`PlayMario` is built on a custom, headless-first 2D platformer engine written in Rust on top of `macroquad` (windowing, 2D GPU batching, and audio output). Every gameplay rule lives inside `src/game/` with zero dependency on the rendering or audio backend.

## High-Level Pipeline

```text
  Keyboard (60/120Hz)
         │
         ▼
  InputState::merge_frame()        ← Latches edge presses across sub-step frames
         │
         ▼
  Fixed-Timestep Loop (1/60s)
    ├─ Player physics & timers     ← Acceleration, skid, coyote time, jump buffer,
    │                                underwater swimming, low-G, ice friction
    ├─ AABB tile collision         ← Separate X / Y sweep against flat TileKind grid
    ├─ Dynamic world systems       ← Moving platforms, Fire Bars, springs, cannons
    ├─ Entities & AI               ← 10 enemy types, Bowser, projectiles, items
    └─ Event queue (SoundEvent)    ← Pure enum events consumed by audio layer
         │
         ├──────────────────────────┐
         ▼                          ▼
  src/audio.rs                src/render/
  44.1kHz PCM synthesizer     Pixel-art SpriteAtlas + Camera2D + HUD/i18n
```

## Core Subsystems

### 1. Headless Simulation (`src/game/`)
All game state is owned by `GameState` (`src/game/state.rs`). It operates on its own math primitives (`Vec2f`, `RectF`) and emits `SoundEvent` values into a queue rather than calling audio APIs directly.

- **Deterministic stepping**: `state.step(&input, FIXED_DT)` advances the entire world by `1.0 / 60.0` seconds.
- **No GPU required for tests**: Integration tests in `tests/world_1_1_tests.rs` construct full stages, feed synthetic `InputState` frames, and assert positions, scores, state transitions, and emitted sound events in milliseconds.

### 2. Fixed Timestep & Input Latching (`src/main.rs`, `src/game/types.rs`)
Modern displays (such as 120Hz ProMotion panels) render frames faster than `16.67ms`. If edge-triggered inputs (`is_key_pressed`) were read and discarded on frames where the physics accumulator did not reach `FIXED_DT`, button presses would be silently dropped.

To prevent this, `InputState::merge_frame` latches all `*_pressed` flags using bitwise OR across render frames and only clears them inside the `while accumulator >= FIXED_DT` loop once consumed by `GameState::step`.

### 3. Physics & Tile Collision (`src/game/physics.rs`, `src/game/player.rs`)
- **Axis-separated AABB resolution**: Entities move horizontally first and resolve against solid tiles, then move vertically. This avoids corner snagging and distinguishes floor landings from ceiling head-bumps.
- **Responsive platformer feel**:
  - Variable jump height (`GRAVITY_HOLD_JUMP` vs `GRAVITY_FALL`)
  - Coyote time (`0.08s`) and jump buffering (`0.09s`)
  - Momentum-scaled jump bonus when running
  - Context-aware physics modes: normal gravity, underwater swimming (`2-2`, `7-2`), low-gravity lunar arcs (`9-1`, `9-3`), slippery ice traction (`9-2`), and spring jump pads.

### 4. Declarative Stage Construction (`src/game/level_builder.rs`)
All 36 stages across Worlds 1 through 9 are authored with a fluent `LevelBuilder` DSL (`ground`, `pipe`, `cannon`, `treetop`, `moving_platform`, `fire_bar`, `spring`, `ice_row`, `castle_bowser_finale`, etc.) backed by a flat contiguous `Vec<TileKind>` grid for cache-friendly O(1) tile lookups.

### 5. Procedural Pixel Art (`src/render/sprites.rs`, `src/render/renderer.rs`)
- **Zero external image assets**: Sprites are encoded as compact ASCII pixel grids paired with RGBA palettes and uploaded once at startup as nearest-neighbor `Texture2D` instances (`SpriteAtlas`).
- **Logical NES-style viewport**: World rendering uses a fixed `320x240` logical `Camera2D` scaled cleanly to any window size, with per-theme palettes (`Overworld`, `Underground`, `Athletic`, `Underwater`, `Night`, `Castle`, `Starlight`).

### 6. In-Memory Chiptune Synthesizer (`src/audio.rs`)
- **Zero external audio files**: All 16 sound effects and 5 looping BGM tracks (`Overworld`, `Underground`, `Underwater`, `Castle`, `Starlight`) are synthesized in memory at startup into native **44.1kHz 16-bit PCM WAV** buffers.
- **3-channel NES-inspired mixer**: Combines a 25% duty-cycle pulse lead, a 50% pulse harmony channel (both with exponential decay envelopes), and a triangle bass channel, supporting fractional beat durations (such as exact `4/3` triplets) and authentic NTSC timing.

### 7. Embedded Localization (`src/i18n.rs`, `assets/i18n/`)
All user-facing text lives in JSON catalogs (`en.json`, `pt-BR.json`) embedded into the binary via `include_str!` and deserialized with `serde_json`, allowing instant runtime language switching (`L`) without filesystem path dependencies.

---

## Why Rust? Advantages Gained in This Project

Building a 2D game engine from scratch in Rust delivered concrete engineering benefits throughout development:

1. **Predictable Frame Pacing (No Garbage Collector)**
   - Without GC stop-the-world pauses, the 60Hz simulation loop and audio playback stay smooth and consistent even during heavy entity activity (shells, fireballs, particles, Fire Bars, and scrolling scenery).

2. **Compile-Time Completeness via Algebraic Data Types (`enum` + Exhaustive `match`)**
   - Core concepts (`StageTheme`, `TileKind`, `EnemyKind`, `ItemKind`, `GamePhase`, `BgmTrack`, `SoundEvent`) are modeled as Rust enums.
   - Whenever a new mechanic was added (such as `StageTheme::Starlight`, `TileKind::Spring`, `TileKind::Ice`, or `ItemKind::SuperStar`), the compiler immediately pointed to every renderer, physics handler, and audio matcher that needed an explicit branch. Entire classes of runtime `null`/`undefined` or missed-case bugs simply cannot compile.

3. **Ownership & Clean State Boundaries**
   - Rust's borrow checker naturally encouraged separating pure simulation data (`src/game/`) from rendering (`src/render/`) and audio (`src/audio.rs`), and using explicit event queues (`Vec<SoundEvent>`) instead of tangled global mutable state or callbacks.

4. **Zero-Cost Abstractions & Fast Contiguous Data**
   - Flat `Vec<TileKind>` tile grids, stack-allocated `Copy` value types (`Vec2f`, `RectF`, `StageId`, `InputState`), and inline iterators compile down to tight native machine code while keeping the source expressive and readable.
   - Real-time synthesis of 5 full 44.1kHz multi-channel WAV tracks plus 16 SFX runs in a few milliseconds at startup.

5. **Single Self-Contained Native Binary**
   - `cargo build --release` produces a fast native executable with embedded sprites, synthesized audio, and embedded i18n catalogs, requiring no external runtime, VM, or asset bundle setup.

6. **Unified Tooling (`cargo`, `clippy`, integrated tests)**
   - Running `cargo test` executes 19 headless integration tests verifying all 36 stages, physics, power-ups, bosses, input latching, and WAV headers in ~0.1s.
   - `cargo clippy --all-targets -- -D warnings` enforces idiomatic, warning-free code on every change.
