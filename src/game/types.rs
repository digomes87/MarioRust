pub const TILE_SIZE: f32 = 16.0;
pub const LEVEL_HEIGHT_TILES: usize = 15;
pub const VIEWPORT_WIDTH: f32 = 320.0;
pub const VIEWPORT_HEIGHT: f32 = 240.0;
pub const FIXED_DT: f32 = 1.0 / 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StageId {
    pub world: u8,
    pub stage: u8,
}

impl StageId {
    pub const WORLD_1_1: Self = Self { world: 1, stage: 1 };
    pub const WORLD_1_2: Self = Self { world: 1, stage: 2 };
    pub const WORLD_1_3: Self = Self { world: 1, stage: 3 };
    pub const WORLD_1_4: Self = Self { world: 1, stage: 4 };
    pub const WORLD_8_4: Self = Self { world: 8, stage: 4 };
    pub const WORLD_9_1: Self = Self { world: 9, stage: 1 };
    pub const WORLD_9_4: Self = Self { world: 9, stage: 4 };

    pub const fn new(world: u8, stage: u8) -> Self {
        Self { world, stage }
    }

    pub fn all() -> Vec<Self> {
        let mut stages = Vec::with_capacity(36);
        for world in 1..=9 {
            for stage in 1..=4 {
                stages.push(Self::new(world, stage));
            }
        }
        stages
    }

    pub fn code(self) -> String {
        format!("{}-{}", self.world, self.stage)
    }

    pub fn is_final_castle(self) -> bool {
        self.world == 9 && self.stage == 4
    }

    pub fn next(self) -> Option<Self> {
        if self.stage < 4 {
            return Some(Self::new(self.world, self.stage + 1));
        }
        if self.world < 9 {
            return Some(Self::new(self.world + 1, 1));
        }
        None
    }

    pub fn cycle_stage_next(self) -> Self {
        let next_stage = if self.stage >= 4 { 1 } else { self.stage + 1 };
        Self::new(self.world, next_stage)
    }

    pub fn cycle_stage_prev(self) -> Self {
        let prev_stage = if self.stage <= 1 { 4 } else { self.stage - 1 };
        Self::new(self.world, prev_stage)
    }

    pub fn cycle_world_next(self) -> Self {
        let next_world = if self.world >= 9 { 1 } else { self.world + 1 };
        Self::new(next_world, self.stage)
    }

    pub fn cycle_world_prev(self) -> Self {
        let prev_world = if self.world <= 1 { 9 } else { self.world - 1 };
        Self::new(prev_world, self.stage)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StageTheme {
    Overworld,
    Underground,
    Athletic,
    Castle,
    Underwater,
    Night,
    Starlight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BgmTrack {
    Overworld,
    Underground,
    Underwater,
    Castle,
    Starlight,
}

impl StageTheme {
    pub fn is_underwater(self) -> bool {
        self == StageTheme::Underwater
    }

    pub fn bgm_track(self) -> BgmTrack {
        match self {
            StageTheme::Overworld | StageTheme::Athletic | StageTheme::Night => BgmTrack::Overworld,
            StageTheme::Underground => BgmTrack::Underground,
            StageTheme::Underwater => BgmTrack::Underwater,
            StageTheme::Castle => BgmTrack::Castle,
            StageTheme::Starlight => BgmTrack::Starlight,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2f {
    pub x: f32,
    pub y: f32,
}

impl Vec2f {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn left(&self) -> f32 {
        self.x
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn top(&self) -> f32 {
        self.y
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn center_x(&self) -> f32 {
        self.x + self.w * 0.5
    }

    pub fn center_y(&self) -> f32 {
        self.y + self.h * 0.5
    }

    pub fn intersects(&self, other: &RectF) -> bool {
        self.left() < other.right()
            && self.right() > other.left()
            && self.top() < other.bottom()
            && self.bottom() > other.top()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
}

impl Direction {
    pub fn sign(self) -> f32 {
        match self {
            Direction::Left => -1.0,
            Direction::Right => 1.0,
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub left_pressed: bool,
    pub right_pressed: bool,
    pub up_pressed: bool,
    pub down_pressed: bool,
    pub run: bool,
    pub fire_pressed: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub confirm_pressed: bool,
    pub restart_pressed: bool,
}

impl InputState {
    pub fn merge_frame(&mut self, frame: &InputState) {
        self.left = frame.left;
        self.right = frame.right;
        self.run = frame.run;
        self.jump_held = frame.jump_held;

        self.left_pressed |= frame.left_pressed;
        self.right_pressed |= frame.right_pressed;
        self.up_pressed |= frame.up_pressed;
        self.down_pressed |= frame.down_pressed;
        self.fire_pressed |= frame.fire_pressed;
        self.jump_pressed |= frame.jump_pressed;
        self.confirm_pressed |= frame.confirm_pressed;
        self.restart_pressed |= frame.restart_pressed;
    }

    pub fn clear_presses(&mut self) {
        self.left_pressed = false;
        self.right_pressed = false;
        self.up_pressed = false;
        self.down_pressed = false;
        self.fire_pressed = false;
        self.jump_pressed = false;
        self.confirm_pressed = false;
        self.restart_pressed = false;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundEvent {
    Jump,
    Spring,
    Coin,
    Bump,
    BrickBreak,
    PowerUpAppear,
    PowerUpCollect,
    Fireball,
    BowserFire,
    BridgeCollapse,
    Stomp,
    Kick,
    Shrink,
    Die,
    Flagpole,
    StageClear,
}
