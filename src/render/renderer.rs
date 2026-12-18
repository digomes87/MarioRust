use macroquad::prelude::*;

use crate::game::enemy::{Enemy, EnemyKind, EnemyState};
use crate::game::item::ItemKind;
use crate::game::level::{Level, SceneryKind, TileKind};
use crate::game::player::{PlayerAnim, PlayerSize};
use crate::game::state::{GamePhase, GameState};
use crate::game::types::{Direction, StageTheme, TILE_SIZE, VIEWPORT_HEIGHT, VIEWPORT_WIDTH};
use crate::render::sprites::SpriteAtlas;

const SKY_BLUE: Color = Color::from_rgba(92, 148, 252, 255);
const DARK_BG: Color = Color::from_rgba(8, 8, 12, 255);
const NIGHT_BG: Color = Color::from_rgba(12, 18, 46, 255);
const WATER_BG: Color = Color::from_rgba(24, 72, 168, 255);
const STARLIGHT_BG: Color = Color::from_rgba(18, 8, 44, 255);

pub fn draw_world(state: &GameState, atlas: &SpriteAtlas) {
    let bg = match state.level.theme {
        StageTheme::Overworld | StageTheme::Athletic => SKY_BLUE,
        StageTheme::Underground | StageTheme::Castle => DARK_BG,
        StageTheme::Night => NIGHT_BG,
        StageTheme::Underwater => WATER_BG,
        StageTheme::Starlight => STARLIGHT_BG,
    };
    clear_background(bg);

    let camera = Camera2D {
        target: vec2(
            state.camera_x.floor() + VIEWPORT_WIDTH * 0.5,
            VIEWPORT_HEIGHT * 0.5,
        ),
        zoom: vec2(2.0 / VIEWPORT_WIDTH, 2.0 / VIEWPORT_HEIGHT),
        ..Default::default()
    };
    set_camera(&camera);

    if state.level.theme == StageTheme::Starlight {
        draw_starlight_backdrop(state.camera_x, state.elapsed_time);
    }
    draw_scenery(&state.level, state.camera_x);
    if state.level.has_castle {
        draw_castle(&state.level);
    }
    draw_tiles(&state.level, state.camera_x, state.elapsed_time, atlas);
    draw_moving_platforms(&state.level);
    draw_fire_bars(&state.level, atlas);
    if state.level.has_flagpole {
        draw_flag(state);
    }
    draw_rescue_character(state, atlas);
    draw_items(state, atlas);
    draw_pop_coins(&state.level, atlas);
    draw_brick_shards(&state.level);
    draw_enemies(state, atlas);
    draw_enemy_projectiles(state, atlas);
    draw_boss(state, atlas);
    draw_fireballs(state, atlas);
    draw_player(state, atlas);
    draw_floating_scores(&state.level);

    set_default_camera();
}

fn draw_starlight_backdrop(camera_x: f32, elapsed: f32) {
    let base_x = camera_x.floor();
    for i in 0..38_u32 {
        let sx = ((i.wrapping_mul(73) + 19) % 320) as f32;
        let sy = ((i.wrapping_mul(41) + 11) % 200) as f32;
        let parallax_x = base_x + ((sx - camera_x * 0.15).rem_euclid(VIEWPORT_WIDTH));
        let twinkle = ((elapsed * 3.5 + i as f32 * 0.7).sin() * 0.5 + 0.5) * 180.0 + 75.0;
        let size = if i.is_multiple_of(5) { 2.0 } else { 1.2 };
        draw_rectangle(
            parallax_x,
            sy,
            size,
            size,
            Color::from_rgba(220, 232, 255, twinkle as u8),
        );
    }

    let planet_x = base_x + ((230.0 - camera_x * 0.08).rem_euclid(VIEWPORT_WIDTH + 80.0)) - 40.0;
    draw_circle(planet_x, 56.0, 18.0, Color::from_rgba(104, 52, 168, 255));
    draw_circle(planet_x - 5.0, 51.0, 12.0, Color::from_rgba(148, 84, 212, 255));
    draw_line(
        planet_x - 30.0,
        62.0,
        planet_x + 30.0,
        50.0,
        3.0,
        Color::from_rgba(116, 228, 248, 200),
    );
}

fn draw_scenery(level: &Level, camera_x: f32) {
    let min_x = camera_x - 96.0;
    let max_x = camera_x + VIEWPORT_WIDTH + 96.0;

    for prop in &level.scenery {
        let px = prop.tile_x * TILE_SIZE;
        let py = prop.tile_y * TILE_SIZE;
        if px < min_x || px > max_x {
            continue;
        }
        match prop.kind {
            SceneryKind::HillLarge => draw_hill(px, py, 80.0, 36.0),
            SceneryKind::HillSmall => draw_hill(px, py, 48.0, 22.0),
            SceneryKind::BushSingle => draw_bush(px, py, 1),
            SceneryKind::BushDouble => draw_bush(px, py, 2),
            SceneryKind::BushTriple => draw_bush(px, py, 3),
            SceneryKind::CloudSingle => draw_cloud(px, py, 1),
            SceneryKind::CloudDouble => draw_cloud(px, py, 2),
            SceneryKind::CloudTriple => draw_cloud(px, py, 3),
        }
    }
}

fn draw_hill(x: f32, base_y: f32, width: f32, height: f32) {
    let dark = Color::from_rgba(0, 148, 0, 255);
    let mid = Color::from_rgba(0, 176, 0, 255);
    draw_triangle(
        Vec2::new(x, base_y),
        Vec2::new(x + width * 0.5, base_y - height),
        Vec2::new(x + width, base_y),
        mid,
    );
    draw_circle(x + width * 0.5, base_y - height + 4.0, 5.0, mid);
    draw_rectangle(x + width * 0.38, base_y - height * 0.45, 3.0, 5.0, dark);
    draw_rectangle(x + width * 0.56, base_y - height * 0.30, 3.0, 5.0, dark);
}

fn draw_bush(x: f32, base_y: f32, puffs: usize) {
    let green = Color::from_rgba(0, 184, 0, 255);
    let light = Color::from_rgba(128, 224, 64, 255);
    for i in 0..puffs {
        let cx = x + 8.0 + i as f32 * 14.0;
        draw_circle(cx, base_y - 6.0, 8.0, green);
        draw_circle(cx - 2.0, base_y - 8.0, 3.0, light);
    }
    draw_rectangle(x, base_y - 6.0, puffs as f32 * 14.0 + 4.0, 6.0, green);
}

fn draw_cloud(x: f32, y: f32, puffs: usize) {
    let white = Color::from_rgba(252, 252, 252, 255);
    let shadow = Color::from_rgba(180, 216, 252, 255);
    for i in 0..puffs {
        let cx = x + 8.0 + i as f32 * 14.0;
        draw_circle(cx, y + 6.0, 8.0, white);
        draw_circle(cx, y + 10.0, 6.0, shadow);
        draw_circle(cx, y + 8.0, 6.5, white);
    }
}

fn draw_castle(level: &Level) {
    let base_x = level.castle_tile_x as f32 * TILE_SIZE;
    let ground_y = 13.0 * TILE_SIZE;
    let brick = Color::from_rgba(188, 76, 36, 255);
    let mortar = Color::from_rgba(124, 44, 16, 255);
    let dark = Color::from_rgba(24, 20, 20, 255);

    let main_w = 5.0 * TILE_SIZE;
    let main_h = 3.0 * TILE_SIZE;
    draw_rectangle(base_x, ground_y - main_h, main_w, main_h, brick);

    let tower_x = base_x + TILE_SIZE;
    let tower_w = 3.0 * TILE_SIZE;
    let tower_h = 2.0 * TILE_SIZE;
    draw_rectangle(
        tower_x,
        ground_y - main_h - tower_h,
        tower_w,
        tower_h,
        brick,
    );

    for i in 0..5 {
        if i % 2 == 0 {
            draw_rectangle(
                base_x + i as f32 * TILE_SIZE,
                ground_y - main_h - 6.0,
                TILE_SIZE * 0.7,
                6.0,
                brick,
            );
        }
    }
    for i in 0..3 {
        draw_rectangle(
            tower_x + i as f32 * TILE_SIZE + 2.0,
            ground_y - main_h - tower_h - 6.0,
            TILE_SIZE * 0.65,
            6.0,
            brick,
        );
    }

    for row in 0..10 {
        let ly = ground_y - row as f32 * 8.0;
        if ly >= ground_y - main_h {
            draw_line(base_x, ly, base_x + main_w, ly, 1.0, mortar);
        } else if ly >= ground_y - main_h - tower_h {
            draw_line(tower_x, ly, tower_x + tower_w, ly, 1.0, mortar);
        }
    }

    let door_x = base_x + 2.0 * TILE_SIZE;
    draw_rectangle(door_x, ground_y - 26.0, TILE_SIZE, 26.0, dark);
    draw_circle(
        door_x + TILE_SIZE * 0.5,
        ground_y - 26.0,
        TILE_SIZE * 0.5,
        dark,
    );

    draw_rectangle(tower_x + 8.0, ground_y - main_h - 22.0, 8.0, 12.0, dark);
    draw_rectangle(tower_x + 32.0, ground_y - main_h - 22.0, 8.0, 12.0, dark);
}

fn draw_tiles(level: &Level, camera_x: f32, elapsed: f32, atlas: &SpriteAtlas) {
    let start_tx = (camera_x / TILE_SIZE).floor().max(0.0) as usize;
    let end_tx = (((camera_x + VIEWPORT_WIDTH) / TILE_SIZE).ceil() as usize + 1).min(level.width);

    for ty in 0..level.height {
        for tx in start_tx..end_tx {
            let kind = level.get_tile(tx as i32, ty as i32);
            if kind == TileKind::Empty {
                continue;
            }
            let x = tx as f32 * TILE_SIZE;
            let y = ty as f32 * TILE_SIZE + level.bump_offset(tx, ty);
            draw_tile(kind, level.theme, x, y, elapsed, atlas);
        }
    }
}

fn draw_tile(
    kind: TileKind,
    theme: StageTheme,
    x: f32,
    y: f32,
    elapsed: f32,
    atlas: &SpriteAtlas,
) {
    let (ground_base, ground_hi, ground_line) = match theme {
        StageTheme::Underground => (
            Color::from_rgba(32, 92, 136, 255),
            Color::from_rgba(68, 148, 196, 255),
            Color::from_rgba(12, 36, 60, 255),
        ),
        StageTheme::Castle => (
            Color::from_rgba(116, 116, 124, 255),
            Color::from_rgba(176, 176, 184, 255),
            Color::from_rgba(44, 44, 52, 255),
        ),
        StageTheme::Starlight => (
            Color::from_rgba(74, 44, 148, 255),
            Color::from_rgba(128, 92, 224, 255),
            Color::from_rgba(28, 14, 68, 255),
        ),
        _ => (
            Color::from_rgba(184, 80, 32, 255),
            Color::from_rgba(216, 112, 56, 255),
            Color::from_rgba(92, 32, 12, 255),
        ),
    };

    match kind {
        TileKind::Empty => {}
        TileKind::Ground => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, ground_base);
            draw_rectangle(x + 1.0, y + 1.0, 6.0, 6.0, ground_hi);
            draw_rectangle(x + 9.0, y + 1.0, 6.0, 6.0, ground_hi);
            draw_rectangle(x + 1.0, y + 9.0, 9.0, 6.0, ground_hi);
            draw_rectangle_lines(x, y, TILE_SIZE, TILE_SIZE, 1.0, ground_line);
        }
        TileKind::Brick => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, ground_base);
            draw_line(x, y + 4.0, x + TILE_SIZE, y + 4.0, 1.0, ground_line);
            draw_line(x, y + 8.0, x + TILE_SIZE, y + 8.0, 1.0, ground_line);
            draw_line(x, y + 12.0, x + TILE_SIZE, y + 12.0, 1.0, ground_line);
            draw_line(x + 8.0, y, x + 8.0, y + 4.0, 1.0, ground_line);
            draw_line(x + 4.0, y + 4.0, x + 4.0, y + 8.0, 1.0, ground_line);
            draw_line(x + 12.0, y + 4.0, x + 12.0, y + 8.0, 1.0, ground_line);
            draw_line(x + 8.0, y + 8.0, x + 8.0, y + 12.0, 1.0, ground_line);
            draw_line(x + 4.0, y + 12.0, x + 4.0, y + 16.0, 1.0, ground_line);
        }
        TileKind::QuestionCoin
        | TileKind::QuestionPowerUp
        | TileKind::QuestionStar
        | TileKind::QuestionMultiCoin(_) => {
            let pulse = (elapsed * 5.0).sin() * 0.5 + 0.5;
            let gold = Color::from_rgba(
                (230.0 + pulse * 24.0) as u8,
                (160.0 + pulse * 48.0) as u8,
                28,
                255,
            );
            let border = Color::from_rgba(116, 60, 12, 255);
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, gold);
            draw_rectangle_lines(x, y, TILE_SIZE, TILE_SIZE, 1.0, border);
            draw_rectangle(x + 2.0, y + 2.0, 1.5, 1.5, border);
            draw_rectangle(x + 12.5, y + 2.0, 1.5, 1.5, border);
            draw_rectangle(x + 2.0, y + 12.5, 1.5, 1.5, border);
            draw_rectangle(x + 12.5, y + 12.5, 1.5, 1.5, border);

            let q_color = Color::from_rgba(255, 248, 220, 255);
            draw_rectangle(x + 5.0, y + 3.0, 6.0, 2.0, q_color);
            draw_rectangle(x + 9.0, y + 5.0, 2.0, 3.0, q_color);
            draw_rectangle(x + 7.0, y + 7.0, 3.0, 2.0, q_color);
            draw_rectangle(x + 7.0, y + 9.0, 2.0, 2.0, q_color);
            draw_rectangle(x + 7.0, y + 12.0, 2.0, 2.0, q_color);
        }
        TileKind::UsedBlock => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, Color::from_rgba(148, 96, 56, 255));
            draw_rectangle_lines(
                x,
                y,
                TILE_SIZE,
                TILE_SIZE,
                1.0,
                Color::from_rgba(56, 32, 16, 255),
            );
            let rivet = Color::from_rgba(68, 40, 20, 255);
            draw_rectangle(x + 2.0, y + 2.0, 2.0, 2.0, rivet);
            draw_rectangle(x + 12.0, y + 2.0, 2.0, 2.0, rivet);
            draw_rectangle(x + 2.0, y + 12.0, 2.0, 2.0, rivet);
            draw_rectangle(x + 12.0, y + 12.0, 2.0, 2.0, rivet);
        }
        TileKind::HardBlock => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, ground_base);
            draw_line(x, y, x + TILE_SIZE, y, 2.0, ground_hi);
            draw_line(x, y, x, y + TILE_SIZE, 2.0, ground_hi);
            draw_line(
                x,
                y + TILE_SIZE - 1.0,
                x + TILE_SIZE,
                y + TILE_SIZE - 1.0,
                2.0,
                ground_line,
            );
            draw_line(
                x + TILE_SIZE - 1.0,
                y,
                x + TILE_SIZE - 1.0,
                y + TILE_SIZE,
                2.0,
                ground_line,
            );
        }
        TileKind::PipeTopLeft => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, Color::from_rgba(0, 168, 0, 255));
            draw_rectangle(
                x + 2.0,
                y + 2.0,
                4.0,
                TILE_SIZE - 4.0,
                Color::from_rgba(128, 232, 64, 255),
            );
            draw_rectangle_lines(x, y, TILE_SIZE, TILE_SIZE, 1.0, Color::from_rgba(0, 68, 0, 255));
        }
        TileKind::PipeTopRight => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, Color::from_rgba(0, 140, 0, 255));
            draw_rectangle(
                x + 10.0,
                y + 2.0,
                4.0,
                TILE_SIZE - 4.0,
                Color::from_rgba(0, 96, 0, 255),
            );
            draw_rectangle_lines(x, y, TILE_SIZE, TILE_SIZE, 1.0, Color::from_rgba(0, 68, 0, 255));
        }
        TileKind::PipeBodyLeft => {
            draw_rectangle(
                x + 2.0,
                y,
                TILE_SIZE - 2.0,
                TILE_SIZE,
                Color::from_rgba(0, 168, 0, 255),
            );
            draw_rectangle(
                x + 4.0,
                y,
                4.0,
                TILE_SIZE,
                Color::from_rgba(128, 232, 64, 255),
            );
            draw_line(x + 2.0, y, x + 2.0, y + TILE_SIZE, 1.0, Color::from_rgba(0, 68, 0, 255));
        }
        TileKind::PipeBodyRight => {
            draw_rectangle(
                x,
                y,
                TILE_SIZE - 2.0,
                TILE_SIZE,
                Color::from_rgba(0, 140, 0, 255),
            );
            draw_rectangle(x + 8.0, y, 4.0, TILE_SIZE, Color::from_rgba(0, 96, 0, 255));
            draw_line(
                x + TILE_SIZE - 2.0,
                y,
                x + TILE_SIZE - 2.0,
                y + TILE_SIZE,
                1.0,
                Color::from_rgba(0, 68, 0, 255),
            );
        }
        TileKind::FlagpoleTop => {
            draw_rectangle(x + 7.0, y + 8.0, 2.0, 8.0, Color::from_rgba(128, 224, 96, 255));
            draw_circle(x + 8.0, y + 6.0, 4.0, Color::from_rgba(0, 184, 0, 255));
        }
        TileKind::FlagpoleShaft => {
            draw_rectangle(x + 7.0, y, 2.0, TILE_SIZE, Color::from_rgba(128, 224, 96, 255));
        }
        TileKind::Coin => {
            let bob = (elapsed * 6.0 + x * 0.1).sin() * 1.5;
            draw_texture_ex(
                &atlas.coin,
                x + 3.0,
                y + 2.0 + bob,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(Vec2::new(10.0, 12.0)),
                    ..Default::default()
                },
            );
        }
        TileKind::TreetopLeft | TileKind::TreetopMid | TileKind::TreetopRight => {
            let cap = Color::from_rgba(220, 112, 40, 255);
            let highlight = Color::from_rgba(252, 180, 96, 255);
            let border = Color::from_rgba(124, 52, 16, 255);
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, cap);
            draw_rectangle(x, y + 1.0, TILE_SIZE, 4.0, highlight);
            draw_rectangle_lines(x, y, TILE_SIZE, TILE_SIZE, 1.0, border);
        }
        TileKind::TreeTrunk => {
            draw_rectangle(x + 2.0, y, TILE_SIZE - 4.0, TILE_SIZE, Color::from_rgba(148, 84, 40, 255));
            draw_line(
                x + 6.0,
                y,
                x + 6.0,
                y + TILE_SIZE,
                1.0,
                Color::from_rgba(104, 52, 20, 255),
            );
        }
        TileKind::Lava => {
            let wave = (elapsed * 5.0 + x * 0.15).sin() * 2.0;
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, Color::from_rgba(216, 40, 16, 255));
            draw_rectangle(
                x,
                y + wave.max(0.0),
                TILE_SIZE,
                4.0,
                Color::from_rgba(252, 152, 32, 255),
            );
        }
        TileKind::Bridge => {
            draw_rectangle(x, y + 4.0, TILE_SIZE, 8.0, Color::from_rgba(208, 120, 36, 255));
            draw_line(x, y + 4.0, x + TILE_SIZE, y + 4.0, 1.5, Color::from_rgba(252, 208, 96, 255));
            draw_line(x + 4.0, y + 4.0, x + 4.0, y + 12.0, 1.0, Color::from_rgba(116, 52, 12, 255));
            draw_line(x + 12.0, y + 4.0, x + 12.0, y + 12.0, 1.0, Color::from_rgba(116, 52, 12, 255));
        }
        TileKind::Axe => {
            let bob = (elapsed * 7.0).sin() * 1.5;
            draw_texture_ex(
                &atlas.axe,
                x,
                y + bob,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
                    ..Default::default()
                },
            );
        }
        TileKind::Cannon => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, Color::from_rgba(24, 24, 30, 255));
            draw_rectangle(x + 2.0, y + 3.0, TILE_SIZE - 4.0, 4.0, Color::from_rgba(72, 76, 92, 255));
            draw_circle(x + 8.0, y + 10.0, 3.0, Color::from_rgba(232, 232, 232, 255));
            draw_rectangle_lines(x, y, TILE_SIZE, TILE_SIZE, 1.0, Color::from_rgba(120, 120, 132, 255));
        }
        TileKind::Coral => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, Color::from_rgba(216, 76, 120, 255));
            draw_rectangle(x + 2.0, y + 2.0, 5.0, 5.0, Color::from_rgba(248, 140, 172, 255));
            draw_rectangle(x + 9.0, y + 8.0, 5.0, 5.0, Color::from_rgba(248, 140, 172, 255));
            draw_rectangle_lines(x, y, TILE_SIZE, TILE_SIZE, 1.0, Color::from_rgba(128, 28, 64, 255));
        }
        TileKind::Spring => {
            draw_rectangle(x + 1.0, y, TILE_SIZE - 2.0, 4.0, Color::from_rgba(236, 52, 40, 255));
            draw_rectangle(x + 1.0, y + 12.0, TILE_SIZE - 2.0, 4.0, Color::from_rgba(236, 52, 40, 255));
            let coil = Color::from_rgba(252, 216, 68, 255);
            draw_line(x + 3.0, y + 4.0, x + 13.0, y + 8.0, 2.0, coil);
            draw_line(x + 13.0, y + 8.0, x + 3.0, y + 12.0, 2.0, coil);
        }
        TileKind::Ice => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, Color::from_rgba(116, 212, 248, 255));
            draw_rectangle(x + 2.0, y + 2.0, 8.0, 3.0, Color::from_rgba(224, 250, 255, 255));
            draw_rectangle(x + 9.0, y + 8.0, 5.0, 3.0, Color::from_rgba(184, 238, 255, 255));
            draw_rectangle_lines(x, y, TILE_SIZE, TILE_SIZE, 1.0, Color::from_rgba(44, 132, 188, 255));
        }
    }
}

fn draw_moving_platforms(level: &Level) {
    for platform in &level.moving_platforms {
        draw_rectangle(
            platform.rect.x,
            platform.rect.y,
            platform.rect.w,
            platform.rect.h,
            Color::from_rgba(232, 140, 36, 255),
        );
        draw_rectangle(
            platform.rect.x + 1.0,
            platform.rect.y + 1.0,
            platform.rect.w - 2.0,
            2.0,
            Color::from_rgba(252, 216, 120, 255),
        );
        draw_rectangle_lines(
            platform.rect.x,
            platform.rect.y,
            platform.rect.w,
            platform.rect.h,
            1.0,
            Color::from_rgba(108, 48, 12, 255),
        );
    }
}

fn draw_fire_bars(level: &Level, atlas: &SpriteAtlas) {
    for bar in &level.fire_bars {
        draw_circle(bar.pivot.x, bar.pivot.y, 3.0, Color::from_rgba(252, 204, 60, 255));
        for orb in bar.orb_rects() {
            draw_texture_ex(
                &atlas.fireball,
                orb.x,
                orb.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(Vec2::new(orb.w, orb.h)),
                    ..Default::default()
                },
            );
        }
    }
}

fn draw_rescue_character(state: &GameState, atlas: &SpriteAtlas) {
    if let Some(pos) = state.level.rescue_pos {
        let texture = if state.stage_id.is_final_castle() {
            &atlas.princess
        } else {
            &atlas.toad
        };
        draw_texture_ex(
            texture,
            pos.x,
            pos.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(16.0, 24.0)),
                ..Default::default()
            },
        );
    }
}

fn draw_enemy_projectiles(state: &GameState, atlas: &SpriteAtlas) {
    for proj in &state.enemy_projectiles {
        if !proj.alive {
            continue;
        }
        let flip_x = (proj.anim_timer as usize).is_multiple_of(2);
        let flip_y = ((proj.anim_timer as usize) / 2).is_multiple_of(2);
        draw_texture_ex(
            &atlas.hammer,
            proj.rect.x,
            proj.rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(proj.rect.w, proj.rect.h)),
                flip_x,
                flip_y,
                ..Default::default()
            },
        );
    }
}

fn draw_boss(state: &GameState, atlas: &SpriteAtlas) {
    if let Some(boss) = &state.boss
        && boss.active
    {
        let texture = if (boss.anim_timer as usize).is_multiple_of(2) {
            &atlas.bowser_1
        } else {
            &atlas.bowser_2
        };
        draw_texture_ex(
            texture,
            boss.rect.x,
            boss.rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(boss.rect.w, boss.rect.h)),
                flip_y: boss.defeated,
                ..Default::default()
            },
        );
    }

    for flame in &state.boss_flames {
        if !flame.alive {
            continue;
        }
        draw_texture_ex(
            &atlas.bowser_flame,
            flame.rect.x,
            flame.rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(flame.rect.w, flame.rect.h)),
                flip_y: (flame.anim_timer as usize).is_multiple_of(2),
                ..Default::default()
            },
        );
    }
}

fn draw_flag(state: &GameState) {
    let pole_x = state.level.flagpole_tile_x as f32 * TILE_SIZE + 7.0;
    let flag_y = state.flag_y;
    draw_triangle(
        Vec2::new(pole_x, flag_y),
        Vec2::new(pole_x - 14.0, flag_y + 6.0),
        Vec2::new(pole_x, flag_y + 12.0),
        Color::from_rgba(248, 248, 248, 255),
    );
    draw_circle(
        pole_x - 5.0,
        flag_y + 6.0,
        2.2,
        Color::from_rgba(0, 168, 0, 255),
    );
}

fn draw_items(state: &GameState, atlas: &SpriteAtlas) {
    for item in &state.items {
        if item.collected {
            continue;
        }
        let texture = match item.kind {
            ItemKind::SuperMushroom => &atlas.mushroom,
            ItemKind::FireFlower => {
                if (item.anim_timer as usize).is_multiple_of(2) {
                    &atlas.fire_flower_1
                } else {
                    &atlas.fire_flower_2
                }
            }
            ItemKind::SuperStar => {
                if (item.anim_timer as usize).is_multiple_of(2) {
                    &atlas.star_1
                } else {
                    &atlas.star_2
                }
            }
        };
        draw_texture_ex(
            texture,
            item.rect.x,
            item.rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(item.rect.w, item.rect.h)),
                ..Default::default()
            },
        );
    }
}

fn draw_fireballs(state: &GameState, atlas: &SpriteAtlas) {
    for fireball in &state.fireballs {
        if !fireball.alive {
            continue;
        }
        let flip_x = (fireball.anim_timer as usize).is_multiple_of(2);
        let flip_y = ((fireball.anim_timer as usize) / 2).is_multiple_of(2);
        draw_texture_ex(
            &atlas.fireball,
            fireball.rect.x,
            fireball.rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(fireball.rect.w, fireball.rect.h)),
                flip_x,
                flip_y,
                ..Default::default()
            },
        );
    }
}

fn draw_pop_coins(level: &Level, atlas: &SpriteAtlas) {
    for coin in &level.pop_coins {
        draw_texture_ex(
            &atlas.coin,
            coin.pos.x,
            coin.pos.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(10.0, 12.0)),
                ..Default::default()
            },
        );
    }
}

fn draw_brick_shards(level: &Level) {
    let color = Color::from_rgba(184, 72, 28, 255);
    for shard in &level.shards {
        draw_rectangle(shard.pos.x - 3.0, shard.pos.y - 3.0, 6.0, 6.0, color);
    }
}

fn draw_enemies(state: &GameState, atlas: &SpriteAtlas) {
    for enemy in &state.enemies {
        if !enemy.active {
            continue;
        }
        draw_enemy(enemy, atlas);
    }
}

fn draw_enemy(enemy: &Enemy, atlas: &SpriteAtlas) {
    let walk_frame = (enemy.anim_timer as usize) % 2;
    let texture = match (enemy.kind, enemy.state) {
        (EnemyKind::Goomba, EnemyState::Squashed(_)) => &atlas.goomba_squashed,
        (EnemyKind::Goomba, _) => {
            if walk_frame == 0 {
                &atlas.goomba_walk1
            } else {
                &atlas.goomba_walk2
            }
        }
        (EnemyKind::Koopa, EnemyState::ShellIdle | EnemyState::ShellMoving) => &atlas.koopa_shell,
        (EnemyKind::Koopa | EnemyKind::Paratroopa, _) => {
            if walk_frame == 0 {
                &atlas.koopa_walk1
            } else {
                &atlas.koopa_walk2
            }
        }
        (EnemyKind::BuzzyBeetle, _) => &atlas.buzzy_beetle,
        (EnemyKind::Spiny, _) => &atlas.spiny,
        (EnemyKind::PiranhaPlant, _) => &atlas.piranha_plant,
        (EnemyKind::CheepCheep, _) => &atlas.cheep_cheep,
        (EnemyKind::Blooper, _) => &atlas.blooper,
        (EnemyKind::HammerBro, _) => &atlas.hammer_bro,
        (EnemyKind::BulletBill, _) => &atlas.bullet_bill,
    };

    let flip_x = enemy.facing == Direction::Right;
    let flip_y = enemy.state == EnemyState::Flipped;

    draw_texture_ex(
        texture,
        enemy.rect.x,
        enemy.rect.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(Vec2::new(enemy.rect.w, enemy.rect.h)),
            flip_x,
            flip_y,
            ..Default::default()
        },
    );

    if enemy.kind == EnemyKind::Paratroopa && enemy.state == EnemyState::Walking {
        let wing_y = enemy.rect.y + 4.0 + if walk_frame == 0 { -2.0 } else { 1.0 };
        draw_rectangle(enemy.rect.x + 8.0, wing_y, 7.0, 4.0, WHITE);
    }
}

fn draw_player(state: &GameState, atlas: &SpriteAtlas) {
    if state.phase == GamePhase::StageClear {
        return;
    }

    if state.player.invulnerable_timer > 0.0 && !state.player.has_star_power() {
        let blink = ((state.elapsed_time * 20.0) as u32).is_multiple_of(2);
        if blink {
            return;
        }
    }

    let anim = state.player.current_anim(
        state.phase == GamePhase::Dying,
        state.phase == GamePhase::FlagpoleSlide,
    );

    let texture = match (state.player.size, anim) {
        (_, PlayerAnim::Dead) => &atlas.mario_small_dead,
        (PlayerSize::Small, PlayerAnim::Jump | PlayerAnim::FlagSlide) => &atlas.mario_small_jump,
        (PlayerSize::Small, PlayerAnim::Skid) => &atlas.mario_small_skid,
        (PlayerSize::Small, PlayerAnim::Walk(1)) => &atlas.mario_small_walk1,
        (PlayerSize::Small, PlayerAnim::Walk(2)) => &atlas.mario_small_walk2,
        (PlayerSize::Small, _) => &atlas.mario_small_idle,
        (PlayerSize::Super, PlayerAnim::Jump | PlayerAnim::FlagSlide) => &atlas.mario_super_jump,
        (PlayerSize::Super, PlayerAnim::Walk(1 | 2)) => &atlas.mario_super_walk1,
        (PlayerSize::Super, _) => &atlas.mario_super_idle,
        (PlayerSize::Fire, PlayerAnim::Jump | PlayerAnim::FlagSlide) => &atlas.mario_fire_jump,
        (PlayerSize::Fire, PlayerAnim::Walk(1 | 2)) => &atlas.mario_fire_walk1,
        (PlayerSize::Fire, _) => &atlas.mario_fire_idle,
    };

    let draw_w = 16.0;
    let draw_x = state.player.rect.x - (draw_w - state.player.rect.w) * 0.5;
    let flip_x = state.player.facing == Direction::Left;
    let tint = if state.player.has_star_power() {
        let phase = ((state.elapsed_time * 18.0) as usize) % 4;
        match phase {
            0 => Color::from_rgba(255, 240, 100, 255),
            1 => Color::from_rgba(120, 248, 255, 255),
            2 => Color::from_rgba(255, 132, 224, 255),
            _ => Color::from_rgba(150, 255, 150, 255),
        }
    } else {
        WHITE
    };

    draw_texture_ex(
        texture,
        draw_x,
        state.player.rect.y,
        tint,
        DrawTextureParams {
            dest_size: Some(Vec2::new(draw_w, state.player.rect.h)),
            flip_x,
            ..Default::default()
        },
    );
}

fn draw_floating_scores(level: &Level) {
    for score in &level.floating_scores {
        draw_text(&score.text, score.pos.x, score.pos.y, 10.0, WHITE);
    }
}
