use crate::game::level::Level;
use crate::game::types::{RectF, TILE_SIZE, Vec2f};

pub const GRAVITY_FALL: f32 = 1080.0;
pub const GRAVITY_HOLD_JUMP: f32 = 480.0;
pub const MAX_FALL_SPEED: f32 = 340.0;

pub const WALK_MAX_SPEED: f32 = 96.0;
pub const RUN_MAX_SPEED: f32 = 152.0;
pub const GROUND_ACCEL: f32 = 310.0;
pub const GROUND_FRICTION: f32 = 360.0;
pub const SKID_DECEL: f32 = 640.0;
pub const AIR_ACCEL: f32 = 220.0;

pub const JUMP_VELOCITY: f32 = -275.0;
pub const RUN_JUMP_BONUS: f32 = -28.0;
pub const STOMP_BOUNCE_VELOCITY: f32 = -185.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct MoveResult {
    pub on_ground: bool,
    pub hit_wall_left: bool,
    pub hit_wall_right: bool,
    pub hit_ceiling_tile: Option<(usize, usize)>,
}

pub fn move_and_collide(
    rect: &mut RectF,
    vel: &mut Vec2f,
    level: &Level,
    dt: f32,
    min_x: f32,
) -> MoveResult {
    let mut result = MoveResult::default();

    rect.x += vel.x * dt;
    if rect.x < min_x {
        rect.x = min_x;
        vel.x = 0.0;
        result.hit_wall_left = true;
    }

    resolve_horizontal(rect, vel, level, &mut result);

    rect.y += vel.y * dt;
    resolve_vertical(rect, vel, level, &mut result);

    result
}

fn resolve_horizontal(rect: &mut RectF, vel: &mut Vec2f, level: &Level, result: &mut MoveResult) {
    let top_tile = (rect.top() / TILE_SIZE).floor() as i32;
    let bottom_tile = ((rect.bottom() - 0.01) / TILE_SIZE).floor() as i32;

    if vel.x > 0.0 {
        let right_tile = ((rect.right() - 0.01) / TILE_SIZE).floor() as i32;
        for ty in top_tile..=bottom_tile {
            if level.is_solid(right_tile, ty) {
                rect.x = right_tile as f32 * TILE_SIZE - rect.w;
                vel.x = 0.0;
                result.hit_wall_right = true;
                return;
            }
        }
        return;
    }

    if vel.x < 0.0 {
        let left_tile = (rect.left() / TILE_SIZE).floor() as i32;
        for ty in top_tile..=bottom_tile {
            if level.is_solid(left_tile, ty) {
                rect.x = (left_tile + 1) as f32 * TILE_SIZE;
                vel.x = 0.0;
                result.hit_wall_left = true;
                return;
            }
        }
    }
}

fn resolve_vertical(rect: &mut RectF, vel: &mut Vec2f, level: &Level, result: &mut MoveResult) {
    let left_tile = (rect.left() / TILE_SIZE).floor() as i32;
    let right_tile = ((rect.right() - 0.01) / TILE_SIZE).floor() as i32;

    if vel.y >= 0.0 {
        let bottom_tile = ((rect.bottom() - 0.01) / TILE_SIZE).floor() as i32;
        for tx in left_tile..=right_tile {
            if level.is_solid(tx, bottom_tile) {
                rect.y = bottom_tile as f32 * TILE_SIZE - rect.h;
                vel.y = 0.0;
                result.on_ground = true;
                return;
            }
        }
        return;
    }

    let top_tile = (rect.top() / TILE_SIZE).floor() as i32;
    let center_x = rect.center_x();
    let mut best_tile: Option<(usize, usize, f32)> = None;

    for tx in left_tile..=right_tile {
        if level.is_solid(tx, top_tile) && tx >= 0 && top_tile >= 0 {
            let tile_center = (tx as f32 + 0.5) * TILE_SIZE;
            let dist = (center_x - tile_center).abs();
            let is_closer = best_tile.is_none_or(|(_, _, best_dist)| dist < best_dist);
            if is_closer {
                best_tile = Some((tx as usize, top_tile as usize, dist));
            }
        }
    }

    if let Some((tx, ty, _)) = best_tile {
        rect.y = (top_tile + 1) as f32 * TILE_SIZE;
        vel.y = 0.0;
        result.hit_ceiling_tile = Some((tx, ty));
    }
}
