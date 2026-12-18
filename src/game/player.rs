use crate::game::physics::{
    AIR_ACCEL, GRAVITY_FALL, GRAVITY_HOLD_JUMP, GROUND_ACCEL, GROUND_FRICTION, JUMP_VELOCITY,
    MAX_FALL_SPEED, RUN_JUMP_BONUS, RUN_MAX_SPEED, SKID_DECEL, WALK_MAX_SPEED,
};
use crate::game::types::{Direction, InputState, RectF, Vec2f};

pub const PLAYER_WIDTH: f32 = 12.0;
pub const SMALL_HEIGHT: f32 = 16.0;
pub const SUPER_HEIGHT: f32 = 30.0;
const COYOTE_TIME: f32 = 0.08;
const JUMP_BUFFER_TIME: f32 = 0.09;
const INVULNERABLE_DURATION: f32 = 2.0;
const STAR_POWER_DURATION: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerSize {
    Small,
    Super,
    Fire,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerAnim {
    Idle,
    Walk(usize),
    Skid,
    Jump,
    Dead,
    FlagSlide,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub rect: RectF,
    pub vel: Vec2f,
    pub facing: Direction,
    pub size: PlayerSize,
    pub on_ground: bool,
    pub skidding: bool,
    pub invulnerable_timer: f32,
    pub star_timer: f32,
    pub coyote_timer: f32,
    pub jump_buffer_timer: f32,
    pub anim_timer: f32,
    pub stomp_combo: u32,
}

impl Player {
    pub fn new(spawn: Vec2f) -> Self {
        Self {
            rect: RectF::new(spawn.x, spawn.y, PLAYER_WIDTH, SMALL_HEIGHT),
            vel: Vec2f::default(),
            facing: Direction::Right,
            size: PlayerSize::Small,
            on_ground: false,
            skidding: false,
            invulnerable_timer: 0.0,
            star_timer: 0.0,
            coyote_timer: 0.0,
            jump_buffer_timer: 0.0,
            anim_timer: 0.0,
            stomp_combo: 0,
        }
    }

    pub fn is_super(&self) -> bool {
        matches!(self.size, PlayerSize::Super | PlayerSize::Fire)
    }

    pub fn can_shoot_fire(&self) -> bool {
        self.size == PlayerSize::Fire
    }

    pub fn is_invulnerable(&self) -> bool {
        self.invulnerable_timer > 0.0 || self.star_timer > 0.0
    }

    pub fn has_star_power(&self) -> bool {
        self.star_timer > 0.0
    }

    pub fn activate_star_power(&mut self) {
        self.star_timer = STAR_POWER_DURATION;
    }

    pub fn grow(&mut self) -> bool {
        if self.size != PlayerSize::Small {
            return false;
        }
        let delta_h = SUPER_HEIGHT - SMALL_HEIGHT;
        self.rect.y -= delta_h;
        self.rect.h = SUPER_HEIGHT;
        self.size = PlayerSize::Super;
        true
    }

    pub fn grow_to_fire(&mut self) {
        if self.size == PlayerSize::Small {
            let delta_h = SUPER_HEIGHT - SMALL_HEIGHT;
            self.rect.y -= delta_h;
            self.rect.h = SUPER_HEIGHT;
        }
        self.size = PlayerSize::Fire;
    }

    pub fn shrink(&mut self) {
        if self.size == PlayerSize::Small {
            return;
        }
        let delta_h = SUPER_HEIGHT - SMALL_HEIGHT;
        self.rect.y += delta_h;
        self.rect.h = SMALL_HEIGHT;
        self.size = PlayerSize::Small;
        self.invulnerable_timer = INVULNERABLE_DURATION;
    }

    pub fn update_timers(&mut self, dt: f32) {
        if self.invulnerable_timer > 0.0 {
            self.invulnerable_timer = (self.invulnerable_timer - dt).max(0.0);
        }
        if self.star_timer > 0.0 {
            self.star_timer = (self.star_timer - dt).max(0.0);
        }
        if self.on_ground {
            self.coyote_timer = COYOTE_TIME;
            self.stomp_combo = 0;
        } else if self.coyote_timer > 0.0 {
            self.coyote_timer = (self.coyote_timer - dt).max(0.0);
        }
        if self.jump_buffer_timer > 0.0 {
            self.jump_buffer_timer = (self.jump_buffer_timer - dt).max(0.0);
        }
    }

    pub fn apply_input(
        &mut self,
        input: &InputState,
        underwater: bool,
        low_gravity: bool,
        on_ice: bool,
        dt: f32,
    ) -> bool {
        if underwater {
            return self.apply_underwater_input(input, dt);
        }
        let move_dir = match (input.left, input.right) {
            (true, false) => -1.0,
            (false, true) => 1.0,
            _ => 0.0,
        };

        let star_boost = if self.has_star_power() { 1.18 } else { 1.0 };
        let max_speed = if input.run {
            RUN_MAX_SPEED * star_boost
        } else {
            WALK_MAX_SPEED * star_boost
        };

        let friction_scale = if on_ice { 0.22 } else { 1.0 };
        self.skidding = false;
        if move_dir != 0.0 {
            let opposing = self.vel.x != 0.0 && self.vel.x.signum() != move_dir;
            let accel = if !self.on_ground {
                AIR_ACCEL
            } else if opposing {
                self.skidding = true;
                SKID_DECEL * friction_scale
            } else {
                GROUND_ACCEL * if on_ice { 0.55 } else { 1.0 }
            };

            self.vel.x += move_dir * accel * dt;
            if self.vel.x.abs() > max_speed {
                let drag = GROUND_FRICTION * friction_scale * dt;
                if self.vel.x > max_speed {
                    self.vel.x = (self.vel.x - drag).max(max_speed);
                } else {
                    self.vel.x = (self.vel.x + drag).min(-max_speed);
                }
            }
            if !self.skidding {
                self.facing = if move_dir > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };
            }
        } else if self.on_ground {
            let drag = GROUND_FRICTION * friction_scale * dt;
            if self.vel.x.abs() <= drag {
                self.vel.x = 0.0;
            } else {
                self.vel.x -= self.vel.x.signum() * drag;
            }
        }

        if input.jump_pressed {
            self.jump_buffer_timer = JUMP_BUFFER_TIME;
        }

        let mut jumped = false;
        if self.jump_buffer_timer > 0.0 && self.coyote_timer > 0.0 {
            let speed_ratio = (self.vel.x.abs() / RUN_MAX_SPEED).clamp(0.0, 1.0);
            self.vel.y = JUMP_VELOCITY + RUN_JUMP_BONUS * speed_ratio;
            self.on_ground = false;
            self.coyote_timer = 0.0;
            self.jump_buffer_timer = 0.0;
            jumped = true;
        }

        let gravity_scale = if low_gravity { 0.56 } else { 1.0 };
        let gravity = if self.vel.y < 0.0 && input.jump_held {
            GRAVITY_HOLD_JUMP * gravity_scale
        } else {
            GRAVITY_FALL * gravity_scale
        };
        let fall_cap = if low_gravity {
            MAX_FALL_SPEED * 0.72
        } else {
            MAX_FALL_SPEED
        };
        self.vel.y = (self.vel.y + gravity * dt).min(fall_cap);

        if self.on_ground && self.vel.x.abs() > 4.0 {
            self.anim_timer += dt * (4.0 + self.vel.x.abs() * 0.08);
        } else {
            self.anim_timer = 0.0;
        }

        jumped
    }

    fn apply_underwater_input(&mut self, input: &InputState, dt: f32) -> bool {
        let move_dir = match (input.left, input.right) {
            (true, false) => -1.0,
            (false, true) => 1.0,
            _ => 0.0,
        };

        let max_swim_x = 74.0;
        self.skidding = false;
        if move_dir != 0.0 {
            self.vel.x = (self.vel.x + move_dir * 210.0 * dt).clamp(-max_swim_x, max_swim_x);
            self.facing = if move_dir > 0.0 {
                Direction::Right
            } else {
                Direction::Left
            };
        } else {
            let drag = 180.0 * dt;
            if self.vel.x.abs() <= drag {
                self.vel.x = 0.0;
            } else {
                self.vel.x -= self.vel.x.signum() * drag;
            }
        }

        let mut swam = false;
        if input.jump_pressed {
            self.vel.y = -115.0;
            self.on_ground = false;
            swam = true;
        }

        let water_gravity = 210.0;
        self.vel.y = (self.vel.y + water_gravity * dt).min(95.0);

        if self.vel.x.abs() > 4.0 || !self.on_ground {
            self.anim_timer += dt * 7.0;
        } else {
            self.anim_timer = 0.0;
        }

        swam
    }

    pub fn current_anim(&self, is_dead: bool, is_flag_slide: bool) -> PlayerAnim {
        if is_dead {
            return PlayerAnim::Dead;
        }
        if is_flag_slide {
            return PlayerAnim::FlagSlide;
        }
        if !self.on_ground {
            return PlayerAnim::Jump;
        }
        if self.skidding {
            return PlayerAnim::Skid;
        }
        if self.vel.x.abs() > 4.0 {
            let frame = (self.anim_timer as usize) % 3;
            return PlayerAnim::Walk(frame);
        }
        PlayerAnim::Idle
    }
}
