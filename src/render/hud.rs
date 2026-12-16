use macroquad::prelude::*;

use crate::game::state::{GamePhase, GameState};
use crate::i18n::TextCatalog;

pub fn draw_hud_and_overlays(state: &GameState, text: &TextCatalog) {
    let sw = screen_width();
    let sh = screen_height();
    let font_size = (sh * 0.032).clamp(14.0, 26.0);

    draw_hud_bar(state, text, sw, font_size);

    match state.phase {
        GamePhase::Title => draw_title_overlay(state, text, sw, sh, font_size),
        GamePhase::StageIntro => draw_stage_intro_overlay(state, text, sw, sh, font_size),
        GamePhase::GameOver => draw_game_over_overlay(text, sw, sh, font_size),
        GamePhase::StageClear => draw_stage_clear_overlay(state, text, sw, sh, font_size),
        GamePhase::CastleClear => draw_castle_clear_overlay(state, text, sw, sh, font_size),
        GamePhase::WorldClear => draw_world_clear_overlay(state, text, sw, sh, font_size),
        _ => {}
    }
}

fn draw_hud_bar(state: &GameState, text: &TextCatalog, sw: f32, font_size: f32) {
    let pad_x = sw * 0.05;
    let y1 = font_size * 1.15;
    let y2 = font_size * 2.15;

    draw_text_shadow(&text.hud_mario, pad_x, y1, font_size, WHITE);
    draw_text_shadow(&format!("{:06}", state.score), pad_x, y2, font_size, WHITE);

    let coins_x = sw * 0.30;
    draw_circle(
        coins_x - font_size * 0.55,
        y2 - font_size * 0.32,
        font_size * 0.28,
        Color::from_rgba(252, 212, 48, 255),
    );
    draw_text_shadow(&format!("x{:02}", state.coins), coins_x, y2, font_size, WHITE);

    let world_x = sw * 0.50;
    draw_text_shadow(&text.hud_world, world_x, y1, font_size, WHITE);
    draw_text_shadow(
        &state.stage_id.code(),
        world_x + font_size * 0.6,
        y2,
        font_size,
        WHITE,
    );

    let time_x = sw * 0.72;
    draw_text_shadow(&text.hud_time, time_x, y1, font_size, WHITE);
    draw_text_shadow(
        &format!("{:03}", state.time_remaining.ceil() as u32),
        time_x + font_size * 0.3,
        y2,
        font_size,
        WHITE,
    );

    let lives_x = sw * 0.87;
    draw_text_shadow(&text.hud_lives, lives_x, y1, font_size, WHITE);
    draw_text_shadow(
        &format!("x{}", state.lives),
        lives_x + font_size * 0.4,
        y2,
        font_size,
        WHITE,
    );
}

fn draw_title_overlay(state: &GameState, text: &TextCatalog, sw: f32, sh: f32, font_size: f32) {
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 120));

    let box_w = sw * 0.68;
    let box_h = sh * 0.26;
    let box_x = (sw - box_w) * 0.5;
    let box_y = sh * 0.20;

    draw_rectangle(
        box_x + 6.0,
        box_y + 6.0,
        box_w,
        box_h,
        Color::from_rgba(0, 0, 0, 180),
    );
    draw_rectangle(
        box_x,
        box_y,
        box_w,
        box_h,
        Color::from_rgba(196, 76, 28, 255),
    );
    draw_rectangle_lines(
        box_x,
        box_y,
        box_w,
        box_h,
        4.0,
        Color::from_rgba(252, 212, 168, 255),
    );

    draw_centered(
        &text.title_heading,
        sw * 0.5,
        box_y + box_h * 0.48,
        font_size * 1.9,
        Color::from_rgba(252, 236, 200, 255),
    );
    draw_centered(
        &format!(
            "< {} {} >",
            text.hud_world,
            state.selected_stage.code()
        ),
        sw * 0.5,
        box_y + box_h * 0.78,
        font_size * 1.15,
        Color::from_rgba(252, 216, 80, 255),
    );
    draw_centered(
        &text.title_stage_select,
        sw * 0.5,
        sh * 0.53,
        font_size * 0.70,
        Color::from_rgba(252, 224, 160, 255),
    );

    draw_centered(&text.title_prompt, sw * 0.5, sh * 0.60, font_size * 1.05, WHITE);
    draw_centered(
        &text.controls_hint,
        sw * 0.5,
        sh * 0.70,
        font_size * 0.70,
        Color::from_rgba(230, 230, 230, 255),
    );
}

fn draw_stage_intro_overlay(
    state: &GameState,
    text: &TextCatalog,
    sw: f32,
    sh: f32,
    font_size: f32,
) {
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 240));
    draw_centered(
        &format!("{} {}", text.hud_world, state.stage_id.code()),
        sw * 0.5,
        sh * 0.44,
        font_size * 1.6,
        WHITE,
    );
    draw_centered(
        &format!("{} x{}", text.hud_lives, state.lives),
        sw * 0.5,
        sh * 0.55,
        font_size * 1.2,
        Color::from_rgba(252, 216, 80, 255),
    );
}

fn draw_game_over_overlay(text: &TextCatalog, sw: f32, sh: f32, font_size: f32) {
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 210));
    draw_centered(
        &text.game_over_heading,
        sw * 0.5,
        sh * 0.44,
        font_size * 2.0,
        Color::from_rgba(240, 72, 60, 255),
    );
    draw_centered(&text.game_over_prompt, sw * 0.5, sh * 0.56, font_size, WHITE);
}

fn draw_stage_clear_overlay(
    state: &GameState,
    text: &TextCatalog,
    sw: f32,
    sh: f32,
    font_size: f32,
) {
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 155));
    draw_centered(
        &text.stage_clear_heading,
        sw * 0.5,
        sh * 0.36,
        font_size * 1.85,
        Color::from_rgba(252, 216, 60, 255),
    );
    draw_centered(
        &text.stage_clear_subtitle,
        sw * 0.5,
        sh * 0.45,
        font_size * 1.1,
        WHITE,
    );
    draw_centered(
        &format!("{}: {:06}", text.stage_clear_score, state.score),
        sw * 0.5,
        sh * 0.54,
        font_size * 1.1,
        Color::from_rgba(140, 240, 140, 255),
    );
    draw_centered(
        &text.stage_clear_prompt,
        sw * 0.5,
        sh * 0.65,
        font_size * 0.95,
        WHITE,
    );
}

fn draw_castle_clear_overlay(
    state: &GameState,
    text: &TextCatalog,
    sw: f32,
    sh: f32,
    font_size: f32,
) {
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 165));
    draw_centered(
        &text.castle_clear_heading,
        sw * 0.5,
        sh * 0.36,
        font_size * 1.65,
        Color::from_rgba(252, 216, 60, 255),
    );
    draw_centered(
        &text.castle_clear_subtitle,
        sw * 0.5,
        sh * 0.46,
        font_size * 0.95,
        WHITE,
    );
    draw_centered(
        &format!("{}: {:06}", text.stage_clear_score, state.score),
        sw * 0.5,
        sh * 0.56,
        font_size * 1.1,
        Color::from_rgba(140, 240, 140, 255),
    );
    draw_centered(
        &text.stage_clear_prompt,
        sw * 0.5,
        sh * 0.67,
        font_size * 0.9,
        WHITE,
    );
}

fn draw_world_clear_overlay(
    state: &GameState,
    text: &TextCatalog,
    sw: f32,
    sh: f32,
    font_size: f32,
) {
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 165));
    draw_centered(
        &text.world_clear_heading,
        sw * 0.5,
        sh * 0.34,
        font_size * 1.9,
        Color::from_rgba(252, 216, 60, 255),
    );
    draw_centered(
        &text.world_clear_subtitle,
        sw * 0.5,
        sh * 0.44,
        font_size * 1.05,
        Color::from_rgba(255, 200, 224, 255),
    );
    draw_centered(
        &format!("{}: {:06}", text.stage_clear_score, state.score),
        sw * 0.5,
        sh * 0.54,
        font_size * 1.15,
        Color::from_rgba(140, 240, 140, 255),
    );
    draw_centered(
        &text.world_clear_prompt,
        sw * 0.5,
        sh * 0.66,
        font_size * 0.95,
        WHITE,
    );
}

fn draw_centered(label: &str, cx: f32, y: f32, font_size: f32, color: Color) {
    let dims = measure_text(label, None, font_size as u16, 1.0);
    draw_text_shadow(label, cx - dims.width * 0.5, y, font_size, color);
}

fn draw_text_shadow(label: &str, x: f32, y: f32, font_size: f32, color: Color) {
    draw_text(
        label,
        x + 2.0,
        y + 2.0,
        font_size,
        Color::from_rgba(0, 0, 0, 220),
    );
    draw_text(label, x, y, font_size, color);
}
