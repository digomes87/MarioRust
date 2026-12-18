use play_mario::audio::{
    build_castle_bgm_wav, build_overworld_bgm_wav, build_starlight_bgm_wav,
    build_underground_bgm_wav, build_underwater_bgm_wav,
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
fn all_36_stages_build_with_valid_goals() {
    let stages = StageId::all();
    assert_eq!(stages.len(), 36);

    for stage_id in stages {
        let level = build_stage(stage_id);
        assert_eq!(level.stage_id, stage_id);
        assert!(level.width >= 150);
        if stage_id.stage == 4 {
            assert!(level.boss_spawn.is_some());
            assert!(level.axe_tile.is_some());
            assert!(!level.bridge_tiles.is_empty());
        } else {
            assert!(level.has_flagpole);
        }
    }

    assert_eq!(build_stage(StageId::new(2, 2)).theme, StageTheme::Underwater);
    assert_eq!(build_stage(StageId::new(7, 2)).theme, StageTheme::Underwater);
    assert_eq!(build_stage(StageId::new(3, 1)).theme, StageTheme::Night);
    assert_eq!(build_stage(StageId::WORLD_9_1).theme, StageTheme::Starlight);
    assert!(build_stage(StageId::WORLD_9_1).low_gravity);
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
fn title_screen_cycles_world_and_stage() {
    let mut state = GameState::new();
    assert_eq!(state.selected_stage, StageId::WORLD_1_1);

    state.step(
        &InputState {
            right_pressed: true,
            ..Default::default()
        },
        FIXED_DT,
    );
    assert_eq!(state.selected_stage, StageId::new(1, 2));

    state.step(
        &InputState {
            up_pressed: true,
            ..Default::default()
        },
        FIXED_DT,
    );
    assert_eq!(state.selected_stage, StageId::new(2, 2));

    state.step(
        &InputState {
            down_pressed: true,
            ..Default::default()
        },
        FIXED_DT,
    );
    assert_eq!(state.selected_stage, StageId::new(1, 2));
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
fn underwater_stage_allows_midair_swimming() {
    let mut state = GameState::new_for_stage(StageId::new(2, 2));
    state.player.on_ground = false;
    state.player.vel.y = 40.0;

    state.step(
        &InputState {
            jump_pressed: true,
            ..Default::default()
        },
        FIXED_DT,
    );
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
fn spiny_cannot_be_stomped_and_buzzy_beetle_resists_fireball() {
    let mut state = GameState::new();
    state.start_new_game();
    state.player.grow_to_fire();
    state.enemies.clear();

    let mut beetle = Enemy::from_spawn(EnemySpawn {
        kind: EnemySpawnKind::BuzzyBeetle,
        tile_x: 6,
        tile_y: 12,
    });
    beetle.active = true;
    beetle.rect.x = state.player.rect.right() + 20.0;
    state.enemies.push(beetle);

    state.step(
        &InputState {
            fire_pressed: true,
            ..Default::default()
        },
        FIXED_DT,
    );
    step_frames(&mut state, InputState::default(), 16);
    assert_eq!(state.enemies[0].state, EnemyState::Walking);

    let spiny = Enemy::from_spawn(EnemySpawn {
        kind: EnemySpawnKind::Spiny,
        tile_x: 6,
        tile_y: 12,
    });
    assert!(!spiny.can_be_stomped(false));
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
    assert_eq!(state.stage_id, StageId::WORLD_1_2);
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
fn world_1_4_advances_to_world_2_1_and_world_8_4_completes_game() {
    let mut state = GameState::new_for_stage(StageId::WORLD_1_4);
    let (ax, ay) = state.level.axe_tile.expect("1-4 must have an axe");
    state.player.rect.x = ax as f32 * TILE_SIZE;
    state.player.rect.y = ay as f32 * TILE_SIZE;
    state.camera_x = (ax as f32 - 12.0) * TILE_SIZE;

    state.step(&InputState::default(), FIXED_DT);
    assert_eq!(state.phase, GamePhase::BridgeCollapse);

    for _ in 0..400 {
        state.step(&InputState::default(), FIXED_DT);
        if state.phase == GamePhase::CastleClear {
            break;
        }
    }
    assert_eq!(state.phase, GamePhase::CastleClear);

    state.step(
        &InputState {
            confirm_pressed: true,
            ..Default::default()
        },
        FIXED_DT,
    );
    assert_eq!(state.stage_id, StageId::new(2, 1));
    assert_eq!(state.phase, GamePhase::StageIntro);

    let mut final_state = GameState::new_for_stage(StageId::WORLD_9_4);
    assert_eq!(final_state.boss.as_ref().map(|b| b.hp), Some(8));
    let (fx, fy) = final_state.level.axe_tile.expect("9-4 must have an axe");
    final_state.player.rect.x = fx as f32 * TILE_SIZE;
    final_state.player.rect.y = fy as f32 * TILE_SIZE;
    final_state.camera_x = (fx as f32 - 12.0) * TILE_SIZE;

    final_state.step(&InputState::default(), FIXED_DT);
    for _ in 0..450 {
        final_state.step(&InputState::default(), FIXED_DT);
        if final_state.phase == GamePhase::WorldClear {
            break;
        }
    }
    assert_eq!(final_state.phase, GamePhase::WorldClear);
}

#[test]
fn world_9_spring_launches_player_and_super_star_defeats_enemy_on_contact() {
    let mut state = GameState::new_for_stage(StageId::WORLD_9_1);
    state.enemies.clear();

    // Stand on spring tile at (24, 12).
    state.player.rect.x = 24.0 * TILE_SIZE + 2.0;
    state.player.rect.y = 11.0 * TILE_SIZE - 0.5;
    state.player.vel.y = 30.0;
    state.step(&InputState::default(), FIXED_DT);
    assert!(state.player.vel.y < -250.0);
    assert!(state.drain_sounds().contains(&SoundEvent::Spring));

    // Collect Super Star and touch a Spiny without taking damage.
    let mut star = Item::spawn_star_from_block(5, 11);
    star.emerging_target_y = None;
    star.rect.x = state.player.rect.x;
    star.rect.y = state.player.rect.y;
    state.items.push(star);

    let mut spiny = Enemy::from_spawn(EnemySpawn {
        kind: EnemySpawnKind::Spiny,
        tile_x: 5,
        tile_y: 12,
    });
    spiny.active = true;
    spiny.rect.x = state.player.rect.x;
    spiny.rect.y = state.player.rect.y;
    state.enemies.push(spiny);

    state.step(&InputState::default(), FIXED_DT);
    assert!(state.player.has_star_power());
    assert_eq!(state.enemies[0].state, EnemyState::Flipped);
    assert_eq!(state.phase, GamePhase::Playing);
}

#[test]
fn touching_lava_in_castle_kills_player() {
    let mut state = GameState::new_for_stage(StageId::WORLD_1_4);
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
    assert_ne!(en.castle_clear_subtitle, pt.castle_clear_subtitle);
    assert_ne!(en.world_clear_heading, pt.world_clear_heading);
}

#[test]
fn all_five_bgm_wavs_have_valid_headers() {
    for wav in [
        build_overworld_bgm_wav(),
        build_underground_bgm_wav(),
        build_underwater_bgm_wav(),
        build_castle_bgm_wav(),
        build_starlight_bgm_wav(),
    ] {
        assert!(wav.len() > 100_000);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 44_100);
        assert_eq!(&wav[36..40], b"data");
    }
}

#[test]
fn input_latching_preserves_jump_press_across_sub_step_frames() {
    let mut pending = InputState::default();
    pending.merge_frame(&InputState {
        right: true,
        jump_pressed: true,
        jump_held: true,
        ..Default::default()
    });
    pending.merge_frame(&InputState {
        right: true,
        jump_pressed: false,
        jump_held: true,
        ..Default::default()
    });
    assert!(pending.jump_pressed);
    assert!(pending.right);

    pending.clear_presses();
    assert!(!pending.jump_pressed);
    assert!(pending.right);
    assert!(pending.jump_held);
}
