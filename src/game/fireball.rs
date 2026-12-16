use crate::game::level::Level;
use crate::game::physics::{GRAVITY_FALL, MAX_FALL_SPEED, move_and_collide};
use crate::game::types::{Direction, RectF, VIEWPORT_WIDTH, Vec2f};

const FIREBALL_SIZE: f32 = 8.0;
const FIREBALL_SPEED: f32 = 220.0;
const FIREBALL_BOUNCE_VELOCITY: f32 = -155.0;

#[derive(Debug, Clone)]
pub struct Fireball {
    pub rect: RectF,
    pub vel: Vec2f,
    pub facing: Direction,
    pub alive: bool,
    pub anim_timer: f32,
}

impl Fireball {
    pub fn spawn(origin: Vec2f, facing: Direction) -> Self {
        Self {
            rect: RectF::new(origin.x, origin.y, FIREBALL_SIZE, FIREBALL_SIZE),
            vel: Vec2f::new(facing.sign() * FIREBALL_SPEED, 40.0),
            facing,
            alive: true,
            anim_timer: 0.0,
        }
    }

    pub fn update(&mut self, level: &Level, camera_x: f32, dt: f32) {
        if !self.alive {
            return;
        }

        self.anim_timer += dt * 16.0;
        self.vel.x = self.facing.sign() * FIREBALL_SPEED;
        self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);

        let moved = move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
        if moved.hit_wall_left || moved.hit_wall_right {
            self.alive = false;
            return;
        }
        if moved.on_ground {
            self.vel.y = FIREBALL_BOUNCE_VELOCITY;
        }

        let off_left = self.rect.right() < camera_x - 16.0;
        let off_right = self.rect.left() > camera_x + VIEWPORT_WIDTH + 24.0;
        let off_bottom = self.rect.top() > level.pixel_height() + 16.0;
        if off_left || off_right || off_bottom {
            self.alive = false;
        }
    }
}
