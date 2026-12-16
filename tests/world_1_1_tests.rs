use play_mario::audio::{
    build_castle_bgm_wav, build_overworld_bgm_wav, build_underground_bgm_wav,
};
use play_mario::game::build_stage;
use play_mario::game::enemy::{Enemy, EnemyKind, EnemyState};
use play_mario::game::item::{Item, ItemKind};
use play_mario::game::level::{BlockHitOutcome, EnemySpawn, EnemySpawnKind, TileKind};
use play_mario::game::player::PlayerSize;
use play_mario::game::state::{GamePhase, GameState};
use play_mario::game::types::{
    Direction, FIXED_DT, InputState, SoundEvent, StageId, StageTheme, TILE_SIZE,
};
use play_mario::game::world_1_1::build_world_1_1;
use play_mario::i18n::{Locale, TextCatalog};

fn step_frames(state: &mut GameState, input: InputState, frames: usize) {
    for _ in 0..frames {
        state.step(&input, FIXED_DT);
    }
}

#[test]
fn all_world_1_stages_build_with_expected_themes() {
    let s1 = build_stage(StageId::World1_1);
    let s2 = build_stage(StageId::World1_2);
    let s3 = build_stage(StageId::World1_3);
    let s4 = build_stage(StageId::World1_4);

    assert_eq!(s1.theme, StageTheme::Overworld);
    assert_eq!(s2.theme, StageTheme::Underground);
    assert_eq!(s3.theme, StageTheme::Athletic);
    assert_eq!(s4.theme, StageTheme::Castle);

    assert!(s1.has_flagpole && s2.has_flagpole && s3.has_flagpole);
    assert!(!s4.has_flagpole);
    assert!(!s2.moving_platforms.is_empty());
    assert!(!s3.moving_platforms.is_empty());
    assert!(!s4.fire_bars.is_empty());
    assert!(s4.boss_spawn.is_some());
    assert!(s4.axe_tile.is_some());
}

#[test]
fn world_1_1_has_expected_landmarks() {
    let level = build_world_1_1();
    assert_eq!(level.width, 212);
    assert_eq!(level.height, 15);
    assert_eq!(level.get_tile(0, 13), TileKind::Ground);
    assert_eq!(level.get_tile(69, 13), TileKind::Empty);
    assert_eq!(level.get_tile(16, 9), TileKind::QuestionCoin);
    assert_eq!(level.get_tile(21, 9), TileKind::QuestionPowerUp);
    assert_eq!(level.get_tile(28, 11), TileKind::PipeTopLeft);
    assert_eq!(level.get_tile(198, 3), TileKind::FlagpoleTop);
    assert!(!level.enemy_spawns.is_empty());
}

#[test]
fn title_screen_cycles_selected_stage() {
    let mut state = GameState::new();
    assert_eq!(state.selected_stage, StageId::World1_1);

    state.step(
        &InputState {
            right_pressed: true,
            ..Default::default()
        },
        FIXED_DT,
    );
    assert_eq!(state.selected_stage, StageId::World1_2);

    state.step(
        &InputState {
            left_pressed: true,
            ..Default::default()
        },
        FIXED_DT,
    );
    assert_eq!(state.selected_stage, StageId::World1_1);
}

#[test]
fn player_walks_and_jumps_on_ground() {
    let mut state = GameState::new();
    state.start_new_game();

    let start_x = state.player.rect.x;
    let right_input = InputState {
        right: true,
        ..Default::default()
    };
    step_frames(&mut state, right_input, 30);
    assert!(state.player.rect.x > start_x + 20.0);
    assert!(state.player.on_ground);

    let jump_input = InputState {
        jump_pressed: true,
        jump_held: true,
        ..Default::default()
    };
    state.step(&jump_input, FIXED_DT);
    let sounds = state.drain_sounds();
    assert!(sounds.contains(&SoundEvent::Jump));
    assert!(!state.player.on_ground);
    assert!(state.player.vel.y < 0.0);
}

#[test]
fn hitting_question_block_spawns_coin_and_super_breaks_brick() {
    let mut level = build_world_1_1();

    let coin_hit = level.hit_block(16, 9, false);
    assert_eq!(coin_hit, BlockHitOutcome::SpawnCoin);
    assert_eq!(level.get_tile(16, 9), TileKind::UsedBlock);

    let small_brick_hit = level.hit_block(20, 9, false);
    assert_eq!(small_brick_hit, BlockHitOutcome::Bumped);
    assert_eq!(level.get_tile(20, 9), TileKind::Brick);

    let super_brick_hit = level.hit_block(20, 9, true);
    assert_eq!(super_brick_hit, BlockHitOutcome::Broken);
    assert_eq!(level.get_tile(20, 9), TileKind::Empty);
}

#[test]
fn player_grows_on_mushroom_and_shrinks_on_damage() {
    let mut state = GameState::new();
    state.start_new_game();
    assert_eq!(state.player.size, PlayerSize::Small);

    assert!(state.player.grow());
    assert_eq!(state.player.size, PlayerSize::Super);

    let px = state.player.rect.x;
    let py = state.player.rect.y;
    let mut goomba = Enemy::from_spawn(EnemySpawn {
        kind: EnemySpawnKind::Goomba,
        tile_x: 0,
        tile_y: 12,
    });
    goomba.active = true;
    goomba.rect.x = px + 6.0;
    goomba.rect.y = py + 14.0;
    state.enemies = vec![goomba];

    state.step(&InputState::default(), FIXED_DT);
    assert_eq!(state.player.size, PlayerSize::Small);
    assert!(state.player.is_invulnerable());
    assert_eq!(state.phase, GamePhase::Playing);
}

#[test]
fn stomping_goomba_awards_score_and_bounces_player() {
    let mut state = GameState::new();
    state.start_new_game();

    let mut goomba = Enemy::from_spawn(EnemySpawn {
        kind: EnemySpawnKind::Goomba,
        tile_x: 6,
        tile_y: 12,
    });
    goomba.active = true;
    let gx = goomba.rect.x;
    let gy = goomba.rect.y;
    state.enemies = vec![goomba];

    state.player.rect.x = gx + 1.0;
    state.player.rect.y = gy - state.player.rect.h - 1.0;
    state.player.vel.y = 140.0;
    state.player.on_ground = false;

    state.step(&InputState::default(), FIXED_DT);

    assert_eq!(state.score, 100);
    assert!(state.player.vel.y < 0.0);
    assert!(matches!(state.enemies[0].state, EnemyState::Squashed(_)));
}

#[test]
fn koopa_becomes_shell_and_kicked_shell_defeats_goomba() {
    let mut state = GameState::new();
    state.start_new_game();

    let mut koopa = Enemy::from_spawn(EnemySpawn {
        kind: EnemySpawnKind::Koopa,
        tile_x: 8,
        tile_y: 11,
    });
    koopa.active = true;
    koopa.stomp();
    assert_eq!(koopa.kind, EnemyKind::Koopa);
    assert_eq!(koopa.state, EnemyState::ShellIdle);
    koopa.kick_shell(Direction::Right);

    let mut goomba = Enemy::from_spawn(EnemySpawn {
        kind: EnemySpawnKind::Goomba,
        tile_x: 9,
        tile_y: 12,
    });
    goomba.active = true;
    goomba.rect.x = koopa.rect.x + 12.0;

    state.enemies = vec![koopa, goomba];
    state.step(&InputState::default(), FIXED_DT);

    assert_eq!(state.enemies[1].state, EnemyState::Flipped);
    assert_eq!(state.score, 200);
}

#[test]
fn reaching_flagpole_completes_stage_and_advances_to_1_2_keeping_powerup() {
    let mut state = GameState::new();
    state.start_new_game();
    state.player.grow_to_fire();
    state.enemies.clear();

    let pole_x = state.level.flagpole_tile_x as f32 * TILE_SIZE;
    state.player.rect.x = pole_x - 4.0;
    state.player.rect.y = 6.0 * TILE_SIZE;

    state.step(&InputState::default(), FIXED_DT);
    assert_eq!(state.phase, GamePhase::FlagpoleSlide);

    for _ in 0..300 {
        state.step(&InputState::default(), FIXED_DT);
        if state.phase == GamePhase::StageClear {
            break;
        }
    }
    assert_eq!(state.phase, GamePhase::StageClear);

    state.step(
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
        FIXED_DT,
    );
    assert_eq!(state.stage_id, StageId::World1_2);
    assert_eq!(state.phase, GamePhase::StageIntro);
    assert_eq!(state.player.size, PlayerSize::Fire);
}

#[test]
fn super_mario_spawns_fire_flower_from_powerup_block() {
    let mut state = GameState::new();
    state.start_new_game();
    state.player.grow();

    state.player.rect.x = 21.0 * TILE_SIZE + 2.0;
    state.player.rect.y = 10.0 * TILE_SIZE + 1.0;
    state.player.vel.y = -180.0;
    state.player.on_ground = false;

    state.step(&InputState::default(), FIXED_DT);

    assert_eq!(state.items.len(), 1);
    assert_eq!(state.items[0].kind, ItemKind::FireFlower);
}

#[test]
fn fire_mario_shoots_fireball_that_defeats_enemy() {
    let mut state = GameState::new();
    state.start_new_game();
    state.enemies.clear();

    let mut flower = Item::spawn_fire_flower_from_block(4, 12);
    flower.emerging_target_y = None;
    flower.rect.x = state.player.rect.x;
    flower.rect.y = state.player.rect.y;
    state.items.push(flower);

    state.step(&InputState::default(), FIXED_DT);
    assert_eq!(state.player.size, PlayerSize::Fire);
    assert_eq!(state.score, 1000);

    let mut goomba = Enemy::from_spawn(EnemySpawn {
        kind: EnemySpawnKind::Goomba,
        tile_x: 6,
        tile_y: 12,
    });
    goomba.active = true;
    goomba.rect.x = state.player.rect.right() + 28.0;
    state.enemies.push(goomba);

    let fire_input = InputState {
        fire_pressed: true,
        ..Default::default()
    };
    state.step(&fire_input, FIXED_DT);
    assert_eq!(state.fireballs.len(), 1);
    assert!(state.drain_sounds().contains(&SoundEvent::Fireball));

    step_frames(&mut state, InputState::default(), 20);
    assert_eq!(state.enemies[0].state, EnemyState::Flipped);
    assert_eq!(state.score, 1200);
}

#[test]
fn world_1_4_axe_collapses_bridge_defeats_bowser_and_clears_world() {
    let mut state = GameState::new_for_stage(StageId::World1_4);
    let (ax, ay) = state.level.axe_tile.expect("1-4 must have an axe");

    state.player.rect.x = ax as f32 * TILE_SIZE;
    state.player.rect.y = ay as f32 * TILE_SIZE;
    state.camera_x = (ax as f32 - 12.0) * TILE_SIZE;

    state.step(&InputState::default(), FIXED_DT);
    assert_eq!(state.phase, GamePhase::BridgeCollapse);

    step_frames(&mut state, InputState::default(), 400);
    assert_eq!(state.phase, GamePhase::WorldClear);
    assert!(state.boss.as_ref().is_some_and(|b| b.defeated));
    assert!(state.score >= 5000);
}

#[test]
fn touching_lava_in_castle_kills_player() {
    let mut state = GameState::new_for_stage(StageId::World1_4);
    state.player.grow();
    state.player.rect.x = 18.0 * TILE_SIZE;
    state.player.rect.y = 13.0 * TILE_SIZE;

    state.step(&InputState::default(), FIXED_DT);
    assert_eq!(state.phase, GamePhase::Dying);
}

#[test]
fn i18n_catalogs_load_for_both_locales() {
    let en = TextCatalog::load(Locale::En);
    let pt = TextCatalog::load(Locale::PtBr);
    assert_ne!(en.hud_world, pt.hud_world);
    assert_ne!(en.world_clear_heading, pt.world_clear_heading);
}

#[test]
fn all_bgm_wavs_have_valid_headers() {
    for wav in [
        build_overworld_bgm_wav(),
        build_underground_bgm_wav(),
        build_castle_bgm_wav(),
    ] {
        assert!(wav.len() > 50_000);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
    }
}
