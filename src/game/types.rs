pub const TILE_SIZE: f32 = 16.0;
pub const LEVEL_HEIGHT_TILES: usize = 15;
pub const VIEWPORT_WIDTH: f32 = 320.0;
pub const VIEWPORT_HEIGHT: f32 = 240.0;
pub const FIXED_DT: f32 = 1.0 / 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StageId {
    World1_1,
    World1_2,
    World1_3,
    World1_4,
}

impl StageId {
    pub const ALL: [StageId; 4] = [
        StageId::World1_1,
        StageId::World1_2,
        StageId::World1_3,
        StageId::World1_4,
    ];

    pub fn code(self) -> &'static str {
        match self {
            StageId::World1_1 => "1-1",
            StageId::World1_2 => "1-2",
            StageId::World1_3 => "1-3",
            StageId::World1_4 => "1-4",
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            StageId::World1_1 => Some(StageId::World1_2),
            StageId::World1_2 => Some(StageId::World1_3),
            StageId::World1_3 => Some(StageId::World1_4),
            StageId::World1_4 => None,
        }
    }

    pub fn cycle_next(self) -> Self {
        self.next().unwrap_or(StageId::World1_1)
    }

    pub fn cycle_prev(self) -> Self {
        match self {
            StageId::World1_1 => StageId::World1_4,
            StageId::World1_2 => StageId::World1_1,
            StageId::World1_3 => StageId::World1_2,
            StageId::World1_4 => StageId::World1_3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StageTheme {
    Overworld,
    Underground,
    Athletic,
    Castle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BgmTrack {
    Overworld,
    Underground,
    Castle,
}

impl StageTheme {
    pub fn bgm_track(self) -> BgmTrack {
        match self {
            StageTheme::Overworld | StageTheme::Athletic => BgmTrack::Overworld,
            StageTheme::Underground => BgmTrack::Underground,
            StageTheme::Castle => BgmTrack::Castle,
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
    pub run: bool,
    pub fire_pressed: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub confirm_pressed: bool,
    pub restart_pressed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundEvent {
    Jump,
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
