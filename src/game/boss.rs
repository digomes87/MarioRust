use crate::game::level::Level;
use crate::game::physics::{GRAVITY_FALL, MAX_FALL_SPEED, move_and_collide};
use crate::game::types::{Direction, RectF, TILE_SIZE, Vec2f};

const BOWSER_WIDTH: f32 = 28.0;
const BOWSER_HEIGHT: f32 = 30.0;
const BOWSER_SPEED: f32 = 26.0;
const BOWSER_JUMP_VEL: f32 = -225.0;
const BOWSER_MAX_HP: u8 = 5;
const FLAME_SPEED: f32 = 105.0;

#[derive(Debug, Clone)]
pub struct BowserFlame {
    pub rect: RectF,
    pub vel_x: f32,
    pub alive: bool,
    pub anim_timer: f32,
}

impl BowserFlame {
    pub fn spawn(origin: Vec2f) -> Self {
        Self {
            rect: RectF::new(origin.x, origin.y, 16.0, 8.0),
            vel_x: -FLAME_SPEED,
            alive: true,
            anim_timer: 0.0,
        }
    }

    pub fn update(&mut self, camera_x: f32, dt: f32) {
        self.anim_timer += dt * 12.0;
        self.rect.x += self.vel_x * dt;
        if self.rect.right() < camera_x - 32.0 {
            self.alive = false;
        }
    }
}

#[derive(Debug, Clone)]
pub struct Bowser {
    pub rect: RectF,
    pub vel: Vec2f,
    pub facing: Direction,
    pub hp: u8,
    pub active: bool,
    pub defeated: bool,
    pub patrol_min_x: f32,
    pub patrol_max_x: f32,
    pub move_dir: f32,
    pub jump_timer: f32,
    pub fire_timer: f32,
    pub anim_timer: f32,
}

impl Bowser {
    pub fn new(spawn: Vec2f) -> Self {
        Self::new_for_world(spawn, 1)
    }

    pub fn new_for_world(spawn: Vec2f, world: u8) -> Self {
        let hp = if world >= 9 { 8 } else { BOWSER_MAX_HP };
        let fire_interval = if world >= 9 { 1.6 } else { 2.1 };
        Self {
            rect: RectF::new(spawn.x, spawn.y, BOWSER_WIDTH, BOWSER_HEIGHT),
            vel: Vec2f::default(),
            facing: Direction::Left,
            hp,
            active: false,
            defeated: false,
            patrol_min_x: spawn.x - 5.5 * TILE_SIZE,
            patrol_max_x: spawn.x + 2.5 * TILE_SIZE,
            move_dir: -1.0,
            jump_timer: 1.6,
            fire_timer: fire_interval,
            anim_timer: 0.0,
        }
    }

    pub fn take_fireball_hit(&mut self) -> bool {
        if self.defeated {
            return false;
        }
        self.hp = self.hp.saturating_sub(1);
        if self.hp == 0 {
            self.defeat();
            return true;
        }
        false
    }

    pub fn defeat(&mut self) {
        self.defeated = true;
        self.vel = Vec2f::new(0.0, -90.0);
    }

    pub fn update(&mut self, level: &Level, dt: f32) -> Option<BowserFlame> {
        if !self.active {
            return None;
        }

        if self.defeated {
            self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
            self.rect.y += self.vel.y * dt;
            return None;
        }

        self.anim_timer += dt * 5.0;
        self.vel.x = self.move_dir * BOWSER_SPEED;
        self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);

        let moved = move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
        if self.rect.x <= self.patrol_min_x || moved.hit_wall_left {
            self.move_dir = 1.0;
        } else if self.rect.x >= self.patrol_max_x || moved.hit_wall_right {
            self.move_dir = -1.0;
        }

        self.jump_timer -= dt;
        if self.jump_timer <= 0.0 && moved.on_ground {
            self.vel.y = BOWSER_JUMP_VEL;
            self.jump_timer = 2.2;
        }

        self.fire_timer -= dt;
        if self.fire_timer <= 0.0 {
            self.fire_timer = 2.4;
            return Some(BowserFlame::spawn(Vec2f::new(
                self.rect.left() - 12.0,
                self.rect.top() + 8.0,
            )));
        }

        None
    }
}
