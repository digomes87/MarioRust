use crate::game::level::{EnemySpawnKind, Level, TileKind};
use crate::game::level_builder::LevelBuilder;
use crate::game::types::{StageId, StageTheme};

pub fn build_world_6(stage: u8) -> Level {
    match stage {
        1 => build_6_1(),
        2 => build_6_2(),
        3 => build_6_3(),
        _ => build_6_4(),
    }
}

fn build_6_1() -> Level {
    let mut b = LevelBuilder::new(StageId::new(6, 1), StageTheme::Night, 192);
    b.ground(0..54)
        .ground(58..112)
        .ground(116..192)
        .sky_clouds_scenery()
        .tile(16, 9, TileKind::QuestionPowerUp)
        .stairs_up(24, 4)
        .stairs_down(30, 4)
        .cannon(44, 2)
        .row(64..74, 9, TileKind::Brick)
        .tile(69, 9, TileKind::QuestionPowerUp)
        .pipe(82, 4, true)
        .cannon(98, 3)
        .row(124..134, 8, TileKind::Brick)
        .row(126..132, 7, TileKind::Coin)
        .cannon(146, 2)
        .stairs_up(162, 8)
        .flagpole_and_castle(178)
        .enemy(EnemySpawnKind::Spiny, 22, 12)
        .enemy(EnemySpawnKind::Spiny, 38, 12)
        .enemy(EnemySpawnKind::Paratroopa, 70, 7)
        .enemy(EnemySpawnKind::Spiny, 92, 12)
        .enemy(EnemySpawnKind::Spiny, 132, 12)
        .enemy(EnemySpawnKind::Paratroopa, 152, 8);
    b.build()
}

fn build_6_2() -> Level {
    let mut b = LevelBuilder::new(StageId::new(6, 2), StageTheme::Overworld, 196);
    b.ground(0..74)
        .ground(78..134)
        .ground(138..196)
        .standard_overworld_scenery()
        .tile(14, 9, TileKind::QuestionPowerUp)
        .pipe(22, 2, true)
        .pipe(32, 3, true)
        .pipe(42, 4, true)
        .pipe(54, 3, true)
        .pipe(66, 2, true)
        .row(84..94, 9, TileKind::Brick)
        .tile(89, 5, TileKind::QuestionPowerUp)
        .pipe(100, 4, true)
        .pipe(112, 3, true)
        .pipe(124, 4, true)
        .pipe(146, 3, true)
        .pipe(156, 2, true)
        .stairs_up(166, 8)
        .flagpole_and_castle(182)
        .enemy(EnemySpawnKind::BuzzyBeetle, 28, 12)
        .enemy(EnemySpawnKind::Koopa, 48, 11)
        .enemy(EnemySpawnKind::BuzzyBeetle, 88, 12)
        .enemy(EnemySpawnKind::Paratroopa, 108, 8)
        .enemy(EnemySpawnKind::BuzzyBeetle, 142, 12)
        .enemy(EnemySpawnKind::Koopa, 162, 11);
    b.build()
}

fn build_6_3() -> Level {
    let mut b = LevelBuilder::new(StageId::new(6, 3), StageTheme::Night, 178);
    b.ground(0..16)
        .ground(146..178)
        .sky_clouds_scenery()
        .treetop(18, 25, 10)
        .moving_platform((28.0, 10.0), (35.0, 7.0), 3.0, 2.0, 0.0)
        .treetop(39, 47, 8)
        .tile(43, 4, TileKind::QuestionPowerUp)
        .moving_platform((50.0, 8.0), (58.0, 11.0), 3.0, 2.1, 0.5)
        .treetop(62, 71, 9)
        .row(64..69, 8, TileKind::Coin)
        .moving_platform((74.0, 9.0), (82.0, 6.0), 3.0, 2.1, 1.0)
        .treetop(86, 95, 7)
        .treetop(99, 109, 10)
        .moving_platform((112.0, 10.0), (120.0, 7.0), 3.0, 2.2, 0.2)
        .treetop(124, 134, 8)
        .moving_platform((136.0, 8.0), (142.0, 10.0), 3.0, 2.0, 0.7)
        .stairs_up(150, 6)
        .flagpole_and_castle(164)
        .enemy(EnemySpawnKind::Paratroopa, 42, 6)
        .enemy(EnemySpawnKind::Koopa, 66, 7)
        .enemy(EnemySpawnKind::Paratroopa, 90, 5)
        .enemy(EnemySpawnKind::BuzzyBeetle, 104, 9)
        .enemy(EnemySpawnKind::Paratroopa, 128, 6);
    b.build()
}

fn build_6_4() -> Level {
    let mut b = LevelBuilder::new(StageId::new(6, 4), StageTheme::Castle, 162);
    b.fill_rect(0..162, 1..3, TileKind::HardBlock)
        .fill_rect(0..16, 10..15, TileKind::HardBlock)
        .lava(16..24)
        .fill_rect(24..48, 11..15, TileKind::HardBlock)
        .tile(30, 7, TileKind::QuestionPowerUp)
        .fire_bar(34, 10, 6, 2.7)
        .fire_bar(44, 7, 6, -2.7)
        .lava(48..58)
        .moving_platform((50.0, 10.0), (54.0, 10.0), 3.0, 2.1, 0.0)
        .fill_rect(58..88, 11..15, TileKind::HardBlock)
        .fire_bar(68, 10, 6, 2.8)
        .fire_bar(80, 7, 6, -2.8)
        .lava(88..94)
        .fill_rect(94..116, 11..15, TileKind::HardBlock)
        .fire_bar(106, 10, 6, 2.9)
        .castle_bowser_finale(120, 14);
    b.build()
}
