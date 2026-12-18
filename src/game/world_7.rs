use crate::game::level::{EnemySpawnKind, Level, TileKind};
use crate::game::level_builder::LevelBuilder;
use crate::game::types::{StageId, StageTheme};

pub fn build_world_7(stage: u8) -> Level {
    match stage {
        1 => build_7_1(),
        2 => build_7_2(),
        3 => build_7_3(),
        _ => build_7_4(),
    }
}

fn build_7_1() -> Level {
    let mut b = LevelBuilder::new(StageId::new(7, 1), StageTheme::Overworld, 194);
    b.ground(0..60)
        .ground(64..122)
        .ground(126..194)
        .standard_overworld_scenery()
        .tile(15, 9, TileKind::QuestionPowerUp)
        .cannon(26, 2)
        .row(34..44, 9, TileKind::Brick)
        .row(34..44, 5, TileKind::Brick)
        .cannon(52, 3)
        .pipe(70, 4, true)
        .cannon(82, 2)
        .row(92..102, 9, TileKind::Brick)
        .tile(97, 9, TileKind::QuestionPowerUp)
        .cannon(112, 3)
        .row(134..144, 9, TileKind::Brick)
        .row(134..144, 5, TileKind::Brick)
        .cannon(152, 2)
        .stairs_up(164, 8)
        .flagpole_and_castle(180)
        .enemy(EnemySpawnKind::HammerBro, 38, 8)
        .enemy(EnemySpawnKind::BuzzyBeetle, 48, 12)
        .enemy(EnemySpawnKind::Paratroopa, 78, 8)
        .enemy(EnemySpawnKind::BuzzyBeetle, 96, 12)
        .enemy(EnemySpawnKind::HammerBro, 138, 4)
        .enemy(EnemySpawnKind::Koopa, 158, 11);
    b.build()
}

fn build_7_2() -> Level {
    let mut b = LevelBuilder::new(StageId::new(7, 2), StageTheme::Underwater, 182);
    b.ground(0..40)
        .ground(45..86)
        .ground(91..136)
        .ground(141..182)
        .coral(14, 4)
        .coral(24, 5)
        .row(18..22, 6, TileKind::Coin)
        .coral(36, 4)
        .coral(52, 5)
        .row(58..66, 7, TileKind::Coral)
        .row(59..65, 6, TileKind::Coin)
        .coral(76, 5)
        .coral(98, 4)
        .row(106..114, 6, TileKind::Coral)
        .row(107..113, 5, TileKind::Coin)
        .coral(124, 5)
        .coral(148, 4)
        .flagpole_and_castle(168)
        .enemy(EnemySpawnKind::Blooper, 22, 7)
        .enemy(EnemySpawnKind::CheepCheep, 32, 8)
        .enemy(EnemySpawnKind::Blooper, 48, 6)
        .enemy(EnemySpawnKind::CheepCheep, 62, 9)
        .enemy(EnemySpawnKind::Blooper, 74, 7)
        .enemy(EnemySpawnKind::CheepCheep, 88, 6)
        .enemy(EnemySpawnKind::Blooper, 102, 8)
        .enemy(EnemySpawnKind::CheepCheep, 118, 7)
        .enemy(EnemySpawnKind::Blooper, 134, 6)
        .enemy(EnemySpawnKind::CheepCheep, 152, 8);
    b.build()
}

fn build_7_3() -> Level {
    let mut b = LevelBuilder::new(StageId::new(7, 3), StageTheme::Athletic, 182);
    b.ground(0..16)
        .ground(152..182)
        .sky_clouds_scenery()
        .row(16..42, 11, TileKind::Bridge)
        .row(46..74, 10, TileKind::Bridge)
        .tile(58, 6, TileKind::QuestionPowerUp)
        .row(54..62, 9, TileKind::Coin)
        .row(78..108, 11, TileKind::Bridge)
        .row(88..96, 8, TileKind::Coin)
        .row(112..148, 10, TileKind::Bridge)
        .row(126..134, 7, TileKind::Coin)
        .stairs_up(156, 6)
        .flagpole_and_castle(168)
        .enemy(EnemySpawnKind::Koopa, 28, 9)
        .enemy(EnemySpawnKind::CheepCheep, 36, 14)
        .enemy(EnemySpawnKind::CheepCheep, 54, 14)
        .enemy(EnemySpawnKind::Paratroopa, 66, 7)
        .enemy(EnemySpawnKind::CheepCheep, 84, 14)
        .enemy(EnemySpawnKind::Koopa, 96, 9)
        .enemy(EnemySpawnKind::CheepCheep, 118, 14)
        .enemy(EnemySpawnKind::Paratroopa, 132, 7)
        .enemy(EnemySpawnKind::CheepCheep, 142, 14);
    b.build()
}

fn build_7_4() -> Level {
    let mut b = LevelBuilder::new(StageId::new(7, 4), StageTheme::Castle, 164);
    b.fill_rect(0..164, 1..3, TileKind::HardBlock)
        .fill_rect(0..16, 10..15, TileKind::HardBlock)
        .lava(16..26)
        .moving_platform((18.0, 10.0), (22.0, 7.0), 3.0, 2.2, 0.0)
        .fill_rect(26..54, 11..15, TileKind::HardBlock)
        .tile(32, 7, TileKind::QuestionPowerUp)
        .fire_bar(36, 10, 6, 2.9)
        .fire_bar(48, 7, 6, -2.9)
        .lava(54..64)
        .moving_platform((56.0, 10.0), (60.0, 10.0), 3.0, 2.3, 0.4)
        .fill_rect(64..92, 11..15, TileKind::HardBlock)
        .fire_bar(74, 10, 6, 3.0)
        .fire_bar(86, 8, 6, -3.0)
        .lava(92..98)
        .fill_rect(98..118, 11..15, TileKind::HardBlock)
        .fire_bar(108, 10, 6, 3.0)
        .castle_bowser_finale(122, 14);
    b.build()
}
