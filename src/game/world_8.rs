use crate::game::level::{EnemySpawnKind, Level, TileKind};
use crate::game::level_builder::LevelBuilder;
use crate::game::types::{StageId, StageTheme};

pub fn build_world_8(stage: u8) -> Level {
    match stage {
        1 => build_8_1(),
        2 => build_8_2(),
        3 => build_8_3(),
        _ => build_8_4(),
    }
}

fn build_8_1() -> Level {
    let mut b = LevelBuilder::new(StageId::new(8, 1), StageTheme::Overworld, 206);
    b.ground(0..36)
        .ground(41..74)
        .ground(80..112)
        .ground(118..154)
        .ground(160..206)
        .standard_overworld_scenery()
        .tile(15, 9, TileKind::QuestionPowerUp)
        .pipe(24, 3, true)
        .pipe(48, 4, true)
        .row(56..66, 9, TileKind::Brick)
        .tile(61, 9, TileKind::QuestionPowerUp)
        .pipe(86, 3, true)
        .pipe(98, 4, true)
        .row(124..134, 8, TileKind::Brick)
        .row(126..132, 7, TileKind::Coin)
        .pipe(142, 4, true)
        .stairs_up(176, 8)
        .flagpole_and_castle(192)
        .enemy(EnemySpawnKind::BuzzyBeetle, 20, 12)
        .enemy(EnemySpawnKind::Goomba, 32, 12)
        .enemy(EnemySpawnKind::Paratroopa, 58, 8)
        .enemy(EnemySpawnKind::BuzzyBeetle, 68, 12)
        .enemy(EnemySpawnKind::Paratroopa, 92, 8)
        .enemy(EnemySpawnKind::Koopa, 106, 11)
        .enemy(EnemySpawnKind::BuzzyBeetle, 128, 12)
        .enemy(EnemySpawnKind::Paratroopa, 136, 7)
        .enemy(EnemySpawnKind::BuzzyBeetle, 166, 12);
    b.build()
}

fn build_8_2() -> Level {
    let mut b = LevelBuilder::new(StageId::new(8, 2), StageTheme::Overworld, 198);
    b.ground(0..54)
        .ground(59..114)
        .ground(119..198)
        .standard_overworld_scenery()
        .tile(14, 9, TileKind::QuestionPowerUp)
        .cannon(24, 2)
        .cannon(36, 3)
        .pipe(46, 3, true)
        .cannon(66, 2)
        .row(76..86, 9, TileKind::Brick)
        .tile(81, 9, TileKind::QuestionPowerUp)
        .cannon(94, 3)
        .pipe(104, 4, true)
        .cannon(128, 2)
        .row(138..148, 9, TileKind::Brick)
        .row(138..148, 5, TileKind::Brick)
        .cannon(156, 3)
        .stairs_up(168, 8)
        .flagpole_and_castle(184)
        .enemy(EnemySpawnKind::Spiny, 30, 12)
        .enemy(EnemySpawnKind::Paratroopa, 72, 8)
        .enemy(EnemySpawnKind::Spiny, 86, 12)
        .enemy(EnemySpawnKind::HammerBro, 142, 8)
        .enemy(EnemySpawnKind::BuzzyBeetle, 162, 12);
    b.build()
}

fn build_8_3() -> Level {
    let mut b = LevelBuilder::new(StageId::new(8, 3), StageTheme::Overworld, 196);
    b.ground(0..56)
        .ground(61..122)
        .ground(127..196)
        .standard_overworld_scenery()
        .tile(16, 9, TileKind::QuestionPowerUp)
        .row(26..36, 9, TileKind::Brick)
        .row(26..36, 5, TileKind::Brick)
        .pipe(44, 4, true)
        .row(68..78, 9, TileKind::Brick)
        .row(68..78, 5, TileKind::Brick)
        .tile(73, 9, TileKind::QuestionPowerUp)
        .row(92..102, 9, TileKind::Brick)
        .row(92..102, 5, TileKind::Brick)
        .pipe(110, 4, true)
        .row(134..144, 9, TileKind::Brick)
        .row(134..144, 5, TileKind::Brick)
        .stairs_up(166, 8)
        .flagpole_and_castle(182)
        .enemy(EnemySpawnKind::HammerBro, 30, 8)
        .enemy(EnemySpawnKind::HammerBro, 34, 4)
        .enemy(EnemySpawnKind::Paratroopa, 50, 8)
        .enemy(EnemySpawnKind::HammerBro, 72, 8)
        .enemy(EnemySpawnKind::HammerBro, 96, 4)
        .enemy(EnemySpawnKind::BuzzyBeetle, 106, 12)
        .enemy(EnemySpawnKind::HammerBro, 138, 8)
        .enemy(EnemySpawnKind::HammerBro, 142, 4);
    b.build()
}

fn build_8_4() -> Level {
    let mut b = LevelBuilder::new(StageId::new(8, 4), StageTheme::Castle, 174);
    b.fill_rect(0..174, 1..3, TileKind::HardBlock)
        .fill_rect(0..16, 10..15, TileKind::HardBlock)
        .lava(16..24)
        .fill_rect(24..48, 11..15, TileKind::HardBlock)
        .tile(30, 7, TileKind::QuestionPowerUp)
        .fire_bar(36, 10, 6, 3.0)
        .lava(48..58)
        .moving_platform((50.0, 10.0), (54.0, 7.0), 3.0, 2.3, 0.0)
        .fill_rect(58..88, 11..15, TileKind::HardBlock)
        .pipe(66, 3, true)
        .fire_bar(78, 7, 6, -3.1)
        .lava(88..98)
        .moving_platform((90.0, 10.0), (94.0, 10.0), 3.0, 2.4, 0.5)
        .fill_rect(98..126, 11..15, TileKind::HardBlock)
        .fire_bar(106, 10, 6, 3.1)
        .fire_bar(118, 8, 6, -3.2)
        .castle_bowser_finale(130, 14);
    b.build()
}
