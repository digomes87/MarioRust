use crate::game::level::{EnemySpawnKind, Level, TileKind};
use crate::game::level_builder::LevelBuilder;
use crate::game::types::{StageId, StageTheme};

pub fn build_world_2(stage: u8) -> Level {
    match stage {
        1 => build_2_1(),
        2 => build_2_2(),
        3 => build_2_3(),
        _ => build_2_4(),
    }
}

fn build_2_1() -> Level {
    let mut b = LevelBuilder::new(StageId::new(2, 1), StageTheme::Overworld, 194);
    b.ground(0..62)
        .ground(65..118)
        .ground(121..194)
        .standard_overworld_scenery()
        .tile(15, 9, TileKind::QuestionPowerUp)
        .row(18..24, 9, TileKind::Brick)
        .tile(21, 5, TileKind::QuestionCoin)
        .pipe(28, 3, true)
        .pipe(38, 4, true)
        .row(44..54, 9, TileKind::Brick)
        .tile(48, 9, TileKind::QuestionMultiCoin(5))
        .row(52..58, 5, TileKind::Brick)
        .pipe(72, 3, true)
        .row(80..88, 8, TileKind::Brick)
        .tile(84, 8, TileKind::QuestionPowerUp)
        .row(82..86, 7, TileKind::Coin)
        .pipe(96, 4, true)
        .pipe(106, 3, true)
        .stairs_up(126, 4)
        .stairs_down(132, 4)
        .row(142..150, 9, TileKind::Brick)
        .tile(146, 5, TileKind::QuestionCoin)
        .pipe(156, 3, true)
        .stairs_up(166, 8)
        .flagpole_and_castle(180)
        .enemy(EnemySpawnKind::Goomba, 22, 12)
        .enemy(EnemySpawnKind::Koopa, 34, 11)
        .enemy(EnemySpawnKind::Paratroopa, 50, 8)
        .enemy(EnemySpawnKind::Goomba, 78, 12)
        .enemy(EnemySpawnKind::Goomba, 80, 12)
        .enemy(EnemySpawnKind::Paratroopa, 102, 8)
        .enemy(EnemySpawnKind::Koopa, 138, 11)
        .enemy(EnemySpawnKind::Goomba, 152, 12);
    b.build()
}

fn build_2_2() -> Level {
    let mut b = LevelBuilder::new(StageId::new(2, 2), StageTheme::Underwater, 176);
    b.ground(0..44)
        .ground(48..92)
        .ground(96..136)
        .ground(140..176)
        .coral(16, 4)
        .coral(26, 3)
        .row(20..24, 6, TileKind::Coin)
        .coral(38, 5)
        .row(44..48, 8, TileKind::Coin)
        .coral(56, 4)
        .row(62..68, 7, TileKind::Coral)
        .row(63..67, 6, TileKind::Coin)
        .coral(78, 5)
        .coral(86, 3)
        .row(92..96, 9, TileKind::Coin)
        .coral(104, 4)
        .row(112..118, 6, TileKind::Coral)
        .row(113..117, 5, TileKind::Coin)
        .coral(126, 5)
        .coral(146, 3)
        .flagpole_and_castle(162)
        .enemy(EnemySpawnKind::CheepCheep, 24, 8)
        .enemy(EnemySpawnKind::Blooper, 36, 7)
        .enemy(EnemySpawnKind::CheepCheep, 54, 6)
        .enemy(EnemySpawnKind::Blooper, 70, 8)
        .enemy(EnemySpawnKind::CheepCheep, 88, 9)
        .enemy(EnemySpawnKind::Blooper, 106, 6)
        .enemy(EnemySpawnKind::CheepCheep, 122, 7)
        .enemy(EnemySpawnKind::Blooper, 138, 8)
        .enemy(EnemySpawnKind::CheepCheep, 150, 7);
    b.build()
}

fn build_2_3() -> Level {
    let mut b = LevelBuilder::new(StageId::new(2, 3), StageTheme::Athletic, 178);
    b.ground(0..16)
        .ground(148..178)
        .sky_clouds_scenery()
        .row(16..44, 11, TileKind::Bridge)
        .row(24..30, 8, TileKind::Coin)
        .row(48..76, 11, TileKind::Bridge)
        .tile(60, 7, TileKind::QuestionPowerUp)
        .row(56..64, 10, TileKind::Coin)
        .row(80..108, 10, TileKind::Bridge)
        .row(90..96, 7, TileKind::Coin)
        .row(112..144, 11, TileKind::Bridge)
        .row(124..130, 8, TileKind::Coin)
        .stairs_up(152, 6)
        .flagpole_and_castle(164)
        .enemy(EnemySpawnKind::CheepCheep, 28, 14)
        .enemy(EnemySpawnKind::CheepCheep, 42, 14)
        .enemy(EnemySpawnKind::CheepCheep, 58, 14)
        .enemy(EnemySpawnKind::CheepCheep, 74, 14)
        .enemy(EnemySpawnKind::CheepCheep, 92, 14)
        .enemy(EnemySpawnKind::CheepCheep, 116, 14)
        .enemy(EnemySpawnKind::CheepCheep, 134, 14);
    b.build()
}

fn build_2_4() -> Level {
    let mut b = LevelBuilder::new(StageId::new(2, 4), StageTheme::Castle, 156);
    b.fill_rect(0..156, 1..3, TileKind::HardBlock)
        .fill_rect(0..18, 10..15, TileKind::HardBlock)
        .lava(18..26)
        .moving_platform((20.0, 10.0), (23.0, 10.0), 3.0, 1.5, 0.0)
        .fill_rect(26..48, 12..15, TileKind::HardBlock)
        .tile(34, 8, TileKind::QuestionPowerUp)
        .fire_bar(36, 11, 5, 2.0)
        .lava(48..54)
        .fill_rect(54..78, 12..15, TileKind::HardBlock)
        .fire_bar(62, 8, 5, -2.2)
        .fire_bar(72, 11, 5, 2.1)
        .lava(78..88)
        .moving_platform((80.0, 11.0), (84.0, 7.0), 3.0, 1.6, 0.4)
        .fill_rect(88..112, 12..15, TileKind::HardBlock)
        .fire_bar(98, 9, 6, -2.1)
        .castle_bowser_finale(114, 14);
    b.build()
}
