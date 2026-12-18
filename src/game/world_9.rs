use crate::game::level::{EnemySpawnKind, Level, TileKind};
use crate::game::level_builder::LevelBuilder;
use crate::game::types::{LEVEL_HEIGHT_TILES, StageId, StageTheme, TILE_SIZE, Vec2f};

pub fn build_world_9(stage: u8) -> Level {
    match stage {
        1 => build_9_1(),
        2 => build_9_2(),
        3 => build_9_3(),
        _ => build_9_4(),
    }
}

fn build_9_1() -> Level {
    let mut b = LevelBuilder::new(StageId::new(9, 1), StageTheme::Starlight, 198);
    b.low_gravity(true)
        .ground(0..28)
        .ground(34..62)
        .ground(70..98)
        .ground(108..138)
        .ground(148..198)
        .tile(12, 9, TileKind::QuestionPowerUp)
        .spring(24, 12)
        .row(28..34, 5, TileKind::Coin)
        .row(38..46, 8, TileKind::Brick)
        .tile(42, 8, TileKind::QuestionStar)
        .pipe(52, 3, true)
        .spring(60, 12)
        .row(64..70, 4, TileKind::Coin)
        .treetop(74, 84, 7)
        .row(76..82, 6, TileKind::Coin)
        .spring(94, 12)
        .moving_platform((99.0, 9.0), (105.0, 5.0), 3.0, 1.8, 0.0)
        .row(114..124, 8, TileKind::Brick)
        .tile(119, 4, TileKind::QuestionPowerUp)
        .pipe(128, 4, true)
        .spring(136, 12)
        .row(140..146, 4, TileKind::Coin)
        .stairs_up(166, 8)
        .flagpole_and_castle(182)
        .enemy(EnemySpawnKind::Paratroopa, 20, 8)
        .enemy(EnemySpawnKind::Koopa, 44, 11)
        .enemy(EnemySpawnKind::Paratroopa, 78, 5)
        .enemy(EnemySpawnKind::BuzzyBeetle, 88, 12)
        .enemy(EnemySpawnKind::Spiny, 116, 12)
        .enemy(EnemySpawnKind::Paratroopa, 154, 8)
        .enemy(EnemySpawnKind::Goomba, 160, 12);
    b.build()
}

fn build_9_2() -> Level {
    let mut b = LevelBuilder::new(StageId::new(9, 2), StageTheme::Starlight, 190);
    b.ceiling(4..164, 1, TileKind::Ice)
        .ground(0..16)
        .ice_row(16..66, 13)
        .row(16..66, 14, TileKind::Ground)
        .ice_row(72..120, 13)
        .row(72..120, 14, TileKind::Ground)
        .ice_row(128..154, 13)
        .row(128..154, 14, TileKind::Ground)
        .ground(154..190)
        .tile(14, 9, TileKind::QuestionPowerUp)
        .ice_row(26..36, 9)
        .row(28..34, 8, TileKind::Coin)
        .tile(44, 9, TileKind::QuestionStar)
        .pipe(54, 3, true)
        .moving_platform((67.0, 12.0), (67.0, 6.0), 3.0, 1.7, 0.0)
        .ice_row(78..90, 9)
        .tile(84, 5, TileKind::QuestionPowerUp)
        .spring(98, 12)
        .row(102..110, 5, TileKind::Coin)
        .pipe(112, 4, true)
        .moving_platform((122.0, 6.0), (122.0, 12.0), 3.0, 1.8, 0.8)
        .ice_row(134..146, 8)
        .row(136..144, 7, TileKind::Coin)
        .stairs_up(162, 6)
        .flagpole_and_castle(176)
        .enemy(EnemySpawnKind::BuzzyBeetle, 28, 12)
        .enemy(EnemySpawnKind::Spiny, 40, 12)
        .enemy(EnemySpawnKind::BuzzyBeetle, 60, 12)
        .enemy(EnemySpawnKind::Spiny, 82, 12)
        .enemy(EnemySpawnKind::Koopa, 94, 11)
        .enemy(EnemySpawnKind::HammerBro, 106, 11)
        .enemy(EnemySpawnKind::BuzzyBeetle, 138, 12)
        .enemy(EnemySpawnKind::Spiny, 148, 12);
    b.build()
}

fn build_9_3() -> Level {
    let mut b = LevelBuilder::new(StageId::new(9, 3), StageTheme::Starlight, 184);
    b.low_gravity(true)
        .ground(0..16)
        .ground(152..184)
        .spring(13, 12)
        .treetop(20, 28, 8)
        .tile(24, 4, TileKind::QuestionPowerUp)
        .row(30..35, 5, TileKind::Coin)
        .treetop(36, 45, 10)
        .spring(43, 9)
        .cannon(40, 4)
        .treetop(52, 62, 6)
        .row(54..60, 5, TileKind::Coin)
        .moving_platform((65.0, 7.0), (74.0, 10.0), 3.0, 2.0, 0.0)
        .treetop(78, 88, 9)
        .tile(83, 5, TileKind::QuestionStar)
        .spring(86, 8)
        .treetop(95, 106, 6)
        .cannon(100, 7)
        .moving_platform((109.0, 7.0), (118.0, 7.0), 3.0, 2.2, 0.4)
        .treetop(122, 134, 9)
        .spring(132, 8)
        .moving_platform((138.0, 6.0), (146.0, 10.0), 3.0, 2.1, 1.0)
        .stairs_up(156, 6)
        .flagpole_and_castle(170)
        .enemy(EnemySpawnKind::Paratroopa, 24, 6)
        .enemy(EnemySpawnKind::HammerBro, 56, 4)
        .enemy(EnemySpawnKind::Paratroopa, 82, 7)
        .enemy(EnemySpawnKind::HammerBro, 102, 4)
        .enemy(EnemySpawnKind::Paratroopa, 126, 7)
        .enemy(EnemySpawnKind::BuzzyBeetle, 130, 8);
    b.build()
}

fn build_9_4() -> Level {
    let mut b = LevelBuilder::new(StageId::new(9, 4), StageTheme::Starlight, 178);
    b.fill_rect(0..178, 1..3, TileKind::HardBlock)
        .fill_rect(0..16, 10..LEVEL_HEIGHT_TILES, TileKind::HardBlock)
        .lava(16..26)
        .spring(14, 9)
        .fill_rect(26..52, 11..LEVEL_HEIGHT_TILES, TileKind::HardBlock)
        .tile(32, 7, TileKind::QuestionPowerUp)
        .fire_bar(38, 10, 6, 3.0)
        .lava(52..64)
        .moving_platform((54.0, 10.0), (60.0, 7.0), 3.0, 2.2, 0.0)
        .fill_rect(64..92, 11..LEVEL_HEIGHT_TILES, TileKind::HardBlock)
        .tile(74, 7, TileKind::QuestionStar)
        .fire_bar(82, 7, 6, -3.1)
        .lava(92..104)
        .spring(90, 10)
        .moving_platform((96.0, 9.0), (100.0, 9.0), 3.0, 2.4, 0.5)
        .fill_rect(104..130, 11..LEVEL_HEIGHT_TILES, TileKind::HardBlock)
        .fire_bar(112, 10, 6, 3.2)
        .fire_bar(122, 8, 6, -3.2)
        .castle_bowser_finale(134, 14);

    let mut level = b.build();
    level.has_flagpole = false;
    level.has_castle = false;
    level.player_spawn = Vec2f::new(2.5 * TILE_SIZE, 8.0 * TILE_SIZE);
    level
}
