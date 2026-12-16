pub mod boss;
pub mod enemy;
pub mod fireball;
pub mod item;
pub mod level;
pub mod physics;
pub mod player;
pub mod state;
pub mod types;
pub mod world_1_1;
pub mod world_1_2;
pub mod world_1_3;
pub mod world_1_4;

use crate::game::level::Level;
use crate::game::types::StageId;

pub fn build_stage(stage_id: StageId) -> Level {
    match stage_id {
        StageId::World1_1 => world_1_1::build_world_1_1(),
        StageId::World1_2 => world_1_2::build_world_1_2(),
        StageId::World1_3 => world_1_3::build_world_1_3(),
        StageId::World1_4 => world_1_4::build_world_1_4(),
    }
}
