use crate::game::level::{EnemySpawnKind, Level, TileKind};
use crate::game::level_builder::LevelBuilder;
use crate::game::types::{StageId, StageTheme};

pub fn build_world_4(stage: u8) -> Level {
    match stage {
        1 => build_4_1(),
        2 => build_4_2(),
        3 => build_4_3(),
        _ => build_4_4(),
    }
}

fn build_4_1() -> Level {
    let mut b = LevelBuilder::new(StageId::new(4, 1), StageTheme::Overworld, 192);
    b.ground(0..60)
        .ground(64..122)
        .ground(126..192)
        .standard_overworld_scenery()
        .tile(16, 9, TileKind::QuestionPowerUp)
        .row(22..28, 9, TileKind::Brick)
        .pipe(34, 3, true)
        .row(44..52, 8, TileKind::Brick)
        .row(45..51, 7, TileKind::Coin)
        .pipe(70, 4, true)
        .tile(82, 9, TileKind::QuestionPowerUp)
        .row(88..96, 9, TileKind::Brick)
        .pipe(106, 3, true)
        .pipe(134, 4, true)
        .row(144..152, 9, TileKind::Brick)
        .tile(148, 9, TileKind::QuestionMultiCoin(5))
        .stairs_up(162, 8)
        .flagpole_and_castle(178)
        .enemy(EnemySpawnKind::Spiny, 26, 12)
        .enemy(EnemySpawnKind::Spiny, 46, 12)
        .enemy(EnemySpawnKind::Spiny, 76, 12)
        .enemy(EnemySpawnKind::Spiny, 94, 12)
        .enemy(EnemySpawnKind::Paratroopa, 114, 8)
        .enemy(EnemySpawnKind::Spiny, 140, 12)
        .enemy(EnemySpawnKind::Spiny, 154, 12);
    b.build()
}

fn build_4_2() -> Level {
    let mut b = LevelBuilder::new(StageId::new(4, 2), StageTheme::Underground, 186);
    b.ground(0..68)
        .ground(74..124)
        .ground(134..186)
        .ceiling(4..160, 1, TileKind::Brick)
        .tile(14, 9, TileKind::QuestionPowerUp)
        .row(20..28, 9, TileKind::Brick)
        .row(22..26, 8, TileKind::Coin)
        .pipe(34, 3, true)
        .row(44..54, 6, TileKind::Brick)
        .row(46..52, 9, TileKind::Brick)
        .tile(49, 9, TileKind::QuestionPowerUp)
        .moving_platform((69.0, 12.0), (69.0, 5.0), 3.0, 1.6, 0.0)
        .pipe(84, 4, true)
        .row(94..104, 9, TileKind::Brick)
        .row(96..102, 8, TileKind::Coin)
        .pipe(112, 3, true)
        .moving_platform((126.0, 5.0), (126.0, 12.0), 3.0, 1.7, 1.0)
        .stairs_up(158, 6)
        .flagpole_and_castle(172)
        .enemy(EnemySpawnKind::BuzzyBeetle, 24, 12)
        .enemy(EnemySpawnKind::BuzzyBeetle, 48, 12)
        .enemy(EnemySpawnKind::Koopa, 60, 11)
        .enemy(EnemySpawnKind::BuzzyBeetle, 92, 12)
        .enemy(EnemySpawnKind::BuzzyBeetle, 102, 12)
        .enemy(EnemySpawnKind::Koopa, 142, 11);
    b.build()
}

fn build_4_3() -> Level {
    let mut b = LevelBuilder::new(StageId::new(4, 3), StageTheme::Athletic, 176);
    b.ground(0..16)
        .ground(144..176)
        .sky_clouds_scenery()
        .treetop(18, 25, 11)
        .treetop(28, 36, 7)
        .tile(32, 3, TileKind::QuestionPowerUp)
        .treetop(39, 47, 10)
        .moving_platform((50.0, 10.0), (56.0, 6.0), 3.0, 1.8, 0.0)
        .treetop(60, 68, 8)
        .row(62..67, 7, TileKind::Coin)
        .treetop(72, 81, 5)
        .treetop(84, 93, 11)
        .moving_platform((96.0, 11.0), (104.0, 7.0), 3.0, 1.8, 0.6)
        .treetop(108, 117, 8)
        .treetop(121, 130, 10)
        .moving_platform((133.0, 10.0), (139.0, 8.0), 3.0, 1.7, 0.2)
        .stairs_up(148, 6)
        .flagpole_and_castle(162)
        .enemy(EnemySpawnKind::Koopa, 22, 9)
        .enemy(EnemySpawnKind::Paratroopa, 33, 5)
        .enemy(EnemySpawnKind::Koopa, 64, 6)
        .enemy(EnemySpawnKind::Paratroopa, 77, 4)
        .enemy(EnemySpawnKind::Koopa, 89, 9)
        .enemy(EnemySpawnKind::Paratroopa, 112, 6);
    b.build()
}

fn build_4_4() -> Level {
    let mut b = LevelBuilder::new(StageId::new(4, 4), StageTheme::Castle, 160);
    b.fill_rect(0..160, 1..3, TileKind::HardBlock)
        .fill_rect(0..18, 10..15, TileKind::HardBlock)
        .lava(18..24)
        .fill_rect(24..54, 12..15, TileKind::HardBlock)
        .row(30..48, 7, TileKind::HardBlock)
        .tile(36, 4, TileKind::QuestionPowerUp)
        .fire_bar(38, 11, 5, 2.3)
        .lava(54..60)
        .fill_rect(60..88, 12..15, TileKind::HardBlock)
        .row(66..82, 8, TileKind::HardBlock)
        .fire_bar(74, 8, 6, -2.4)
        .lava(88..94)
        .fill_rect(94..114, 12..15, TileKind::HardBlock)
        .fire_bar(104, 10, 6, 2.5)
        .castle_bowser_finale(118, 14);
    b.build()
}
