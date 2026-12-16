use crate::game::types::{TILE_SIZE, Vec2f};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileKind {
    Empty,
    Ground,
    Brick,
    QuestionCoin,
    QuestionPowerUp,
    QuestionMultiCoin(u8),
    UsedBlock,
    HardBlock,
    PipeTopLeft,
    PipeTopRight,
    PipeBodyLeft,
    PipeBodyRight,
    FlagpoleTop,
    FlagpoleShaft,
}

impl TileKind {
    pub fn is_solid(self) -> bool {
        !matches!(
            self,
            TileKind::Empty | TileKind::FlagpoleTop | TileKind::FlagpoleShaft
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemySpawnKind {
    Goomba,
    Koopa,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnemySpawn {
    pub kind: EnemySpawnKind,
    pub tile_x: usize,
    pub tile_y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneryKind {
    HillLarge,
    HillSmall,
    BushSingle,
    BushDouble,
    BushTriple,
    CloudSingle,
    CloudDouble,
    CloudTriple,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneryProp {
    pub kind: SceneryKind,
    pub tile_x: f32,
    pub tile_y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BumpAnim {
    pub tx: usize,
    pub ty: usize,
    pub timer: f32,
}

impl BumpAnim {
    pub const DURATION: f32 = 0.16;

    pub fn offset_y(&self) -> f32 {
        let progress = (self.timer / Self::DURATION).clamp(0.0, 1.0);
        let arc = (progress * std::f32::consts::PI).sin();
        -arc * 5.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrickShard {
    pub pos: Vec2f,
    pub vel: Vec2f,
    pub timer: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PopCoin {
    pub pos: Vec2f,
    pub vel_y: f32,
    pub timer: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FloatingScore {
    pub pos: Vec2f,
    pub text: String,
    pub timer: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockHitOutcome {
    None,
    Bumped,
    Broken,
    SpawnCoin,
    SpawnPowerUp,
}

#[derive(Debug, Clone)]
pub struct Level {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<TileKind>,
    pub enemy_spawns: Vec<EnemySpawn>,
    pub scenery: Vec<SceneryProp>,
    pub bumps: Vec<BumpAnim>,
    pub shards: Vec<BrickShard>,
    pub pop_coins: Vec<PopCoin>,
    pub floating_scores: Vec<FloatingScore>,
    pub player_spawn: Vec2f,
    pub flagpole_tile_x: usize,
    pub flagpole_top_y: usize,
    pub flagpole_bottom_y: usize,
    pub castle_tile_x: usize,
    pub castle_door_x: f32,
}

impl Level {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            tiles: vec![TileKind::Empty; width * height],
            enemy_spawns: Vec::new(),
            scenery: Vec::new(),
            bumps: Vec::new(),
            shards: Vec::new(),
            pop_coins: Vec::new(),
            floating_scores: Vec::new(),
            player_spawn: Vec2f::new(2.5 * TILE_SIZE, 12.0 * TILE_SIZE),
            flagpole_tile_x: 198,
            flagpole_top_y: 3,
            flagpole_bottom_y: 12,
            castle_tile_x: 202,
            castle_door_x: 204.5 * TILE_SIZE,
        }
    }

    pub fn pixel_width(&self) -> f32 {
        self.width as f32 * TILE_SIZE
    }

    pub fn pixel_height(&self) -> f32 {
        self.height as f32 * TILE_SIZE
    }

    pub fn get_tile(&self, tx: i32, ty: i32) -> TileKind {
        if tx < 0 || tx >= self.width as i32 {
            return TileKind::HardBlock;
        }
        if ty < 0 {
            return TileKind::Empty;
        }
        if ty >= self.height as i32 {
            return TileKind::Empty;
        }
        self.tiles[ty as usize * self.width + tx as usize]
    }

    pub fn set_tile(&mut self, tx: usize, ty: usize, kind: TileKind) {
        if tx < self.width && ty < self.height {
            self.tiles[ty * self.width + tx] = kind;
        }
    }

    pub fn is_solid(&self, tx: i32, ty: i32) -> bool {
        self.get_tile(tx, ty).is_solid()
    }

    pub fn bump_offset(&self, tx: usize, ty: usize) -> f32 {
        self.bumps
            .iter()
            .find(|b| b.tx == tx && b.ty == ty)
            .map_or(0.0, BumpAnim::offset_y)
    }

    pub fn hit_block(&mut self, tx: usize, ty: usize, is_super: bool) -> BlockHitOutcome {
        if tx >= self.width || ty >= self.height {
            return BlockHitOutcome::None;
        }
        let tile = self.tiles[ty * self.width + tx];
        match tile {
            TileKind::Brick => {
                if is_super {
                    self.set_tile(tx, ty, TileKind::Empty);
                    self.spawn_brick_shards(tx, ty);
                    return BlockHitOutcome::Broken;
                }
                self.trigger_bump(tx, ty);
                BlockHitOutcome::Bumped
            }
            TileKind::QuestionCoin => {
                self.set_tile(tx, ty, TileKind::UsedBlock);
                self.trigger_bump(tx, ty);
                self.spawn_pop_coin(tx, ty);
                BlockHitOutcome::SpawnCoin
            }
            TileKind::QuestionPowerUp => {
                self.set_tile(tx, ty, TileKind::UsedBlock);
                self.trigger_bump(tx, ty);
                BlockHitOutcome::SpawnPowerUp
            }
            TileKind::QuestionMultiCoin(remaining) => {
                let next = if remaining <= 1 {
                    TileKind::UsedBlock
                } else {
                    TileKind::QuestionMultiCoin(remaining - 1)
                };
                self.set_tile(tx, ty, next);
                self.trigger_bump(tx, ty);
                self.spawn_pop_coin(tx, ty);
                BlockHitOutcome::SpawnCoin
            }
            _ => BlockHitOutcome::None,
        }
    }

    pub fn add_floating_score(&mut self, pos: Vec2f, text: impl Into<String>) {
        self.floating_scores.push(FloatingScore {
            pos,
            text: text.into(),
            timer: 0.75,
        });
    }

    pub fn update_effects(&mut self, dt: f32) {
        for bump in &mut self.bumps {
            bump.timer += dt;
        }
        self.bumps.retain(|b| b.timer < BumpAnim::DURATION);

        for shard in &mut self.shards {
            shard.vel.y += 720.0 * dt;
            shard.pos.x += shard.vel.x * dt;
            shard.pos.y += shard.vel.y * dt;
            shard.timer -= dt;
        }
        self.shards.retain(|s| s.timer > 0.0);

        for coin in &mut self.pop_coins {
            coin.vel_y += 680.0 * dt;
            coin.pos.y += coin.vel_y * dt;
            coin.timer -= dt;
        }
        self.pop_coins.retain(|c| c.timer > 0.0);

        for score in &mut self.floating_scores {
            score.pos.y -= 28.0 * dt;
            score.timer -= dt;
        }
        self.floating_scores.retain(|s| s.timer > 0.0);
    }

    fn trigger_bump(&mut self, tx: usize, ty: usize) {
        self.bumps.retain(|b| !(b.tx == tx && b.ty == ty));
        self.bumps.push(BumpAnim {
            tx,
            ty,
            timer: 0.0,
        });
    }

    fn spawn_brick_shards(&mut self, tx: usize, ty: usize) {
        let cx = (tx as f32 + 0.5) * TILE_SIZE;
        let cy = (ty as f32 + 0.5) * TILE_SIZE;
        let impulses = [
            Vec2f::new(-55.0, -210.0),
            Vec2f::new(55.0, -210.0),
            Vec2f::new(-42.0, -140.0),
            Vec2f::new(42.0, -140.0),
        ];
        for vel in impulses {
            self.shards.push(BrickShard {
                pos: Vec2f::new(cx, cy),
                vel,
                timer: 0.9,
            });
        }
    }

    fn spawn_pop_coin(&mut self, tx: usize, ty: usize) {
        let cx = tx as f32 * TILE_SIZE + 3.0;
        let cy = (ty as f32 - 0.8) * TILE_SIZE;
        self.pop_coins.push(PopCoin {
            pos: Vec2f::new(cx, cy),
            vel_y: -190.0,
            timer: 0.45,
        });
    }
}
