pub mod boss;
pub mod enemy;
pub mod fireball;
pub mod item;
pub mod level;
pub mod level_builder;
pub mod physics;
pub mod player;
pub mod state;
pub mod types;
pub mod world_1_1;
pub mod world_1_2;
pub mod world_1_3;
pub mod world_1_4;
pub mod world_2;
pub mod world_3;
pub mod world_4;
pub mod world_5;
pub mod world_6;
pub mod world_7;
pub mod world_8;
pub mod world_9;

use crate::game::level::Level;
use crate::game::types::StageId;

pub fn build_stage(stage_id: StageId) -> Level {
    match (stage_id.world, stage_id.stage) {
        (1, 1) => world_1_1::build_world_1_1(),
        (1, 2) => world_1_2::build_world_1_2(),
        (1, 3) => world_1_3::build_world_1_3(),
        (1, 4) => world_1_4::build_world_1_4(),
        (2, s) => world_2::build_world_2(s),
        (3, s) => world_3::build_world_3(s),
        (4, s) => world_4::build_world_4(s),
        (5, s) => world_5::build_world_5(s),
        (6, s) => world_6::build_world_6(s),
        (7, s) => world_7::build_world_7(s),
        (8, s) => world_8::build_world_8(s),
        (9, s) => world_9::build_world_9(s),
        _ => world_1_1::build_world_1_1(),
    }
}
