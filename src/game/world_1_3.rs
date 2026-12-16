use crate::game::level::{
    EnemySpawn, EnemySpawnKind, Level, MovingPlatform, SceneryKind, SceneryProp, TileKind,
};
use crate::game::types::{LEVEL_HEIGHT_TILES, StageId, StageTheme, TILE_SIZE, Vec2f};

const WORLD_1_3_WIDTH: usize = 166;
const GROUND_ROW: usize = 13;

pub fn build_world_1_3() -> Level {
    let mut level = Level::new(
        StageId::WORLD_1_3,
        StageTheme::Athletic,
        WORLD_1_3_WIDTH,
        LEVEL_HEIGHT_TILES,
    );
    level.player_spawn = Vec2f::new(2.5 * TILE_SIZE, 12.0 * TILE_SIZE);

    fill_ground(&mut level, 0..16);
    fill_ground(&mut level, 136..WORLD_1_3_WIDTH);

    place_treetop(&mut level, 18, 25, 11);
    place_treetop(&mut level, 23, 30, 8);
    for tx in 24..29 {
        level.set_tile(tx, 7, TileKind::Coin);
    }

    place_treetop(&mut level, 32, 39, 10);
    place_treetop(&mut level, 42, 49, 7);
    place_treetop(&mut level, 51, 59, 11);
    level.set_tile(55, 7, TileKind::QuestionPowerUp);

    level.moving_platforms.push(MovingPlatform::new(
        Vec2f::new(61.0 * TILE_SIZE, 10.0 * TILE_SIZE),
        Vec2f::new(61.0 * TILE_SIZE, 6.0 * TILE_SIZE),
        3.0 * TILE_SIZE,
        1.6,
        0.0,
    ));

    place_treetop(&mut level, 66, 75, 9);
    for tx in 68..73 {
        level.set_tile(tx, 8, TileKind::Coin);
    }

    place_treetop(&mut level, 78, 86, 6);
    place_treetop(&mut level, 84, 93, 11);

    level.moving_platforms.push(MovingPlatform::new(
        Vec2f::new(95.0 * TILE_SIZE, 9.0 * TILE_SIZE),
        Vec2f::new(102.0 * TILE_SIZE, 9.0 * TILE_SIZE),
        3.0 * TILE_SIZE,
        1.5,
        0.0,
    ));

    place_treetop(&mut level, 106, 114, 8);
    level.set_tile(110, 4, TileKind::QuestionCoin);
    for tx in 108..113 {
        level.set_tile(tx, 7, TileKind::Coin);
    }

    place_treetop(&mut level, 117, 125, 10);

    level.moving_platforms.push(MovingPlatform::new(
        Vec2f::new(127.0 * TILE_SIZE, 10.0 * TILE_SIZE),
        Vec2f::new(132.0 * TILE_SIZE, 7.0 * TILE_SIZE),
        3.0 * TILE_SIZE,
        1.4,
        0.5,
    ));

    for step in 0..6 {
        for h in 0..=step {
            level.set_tile(140 + step, GROUND_ROW - 1 - h, TileKind::HardBlock);
        }
    }

    level.flagpole_tile_x = 152;
    level.flagpole_top_y = 3;
    level.flagpole_bottom_y = 12;
    level.set_tile(152, 12, TileKind::HardBlock);
    level.set_tile(152, 3, TileKind::FlagpoleTop);
    for y in 4..12 {
        level.set_tile(152, y, TileKind::FlagpoleShaft);
    }

    level.castle_tile_x = 156;
    level.castle_door_x = 158.5 * TILE_SIZE;

    let spawns = [
        (EnemySpawnKind::Goomba, 22, 10),
        (EnemySpawnKind::Koopa, 35, 8),
        (EnemySpawnKind::Goomba, 45, 6),
        (EnemySpawnKind::Goomba, 54, 10),
        (EnemySpawnKind::Koopa, 71, 7),
        (EnemySpawnKind::Goomba, 81, 5),
        (EnemySpawnKind::Goomba, 88, 10),
        (EnemySpawnKind::Koopa, 110, 6),
        (EnemySpawnKind::Goomba, 121, 9),
    ];
    for (kind, tile_x, tile_y) in spawns {
        level.enemy_spawns.push(EnemySpawn {
            kind,
            tile_x,
            tile_y,
        });
    }

    for cycle in 0..4 {
        let base = (cycle * 40) as f32;
        level.scenery.push(SceneryProp {
            kind: SceneryKind::CloudSingle,
            tile_x: base + 6.0,
            tile_y: 2.0,
        });
        level.scenery.push(SceneryProp {
            kind: SceneryKind::CloudDouble,
            tile_x: base + 20.0,
            tile_y: 3.0,
        });
        level.scenery.push(SceneryProp {
            kind: SceneryKind::CloudTriple,
            tile_x: base + 31.0,
            tile_y: 2.0,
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

fn place_treetop(level: &mut Level, start_x: usize, end_x: usize, top_y: usize) {
    if end_x <= start_x {
        return;
    }
    level.set_tile(start_x, top_y, TileKind::TreetopLeft);
    for tx in (start_x + 1)..end_x {
        level.set_tile(tx, top_y, TileKind::TreetopMid);
    }
    level.set_tile(end_x, top_y, TileKind::TreetopRight);

    let trunk_left = start_x + 1;
    let trunk_right = end_x.saturating_sub(1);
    for tx in trunk_left..=trunk_right {
        for ty in (top_y + 1)..LEVEL_HEIGHT_TILES {
            if level.get_tile(tx as i32, ty as i32) == TileKind::Empty {
                level.set_tile(tx, ty, TileKind::TreeTrunk);
            }
        }
    }
}
