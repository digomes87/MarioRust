use crate::game::level::{EnemySpawnKind, Level, TileKind};
use crate::game::level_builder::LevelBuilder;
use crate::game::types::{StageId, StageTheme};

pub fn build_world_5(stage: u8) -> Level {
    match stage {
        1 => build_5_1(),
        2 => build_5_2(),
        3 => build_5_3(),
        _ => build_5_4(),
    }
}

fn build_5_1() -> Level {
    let mut b = LevelBuilder::new(StageId::new(5, 1), StageTheme::Overworld, 192);
    b.ground(0..64)
        .ground(68..126)
        .ground(130..192)
        .standard_overworld_scenery()
        .tile(16, 9, TileKind::QuestionPowerUp)
        .cannon(28, 2)
        .pipe(40, 3, true)
        .cannon(54, 3)
        .row(74..82, 9, TileKind::Brick)
        .tile(78, 9, TileKind::QuestionPowerUp)
        .cannon(90, 2)
        .pipe(104, 4, true)
        .cannon(116, 3)
        .cannon(138, 2)
        .row(146..154, 9, TileKind::Brick)
        .stairs_up(162, 8)
        .flagpole_and_castle(178)
        .enemy(EnemySpawnKind::Goomba, 22, 12)
        .enemy(EnemySpawnKind::Koopa, 48, 11)
        .enemy(EnemySpawnKind::Paratroopa, 78, 7)
        .enemy(EnemySpawnKind::Goomba, 98, 12)
        .enemy(EnemySpawnKind::Koopa, 148, 11);
    b.build()
}

fn build_5_2() -> Level {
    let mut b = LevelBuilder::new(StageId::new(5, 2), StageTheme::Overworld, 194);
    b.ground(0..58)
        .ground(62..118)
        .ground(122..194)
        .standard_overworld_scenery()
        .tile(15, 9, TileKind::QuestionPowerUp)
        .row(24..34, 9, TileKind::Brick)
        .row(24..34, 5, TileKind::Brick)
        .pipe(44, 3, true)
        .row(70..80, 9, TileKind::Brick)
        .row(70..80, 5, TileKind::Brick)
        .tile(75, 9, TileKind::QuestionPowerUp)
        .cannon(92, 2)
        .pipe(106, 4, true)
        .row(130..140, 9, TileKind::Brick)
        .row(130..140, 5, TileKind::Brick)
        .stairs_up(164, 8)
        .flagpole_and_castle(180)
        .enemy(EnemySpawnKind::HammerBro, 28, 8)
        .enemy(EnemySpawnKind::BuzzyBeetle, 50, 12)
        .enemy(EnemySpawnKind::HammerBro, 74, 4)
        .enemy(EnemySpawnKind::BuzzyBeetle, 98, 12)
        .enemy(EnemySpawnKind::HammerBro, 134, 8)
        .enemy(EnemySpawnKind::Paratroopa, 150, 8);
    b.build()
}

fn build_5_3() -> Level {
    let mut b = LevelBuilder::new(StageId::new(5, 3), StageTheme::Athletic, 174);
    b.ground(0..16)
        .ground(142..174)
        .sky_clouds_scenery()
        .treetop(18, 28, 10)
        .cannon(26, 4)
        .treetop(32, 42, 8)
        .tile(37, 4, TileKind::QuestionPowerUp)
        .moving_platform((45.0, 9.0), (53.0, 9.0), 3.0, 1.9, 0.0)
        .treetop(57, 67, 9)
        .cannon(64, 5)
        .treetop(71, 82, 7)
        .row(74..80, 6, TileKind::Coin)
        .moving_platform((85.0, 8.0), (94.0, 10.0), 3.0, 1.9, 0.8)
        .treetop(98, 110, 9)
        .treetop(114, 124, 7)
        .moving_platform((127.0, 8.0), (136.0, 8.0), 3.0, 2.0, 0.0)
        .stairs_up(146, 6)
        .flagpole_and_castle(160)
        .enemy(EnemySpawnKind::Koopa, 36, 6)
        .enemy(EnemySpawnKind::Paratroopa, 60, 7)
        .enemy(EnemySpawnKind::Goomba, 76, 6)
        .enemy(EnemySpawnKind::Paratroopa, 104, 7)
        .enemy(EnemySpawnKind::Koopa, 118, 5);
    b.build()
}

fn build_5_4() -> Level {
    let mut b = LevelBuilder::new(StageId::new(5, 4), StageTheme::Castle, 160);
    b.fill_rect(0..160, 1..3, TileKind::HardBlock)
        .fill_rect(0..16, 10..15, TileKind::HardBlock)
        .lava(16..26)
        .moving_platform((18.0, 10.0), (22.0, 7.0), 3.0, 1.8, 0.0)
        .fill_rect(26..50, 11..15, TileKind::HardBlock)
        .tile(34, 7, TileKind::QuestionPowerUp)
        .fire_bar(38, 10, 6, 2.5)
        .lava(50..60)
        .moving_platform((52.0, 10.0), (56.0, 10.0), 3.0, 1.9, 0.5)
        .fill_rect(60..88, 11..15, TileKind::HardBlock)
        .fire_bar(70, 7, 6, -2.5)
        .fire_bar(82, 10, 6, 2.6)
        .lava(88..94)
        .fill_rect(94..114, 11..15, TileKind::HardBlock)
        .fire_bar(104, 9, 6, -2.6)
        .castle_bowser_finale(118, 14);
    b.build()
}
