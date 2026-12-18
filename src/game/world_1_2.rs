use crate::game::level::{EnemySpawn, EnemySpawnKind, Level, MovingPlatform, TileKind};
use crate::game::types::{LEVEL_HEIGHT_TILES, StageId, StageTheme, TILE_SIZE, Vec2f};

const WORLD_1_2_WIDTH: usize = 186;
const GROUND_ROW: usize = 13;

pub fn build_world_1_2() -> Level {
    let mut level = Level::new(
        StageId::WORLD_1_2,
        StageTheme::Underground,
        WORLD_1_2_WIDTH,
        LEVEL_HEIGHT_TILES,
    );
    level.player_spawn = Vec2f::new(2.5 * TILE_SIZE, 11.0 * TILE_SIZE);

    fill_ground(&mut level, 0..80);
    fill_ground(&mut level, 83..122);
    fill_ground(&mut level, 125..138);
    fill_ground(&mut level, 146..154);
    fill_ground(&mut level, 162..WORLD_1_2_WIDTH);

    for tx in 6..160 {
        level.set_tile(tx, 1, TileKind::Brick);
    }

    level.set_tile(10, 9, TileKind::QuestionPowerUp);
    level.set_tile(11, 9, TileKind::QuestionCoin);
    level.set_tile(12, 9, TileKind::QuestionCoin);
    level.set_tile(13, 9, TileKind::QuestionCoin);
    level.set_tile(14, 9, TileKind::QuestionCoin);

    place_pillar(&mut level, 17, 1);
    place_pillar(&mut level, 19, 2);
    place_pillar(&mut level, 21, 3);
    place_pillar(&mut level, 23, 4);
    place_pillar(&mut level, 25, 4);
    place_pillar(&mut level, 27, 3);
    place_pillar(&mut level, 29, 2);

    for tx in 38..46 {
        level.set_tile(tx, 9, TileKind::Brick);
        level.set_tile(tx, 8, TileKind::Coin);
    }
    level.set_tile(42, 5, TileKind::QuestionPowerUp);

    for tx in 50..60 {
        level.set_tile(tx, 5, TileKind::Brick);
    }
    for tx in 52..58 {
        level.set_tile(tx, 9, TileKind::Brick);
    }
    level.set_tile(54, 4, TileKind::Coin);
    level.set_tile(55, 4, TileKind::Coin);
    level.set_tile(56, 4, TileKind::Coin);

    for tx in 66..74 {
        level.set_tile(tx, 9, TileKind::Brick);
    }
    level.set_tile(69, 9, TileKind::QuestionMultiCoin(5));

    for tx in 85..92 {
        level.set_tile(tx, 8, TileKind::Brick);
        level.set_tile(tx, 7, TileKind::Coin);
    }

    place_pipe(&mut level, 102, 3);
    place_pipe(&mut level, 108, 4);
    place_pipe(&mut level, 114, 2);

    for tx in 126..134 {
        level.set_tile(tx, 9, TileKind::Brick);
    }
    level.set_tile(130, 9, TileKind::QuestionPowerUp);

    level.moving_platforms.push(MovingPlatform::new(
        Vec2f::new(140.0 * TILE_SIZE, 12.0 * TILE_SIZE),
        Vec2f::new(140.0 * TILE_SIZE, 5.0 * TILE_SIZE),
        3.0 * TILE_SIZE,
        1.4,
        0.0,
    ));
    level.moving_platforms.push(MovingPlatform::new(
        Vec2f::new(156.0 * TILE_SIZE, 5.0 * TILE_SIZE),
        Vec2f::new(156.0 * TILE_SIZE, 12.0 * TILE_SIZE),
        3.0 * TILE_SIZE,
        1.5,
        1.2,
    ));

    for step in 0..4 {
        for h in 0..=step {
            level.set_tile(164 + step, GROUND_ROW - 1 - h, TileKind::HardBlock);
        }
    }

    level.flagpole_tile_x = 172;
    level.flagpole_top_y = 3;
    level.flagpole_bottom_y = 12;
    level.set_tile(172, 12, TileKind::HardBlock);
    level.set_tile(172, 3, TileKind::FlagpoleTop);
    for y in 4..12 {
        level.set_tile(172, y, TileKind::FlagpoleShaft);
    }

    level.castle_tile_x = 176;
    level.castle_door_x = 178.5 * TILE_SIZE;

    let spawns = [
        (EnemySpawnKind::Goomba, 15, 12),
        (EnemySpawnKind::Goomba, 16, 12),
        (EnemySpawnKind::Goomba, 33, 12),
        (EnemySpawnKind::Koopa, 45, 11),
        (EnemySpawnKind::Goomba, 62, 12),
        (EnemySpawnKind::Goomba, 64, 12),
        (EnemySpawnKind::Koopa, 74, 11),
        (EnemySpawnKind::Goomba, 96, 12),
        (EnemySpawnKind::Goomba, 98, 12),
        (EnemySpawnKind::Goomba, 130, 12),
        (EnemySpawnKind::Koopa, 149, 11),
    ];
    for (kind, tile_x, tile_y) in spawns {
        level.enemy_spawns.push(EnemySpawn {
            kind,
            tile_x,
            tile_y,
        });
    }

    level
}

fn fill_ground(level: &mut Level, cols: std::ops::Range<usize>) {
    for tx in cols {
        level.set_tile(tx, GROUND_ROW, TileKind::Ground);
        level.set_tile(tx, GROUND_ROW + 1, TileKind::Ground);
    }
}

fn place_pillar(level: &mut Level, tx: usize, height: usize) {
    for h in 0..height {
        level.set_tile(tx, GROUND_ROW - 1 - h, TileKind::HardBlock);
    }
}

fn place_pipe(level: &mut Level, left_x: usize, height: usize) {
    let top_y = GROUND_ROW - height;
    level.set_tile(left_x, top_y, TileKind::PipeTopLeft);
    level.set_tile(left_x + 1, top_y, TileKind::PipeTopRight);
    for y in (top_y + 1)..GROUND_ROW {
        level.set_tile(left_x, y, TileKind::PipeBodyLeft);
        level.set_tile(left_x + 1, y, TileKind::PipeBodyRight);
    }
}
