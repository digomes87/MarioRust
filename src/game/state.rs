use crate::game::boss::{Bowser, BowserFlame};
use crate::game::build_stage;
use crate::game::enemy::{Enemy, EnemyProjectile, EnemyState};
use crate::game::fireball::Fireball;
use crate::game::item::{Item, ItemKind};
use crate::game::level::{BlockHitOutcome, Level, TileKind};
use crate::game::physics::{GRAVITY_FALL, MAX_FALL_SPEED, STOMP_BOUNCE_VELOCITY, move_and_collide};
use crate::game::player::{Player, PlayerSize};
use crate::game::types::{
    Direction, InputState, RectF, SoundEvent, StageId, TILE_SIZE, VIEWPORT_WIDTH, Vec2f,
};

const INITIAL_LIVES: u8 = 3;
const INITIAL_TIME: f32 = 400.0;
const ENEMY_ACTIVATE_MARGIN: f32 = 32.0;
const DYING_DURATION: f32 = 2.0;
const STAGE_INTRO_DURATION: f32 = 1.4;
const BRIDGE_TILE_STEP_TIME: f32 = 0.07;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    Title,
    StageIntro,
    Playing,
    FlagpoleSlide,
    WalkingToCastle,
    BridgeCollapse,
    WalkingToRescue,
    StageClear,
    CastleClear,
    WorldClear,
    Dying,
    GameOver,
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub phase: GamePhase,
    pub phase_timer: f32,
    pub selected_stage: StageId,
    pub stage_id: StageId,
    pub level: Level,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub enemy_projectiles: Vec<EnemyProjectile>,
    pub items: Vec<Item>,
    pub fireballs: Vec<Fireball>,
    pub boss: Option<Bowser>,
    pub boss_flames: Vec<BowserFlame>,
    pub bridge_collapse_timer: f32,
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
        let mut state = Self::new_for_stage(StageId::WORLD_1_1);
        state.phase = GamePhase::Title;
        state
    }

    pub fn new_for_stage(stage_id: StageId) -> Self {
        let level = build_stage(stage_id);
        let player = Player::new(level.player_spawn);
        let enemies = level
            .enemy_spawns
            .iter()
            .copied()
            .map(Enemy::from_spawn)
            .collect();
        let boss = level
            .boss_spawn
            .map(|pos| Bowser::new_for_world(pos, stage_id.world));
        let flag_y = (level.flagpole_top_y as f32 + 0.5) * TILE_SIZE;

        Self {
            phase: GamePhase::Playing,
            phase_timer: 0.0,
            selected_stage: stage_id,
            stage_id,
            level,
            player,
            enemies,
            enemy_projectiles: Vec::new(),
            items: Vec::new(),
            fireballs: Vec::new(),
            boss,
            boss_flames: Vec::new(),
            bridge_collapse_timer: 0.0,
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
        self.start_stage_fresh(self.selected_stage);
    }

    pub fn start_stage_fresh(&mut self, stage_id: StageId) {
        self.score = 0;
        self.coins = 0;
        self.lives = INITIAL_LIVES;
        self.stage_id = stage_id;
        self.selected_stage = stage_id;
        self.load_stage(stage_id, PlayerSize::Small);
        self.phase = GamePhase::Playing;
    }

    pub fn load_stage(&mut self, stage_id: StageId, keep_size: PlayerSize) {
        self.stage_id = stage_id;
        self.level = build_stage(stage_id);
        self.player = Player::new(self.level.player_spawn);
        match keep_size {
            PlayerSize::Small => {}
            PlayerSize::Super => {
                self.player.grow();
            }
            PlayerSize::Fire => {
                self.player.grow_to_fire();
            }
        }
        self.enemies = self
            .level
            .enemy_spawns
            .iter()
            .copied()
            .map(Enemy::from_spawn)
            .collect();
        self.enemy_projectiles.clear();
        self.items.clear();
        self.fireballs.clear();
        self.boss = self
            .level
            .boss_spawn
            .map(|pos| Bowser::new_for_world(pos, stage_id.world));
        self.boss_flames.clear();
        self.bridge_collapse_timer = 0.0;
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
            self.start_stage_fresh(self.stage_id);
            return;
        }

        match self.phase {
            GamePhase::Title => {
                let mut changed = false;
                if input.left_pressed {
                    self.selected_stage = self.selected_stage.cycle_stage_prev();
                    changed = true;
                } else if input.right_pressed {
                    self.selected_stage = self.selected_stage.cycle_stage_next();
                    changed = true;
                } else if input.up_pressed {
                    self.selected_stage = self.selected_stage.cycle_world_next();
                    changed = true;
                } else if input.down_pressed {
                    self.selected_stage = self.selected_stage.cycle_world_prev();
                    changed = true;
                }
                if changed {
                    self.load_stage(self.selected_stage, PlayerSize::Small);
                }
                if input.confirm_pressed || input.jump_pressed {
                    self.start_new_game();
                }
            }
            GamePhase::StageIntro => {
                self.phase_timer += dt;
                if self.phase_timer >= STAGE_INTRO_DURATION
                    || input.confirm_pressed
                    || input.jump_pressed
                {
                    self.phase = GamePhase::Playing;
                    self.phase_timer = 0.0;
                }
            }
            GamePhase::Playing => self.step_playing(input, dt),
            GamePhase::FlagpoleSlide => self.step_flagpole_slide(dt),
            GamePhase::WalkingToCastle => self.step_walking_to_castle(dt),
            GamePhase::BridgeCollapse => self.step_bridge_collapse(dt),
            GamePhase::WalkingToRescue => self.step_walking_to_rescue(dt),
            GamePhase::StageClear => {
                self.phase_timer += dt;
                if self.phase_timer >= 1.6 || input.confirm_pressed || input.jump_pressed {
                    self.advance_to_next_stage();
                }
            }
            GamePhase::CastleClear => {
                self.phase_timer += dt;
                if self.phase_timer >= 3.2 || input.confirm_pressed || input.jump_pressed {
                    self.advance_to_next_stage();
                }
            }
            GamePhase::WorldClear => {
                self.phase_timer += dt;
                if input.confirm_pressed || input.jump_pressed {
                    self.selected_stage = StageId::WORLD_1_1;
                    self.start_stage_fresh(StageId::WORLD_1_1);
                }
            }
            GamePhase::Dying => self.step_dying(dt),
            GamePhase::GameOver => {
                self.phase_timer += dt;
                if input.confirm_pressed || input.jump_pressed {
                    self.start_stage_fresh(self.stage_id);
                }
            }
        }
    }

    fn advance_to_next_stage(&mut self) {
        if let Some(next_stage) = self.stage_id.next() {
            let keep_size = self.player.size;
            self.load_stage(next_stage, keep_size);
            self.phase = GamePhase::StageIntro;
            self.phase_timer = 0.0;
            return;
        }
        self.phase = GamePhase::WorldClear;
        self.phase_timer = 0.0;
    }

    fn step_playing(&mut self, input: &InputState, dt: f32) {
        self.time_remaining = (self.time_remaining - dt * 1.5).max(0.0);
        if self.time_remaining <= 0.0 {
            self.trigger_player_death();
            return;
        }

        self.level.update_effects(dt);

        let underwater = self.level.theme.is_underwater();
        let low_gravity = self.level.low_gravity;
        let on_ice = self.is_standing_on_tile(TileKind::Ice);
        let prev_bottom = self.player.rect.bottom();
        self.player.update_timers(dt);
        if self
            .player
            .apply_input(input, underwater, low_gravity, on_ice, dt)
        {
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

        if underwater && self.player.rect.y < TILE_SIZE {
            self.player.rect.y = TILE_SIZE;
            if self.player.vel.y < 0.0 {
                self.player.vel.y = 0.0;
            }
        }

        self.resolve_moving_platform_landing(prev_bottom);

        if self.player.on_ground && self.is_standing_on_tile(TileKind::Spring) {
            self.player.vel.y = if self.level.low_gravity { -310.0 } else { -390.0 };
            self.player.on_ground = false;
            self.sound_events.push(SoundEvent::Spring);
        }

        if let Some((tx, ty)) = moved.hit_ceiling_tile {
            self.handle_block_hit(tx, ty);
        }

        if self.player.rect.top() > self.level.pixel_height() + TILE_SIZE {
            self.trigger_player_death();
            return;
        }

        self.collect_overlapping_coins();
        if self.check_lava_touch() {
            self.trigger_player_death();
            return;
        }

        self.update_camera();
        self.activate_nearby_enemies();
        self.update_cannons(dt);
        self.update_items(dt);
        self.update_fireballs(dt);
        self.update_enemies(dt);
        self.update_enemy_projectiles(dt);
        self.update_boss(dt);

        self.resolve_player_item_collisions();
        self.resolve_fireball_enemy_collisions();
        self.resolve_fireball_boss_collisions();
        self.resolve_enemy_shell_collisions();
        self.resolve_player_enemy_collisions();
        self.resolve_enemy_projectile_collisions();
        self.resolve_fire_bar_collisions();
        self.resolve_player_boss_collisions();

        if self.phase == GamePhase::Playing {
            if self.level.has_flagpole {
                self.check_flagpole_reach();
            } else {
                self.check_axe_reach();
            }
        }
    }

    fn update_cannons(&mut self, dt: f32) {
        let player_cx = self.player.rect.center_x();
        let cam_left = self.camera_x;
        let cam_right = self.camera_x + VIEWPORT_WIDTH;

        for cannon in &mut self.level.cannons {
            let cx = cannon.tile_x as f32 * TILE_SIZE + 8.0;
            if cx < cam_left - 16.0 || cx > cam_right + 16.0 {
                continue;
            }
            cannon.cooldown -= dt;
            if cannon.cooldown <= 0.0 {
                cannon.cooldown = 2.8;
                if (player_cx - cx).abs() > 28.0 {
                    let dir = if player_cx < cx {
                        Direction::Left
                    } else {
                        Direction::Right
                    };
                    self.enemies
                        .push(Enemy::spawn_bullet_bill(cannon.tile_x, cannon.tile_y, dir));
                    self.sound_events.push(SoundEvent::Bump);
                }
            }
        }
    }

    fn update_enemy_projectiles(&mut self, dt: f32) {
        let h = self.level.pixel_height();
        for proj in &mut self.enemy_projectiles {
            proj.update(h, dt);
        }
        self.enemy_projectiles.retain(|p| p.alive);
    }

    fn resolve_enemy_projectile_collisions(&mut self) {
        if self.phase != GamePhase::Playing {
            return;
        }
        for proj in &mut self.enemy_projectiles {
            if proj.alive && self.player.rect.intersects(&proj.rect) {
                proj.alive = false;
                self.damage_player();
                return;
            }
        }
    }

    fn resolve_moving_platform_landing(&mut self, prev_bottom: f32) {
        if self.player.vel.y < 0.0 {
            return;
        }
        for platform in &self.level.moving_platforms {
            let overlaps_x = self.player.rect.right() > platform.rect.left() + 1.0
                && self.player.rect.left() < platform.rect.right() - 1.0;
            if !overlaps_x {
                continue;
            }
            let platform_prev_top = platform.rect.top() - platform.delta.y;
            let was_above = prev_bottom <= platform_prev_top + 6.0;
            let crossed_top = self.player.rect.bottom() >= platform.rect.top() - 1.0
                && self.player.rect.bottom() <= platform.rect.bottom() + 6.0;
            if was_above && crossed_top {
                self.player.rect.y = platform.rect.top() - self.player.rect.h;
                self.player.rect.x = (self.player.rect.x + platform.delta.x).max(self.camera_x);
                self.player.vel.y = 0.0;
                self.player.on_ground = true;
                return;
            }
        }
    }

    fn collect_overlapping_coins(&mut self) {
        let left = (self.player.rect.left() / TILE_SIZE).floor() as i32;
        let right = ((self.player.rect.right() - 0.01) / TILE_SIZE).floor() as i32;
        let top = (self.player.rect.top() / TILE_SIZE).floor() as i32;
        let bottom = ((self.player.rect.bottom() - 0.01) / TILE_SIZE).floor() as i32;

        for ty in top..=bottom {
            for tx in left..=right {
                if tx >= 0 && ty >= 0 && self.level.get_tile(tx, ty) == TileKind::Coin {
                    self.level.set_tile(tx as usize, ty as usize, TileKind::Empty);
                    self.add_coin();
                    self.score += 200;
                    self.sound_events.push(SoundEvent::Coin);
                }
            }
        }
    }

    fn check_lava_touch(&self) -> bool {
        let left = (self.player.rect.left() / TILE_SIZE).floor() as i32;
        let right = ((self.player.rect.right() - 0.01) / TILE_SIZE).floor() as i32;
        let top = (self.player.rect.top() / TILE_SIZE).floor() as i32;
        let bottom = ((self.player.rect.bottom() - 0.01) / TILE_SIZE).floor() as i32;

        for ty in top..=bottom {
            for tx in left..=right {
                if self.level.get_tile(tx, ty) == TileKind::Lava {
                    return true;
                }
            }
        }
        false
    }

    fn is_standing_on_tile(&self, kind: TileKind) -> bool {
        if !self.player.on_ground {
            return false;
        }
        let left = (self.player.rect.left() / TILE_SIZE).floor() as i32;
        let right = ((self.player.rect.right() - 0.01) / TILE_SIZE).floor() as i32;
        let below_ty = ((self.player.rect.bottom() + 1.0) / TILE_SIZE).floor() as i32;
        for tx in left..=right {
            if self.level.get_tile(tx, below_ty) == kind {
                return true;
            }
        }
        false
    }

    fn resolve_fire_bar_collisions(&mut self) {
        if self.phase != GamePhase::Playing {
            return;
        }
        for bar in &self.level.fire_bars {
            for orb in bar.orb_rects() {
                if self.player.rect.intersects(&orb) {
                    self.damage_player();
                    return;
                }
            }
        }
    }

    fn update_boss(&mut self, dt: f32) {
        if let Some(boss) = &mut self.boss {
            if !boss.active && boss.rect.left() <= self.camera_x + VIEWPORT_WIDTH + 32.0 {
                boss.active = true;
            }
            if let Some(flame) = boss.update(&self.level, dt) {
                self.boss_flames.push(flame);
                self.sound_events.push(SoundEvent::BowserFire);
            }
        }

        for flame in &mut self.boss_flames {
            flame.update(self.camera_x, dt);
        }
        self.boss_flames.retain(|f| f.alive);
    }

    fn resolve_fireball_boss_collisions(&mut self) {
        let Some(boss) = &mut self.boss else {
            return;
        };
        if !boss.active || boss.defeated {
            return;
        }
        for fireball in &mut self.fireballs {
            if !fireball.alive {
                continue;
            }
            if fireball.rect.intersects(&boss.rect) {
                fireball.alive = false;
                self.sound_events.push(SoundEvent::Kick);
                if boss.take_fireball_hit() {
                    self.score += 5000;
                    self.level.add_floating_score(
                        Vec2f::new(boss.rect.x, boss.rect.y - 8.0),
                        "5000",
                    );
                }
            }
        }
        self.fireballs.retain(|fb| fb.alive);
    }

    fn resolve_player_boss_collisions(&mut self) {
        if self.phase != GamePhase::Playing {
            return;
        }
        if let Some(boss) = &self.boss
            && boss.active
            && !boss.defeated
            && self.player.rect.intersects(&boss.rect)
        {
            self.damage_player();
            return;
        }
        for flame in &self.boss_flames {
            if flame.alive && self.player.rect.intersects(&flame.rect) {
                self.damage_player();
                return;
            }
        }
    }

    fn check_axe_reach(&mut self) {
        let Some((ax, ay)) = self.level.axe_tile else {
            return;
        };
        let axe_rect = RectF::new(
            ax as f32 * TILE_SIZE,
            ay as f32 * TILE_SIZE,
            TILE_SIZE,
            TILE_SIZE,
        );
        if !self.player.rect.intersects(&axe_rect) {
            return;
        }

        self.level.set_tile(ax, ay, TileKind::Empty);
        self.level.axe_tile = None;
        self.boss_flames.clear();
        self.enemy_projectiles.clear();
        self.player.vel = Vec2f::default();
        self.phase = GamePhase::BridgeCollapse;
        self.phase_timer = 0.0;
        self.bridge_collapse_timer = 0.0;
        self.sound_events.push(SoundEvent::BridgeCollapse);
    }

    fn step_bridge_collapse(&mut self, dt: f32) {
        self.level.update_effects(dt);
        self.bridge_collapse_timer += dt;

        if self.bridge_collapse_timer >= BRIDGE_TILE_STEP_TIME {
            self.bridge_collapse_timer = 0.0;
            if let Some((bx, by)) = self.level.bridge_tiles.pop() {
                self.level.set_tile(bx, by, TileKind::Empty);
                self.sound_events.push(SoundEvent::Bump);
            } else {
                if let Some(boss) = &mut self.boss
                    && !boss.defeated
                {
                    boss.defeat();
                    self.score += 5000;
                    self.level.add_floating_score(
                        Vec2f::new(boss.rect.x, boss.rect.y - 8.0),
                        "5000",
                    );
                }
                self.phase = GamePhase::WalkingToRescue;
                self.phase_timer = 0.0;
                self.sound_events.push(SoundEvent::StageClear);
            }
        }

        if let Some(boss) = &mut self.boss
            && boss.defeated
        {
            boss.update(&self.level, dt);
        }
    }

    fn step_walking_to_rescue(&mut self, dt: f32) {
        self.level.update_effects(dt);
        if let Some(boss) = &mut self.boss {
            boss.update(&self.level, dt);
        }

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
        self.player.facing = Direction::Right;
        self.player.anim_timer += dt * 9.0;
        self.update_camera();

        let target_x = self
            .level
            .rescue_pos
            .map_or(self.level.pixel_width() - 48.0, |p| p.x - 18.0);
        if self.player.rect.right() >= target_x {
            let time_bonus = self.time_remaining.ceil() as u32 * 50;
            self.score += time_bonus;
            self.time_remaining = 0.0;
            self.player.vel = Vec2f::default();
            self.phase = if self.stage_id.is_final_castle() {
                GamePhase::WorldClear
            } else {
                GamePhase::CastleClear
            };
            self.phase_timer = 0.0;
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
            BlockHitOutcome::SpawnStar => {
                self.items.push(Item::spawn_star_from_block(tx, ty));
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
                    if enemy.is_fireball_immune() {
                        self.sound_events.push(SoundEvent::Bump);
                        break;
                    }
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
        let player_center = Vec2f::new(self.player.rect.center_x(), self.player.rect.center_y());
        for enemy in &mut self.enemies {
            if let Some(proj) = enemy.update(&self.level, player_center, dt) {
                self.enemy_projectiles.push(proj);
            }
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
                ItemKind::SuperStar => {
                    self.player.activate_star_power();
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
                    to_flip.push((
                        j,
                        shell_dir,
                        Vec2f::new(self.enemies[j].rect.x, self.enemies[j].rect.y),
                    ));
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
        let underwater = self.level.theme.is_underwater();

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

            if self.player.has_star_power() {
                self.enemies[idx].flip_kill(self.player.facing);
                self.score += 200;
                self.level
                    .add_floating_score(Vec2f::new(enemy_rect.x, enemy_rect.y - 6.0), "200");
                self.sound_events.push(SoundEvent::Kick);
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
            let is_stomp = self.enemies[idx].can_be_stomped(underwater)
                && player_falling
                && player_rect.bottom() <= stomp_cutoff + 4.0;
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
                self.load_stage(self.stage_id, PlayerSize::Small);
                self.phase = GamePhase::StageIntro;
                self.phase_timer = 0.0;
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
            self.player.rect.y =
                (self.player.rect.y + slide_speed * dt).min(base_top - self.player.rect.h);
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
