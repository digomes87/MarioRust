use std::fs;

use macroquad::prelude::*;

use play_mario::game::state::GameState;
use play_mario::game::types::{FIXED_DT, InputState, StageId, TILE_SIZE};
use play_mario::i18n::{Locale, TextCatalog};
use play_mario::render::hud::draw_hud_and_overlays;
use play_mario::render::renderer::draw_world;
use play_mario::render::sprites::SpriteAtlas;

fn window_conf() -> Conf {
    Conf {
        window_title: "PlayMario Screenshot Capture".to_string(),
        window_width: 960,
        window_height: 720,
        window_resizable: false,
        ..Default::default()
    }
}

fn prepare_scene(stage: StageId, setup: impl FnOnce(&mut GameState)) -> GameState {
    let mut state = GameState::new_for_stage(stage);
    setup(&mut state);
    state
}

#[macroquad::main(window_conf)]
async fn main() {
    fs::create_dir_all("docs/screenshots").expect("failed to create docs/screenshots");

    let atlas = SpriteAtlas::build();
    let catalog = TextCatalog::load(Locale::En);

    let scenes: Vec<(&str, GameState)> = vec![
        (
            "docs/screenshots/world-1-1.png",
            prepare_scene(StageId::WORLD_1_1, |s| {
                s.player.grow();
                s.score = 1450;
                s.coins = 7;
                let right = InputState {
                    right: true,
                    run: true,
                    ..Default::default()
                };
                for _ in 0..95 {
                    s.step(&right, FIXED_DT);
                }
                let jump = InputState {
                    right: true,
                    jump_pressed: true,
                    jump_held: true,
                    ..Default::default()
                };
                s.step(&jump, FIXED_DT);
                for _ in 0..10 {
                    s.step(&right, FIXED_DT);
                }
            }),
        ),
        (
            "docs/screenshots/world-1-2.png",
            prepare_scene(StageId::WORLD_1_2, |s| {
                s.player.grow_to_fire();
                s.score = 4200;
                s.coins = 18;
                s.player.rect.x = 7.5 * TILE_SIZE;
                s.player.rect.y = 11.0 * TILE_SIZE;
                s.camera_x = 4.0 * TILE_SIZE;
                for _ in 0..18 {
                    s.step(&InputState::default(), FIXED_DT);
                }
            }),
        ),
        (
            "docs/screenshots/world-2-2.png",
            prepare_scene(StageId::new(2, 2), |s| {
                s.player.grow();
                s.score = 8900;
                s.coins = 31;
                let swim = InputState {
                    right: true,
                    jump_pressed: true,
                    ..Default::default()
                };
                for i in 0..130 {
                    let input = if i % 18 == 0 {
                        swim
                    } else {
                        InputState {
                            right: true,
                            ..Default::default()
                        }
                    };
                    s.step(&input, FIXED_DT);
                }
            }),
        ),
        (
            "docs/screenshots/world-1-4.png",
            prepare_scene(StageId::WORLD_1_4, |s| {
                s.player.grow_to_fire();
                s.score = 12400;
                s.coins = 42;
                s.player.rect.x = 114.0 * TILE_SIZE;
                s.player.rect.y = 8.0 * TILE_SIZE;
                s.camera_x = 108.0 * TILE_SIZE;
                for _ in 0..40 {
                    s.step(&InputState::default(), FIXED_DT);
                }
            }),
        ),
        (
            "docs/screenshots/world-9-1.png",
            prepare_scene(StageId::WORLD_9_1, |s| {
                s.player.grow_to_fire();
                s.player.activate_star_power();
                s.score = 48200;
                s.coins = 64;
                s.player.rect.x = 22.0 * TILE_SIZE;
                s.player.rect.y = 6.0 * TILE_SIZE;
                s.camera_x = 14.0 * TILE_SIZE;
                for _ in 0..12 {
                    s.step(&InputState::default(), FIXED_DT);
                }
            }),
        ),
    ];

    // Warm up one frame so the viewport is ready.
    next_frame().await;

    for (path, state) in &scenes {
        draw_world(state, &atlas);
        draw_hud_and_overlays(state, &catalog);
        next_frame().await;

        draw_world(state, &atlas);
        draw_hud_and_overlays(state, &catalog);
        let screen = get_screen_data();
        screen.export_png(path);
        next_frame().await;
    }

    std::process::exit(0);
}
