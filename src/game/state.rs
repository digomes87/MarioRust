use crate::game::enemy::{Enemy, EnemyState};
use crate::game::fireball::Fireball;
use crate::game::item::{Item, ItemKind};
use crate::game::level::{BlockHitOutcome, Level};
use crate::game::physics::{GRAVITY_FALL, MAX_FALL_SPEED, STOMP_BOUNCE_VELOCITY, move_and_collide};
use crate::game::player::Player;
use crate::game::types::{Direction, InputState, SoundEvent, TILE_SIZE, VIEWPORT_WIDTH, Vec2f};
use crate::game::world_1_1::build_world_1_1;

const INITIAL_LIVES: u8 = 3;
const INITIAL_TIME: f32 = 400.0;
const ENEMY_ACTIVATE_MARGIN: f32 = 32.0;
const DYING_DURATION: f32 = 2.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    Title,
    Playing,
    FlagpoleSlide,
    WalkingToCastle,
    StageClear,
    Dying,
    GameOver,
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub phase: GamePhase,
    pub phase_timer: f32,
    pub level: Level,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub items: Vec<Item>,
    pub fireballs: Vec<Fireball>,
    pub camera_x: f32,
    pub score: u32,
    pub coins: u32,
    pub lives: u8,
    pub time_remaining: f32,
    pub flag_y: f32,
    pub elapsed_time: f32,
    pub sound_events: Vec<SoundEvent>,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    pub fn new() -> Self {
        let level = build_world_1_1();
        let player = Player::new(level.player_spawn);
        let enemies = level
            .enemy_spawns
            .iter()
            .copied()
            .map(Enemy::from_spawn)
            .collect();
        let flag_y = (level.flagpole_top_y as f32 + 0.5) * TILE_SIZE;

        Self {
            phase: GamePhase::Title,
            phase_timer: 0.0,
            level,
            player,
            enemies,
            items: Vec::new(),
            fireballs: Vec::new(),
            camera_x: 0.0,
            score: 0,
            coins: 0,
            lives: INITIAL_LIVES,
            time_remaining: INITIAL_TIME,
            flag_y,
            elapsed_time: 0.0,
            sound_events: Vec::new(),
        }
    }

    pub fn start_new_game(&mut self) {
        self.score = 0;
        self.coins = 0;
        self.lives = INITIAL_LIVES;
        self.reset_stage();
        self.phase = GamePhase::Playing;
    }

    pub fn reset_stage(&mut self) {
        self.level = build_world_1_1();
        self.player = Player::new(self.level.player_spawn);
        self.enemies = self
            .level
            .enemy_spawns
            .iter()
            .copied()
            .map(Enemy::from_spawn)
            .collect();
        self.items.clear();
        self.fireballs.clear();
        self.camera_x = 0.0;
        self.time_remaining = INITIAL_TIME;
        self.flag_y = (self.level.flagpole_top_y as f32 + 0.5) * TILE_SIZE;
        self.phase_timer = 0.0;
    }

    pub fn drain_sounds(&mut self) -> Vec<SoundEvent> {
        std::mem::take(&mut self.sound_events)
    }

    pub fn step(&mut self, input: &InputState, dt: f32) {
        self.elapsed_time += dt;

        if input.restart_pressed && self.phase != GamePhase::Title {
            self.start_new_game();
            return;
        }

        match self.phase {
            GamePhase::Title => {
                if input.confirm_pressed || input.jump_pressed {
                    self.start_new_game();
                }
            }
            GamePhase::Playing => self.step_playing(input, dt),
            GamePhase::FlagpoleSlide => self.step_flagpole_slide(dt),
            GamePhase::WalkingToCastle => self.step_walking_to_castle(dt),
            GamePhase::StageClear => {
                self.phase_timer += dt;
                if input.confirm_pressed || input.jump_pressed {
                    self.start_new_game();
                }
            }
            GamePhase::Dying => self.step_dying(dt),
            GamePhase::GameOver => {
                self.phase_timer += dt;
                if input.confirm_pressed || input.jump_pressed {
                    self.start_new_game();
                }
            }
        }
    }

    fn step_playing(&mut self, input: &InputState, dt: f32) {
        self.time_remaining = (self.time_remaining - dt * 1.5).max(0.0);
        if self.time_remaining <= 0.0 {
            self.trigger_player_death();
            return;
        }

        self.player.update_timers(dt);
        if self.player.apply_input(input, dt) {
            self.sound_events.push(SoundEvent::Jump);
        }

        if input.fire_pressed && self.player.can_shoot_fire() && self.fireballs.len() < 2 {
            let spawn_x = match self.player.facing {
                Direction::Right => self.player.rect.right(),
                Direction::Left => self.player.rect.left() - 8.0,
            };
            let spawn_y = self.player.rect.top() + 8.0;
            self.fireballs.push(Fireball::spawn(
                Vec2f::new(spawn_x, spawn_y),
                self.player.facing,
            ));
            self.sound_events.push(SoundEvent::Fireball);
        }

        let moved = move_and_collide(
            &mut self.player.rect,
            &mut self.player.vel,
            &self.level,
            dt,
            self.camera_x,
        );
        self.player.on_ground = moved.on_ground;

        if let Some((tx, ty)) = moved.hit_ceiling_tile {
            self.handle_block_hit(tx, ty);
        }

        if self.player.rect.top() > self.level.pixel_height() + TILE_SIZE {
            self.trigger_player_death();
            return;
        }

        self.update_camera();
        self.activate_nearby_enemies();
        self.update_items(dt);
        self.update_fireballs(dt);
        self.update_enemies(dt);
        self.resolve_player_item_collisions();
        self.resolve_fireball_enemy_collisions();
        self.resolve_enemy_shell_collisions();
        self.resolve_player_enemy_collisions();
        self.level.update_effects(dt);

        if self.phase == GamePhase::Playing {
            self.check_flagpole_reach();
        }
    }

    fn handle_block_hit(&mut self, tx: usize, ty: usize) {
        let outcome = self.level.hit_block(tx, ty, self.player.is_super());
        let block_pos = Vec2f::new(tx as f32 * TILE_SIZE, ty as f32 * TILE_SIZE);

        match outcome {
            BlockHitOutcome::None => {
                self.sound_events.push(SoundEvent::Bump);
            }
            BlockHitOutcome::Bumped => {
                self.sound_events.push(SoundEvent::Bump);
                self.hit_entities_above_block(tx, ty);
            }
            BlockHitOutcome::Broken => {
                self.score += 50;
                self.sound_events.push(SoundEvent::BrickBreak);
                self.hit_entities_above_block(tx, ty);
            }
            BlockHitOutcome::SpawnCoin => {
                self.add_coin();
                self.score += 200;
                self.level.add_floating_score(
                    Vec2f::new(block_pos.x, block_pos.y - TILE_SIZE),
                    "200",
                );
                self.sound_events.push(SoundEvent::Coin);
                self.hit_entities_above_block(tx, ty);
            }
            BlockHitOutcome::SpawnPowerUp => {
                let item = if self.player.is_super() {
                    Item::spawn_fire_flower_from_block(tx, ty)
                } else {
                    Item::spawn_mushroom_from_block(tx, ty)
                };
                self.items.push(item);
                self.sound_events.push(SoundEvent::PowerUpAppear);
                self.hit_entities_above_block(tx, ty);
            }
        }
    }

    fn hit_entities_above_block(&mut self, tx: usize, ty: usize) {
        let block_left = tx as f32 * TILE_SIZE;
        let block_right = block_left + TILE_SIZE;
        let block_top = ty as f32 * TILE_SIZE;

        for enemy in &mut self.enemies {
            if !enemy.active || matches!(enemy.state, EnemyState::Flipped | EnemyState::Squashed(_))
            {
                continue;
            }
            let overlaps_x = enemy.rect.right() > block_left && enemy.rect.left() < block_right;
            let standing_on = (enemy.rect.bottom() - block_top).abs() <= 4.0;
            if overlaps_x && standing_on {
                let dir = if enemy.rect.center_x() < block_left + TILE_SIZE * 0.5 {
                    Direction::Left
                } else {
                    Direction::Right
                };
                enemy.flip_kill(dir);
                self.score += 100;
                self.level
                    .add_floating_score(Vec2f::new(enemy.rect.x, enemy.rect.y), "100");
            }
        }

        for item in &mut self.items {
            if item.is_emerging() {
                continue;
            }
            let overlaps_x = item.rect.right() > block_left && item.rect.left() < block_right;
            let standing_on = (item.rect.bottom() - block_top).abs() <= 4.0;
            if overlaps_x && standing_on {
                item.vel.y = -150.0;
                item.facing = item.facing.opposite();
            }
        }
    }

    fn add_coin(&mut self) {
        self.coins += 1;
        if self.coins >= 100 {
            self.coins -= 100;
            self.lives = self.lives.saturating_add(1);
        }
    }

    fn update_camera(&mut self) {
        let target_x = self.player.rect.center_x() - VIEWPORT_WIDTH * 0.42;
        let max_camera_x = (self.level.pixel_width() - VIEWPORT_WIDTH).max(0.0);
        if target_x > self.camera_x {
            self.camera_x = target_x.min(max_camera_x);
        }
    }

    fn activate_nearby_enemies(&mut self) {
        let activation_right = self.camera_x + VIEWPORT_WIDTH + ENEMY_ACTIVATE_MARGIN;
        for enemy in &mut self.enemies {
            if !enemy.active && enemy.rect.left() <= activation_right {
                enemy.active = true;
            }
        }
    }

    fn update_items(&mut self, dt: f32) {
        for item in &mut self.items {
            item.update(&self.level, dt);
        }
        let max_y = self.level.pixel_height() + 32.0;
        self.items
            .retain(|item| !item.collected && item.rect.top() <= max_y);
    }

    fn update_fireballs(&mut self, dt: f32) {
        for fireball in &mut self.fireballs {
            fireball.update(&self.level, self.camera_x, dt);
        }
        self.fireballs.retain(|fb| fb.alive);
    }

    fn resolve_fireball_enemy_collisions(&mut self) {
        for fireball in &mut self.fireballs {
            if !fireball.alive {
                continue;
            }
            for enemy in &mut self.enemies {
                if !enemy.active {
                    continue;
                }
                if matches!(enemy.state, EnemyState::Flipped | EnemyState::Squashed(_)) {
                    continue;
                }
                if fireball.rect.intersects(&enemy.rect) {
                    fireball.alive = false;
                    enemy.flip_kill(fireball.facing);
                    self.score += 200;
                    self.level
                        .add_floating_score(Vec2f::new(enemy.rect.x, enemy.rect.y - 4.0), "200");
                    self.sound_events.push(SoundEvent::Kick);
                    break;
                }
            }
        }
        self.fireballs.retain(|fb| fb.alive);
    }

    fn update_enemies(&mut self, dt: f32) {
        for enemy in &mut self.enemies {
            enemy.update(&self.level, dt);
        }

        let len = self.enemies.len();
        for i in 0..len {
            for j in (i + 1)..len {
                if !self.enemies[i].active || !self.enemies[j].active {
                    continue;
                }
                if self.enemies[i].state != EnemyState::Walking
                    || self.enemies[j].state != EnemyState::Walking
                {
                    continue;
                }
                if self.enemies[i].rect.intersects(&self.enemies[j].rect) {
                    if self.enemies[i].rect.x < self.enemies[j].rect.x {
                        self.enemies[i].facing = Direction::Left;
                        self.enemies[j].facing = Direction::Right;
                    } else {
                        self.enemies[i].facing = Direction::Right;
                        self.enemies[j].facing = Direction::Left;
                    }
                }
            }
        }

        let level_h = self.level.pixel_height();
        let cull_left = self.camera_x - 96.0;
        self.enemies
            .retain(|e| !e.is_removable(level_h) && (!e.active || e.rect.right() > cull_left));
    }

    fn resolve_player_item_collisions(&mut self) {
        for item in &mut self.items {
            if item.collected || item.is_emerging() {
                continue;
            }
            if !self.player.rect.intersects(&item.rect) {
                continue;
            }
            item.collected = true;
            match item.kind {
                ItemKind::SuperMushroom => {
                    self.player.grow();
                }
                ItemKind::FireFlower => {
                    self.player.grow_to_fire();
                }
            }
            self.score += 1000;
            self.level
                .add_floating_score(Vec2f::new(item.rect.x, item.rect.y - 8.0), "1000");
            self.sound_events.push(SoundEvent::PowerUpCollect);
        }
    }

    fn resolve_enemy_shell_collisions(&mut self) {
        let len = self.enemies.len();
        let mut to_flip: Vec<(usize, Direction, Vec2f)> = Vec::new();

        for i in 0..len {
            if !self.enemies[i].active || self.enemies[i].state != EnemyState::ShellMoving {
                continue;
            }
            let shell_rect = self.enemies[i].rect;
            let shell_dir = self.enemies[i].facing;
            for j in 0..len {
                if i == j || !self.enemies[j].active {
                    continue;
                }
                if matches!(
                    self.enemies[j].state,
                    EnemyState::Flipped | EnemyState::Squashed(_)
                ) {
                    continue;
                }
                if shell_rect.intersects(&self.enemies[j].rect) {
                    to_flip.push((j, shell_dir, Vec2f::new(self.enemies[j].rect.x, self.enemies[j].rect.y)));
                }
            }
        }

        for (idx, dir, pos) in to_flip {
            if self.enemies[idx].state != EnemyState::Flipped {
                self.enemies[idx].flip_kill(dir);
                self.score += 200;
                self.level.add_floating_score(pos, "200");
                self.sound_events.push(SoundEvent::Kick);
            }
        }
    }

    fn resolve_player_enemy_collisions(&mut self) {
        let player_rect = self.player.rect;
        let player_falling = self.player.vel.y > 0.0;

        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].active {
                continue;
            }
            let state = self.enemies[idx].state;
            if matches!(state, EnemyState::Squashed(_) | EnemyState::Flipped) {
                continue;
            }
            let enemy_rect = self.enemies[idx].rect;
            if !player_rect.intersects(&enemy_rect) {
                continue;
            }

            if state == EnemyState::ShellIdle {
                let kick_dir = if player_rect.center_x() <= enemy_rect.center_x() {
                    Direction::Right
                } else {
                    Direction::Left
                };
                self.enemies[idx].kick_shell(kick_dir);
                if kick_dir == Direction::Right {
                    self.enemies[idx].rect.x = player_rect.right() + 1.0;
                } else {
                    self.enemies[idx].rect.x = player_rect.left() - enemy_rect.w - 1.0;
                }
                self.score += 400;
                self.level
                    .add_floating_score(Vec2f::new(enemy_rect.x, enemy_rect.y - 6.0), "400");
                self.sound_events.push(SoundEvent::Kick);
                return;
            }

            let stomp_cutoff = enemy_rect.top() + enemy_rect.h * 0.55;
            let is_stomp = player_falling && player_rect.bottom() <= stomp_cutoff + 4.0;
            if is_stomp {
                self.enemies[idx].stomp();
                self.player.rect.y = enemy_rect.top() - self.player.rect.h;
                self.player.vel.y = STOMP_BOUNCE_VELOCITY;
                self.player.on_ground = false;
                let points = stomp_points(self.player.stomp_combo);
                self.player.stomp_combo += 1;
                self.score += points;
                self.level.add_floating_score(
                    Vec2f::new(enemy_rect.x, enemy_rect.y - 6.0),
                    points.to_string(),
                );
                self.sound_events.push(SoundEvent::Stomp);
                return;
            }

            if self.enemies[idx].is_alive_hazard() {
                self.damage_player();
                return;
            }
        }
    }

    fn damage_player(&mut self) {
        if self.player.is_invulnerable() {
            return;
        }
        if self.player.is_super() {
            self.player.shrink();
            self.sound_events.push(SoundEvent::Shrink);
            return;
        }
        self.trigger_player_death();
    }

    fn trigger_player_death(&mut self) {
        self.phase = GamePhase::Dying;
        self.phase_timer = 0.0;
        self.player.vel = Vec2f::new(0.0, -240.0);
        self.sound_events.push(SoundEvent::Die);
    }

    fn step_dying(&mut self, dt: f32) {
        self.phase_timer += dt;
        if self.phase_timer > 0.25 {
            self.player.vel.y = (self.player.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
            self.player.rect.y += self.player.vel.y * dt;
        }

        if self.phase_timer >= DYING_DURATION {
            if self.lives > 1 {
                self.lives -= 1;
                self.reset_stage();
                self.phase = GamePhase::Playing;
            } else {
                self.lives = 0;
                self.phase = GamePhase::GameOver;
                self.phase_timer = 0.0;
            }
        }
    }

    fn check_flagpole_reach(&mut self) {
        let pole_x = self.level.flagpole_tile_x as f32 * TILE_SIZE + 6.0;
        if self.player.rect.right() < pole_x {
            return;
        }

        let top_y = self.level.flagpole_top_y as f32 * TILE_SIZE;
        let bottom_y = self.level.flagpole_bottom_y as f32 * TILE_SIZE;
        let ratio = (1.0 - ((self.player.rect.bottom() - top_y) / (bottom_y - top_y)))
            .clamp(0.0, 1.0);
        let bonus = flagpole_bonus(ratio);
        self.score += bonus;
        self.level.add_floating_score(
            Vec2f::new(pole_x + 8.0, self.player.rect.y),
            bonus.to_string(),
        );

        self.player.rect.x = pole_x - self.player.rect.w + 2.0;
        self.player.vel = Vec2f::default();
        self.player.facing = Direction::Right;
        self.phase = GamePhase::FlagpoleSlide;
        self.phase_timer = 0.0;
        self.sound_events.push(SoundEvent::Flagpole);
    }

    fn step_flagpole_slide(&mut self, dt: f32) {
        self.level.update_effects(dt);
        let base_top = self.level.flagpole_bottom_y as f32 * TILE_SIZE;
        let slide_speed = 95.0;

        if self.player.rect.bottom() < base_top {
            self.player.rect.y = (self.player.rect.y + slide_speed * dt).min(base_top - self.player.rect.h);
        }
        let flag_bottom = base_top - TILE_SIZE;
        if self.flag_y < flag_bottom {
            self.flag_y = (self.flag_y + slide_speed * dt).min(flag_bottom);
        }

        if self.player.rect.bottom() >= base_top - 0.5 && self.flag_y >= flag_bottom - 0.5 {
            self.phase_timer += dt;
            if self.phase_timer >= 0.35 {
                self.player.rect.x = (self.level.flagpole_tile_x as f32 + 1.0) * TILE_SIZE;
                self.player.facing = Direction::Right;
                self.phase = GamePhase::WalkingToCastle;
                self.phase_timer = 0.0;
                self.sound_events.push(SoundEvent::StageClear);
            }
        }
    }

    fn step_walking_to_castle(&mut self, dt: f32) {
        self.level.update_effects(dt);
        self.player.vel.x = 58.0;
        self.player.vel.y = (self.player.vel.y + GRAVITY_FALL * dt).min(MAX_FALL_SPEED);
        let moved = move_and_collide(
            &mut self.player.rect,
            &mut self.player.vel,
            &self.level,
            dt,
            self.camera_x,
        );
        self.player.on_ground = moved.on_ground;
        self.player.anim_timer += dt * 9.0;
        self.update_camera();

        if self.player.rect.center_x() >= self.level.castle_door_x {
            let time_bonus = self.time_remaining.ceil() as u32 * 50;
            self.score += time_bonus;
            self.time_remaining = 0.0;
            self.phase = GamePhase::StageClear;
            self.phase_timer = 0.0;
        }
    }
}

fn stomp_points(combo: u32) -> u32 {
    match combo {
        0 => 100,
        1 => 200,
        2 => 400,
        3 => 500,
        4 => 800,
        5 => 1000,
        _ => 2000,
    }
}

fn flagpole_bonus(height_ratio: f32) -> u32 {
    if height_ratio >= 0.88 {
        5000
    } else if height_ratio >= 0.65 {
        2000
    } else if height_ratio >= 0.42 {
        800
    } else if height_ratio >= 0.2 {
        400
    } else {
        100
    }
}
