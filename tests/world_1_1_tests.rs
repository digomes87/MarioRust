use play_mario::audio::build_overworld_bgm_wav;
use play_mario::game::enemy::{Enemy, EnemyKind, EnemyState};
use play_mario::game::item::{Item, ItemKind};
use play_mario::game::level::{BlockHitOutcome, EnemySpawn, EnemySpawnKind, TileKind};
use play_mario::game::player::PlayerSize;
use play_mario::game::state::{GamePhase, GameState};
use play_mario::game::types::{Direction, FIXED_DT, InputState, SoundEvent, TILE_SIZE};
use play_mario::game::world_1_1::build_world_1_1;
use play_mario::i18n::{Locale, TextCatalog};

fn step_frames(state: &mut GameState, input: InputState, frames: usize) {
    for _ in 0..frames {
        state.step(&input, FIXED_DT);
    }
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
fn reaching_flagpole_completes_stage() {
    let mut state = GameState::new();
    state.start_new_game();
    state.enemies.clear();

    let pole_x = state.level.flagpole_tile_x as f32 * TILE_SIZE;
    state.player.rect.x = pole_x - 4.0;
    state.player.rect.y = 6.0 * TILE_SIZE;

    state.step(&InputState::default(), FIXED_DT);
    assert_eq!(state.phase, GamePhase::FlagpoleSlide);
    assert!(state.score >= 800);

    step_frames(&mut state, InputState::default(), 300);
    assert_eq!(state.phase, GamePhase::StageClear);
}

#[test]
fn i18n_catalogs_load_for_both_locales() {
    let en = TextCatalog::load(Locale::En);
    let pt = TextCatalog::load(Locale::PtBr);
    assert_eq!(en.hud_world_value, "1-1");
    assert_eq!(pt.hud_world_value, "1-1");
    assert_ne!(en.hud_world, pt.hud_world);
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
fn overworld_bgm_wav_has_valid_header_and_audio_data() {
    let wav = build_overworld_bgm_wav();
    assert!(wav.len() > 100_000);
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(&wav[36..40], b"data");
}
