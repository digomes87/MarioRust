use crate::game::level::{FireBar, Level, TileKind};
use crate::game::types::{LEVEL_HEIGHT_TILES, StageId, StageTheme, TILE_SIZE, Vec2f};

const WORLD_1_4_WIDTH: usize = 152;
const GROUND_ROW: usize = 12;

pub fn build_world_1_4() -> Level {
    let mut level = Level::new(
        StageId::WORLD_1_4,
        StageTheme::Castle,
        WORLD_1_4_WIDTH,
        LEVEL_HEIGHT_TILES,
    );
    level.player_spawn = Vec2f::new(2.5 * TILE_SIZE, 8.0 * TILE_SIZE);
    level.has_flagpole = false;
    level.has_castle = false;

    for tx in 0..WORLD_1_4_WIDTH {
        level.set_tile(tx, 1, TileKind::HardBlock);
        level.set_tile(tx, 2, TileKind::HardBlock);
    }

    for tx in 0..16 {
        for ty in 10..LEVEL_HEIGHT_TILES {
            level.set_tile(tx, ty, TileKind::HardBlock);
        }
    }

    fill_lava(&mut level, 16..22);
    fill_floor(&mut level, 22..38, GROUND_ROW);
    fill_lava(&mut level, 38..43);
    fill_floor(&mut level, 43..64, GROUND_ROW);
    fill_lava(&mut level, 64..69);
    fill_floor(&mut level, 69..94, GROUND_ROW);
    fill_lava(&mut level, 94..98);
    fill_floor(&mut level, 98..112, GROUND_ROW);

    fill_lava(&mut level, 112..130);
    for tx in 114..128 {
        level.set_tile(tx, 10, TileKind::Bridge);
        level.bridge_tiles.push((tx, 10));
    }

    level.set_tile(128, 9, TileKind::Axe);
    level.axe_tile = Some((128, 9));

    for tx in 128..WORLD_1_4_WIDTH {
        for ty in 10..LEVEL_HEIGHT_TILES {
            level.set_tile(tx, ty, TileKind::HardBlock);
        }
    }
    for ty in 3..10 {
        level.set_tile(WORLD_1_4_WIDTH - 2, ty, TileKind::HardBlock);
    }

    level.set_tile(29, 8, TileKind::QuestionPowerUp);

    level.set_tile(28, 11, TileKind::HardBlock);
    level.fire_bars.push(FireBar::new(28, 11, 5, 1.8));

    level.set_tile(50, 9, TileKind::HardBlock);
    level.fire_bars.push(FireBar::new(50, 9, 5, -2.0));

    level.set_tile(60, 7, TileKind::HardBlock);
    level.fire_bars.push(FireBar::new(60, 7, 5, 2.1));

    for tx in 74..86 {
        level.set_tile(tx, 8, TileKind::HardBlock);
        level.set_tile(tx, 7, TileKind::Coin);
    }
    level.set_tile(80, 11, TileKind::HardBlock);
    level.fire_bars.push(FireBar::new(80, 11, 5, -1.9));

    level.set_tile(104, 8, TileKind::HardBlock);
    level.fire_bars.push(FireBar::new(104, 8, 5, 2.0));

    level.boss_spawn = Some(Vec2f::new(122.0 * TILE_SIZE, 8.0 * TILE_SIZE));
    level.rescue_pos = Some(Vec2f::new(140.0 * TILE_SIZE, 8.5 * TILE_SIZE));

    level
}

fn fill_floor(level: &mut Level, cols: std::ops::Range<usize>, top_row: usize) {
    for tx in cols {
        for ty in top_row..LEVEL_HEIGHT_TILES {
            level.set_tile(tx, ty, TileKind::HardBlock);
        }
    }
}

fn fill_lava(level: &mut Level, cols: std::ops::Range<usize>) {
    for tx in cols {
        level.set_tile(tx, 13, TileKind::Lava);
        level.set_tile(tx, 14, TileKind::Lava);
    }
}
