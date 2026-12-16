use macroquad::prelude::*;

use play_mario::audio::SoundBank;
use play_mario::game::state::{GamePhase, GameState};
use play_mario::game::types::{FIXED_DT, InputState};
use play_mario::i18n::{Locale, TextCatalog};
use play_mario::render::hud::draw_hud_and_overlays;
use play_mario::render::renderer::draw_world;
use play_mario::render::sprites::SpriteAtlas;

fn window_conf() -> Conf {
    let catalog = TextCatalog::load(Locale::PtBr);
    Conf {
        window_title: catalog.window_title,
        window_width: 960,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let atlas = SpriteAtlas::build();
    let mut sound_bank = SoundBank::load().await;
    let mut locale = Locale::PtBr;
    let mut catalog = TextCatalog::load(locale);
    let mut state = GameState::new();
    let mut accumulator = 0.0_f32;

    loop {
        if is_key_pressed(KeyCode::L) {
            locale = locale.toggle();
            catalog = TextCatalog::load(locale);
        }
        if is_key_pressed(KeyCode::M) {
            sound_bank.toggle_mute();
        }

        let mut frame_input = read_input();
        let frame_dt = get_frame_time().min(0.05);
        accumulator += frame_dt;

        while accumulator >= FIXED_DT {
            state.step(&frame_input, FIXED_DT);
            frame_input.left_pressed = false;
            frame_input.right_pressed = false;
            frame_input.up_pressed = false;
            frame_input.down_pressed = false;
            frame_input.jump_pressed = false;
            frame_input.fire_pressed = false;
            frame_input.confirm_pressed = false;
            frame_input.restart_pressed = false;
            accumulator -= FIXED_DT;
        }

        let desired_bgm = if state.phase == GamePhase::Playing {
            Some(state.level.theme.bgm_track())
        } else {
            None
        };
        sound_bank.sync_bgm(desired_bgm);

        for event in state.drain_sounds() {
            sound_bank.play(event);
        }

        draw_world(&state, &atlas);
        draw_hud_and_overlays(&state, &catalog);

        next_frame().await;
    }
}

fn read_input() -> InputState {
    InputState {
        left: is_key_down(KeyCode::Left) || is_key_down(KeyCode::A),
        right: is_key_down(KeyCode::Right) || is_key_down(KeyCode::D),
        left_pressed: is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A),
        right_pressed: is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D),
        up_pressed: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W),
        down_pressed: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S),
        run: is_key_down(KeyCode::LeftShift)
            || is_key_down(KeyCode::RightShift)
            || is_key_down(KeyCode::X),
        fire_pressed: is_key_pressed(KeyCode::LeftShift)
            || is_key_pressed(KeyCode::RightShift)
            || is_key_pressed(KeyCode::X)
            || is_key_pressed(KeyCode::F),
        jump_held: is_key_down(KeyCode::Space)
            || is_key_down(KeyCode::Z)
            || is_key_down(KeyCode::Up)
            || is_key_down(KeyCode::W),
        jump_pressed: is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Z)
            || is_key_pressed(KeyCode::Up)
            || is_key_pressed(KeyCode::W),
        confirm_pressed: is_key_pressed(KeyCode::Enter),
        restart_pressed: is_key_pressed(KeyCode::R),
    }
}
