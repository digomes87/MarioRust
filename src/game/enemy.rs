use crate::game::level::{EnemySpawn, EnemySpawnKind, Level};
use crate::game::physics::{GRAVITY_FALL, MAX_FALL_SPEED, move_and_collide};
use crate::game::types::{Direction, RectF, TILE_SIZE, Vec2f};

pub const ENEMY_WALK_SPEED: f32 = 36.0;
pub const SHELL_SLIDE_SPEED: f32 = 185.0;
const SQUASH_DURATION: f32 = 0.45;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Goomba,
    Koopa,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyState {
    Walking,
    Squashed(f32),
    ShellIdle,
    ShellMoving,
    Flipped,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub state: EnemyState,
    pub rect: RectF,
    pub vel: Vec2f,
    pub facing: Direction,
    pub active: bool,
    pub anim_timer: f32,
}

impl Enemy {
    pub fn from_spawn(spawn: EnemySpawn) -> Self {
        let (kind, height) = match spawn.kind {
            EnemySpawnKind::Goomba => (EnemyKind::Goomba, 16.0),
            EnemySpawnKind::Koopa => (EnemyKind::Koopa, 24.0),
        };
        let x = spawn.tile_x as f32 * TILE_SIZE;
        let y = (spawn.tile_y as f32 + 1.0) * TILE_SIZE - height;

        Self {
            kind,
            state: EnemyState::Walking,
            rect: RectF::new(x, y, 16.0, height),
            vel: Vec2f::new(-ENEMY_WALK_SPEED, 0.0),
            facing: Direction::Left,
            active: false,
            anim_timer: 0.0,
        }
    }

    pub fn is_alive_hazard(&self) -> bool {
        matches!(self.state, EnemyState::Walking | EnemyState::ShellMoving)
    }

    pub fn is_removable(&self, level_pixel_height: f32) -> bool {
        if self.rect.top() > level_pixel_height + 48.0 {
            return true;
        }
        matches!(self.state, EnemyState::Squashed(t) if t <= 0.0)
    }

    pub fn stomp(&mut self) {
        match self.kind {
            EnemyKind::Goomba => {
                self.state = EnemyState::Squashed(SQUASH_DURATION);
                self.vel = Vec2f::default();
            }
            EnemyKind::Koopa => {
                let bottom = self.rect.bottom();
                self.rect.h = 14.0;
                self.rect.y = bottom - self.rect.h;
                self.state = EnemyState::ShellIdle;
                self.vel = Vec2f::default();
            }
        }
    }

    pub fn kick_shell(&mut self, dir: Direction) {
        self.facing = dir;
        self.state = EnemyState::ShellMoving;
        self.vel.x = dir.sign() * SHELL_SLIDE_SPEED;
    }

    pub fn flip_kill(&mut self, dir: Direction) {
        self.state = EnemyState::Flipped;
        self.vel = Vec2f::new(dir.sign() * 55.0, -180.0);
    }

    pub fn update(&mut self, level: &Level, dt: f32) {
        if !self.active {
            return;
        }

        match self.state {
            EnemyState::Squashed(ref mut timer) => {
                *timer -= dt;
            }
            EnemyState::Flipped => {
                self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
                self.rect.x += self.vel.x * dt;
                self.rect.y += self.vel.y * dt;
            }
            EnemyState::ShellIdle => {
                self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
                move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
            }
            EnemyState::Walking => {
                self.anim_timer += dt * 6.0;
                self.vel.x = self.facing.sign() * ENEMY_WALK_SPEED;
                self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
                let moved = move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
                if moved.hit_wall_left {
                    self.facing = Direction::Right;
                } else if moved.hit_wall_right {
                    self.facing = Direction::Left;
                }
            }
            EnemyState::ShellMoving => {
                self.vel.x = self.facing.sign() * SHELL_SLIDE_SPEED;
                self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
                let moved = move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
                if moved.hit_wall_left {
                    self.facing = Direction::Right;
                } else if moved.hit_wall_right {
                    self.facing = Direction::Left;
                }
            }
        }
    }
}
