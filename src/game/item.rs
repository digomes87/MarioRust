use crate::game::level::Level;
use crate::game::physics::{GRAVITY_FALL, MAX_FALL_SPEED, move_and_collide};
use crate::game::types::{Direction, RectF, TILE_SIZE, Vec2f};

const MUSHROOM_SPEED: f32 = 52.0;
const EMERGE_SPEED: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    SuperMushroom,
    FireFlower,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub kind: ItemKind,
    pub rect: RectF,
    pub vel: Vec2f,
    pub facing: Direction,
    pub emerging_target_y: Option<f32>,
    pub anim_timer: f32,
    pub collected: bool,
}

impl Item {
    pub fn spawn_mushroom_from_block(tx: usize, ty: usize) -> Self {
        Self::spawn_from_block(ItemKind::SuperMushroom, tx, ty)
    }

    pub fn spawn_fire_flower_from_block(tx: usize, ty: usize) -> Self {
        Self::spawn_from_block(ItemKind::FireFlower, tx, ty)
    }

    fn spawn_from_block(kind: ItemKind, tx: usize, ty: usize) -> Self {
        let x = tx as f32 * TILE_SIZE;
        let start_y = ty as f32 * TILE_SIZE;
        let target_y = (ty as f32 - 1.0) * TILE_SIZE;
        Self {
            kind,
            rect: RectF::new(x, start_y, 16.0, 16.0),
            vel: Vec2f::default(),
            facing: Direction::Right,
            emerging_target_y: Some(target_y),
            anim_timer: 0.0,
            collected: false,
        }
    }

    pub fn is_emerging(&self) -> bool {
        self.emerging_target_y.is_some()
    }

    pub fn update(&mut self, level: &Level, dt: f32) {
        self.anim_timer += dt * 8.0;

        if let Some(target_y) = self.emerging_target_y {
            self.rect.y -= EMERGE_SPEED * dt;
            if self.rect.y <= target_y {
                self.rect.y = target_y;
                self.emerging_target_y = None;
                if self.kind == ItemKind::SuperMushroom {
                    self.vel.x = self.facing.sign() * MUSHROOM_SPEED;
                }
            }
            return;
        }

        if self.kind == ItemKind::FireFlower {
            return;
        }

        self.vel.x = self.facing.sign() * MUSHROOM_SPEED;
        self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
        let moved = move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
        if moved.hit_wall_left {
            self.facing = Direction::Right;
        } else if moved.hit_wall_right {
            self.facing = Direction::Left;
        }
    }
}
