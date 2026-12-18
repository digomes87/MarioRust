use std::ops::Range;

use crate::game::level::{
    CannonSpawner, EnemySpawn, EnemySpawnKind, FireBar, Level, MovingPlatform, SceneryKind,
    SceneryProp, TileKind,
};
use crate::game::types::{LEVEL_HEIGHT_TILES, StageId, StageTheme, TILE_SIZE, Vec2f};

pub const GROUND_ROW: usize = 13;

pub struct LevelBuilder {
    level: Level,
}

impl LevelBuilder {
    pub fn new(stage_id: StageId, theme: StageTheme, width: usize) -> Self {
        let mut level = Level::new(stage_id, theme, width, LEVEL_HEIGHT_TILES);
        if theme == StageTheme::Castle {
            level.has_flagpole = false;
            level.has_castle = false;
            level.player_spawn = Vec2f::new(2.5 * TILE_SIZE, 8.0 * TILE_SIZE);
        } else if theme == StageTheme::Underwater {
            level.player_spawn = Vec2f::new(2.5 * TILE_SIZE, 6.0 * TILE_SIZE);
        }
        Self { level }
    }

    pub fn ground(&mut self, cols: Range<usize>) -> &mut Self {
        for tx in cols {
            self.level.set_tile(tx, GROUND_ROW, TileKind::Ground);
            self.level.set_tile(tx, GROUND_ROW + 1, TileKind::Ground);
        }
        self
    }

    pub fn ceiling(&mut self, cols: Range<usize>, row: usize, kind: TileKind) -> &mut Self {
        for tx in cols {
            self.level.set_tile(tx, row, kind);
        }
        self
    }

    pub fn fill_rect(&mut self, cols: Range<usize>, rows: Range<usize>, kind: TileKind) -> &mut Self {
        for tx in cols {
            for ty in rows.clone() {
                self.level.set_tile(tx, ty, kind);
            }
        }
        self
    }

    pub fn tile(&mut self, tx: usize, ty: usize, kind: TileKind) -> &mut Self {
        self.level.set_tile(tx, ty, kind);
        self
    }

    pub fn row(&mut self, cols: Range<usize>, ty: usize, kind: TileKind) -> &mut Self {
        for tx in cols {
            self.level.set_tile(tx, ty, kind);
        }
        self
    }

    pub fn pipe(&mut self, left_x: usize, height: usize, with_piranha: bool) -> &mut Self {
        let top_y = GROUND_ROW - height;
        self.level.set_tile(left_x, top_y, TileKind::PipeTopLeft);
        self.level
            .set_tile(left_x + 1, top_y, TileKind::PipeTopRight);
        for y in (top_y + 1)..GROUND_ROW {
            self.level.set_tile(left_x, y, TileKind::PipeBodyLeft);
            self.level.set_tile(left_x + 1, y, TileKind::PipeBodyRight);
        }
        if with_piranha {
            self.enemy(EnemySpawnKind::PiranhaPlant, left_x, top_y);
        }
        self
    }

    pub fn cannon(&mut self, tx: usize, height: usize) -> &mut Self {
        let top_y = GROUND_ROW - height;
        self.level.set_tile(tx, top_y, TileKind::Cannon);
        for y in (top_y + 1)..GROUND_ROW {
            self.level.set_tile(tx, y, TileKind::HardBlock);
        }
        self.level.cannons.push(CannonSpawner::new(tx, top_y));
        self
    }

    pub fn coral(&mut self, tx: usize, height: usize) -> &mut Self {
        for h in 0..height {
            self.level.set_tile(tx, GROUND_ROW - 1 - h, TileKind::Coral);
        }
        self
    }

    pub fn stairs_up(&mut self, start_x: usize, steps: usize) -> &mut Self {
        for step in 0..steps {
            for h in 0..=step {
                self.level
                    .set_tile(start_x + step, GROUND_ROW - 1 - h, TileKind::HardBlock);
            }
        }
        self
    }

    pub fn stairs_down(&mut self, start_x: usize, steps: usize) -> &mut Self {
        for step in 0..steps {
            let height = steps - step;
            for h in 0..height {
                self.level
                    .set_tile(start_x + step, GROUND_ROW - 1 - h, TileKind::HardBlock);
            }
        }
        self
    }

    pub fn treetop(&mut self, start_x: usize, end_x: usize, top_y: usize) -> &mut Self {
        if end_x <= start_x {
            return self;
        }
        self.level.set_tile(start_x, top_y, TileKind::TreetopLeft);
        for tx in (start_x + 1)..end_x {
            self.level.set_tile(tx, top_y, TileKind::TreetopMid);
        }
        self.level.set_tile(end_x, top_y, TileKind::TreetopRight);
        for tx in (start_x + 1)..=(end_x.saturating_sub(1)) {
            for ty in (top_y + 1)..LEVEL_HEIGHT_TILES {
                if self.level.get_tile(tx as i32, ty as i32) == TileKind::Empty {
                    self.level.set_tile(tx, ty, TileKind::TreeTrunk);
                }
            }
        }
        self
    }

    pub fn lava(&mut self, cols: Range<usize>) -> &mut Self {
        self.fill_rect(cols, 13..15, TileKind::Lava)
    }

    pub fn moving_platform(
        &mut self,
        start: (f32, f32),
        end: (f32, f32),
        width_tiles: f32,
        speed: f32,
        phase: f32,
    ) -> &mut Self {
        self.level.moving_platforms.push(MovingPlatform::new(
            Vec2f::new(start.0 * TILE_SIZE, start.1 * TILE_SIZE),
            Vec2f::new(end.0 * TILE_SIZE, end.1 * TILE_SIZE),
            width_tiles * TILE_SIZE,
            speed,
            phase,
        ));
        self
    }

    pub fn fire_bar(&mut self, tx: usize, ty: usize, segments: usize, speed: f32) -> &mut Self {
        self.level.set_tile(tx, ty, TileKind::HardBlock);
        self.level
            .fire_bars
            .push(FireBar::new(tx, ty, segments, speed));
        self
    }

    pub fn enemy(&mut self, kind: EnemySpawnKind, tile_x: usize, tile_y: usize) -> &mut Self {
        self.level.enemy_spawns.push(EnemySpawn {
            kind,
            tile_x,
            tile_y,
        });
        self
    }

    pub fn flagpole_and_castle(&mut self, pole_x: usize) -> &mut Self {
        self.level.has_flagpole = true;
        self.level.has_castle = true;
        self.level.flagpole_tile_x = pole_x;
        self.level.flagpole_top_y = 3;
        self.level.flagpole_bottom_y = 12;
        self.level.set_tile(pole_x, 12, TileKind::HardBlock);
        self.level.set_tile(pole_x, 3, TileKind::FlagpoleTop);
        for y in 4..12 {
            self.level.set_tile(pole_x, y, TileKind::FlagpoleShaft);
        }
        self.level.castle_tile_x = pole_x + 4;
        self.level.castle_door_x = (pole_x as f32 + 6.5) * TILE_SIZE;
        self
    }

    pub fn castle_bowser_finale(&mut self, bridge_start: usize, bridge_len: usize) -> &mut Self {
        let bridge_end = bridge_start + bridge_len;
        let axe_x = bridge_end;
        let width = self.level.width;

        self.lava((bridge_start - 2)..(bridge_end + 2));
        for tx in bridge_start..bridge_end {
            self.level.set_tile(tx, 10, TileKind::Bridge);
            self.level.bridge_tiles.push((tx, 10));
        }
        self.level.set_tile(axe_x, 9, TileKind::Axe);
        self.level.axe_tile = Some((axe_x, 9));

        self.fill_rect(axe_x..width, 10..LEVEL_HEIGHT_TILES, TileKind::HardBlock);
        self.fill_rect((width - 2)..(width - 1), 3..10, TileKind::HardBlock);

        let boss_x = (bridge_start + bridge_len / 2 + 1) as f32 * TILE_SIZE;
        self.level.boss_spawn = Some(Vec2f::new(boss_x, 8.0 * TILE_SIZE));
        self.level.rescue_pos = Some(Vec2f::new((axe_x + 11) as f32 * TILE_SIZE, 8.5 * TILE_SIZE));
        self
    }

    pub fn standard_overworld_scenery(&mut self) -> &mut Self {
        let cycles = (self.level.width / 44) + 1;
        for cycle in 0..cycles {
            let base = (cycle * 44) as f32;
            self.level.scenery.push(SceneryProp {
                kind: SceneryKind::HillLarge,
                tile_x: base,
                tile_y: 13.0,
            });
            self.level.scenery.push(SceneryProp {
                kind: SceneryKind::BushDouble,
                tile_x: base + 12.0,
                tile_y: 13.0,
            });
            self.level.scenery.push(SceneryProp {
                kind: SceneryKind::HillSmall,
                tile_x: base + 18.0,
                tile_y: 13.0,
            });
            self.level.scenery.push(SceneryProp {
                kind: SceneryKind::CloudSingle,
                tile_x: base + 7.0,
                tile_y: 2.5,
            });
            self.level.scenery.push(SceneryProp {
                kind: SceneryKind::CloudDouble,
                tile_x: base + 24.0,
                tile_y: 2.0,
            });
        }
        self
    }

    pub fn sky_clouds_scenery(&mut self) -> &mut Self {
        let cycles = (self.level.width / 36) + 1;
        for cycle in 0..cycles {
            let base = (cycle * 36) as f32;
            self.level.scenery.push(SceneryProp {
                kind: SceneryKind::CloudSingle,
                tile_x: base + 5.0,
                tile_y: 2.0,
            });
            self.level.scenery.push(SceneryProp {
                kind: SceneryKind::CloudTriple,
                tile_x: base + 18.0,
                tile_y: 3.0,
            });
        }
        self
    }

    pub fn low_gravity(&mut self, enabled: bool) -> &mut Self {
        self.level.low_gravity = enabled;
        self
    }

    pub fn spring(&mut self, tx: usize, ty: usize) -> &mut Self {
        self.level.set_tile(tx, ty, TileKind::Spring);
        self
    }

    pub fn ice_row(&mut self, cols: Range<usize>, ty: usize) -> &mut Self {
        self.row(cols, ty, TileKind::Ice)
    }

    pub fn build(self) -> Level {
        self.level
    }
}
