use crate::game::level::{EnemySpawnKind, Level, TileKind};
use crate::game::level_builder::LevelBuilder;
use crate::game::types::{StageId, StageTheme};

pub fn build_world_3(stage: u8) -> Level {
    match stage {
        1 => build_3_1(),
        2 => build_3_2(),
        3 => build_3_3(),
        _ => build_3_4(),
    }
}

fn build_3_1() -> Level {
    let mut b = LevelBuilder::new(StageId::new(3, 1), StageTheme::Night, 192);
    b.ground(0..56)
        .ground(60..112)
        .ground(116..192)
        .sky_clouds_scenery()
        .tile(16, 9, TileKind::QuestionPowerUp)
        .row(22..28, 9, TileKind::Brick)
        .pipe(34, 3, true)
        .row(42..50, 9, TileKind::Brick)
        .row(42..50, 5, TileKind::Brick)
        .pipe(68, 4, true)
        .row(76..84, 9, TileKind::Brick)
        .tile(80, 9, TileKind::QuestionPowerUp)
        .row(92..100, 9, TileKind::Brick)
        .row(92..100, 5, TileKind::Brick)
        .pipe(124, 3, true)
        .row(134..142, 8, TileKind::Brick)
        .row(135..141, 7, TileKind::Coin)
        .stairs_up(162, 8)
        .flagpole_and_castle(178)
        .enemy(EnemySpawnKind::Goomba, 24, 12)
        .enemy(EnemySpawnKind::Paratroopa, 30, 8)
        .enemy(EnemySpawnKind::HammerBro, 45, 8)
        .enemy(EnemySpawnKind::Koopa, 78, 11)
        .enemy(EnemySpawnKind::HammerBro, 96, 4)
        .enemy(EnemySpawnKind::Paratroopa, 130, 8)
        .enemy(EnemySpawnKind::Koopa, 148, 11)
        .enemy(EnemySpawnKind::Goomba, 152, 12);
    b.build()
}

fn build_3_2() -> Level {
    let mut b = LevelBuilder::new(StageId::new(3, 2), StageTheme::Night, 188);
    b.ground(0..90)
        .ground(94..188)
        .sky_clouds_scenery()
        .tile(18, 9, TileKind::QuestionPowerUp)
        .pipe(32, 3, true)
        .row(44..52, 9, TileKind::Brick)
        .tile(48, 9, TileKind::QuestionMultiCoin(5))
        .pipe(64, 4, true)
        .pipe(80, 3, true)
        .row(102..110, 9, TileKind::Brick)
        .tile(106, 5, TileKind::QuestionPowerUp)
        .pipe(122, 4, true)
        .pipe(138, 3, true)
        .stairs_up(158, 8)
        .flagpole_and_castle(174)
        .enemy(EnemySpawnKind::Koopa, 24, 11)
        .enemy(EnemySpawnKind::Goomba, 38, 12)
        .enemy(EnemySpawnKind::Goomba, 40, 12)
        .enemy(EnemySpawnKind::Koopa, 56, 11)
        .enemy(EnemySpawnKind::Paratroopa, 72, 8)
        .enemy(EnemySpawnKind::Goomba, 100, 12)
        .enemy(EnemySpawnKind::Koopa, 114, 11)
        .enemy(EnemySpawnKind::Paratroopa, 130, 8)
        .enemy(EnemySpawnKind::Goomba, 146, 12)
        .enemy(EnemySpawnKind::Goomba, 148, 12);
    b.build()
}

fn build_3_3() -> Level {
    let mut b = LevelBuilder::new(StageId::new(3, 3), StageTheme::Athletic, 174);
    b.ground(0..16)
        .ground(142..174)
        .sky_clouds_scenery()
        .treetop(18, 26, 10)
        .treetop(29, 37, 8)
        .row(31..36, 7, TileKind::Coin)
        .treetop(40, 48, 11)
        .tile(44, 7, TileKind::QuestionPowerUp)
        .moving_platform((50.0, 10.0), (56.0, 6.0), 3.0, 1.7, 0.0)
        .treetop(60, 70, 9)
        .treetop(74, 83, 6)
        .row(76..81, 5, TileKind::Coin)
        .moving_platform((86.0, 7.0), (93.0, 10.0), 3.0, 1.6, 1.0)
        .treetop(97, 107, 9)
        .treetop(110, 120, 7)
        .moving_platform((123.0, 8.0), (134.0, 8.0), 3.0, 1.8, 0.0)
        .stairs_up(146, 6)
        .flagpole_and_castle(160)
        .enemy(EnemySpawnKind::Goomba, 22, 9)
        .enemy(EnemySpawnKind::Koopa, 33, 6)
        .enemy(EnemySpawnKind::Paratroopa, 45, 8)
        .enemy(EnemySpawnKind::Koopa, 65, 7)
        .enemy(EnemySpawnKind::Goomba, 78, 5)
        .enemy(EnemySpawnKind::Paratroopa, 102, 7)
        .enemy(EnemySpawnKind::Koopa, 115, 5);
    b.build()
}

fn build_3_4() -> Level {
    let mut b = LevelBuilder::new(StageId::new(3, 4), StageTheme::Castle, 158);
    b.fill_rect(0..158, 1..3, TileKind::HardBlock)
        .fill_rect(0..16, 10..15, TileKind::HardBlock)
        .lava(16..22)
        .fill_rect(22..44, 11..15, TileKind::HardBlock)
        .tile(30, 7, TileKind::QuestionPowerUp)
        .fire_bar(28, 10, 5, 2.3)
        .fire_bar(38, 10, 5, -2.3)
        .lava(44..50)
        .fill_rect(50..76, 11..15, TileKind::HardBlock)
        .fire_bar(58, 7, 5, 2.4)
        .fire_bar(68, 10, 5, -2.2)
        .lava(76..82)
        .fill_rect(82..112, 11..15, TileKind::HardBlock)
        .fire_bar(90, 10, 6, 2.3)
        .fire_bar(102, 7, 6, -2.4)
        .castle_bowser_finale(116, 14);
    b.build()
}
