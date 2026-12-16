use crate::game::level::{EnemySpawn, EnemySpawnKind, Level, SceneryKind, SceneryProp, TileKind};
use crate::game::types::{LEVEL_HEIGHT_TILES, StageId, StageTheme, TILE_SIZE, Vec2f};

const WORLD_1_1_WIDTH: usize = 212;
const GROUND_TOP_ROW: usize = 13;

pub fn build_world_1_1() -> Level {
    let mut level = Level::new(
        StageId::WORLD_1_1,
        StageTheme::Overworld,
        WORLD_1_1_WIDTH,
        LEVEL_HEIGHT_TILES,
    );
    level.player_spawn = Vec2f::new(2.5 * TILE_SIZE, 12.0 * TILE_SIZE);

    fill_ground(&mut level, 0..69);
    fill_ground(&mut level, 71..86);
    fill_ground(&mut level, 89..153);
    fill_ground(&mut level, 155..WORLD_1_1_WIDTH);

    build_section_1_blocks(&mut level);
    build_section_2_blocks(&mut level);
    build_section_3_blocks(&mut level);
    build_stairs_and_finale(&mut level);
    populate_enemies(&mut level);
    populate_scenery(&mut level);

    level
}

fn fill_ground(level: &mut Level, cols: std::ops::Range<usize>) {
    for tx in cols {
        level.set_tile(tx, GROUND_TOP_ROW, TileKind::Ground);
        level.set_tile(tx, GROUND_TOP_ROW + 1, TileKind::Ground);
    }
}

fn place_pipe(level: &mut Level, left_x: usize, height: usize) {
    let top_y = GROUND_TOP_ROW - height;
    level.set_tile(left_x, top_y, TileKind::PipeTopLeft);
    level.set_tile(left_x + 1, top_y, TileKind::PipeTopRight);
    for y in (top_y + 1)..GROUND_TOP_ROW {
        level.set_tile(left_x, y, TileKind::PipeBodyLeft);
        level.set_tile(left_x + 1, y, TileKind::PipeBodyRight);
    }
}

fn place_brick_row(level: &mut Level, cols: std::ops::Range<usize>, y: usize) {
    for tx in cols {
        level.set_tile(tx, y, TileKind::Brick);
    }
}

fn place_ascending_stairs(level: &mut Level, start_x: usize, steps: usize) {
    for step in 0..steps {
        let tx = start_x + step;
        let height = step + 1;
        for h in 0..height {
            level.set_tile(tx, GROUND_TOP_ROW - 1 - h, TileKind::HardBlock);
        }
    }
}

fn place_descending_stairs(level: &mut Level, start_x: usize, steps: usize) {
    for step in 0..steps {
        let tx = start_x + step;
        let height = steps - step;
        for h in 0..height {
            level.set_tile(tx, GROUND_TOP_ROW - 1 - h, TileKind::HardBlock);
        }
    }
}

fn build_section_1_blocks(level: &mut Level) {
    level.set_tile(16, 9, TileKind::QuestionCoin);

    level.set_tile(20, 9, TileKind::Brick);
    level.set_tile(21, 9, TileKind::QuestionPowerUp);
    level.set_tile(22, 9, TileKind::Brick);
    level.set_tile(23, 9, TileKind::QuestionCoin);
    level.set_tile(24, 9, TileKind::Brick);
    level.set_tile(22, 5, TileKind::QuestionCoin);

    place_pipe(level, 28, 2);
    place_pipe(level, 38, 3);
    place_pipe(level, 46, 4);
    place_pipe(level, 57, 4);
}

fn build_section_2_blocks(level: &mut Level) {
    level.set_tile(77, 9, TileKind::Brick);
    level.set_tile(78, 9, TileKind::QuestionPowerUp);
    level.set_tile(79, 9, TileKind::Brick);

    place_brick_row(level, 80..88, 5);
}

fn build_section_3_blocks(level: &mut Level) {
    place_brick_row(level, 91..94, 5);
    level.set_tile(94, 5, TileKind::QuestionCoin);
    level.set_tile(94, 9, TileKind::QuestionMultiCoin(5));

    level.set_tile(100, 9, TileKind::Brick);
    level.set_tile(101, 9, TileKind::Brick);

    level.set_tile(106, 9, TileKind::QuestionCoin);
    level.set_tile(109, 9, TileKind::QuestionCoin);
    level.set_tile(112, 9, TileKind::QuestionCoin);
    level.set_tile(109, 5, TileKind::QuestionPowerUp);

    level.set_tile(118, 9, TileKind::Brick);
    place_brick_row(level, 121..124, 5);

    level.set_tile(128, 5, TileKind::Brick);
    level.set_tile(129, 5, TileKind::QuestionCoin);
    level.set_tile(130, 5, TileKind::QuestionCoin);
    level.set_tile(131, 5, TileKind::Brick);
    level.set_tile(129, 9, TileKind::Brick);
    level.set_tile(130, 9, TileKind::Brick);
}

fn build_stairs_and_finale(level: &mut Level) {
    place_ascending_stairs(level, 134, 4);
    place_descending_stairs(level, 140, 4);

    place_ascending_stairs(level, 148, 4);
    for h in 0..4 {
        level.set_tile(152, GROUND_TOP_ROW - 1 - h, TileKind::HardBlock);
    }
    place_descending_stairs(level, 155, 4);

    place_pipe(level, 163, 2);

    level.set_tile(168, 9, TileKind::Brick);
    level.set_tile(169, 9, TileKind::Brick);
    level.set_tile(170, 9, TileKind::QuestionCoin);
    level.set_tile(171, 9, TileKind::Brick);

    place_pipe(level, 179, 2);

    place_ascending_stairs(level, 181, 8);
    for h in 0..8 {
        level.set_tile(189, GROUND_TOP_ROW - 1 - h, TileKind::HardBlock);
    }

    level.flagpole_tile_x = 198;
    level.flagpole_top_y = 3;
    level.flagpole_bottom_y = 12;
    level.set_tile(198, 12, TileKind::HardBlock);
    level.set_tile(198, 3, TileKind::FlagpoleTop);
    for y in 4..12 {
        level.set_tile(198, y, TileKind::FlagpoleShaft);
    }

    level.castle_tile_x = 202;
    level.castle_door_x = 204.5 * TILE_SIZE;
}

fn populate_enemies(level: &mut Level) {
    let spawns = [
        (EnemySpawnKind::Goomba, 22, 12),
        (EnemySpawnKind::Goomba, 40, 12),
        (EnemySpawnKind::Goomba, 51, 12),
        (EnemySpawnKind::Goomba, 52, 12),
        (EnemySpawnKind::Goomba, 80, 4),
        (EnemySpawnKind::Goomba, 82, 4),
        (EnemySpawnKind::Goomba, 97, 12),
        (EnemySpawnKind::Goomba, 98, 12),
        (EnemySpawnKind::Koopa, 107, 11),
        (EnemySpawnKind::Goomba, 114, 12),
        (EnemySpawnKind::Goomba, 115, 12),
        (EnemySpawnKind::Goomba, 124, 12),
        (EnemySpawnKind::Goomba, 125, 12),
        (EnemySpawnKind::Goomba, 128, 12),
        (EnemySpawnKind::Goomba, 129, 12),
        (EnemySpawnKind::Goomba, 174, 12),
        (EnemySpawnKind::Goomba, 175, 12),
    ];

    for (kind, tile_x, tile_y) in spawns {
        level.enemy_spawns.push(EnemySpawn {
            kind,
            tile_x,
            tile_y,
        });
    }
}

fn populate_scenery(level: &mut Level) {
    for cycle in 0..5 {
        let base = (cycle * 48) as f32;
        level.scenery.push(SceneryProp {
            kind: SceneryKind::HillLarge,
            tile_x: base,
            tile_y: 13.0,
        });
        level.scenery.push(SceneryProp {
            kind: SceneryKind::BushTriple,
            tile_x: base + 11.5,
            tile_y: 13.0,
        });
        level.scenery.push(SceneryProp {
            kind: SceneryKind::HillSmall,
            tile_x: base + 16.0,
            tile_y: 13.0,
        });
        level.scenery.push(SceneryProp {
            kind: SceneryKind::BushSingle,
            tile_x: base + 23.5,
            tile_y: 13.0,
        });
        level.scenery.push(SceneryProp {
            kind: SceneryKind::BushDouble,
            tile_x: base + 41.5,
            tile_y: 13.0,
        });

        level.scenery.push(SceneryProp {
            kind: SceneryKind::CloudSingle,
            tile_x: base + 8.5,
            tile_y: 3.0,
        });
        level.scenery.push(SceneryProp {
            kind: SceneryKind::CloudSingle,
            tile_x: base + 19.5,
            tile_y: 2.0,
        });
        level.scenery.push(SceneryProp {
            kind: SceneryKind::CloudTriple,
            tile_x: base + 27.5,
            tile_y: 3.0,
        });
        level.scenery.push(SceneryProp {
            kind: SceneryKind::CloudDouble,
            tile_x: base + 36.5,
            tile_y: 2.0,
        });
    }
}
