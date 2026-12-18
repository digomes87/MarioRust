use crate::game::level::{EnemySpawn, EnemySpawnKind, Level};
use crate::game::physics::{GRAVITY_FALL, MAX_FALL_SPEED, move_and_collide};
use crate::game::types::{Direction, RectF, TILE_SIZE, Vec2f};

pub const ENEMY_WALK_SPEED: f32 = 36.0;
pub const SHELL_SLIDE_SPEED: f32 = 185.0;
pub const BULLET_BILL_SPEED: f32 = 128.0;
const SQUASH_DURATION: f32 = 0.45;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Goomba,
    Koopa,
    Paratroopa,
    BuzzyBeetle,
    Spiny,
    PiranhaPlant,
    CheepCheep,
    Blooper,
    HammerBro,
    BulletBill,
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
pub struct EnemyProjectile {
    pub rect: RectF,
    pub vel: Vec2f,
    pub alive: bool,
    pub anim_timer: f32,
}

impl EnemyProjectile {
    pub fn spawn_hammer(origin: Vec2f, dir: Direction) -> Self {
        Self {
            rect: RectF::new(origin.x, origin.y, 10.0, 10.0),
            vel: Vec2f::new(dir.sign() * 72.0, -220.0),
            alive: true,
            anim_timer: 0.0,
        }
    }

    pub fn update(&mut self, level_height: f32, dt: f32) {
        self.anim_timer += dt * 14.0;
        self.vel.y = (self.vel.y + GRAVITY_FALL * 0.72 * dt).min(MAX_FALL_SPEED);
        self.rect.x += self.vel.x * dt;
        self.rect.y += self.vel.y * dt;
        if self.rect.top() > level_height + 24.0 {
            self.alive = false;
        }
    }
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
    pub anchor: Vec2f,
    pub aux_timer: f32,
}

impl Enemy {
    pub fn from_spawn(spawn: EnemySpawn) -> Self {
        let (kind, width, height) = match spawn.kind {
            EnemySpawnKind::Goomba => (EnemyKind::Goomba, 16.0, 16.0),
            EnemySpawnKind::Koopa => (EnemyKind::Koopa, 16.0, 24.0),
            EnemySpawnKind::Paratroopa => (EnemyKind::Paratroopa, 16.0, 24.0),
            EnemySpawnKind::BuzzyBeetle => (EnemyKind::BuzzyBeetle, 16.0, 16.0),
            EnemySpawnKind::Spiny => (EnemyKind::Spiny, 16.0, 16.0),
            EnemySpawnKind::PiranhaPlant => (EnemyKind::PiranhaPlant, 16.0, 22.0),
            EnemySpawnKind::CheepCheep => (EnemyKind::CheepCheep, 16.0, 14.0),
            EnemySpawnKind::Blooper => (EnemyKind::Blooper, 16.0, 22.0),
            EnemySpawnKind::HammerBro => (EnemyKind::HammerBro, 16.0, 24.0),
        };

        let x = if kind == EnemyKind::PiranhaPlant {
            spawn.tile_x as f32 * TILE_SIZE + 8.0
        } else {
            spawn.tile_x as f32 * TILE_SIZE
        };
        let y = if kind == EnemyKind::PiranhaPlant {
            spawn.tile_y as f32 * TILE_SIZE
        } else {
            (spawn.tile_y as f32 + 1.0) * TILE_SIZE - height
        };

        Self {
            kind,
            state: EnemyState::Walking,
            rect: RectF::new(x, y, width, height),
            vel: Vec2f::new(-ENEMY_WALK_SPEED, 0.0),
            facing: Direction::Left,
            active: false,
            anim_timer: 0.0,
            anchor: Vec2f::new(x, y),
            aux_timer: 0.0,
        }
    }

    pub fn spawn_bullet_bill(cannon_tx: usize, cannon_ty: usize, dir: Direction) -> Self {
        let x = cannon_tx as f32 * TILE_SIZE + dir.sign() * 12.0;
        let y = cannon_ty as f32 * TILE_SIZE + 1.0;
        Self {
            kind: EnemyKind::BulletBill,
            state: EnemyState::Walking,
            rect: RectF::new(x, y, 16.0, 14.0),
            vel: Vec2f::new(dir.sign() * BULLET_BILL_SPEED, 0.0),
            facing: dir,
            active: true,
            anim_timer: 0.0,
            anchor: Vec2f::new(x, y),
            aux_timer: 0.0,
        }
    }

    pub fn is_alive_hazard(&self) -> bool {
        matches!(self.state, EnemyState::Walking | EnemyState::ShellMoving)
    }

    pub fn can_be_stomped(&self, underwater: bool) -> bool {
        if underwater {
            return false;
        }
        !matches!(
            self.kind,
            EnemyKind::Spiny | EnemyKind::PiranhaPlant | EnemyKind::Blooper
        )
    }

    pub fn is_fireball_immune(&self) -> bool {
        matches!(self.kind, EnemyKind::BuzzyBeetle | EnemyKind::BulletBill)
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
            EnemyKind::Paratroopa => {
                self.kind = EnemyKind::Koopa;
                self.vel.y = 0.0;
            }
            EnemyKind::Koopa | EnemyKind::BuzzyBeetle => {
                let bottom = self.rect.bottom();
                self.rect.h = 14.0;
                self.rect.y = bottom - self.rect.h;
                self.state = EnemyState::ShellIdle;
                self.vel = Vec2f::default();
            }
            EnemyKind::HammerBro | EnemyKind::CheepCheep | EnemyKind::BulletBill => {
                self.flip_kill(self.facing);
            }
            EnemyKind::Spiny | EnemyKind::PiranhaPlant | EnemyKind::Blooper => {}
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

    pub fn update(
        &mut self,
        level: &Level,
        player_center: Vec2f,
        dt: f32,
    ) -> Option<EnemyProjectile> {
        if !self.active {
            return None;
        }

        match self.state {
            EnemyState::Squashed(ref mut timer) => {
                *timer -= dt;
                None
            }
            EnemyState::Flipped => {
                self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
                self.rect.x += self.vel.x * dt;
                self.rect.y += self.vel.y * dt;
                None
            }
            EnemyState::ShellIdle => {
                self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
                move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
                None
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
                None
            }
            EnemyState::Walking => self.update_active_behavior(level, player_center, dt),
        }
    }

    fn update_active_behavior(
        &mut self,
        level: &Level,
        player_center: Vec2f,
        dt: f32,
    ) -> Option<EnemyProjectile> {
        self.anim_timer += dt * 6.0;
        let underwater = level.theme.is_underwater();

        match self.kind {
            EnemyKind::PiranhaPlant => {
                let player_near = (player_center.x - self.rect.center_x()).abs() < 26.0;
                self.aux_timer += dt * 1.8;
                let wave = (self.aux_timer.sin() + 1.0) * 0.5;
                let target_y = if player_near && wave < 0.25 {
                    self.anchor.y + 4.0
                } else {
                    self.anchor.y - wave * 20.0
                };
                self.rect.y += (target_y - self.rect.y) * (dt * 6.0).min(1.0);
                None
            }
            EnemyKind::BulletBill => {
                self.rect.x += self.vel.x * dt;
                None
            }
            EnemyKind::CheepCheep => {
                self.aux_timer += dt;
                if underwater {
                    self.rect.x -= 38.0 * dt;
                    self.rect.y = self.anchor.y + (self.aux_timer * 2.6).sin() * 14.0;
                } else {
                    self.vel.x = -56.0;
                    self.vel.y = (self.vel.y + GRAVITY_FALL * 0.45 * dt).min(180.0);
                    self.rect.x += self.vel.x * dt;
                    self.rect.y += self.vel.y * dt;
                    if self.rect.y > level.pixel_height() + 8.0 {
                        self.rect.y = level.pixel_height() + 4.0;
                        self.vel.y = -255.0;
                    }
                }
                None
            }
            EnemyKind::Blooper => {
                self.aux_timer -= dt;
                if self.aux_timer <= 0.0 {
                    self.aux_timer = 1.15;
                    let dx = if player_center.x < self.rect.center_x() {
                        -46.0
                    } else {
                        46.0
                    };
                    self.vel.x = dx;
                    self.vel.y = -76.0;
                }
                self.vel.y = (self.vel.y + 120.0 * dt).min(42.0);
                self.vel.x *= 1.0 - (dt * 1.4).min(0.2);
                self.rect.x += self.vel.x * dt;
                self.rect.y = (self.rect.y + self.vel.y * dt).clamp(TILE_SIZE, level.pixel_height() - 48.0);
                None
            }
            EnemyKind::Paratroopa => {
                self.vel.x = self.facing.sign() * (ENEMY_WALK_SPEED * 1.15);
                self.vel.y = (self.vel.y + GRAVITY_FALL * 0.72 * dt).min(MAX_FALL_SPEED);
                let moved = move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
                if moved.on_ground {
                    self.vel.y = -210.0;
                }
                if moved.hit_wall_left {
                    self.facing = Direction::Right;
                } else if moved.hit_wall_right {
                    self.facing = Direction::Left;
                }
                None
            }
            EnemyKind::HammerBro => {
                self.facing = if player_center.x < self.rect.center_x() {
                    Direction::Left
                } else {
                    Direction::Right
                };
                self.aux_timer += dt;
                let patrol_dir = if (self.aux_timer * 1.4).sin() >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                self.vel.x = patrol_dir * 26.0;
                self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
                let moved = move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
                if moved.on_ground && (self.aux_timer % 2.4) < dt * 1.5 {
                    self.vel.y = -215.0;
                }
                if (self.aux_timer % 1.8) < dt {
                    return Some(EnemyProjectile::spawn_hammer(
                        Vec2f::new(self.rect.center_x(), self.rect.top()),
                        self.facing,
                    ));
                }
                None
            }
            EnemyKind::Goomba | EnemyKind::Koopa | EnemyKind::BuzzyBeetle | EnemyKind::Spiny => {
                let speed = if self.kind == EnemyKind::Spiny {
                    ENEMY_WALK_SPEED * 1.1
                } else {
                    ENEMY_WALK_SPEED
                };
                self.vel.x = self.facing.sign() * speed;
                self.vel.y = (self.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
                let moved = move_and_collide(&mut self.rect, &mut self.vel, level, dt, 0.0);
                if moved.hit_wall_left {
                    self.facing = Direction::Right;
                } else if moved.hit_wall_right {
                    self.facing = Direction::Left;
                }
                None
            }
        }
    }
}
