use macroquad::prelude::*;

pub struct SpriteAtlas {
    pub mario_small_idle: Texture2D,
    pub mario_small_walk1: Texture2D,
    pub mario_small_walk2: Texture2D,
    pub mario_small_jump: Texture2D,
    pub mario_small_skid: Texture2D,
    pub mario_small_dead: Texture2D,
    pub mario_super_idle: Texture2D,
    pub mario_super_walk1: Texture2D,
    pub mario_super_jump: Texture2D,
    pub mario_fire_idle: Texture2D,
    pub mario_fire_walk1: Texture2D,
    pub mario_fire_jump: Texture2D,
    pub goomba_walk1: Texture2D,
    pub goomba_walk2: Texture2D,
    pub goomba_squashed: Texture2D,
    pub koopa_walk1: Texture2D,
    pub koopa_walk2: Texture2D,
    pub koopa_shell: Texture2D,
    pub mushroom: Texture2D,
    pub fire_flower_1: Texture2D,
    pub fire_flower_2: Texture2D,
    pub fireball: Texture2D,
    pub bowser_1: Texture2D,
    pub bowser_2: Texture2D,
    pub bowser_flame: Texture2D,
    pub axe: Texture2D,
    pub princess: Texture2D,
    pub coin: Texture2D,
}

impl SpriteAtlas {
    pub fn build() -> Self {
        Self {
            mario_small_idle: make_texture(MARIO_SMALL_IDLE, mario_palette),
            mario_small_walk1: make_texture(MARIO_SMALL_WALK1, mario_palette),
            mario_small_walk2: make_texture(MARIO_SMALL_WALK2, mario_palette),
            mario_small_jump: make_texture(MARIO_SMALL_JUMP, mario_palette),
            mario_small_skid: make_texture(MARIO_SMALL_SKID, mario_palette),
            mario_small_dead: make_texture(MARIO_SMALL_DEAD, mario_palette),
            mario_super_idle: make_texture(MARIO_SUPER_IDLE, mario_palette),
            mario_super_walk1: make_texture(MARIO_SUPER_WALK1, mario_palette),
            mario_super_jump: make_texture(MARIO_SUPER_JUMP, mario_palette),
            mario_fire_idle: make_texture(MARIO_SUPER_IDLE, fire_mario_palette),
            mario_fire_walk1: make_texture(MARIO_SUPER_WALK1, fire_mario_palette),
            mario_fire_jump: make_texture(MARIO_SUPER_JUMP, fire_mario_palette),
            goomba_walk1: make_texture(GOOMBA_WALK1, goomba_palette),
            goomba_walk2: make_texture(GOOMBA_WALK2, goomba_palette),
            goomba_squashed: make_texture(GOOMBA_SQUASHED, goomba_palette),
            koopa_walk1: make_texture(KOOPA_WALK1, koopa_palette),
            koopa_walk2: make_texture(KOOPA_WALK2, koopa_palette),
            koopa_shell: make_texture(KOOPA_SHELL, koopa_palette),
            mushroom: make_texture(MUSHROOM_SPRITE, mushroom_palette),
            fire_flower_1: make_texture(FIRE_FLOWER_SPRITE, fire_flower_palette_a),
            fire_flower_2: make_texture(FIRE_FLOWER_SPRITE, fire_flower_palette_b),
            fireball: make_texture(FIREBALL_SPRITE, fireball_palette),
            bowser_1: make_texture(BOWSER_SPRITE_1, bowser_palette),
            bowser_2: make_texture(BOWSER_SPRITE_2, bowser_palette),
            bowser_flame: make_texture(BOWSER_FLAME_SPRITE, fireball_palette),
            axe: make_texture(AXE_SPRITE, axe_palette),
            princess: make_texture(PRINCESS_SPRITE, princess_palette),
            coin: make_texture(COIN_SPRITE, coin_palette),
        }
    }
}

fn make_texture(rows: &[&str], palette: fn(u8) -> Option<[u8; 4]>) -> Texture2D {
    let height = rows.len() as u16;
    let width = rows[0].len() as u16;
    let mut bytes = vec![0_u8; width as usize * height as usize * 4];

    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if let Some(rgba) = palette(ch) {
                let idx = (y * width as usize + x) * 4;
                bytes[idx..idx + 4].copy_from_slice(&rgba);
            }
        }
    }

    let image = Image {
        bytes,
        width,
        height,
    };
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
}

fn mario_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'R' => Some([228, 38, 28, 255]),
        b'B' => Some([32, 64, 212, 255]),
        b'S' => Some([252, 188, 132, 255]),
        b'H' => Some([116, 62, 16, 255]),
        b'Y' => Some([252, 216, 48, 255]),
        b'W' => Some([252, 252, 252, 255]),
        b'K' => Some([24, 24, 24, 255]),
        _ => None,
    }
}

fn fire_mario_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'R' => Some([252, 252, 252, 255]),
        b'B' => Some([228, 44, 28, 255]),
        b'S' => Some([252, 188, 132, 255]),
        b'H' => Some([168, 56, 16, 255]),
        b'Y' => Some([252, 216, 48, 255]),
        b'W' => Some([252, 252, 252, 255]),
        b'K' => Some([24, 24, 24, 255]),
        _ => None,
    }
}

fn fire_flower_palette_a(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'O' => Some([236, 68, 24, 255]),
        b'Y' => Some([252, 208, 48, 255]),
        b'W' => Some([252, 252, 240, 255]),
        b'G' => Some([0, 176, 40, 255]),
        b'L' => Some([120, 232, 80, 255]),
        b'K' => Some([24, 24, 24, 255]),
        _ => None,
    }
}

fn fire_flower_palette_b(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'O' => Some([252, 208, 48, 255]),
        b'Y' => Some([252, 252, 240, 255]),
        b'W' => Some([236, 68, 24, 255]),
        b'G' => Some([0, 176, 40, 255]),
        b'L' => Some([120, 232, 80, 255]),
        b'K' => Some([24, 24, 24, 255]),
        _ => None,
    }
}

fn fireball_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'R' => Some([232, 52, 20, 255]),
        b'O' => Some([252, 148, 28, 255]),
        b'Y' => Some([252, 236, 112, 255]),
        _ => None,
    }
}

fn bowser_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'G' => Some([0, 148, 36, 255]),
        b'L' => Some([96, 208, 72, 255]),
        b'Y' => Some([248, 204, 84, 255]),
        b'R' => Some([216, 44, 28, 255]),
        b'W' => Some([252, 252, 252, 255]),
        b'K' => Some([20, 20, 20, 255]),
        _ => None,
    }
}

fn axe_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'Y' => Some([252, 212, 52, 255]),
        b'O' => Some([208, 132, 20, 255]),
        b'W' => Some([252, 252, 240, 255]),
        b'H' => Some([148, 84, 36, 255]),
        _ => None,
    }
}

fn princess_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'P' => Some([248, 128, 176, 255]),
        b'W' => Some([252, 244, 248, 255]),
        b'Y' => Some([252, 212, 56, 255]),
        b'S' => Some([252, 204, 156, 255]),
        b'K' => Some([24, 24, 24, 255]),
        _ => None,
    }
}

fn goomba_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'M' => Some([176, 84, 24, 255]),
        b'D' => Some([108, 44, 12, 255]),
        b'S' => Some([248, 208, 152, 255]),
        b'K' => Some([20, 20, 20, 255]),
        b'W' => Some([252, 252, 252, 255]),
        _ => None,
    }
}

fn koopa_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'G' => Some([0, 168, 48, 255]),
        b'L' => Some([120, 224, 96, 255]),
        b'Y' => Some([252, 204, 68, 255]),
        b'W' => Some([252, 252, 252, 255]),
        b'K' => Some([20, 20, 20, 255]),
        _ => None,
    }
}

fn mushroom_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'R' => Some([228, 36, 28, 255]),
        b'W' => Some([252, 248, 232, 255]),
        b'S' => Some([248, 204, 148, 255]),
        b'K' => Some([24, 24, 24, 255]),
        _ => None,
    }
}

fn coin_palette(ch: u8) -> Option<[u8; 4]> {
    match ch {
        b'Y' => Some([252, 212, 48, 255]),
        b'O' => Some([224, 140, 20, 255]),
        b'W' => Some([255, 248, 180, 255]),
        _ => None,
    }
}

const MARIO_SMALL_IDLE: &[&str] = &[
    "....RRRRRR......",
    "...RRRRRRRRRR...",
    "...HHHSSKSS.....",
    "..HSHSSSKSSS....",
    "..HSHHSSSKSSS...",
    "..HHSSSSKKKK....",
    "....SSSSSSSS....",
    "...RRBRRR.......",
    "..RRRBRRBRRR....",
    ".RRRRBBBBBBBB...",
    ".SS.RBYBBYBR.SS.",
    ".SSSBBBBBBBBSSS.",
    "..SSBBBBBBBBSS..",
    "....BBB..BBB....",
    "...HHH....HHH...",
    "..HHHH....HHHH..",
];

const MARIO_SMALL_WALK1: &[&str] = &[
    "....RRRRRR......",
    "...RRRRRRRRRR...",
    "...HHHSSKSS.....",
    "..HSHSSSKSSS....",
    "..HSHHSSSKSSS...",
    "..HHSSSSKKKK....",
    "....SSSSSSSS....",
    "...RRBRRRR......",
    "..RRRBRRBRRR....",
    "..SSSBBBBBBSS...",
    "..SS.BYBBYB.S...",
    "....BBBBBBBB....",
    "...BBB....BBB...",
    "..HHH......HHH..",
    "..HHH.......HH..",
    "................",
];

const MARIO_SMALL_WALK2: &[&str] = &[
    "....RRRRRR......",
    "...RRRRRRRRRR...",
    "...HHHSSKSS.....",
    "..HSHSSSKSSS....",
    "..HSHHSSSKSSS...",
    "..HHSSSSKKKK....",
    "....SSSSSSSS....",
    "....RRBRRR......",
    "...RRBRRBRR.....",
    "...RRBBBBBB.....",
    "...SSBYBBYBS....",
    "....BBBBBBB.....",
    "....BBBBBB......",
    ".....HHHH.......",
    "....HHHHHH......",
    "................",
];

const MARIO_SMALL_JUMP: &[&str] = &[
    "....RRRRRR..SSS.",
    "...RRRRRRRRRRSS.",
    "...HHHSSKSS..SR.",
    "..HSHSSSKSSS.RR.",
    "..HSHHSSSKSSSRR.",
    "..HHSSSSKKKKRR..",
    "....SSSSSSSSRR..",
    "..RRRBRRRRRR....",
    ".SSRRBBBBBBB....",
    ".SSS.BYBBYBB....",
    "....BBBBBBBBB...",
    "...BBBB...BBBB..",
    "..HHH.......HHH.",
    ".HHH........HHH.",
    "................",
    "................",
];

const MARIO_SMALL_SKID: &[&str] = &[
    "....RRRRRR......",
    "...RRRRRRRRRR...",
    "...HHHSSKSS.....",
    "..HSHSSSKSSS....",
    "..HSHHSSSKSSS...",
    "..HHSSSSKKKK....",
    "....SSSSSSSS....",
    "..RRRRBRRR......",
    ".SSRRBBBBBRR....",
    ".SSSBBBBBBBB....",
    "....BYBBYBBB....",
    "....BBBBBBBB....",
    "...BBBB..BBB....",
    "..HHHH....HHH...",
    "................",
    "................",
];

const MARIO_SMALL_DEAD: &[&str] = &[
    "....RRRRRR......",
    "...RRRRRRRRRR...",
    "..HHHHHHHHHHH...",
    "..HSSKSSSKSSH...",
    "..HSSSSSSSSSH...",
    "...SSKKKKKSS....",
    "....SSSSSSSS....",
    ".SS.RRBRRRR.SS..",
    ".SSRRRBBBBBRSS..",
    "..RRRBYBBYBRR...",
    "....BBBBBBBB....",
    "...BBB....BBB...",
    "..HHH......HHH..",
    "................",
    "................",
    "................",
];

const MARIO_SUPER_IDLE: &[&str] = &[
    "....RRRRRR......",
    "...RRRRRRRRRR...",
    "...RRRRRRRRRR...",
    "...HHHSSKSS.....",
    "..HSHSSSKSSS....",
    "..HSHHSSSKSSS...",
    "..HHSSSSKKKK....",
    "....SSSSSSSS....",
    "....SSSSSSSS....",
    "...RRRBRRRRR....",
    "..RRRRBRRBRRRR..",
    "..RRRRBRRBRRRR..",
    ".RRRRBBBBBBBRRR.",
    ".RRRRBBBBBBBRRR.",
    ".SS.RBYBBYBR.SS.",
    ".SSSBBBBBBBBSSS.",
    ".SSSBBBBBBBBSSS.",
    "..SSBBBBBBBBSS..",
    "....BBBBBBBB....",
    "....BBBBBBBB....",
    "...BBBB..BBBB...",
    "...BBBB..BBBB...",
    "...BBBB..BBBB...",
    "...BBB....BBB...",
    "...BBB....BBB...",
    "..HHHH....HHHH..",
    "..HHHH....HHHH..",
    ".HHHHH....HHHHH.",
    ".HHHHH....HHHHH.",
    "................",
];

const MARIO_SUPER_WALK1: &[&str] = &[
    "....RRRRRR......",
    "...RRRRRRRRRR...",
    "...RRRRRRRRRR...",
    "...HHHSSKSS.....",
    "..HSHSSSKSSS....",
    "..HSHHSSSKSSS...",
    "..HHSSSSKKKK....",
    "....SSSSSSSS....",
    "....SSSSSSSS....",
    "...RRRBRRRRR....",
    "..RRRRBRRBRRRR..",
    "..SSRRBRRBRRSS..",
    "..SS.BBBBBB.SS..",
    ".....BBBBBB.....",
    "....BBYBBYBB....",
    "....BBBBBBBB....",
    "....BBBBBBBB....",
    "...BBBB..BBBB...",
    "..BBBB....BBBB..",
    "..BBB......BBB..",
    "..BBB......BBB..",
    ".HHH........HHH.",
    ".HHH........HHH.",
    ".HHH........HHH.",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

const MARIO_SUPER_JUMP: &[&str] = &[
    "....RRRRRR..SSS.",
    "...RRRRRRRRRRSS.",
    "...RRRRRRRRRRSR.",
    "...HHHSSKSS..RR.",
    "..HSHSSSKSSS.RR.",
    "..HSHHSSSKSSSRR.",
    "..HHSSSSKKKKRR..",
    "....SSSSSSSSRR..",
    "...RRRBRRRRRRR..",
    "..RRRRBRRBRRR...",
    ".SSRRBBBBBBBB...",
    ".SSS.BYBBYBBB...",
    ".....BBBBBBBB...",
    "....BBBBBBBBB...",
    "...BBBB...BBBB..",
    "..BBBB.....BBBB.",
    "..BBB.......BBB.",
    ".HHH.........HHH",
    ".HHH.........HHH",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

const GOOMBA_WALK1: &[&str] = &[
    "......MMMM......",
    "....MMMMMMMM....",
    "...MMMMMMMMMM...",
    "..MMMMMMMMMMMM..",
    ".MMMKKMMMMKKMMM.",
    ".MMMWKMMMMKWMMM.",
    ".MMMWKMMMMKWMMM.",
    ".MMMMMMMMMMMMMM.",
    "..MMMMMMMMMMMM..",
    "....SSSSSSSS....",
    "...SSSSSSSSSS...",
    "...SSSSSSSSSS...",
    "..KKKK....SSSS..",
    ".KKKKKK....KKK..",
    ".KKKKKK.........",
    "................",
];

const GOOMBA_WALK2: &[&str] = &[
    "......MMMM......",
    "....MMMMMMMM....",
    "...MMMMMMMMMM...",
    "..MMMMMMMMMMMM..",
    ".MMMKKMMMMKKMMM.",
    ".MMMWKMMMMKWMMM.",
    ".MMMWKMMMMKWMMM.",
    ".MMMMMMMMMMMMMM.",
    "..MMMMMMMMMMMM..",
    "....SSSSSSSS....",
    "...SSSSSSSSSS...",
    "...SSSSSSSSSS...",
    "..SSSS....KKKK..",
    "..KKK....KKKKKK.",
    ".........KKKKKK.",
    "................",
];

const GOOMBA_SQUASHED: &[&str] = &[
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..MMMMMMMMMMMM..",
    ".MMKKMMMMMMKKMM.",
    ".MMMMMMMMMMMMMM.",
    ".DDDDDDDDDDDDDD.",
    "..SSSSSSSSSSSS..",
    "..KKKK....KKKK..",
    "................",
    "................",
];

const KOOPA_WALK1: &[&str] = &[
    "....YYYY........",
    "...YYYYYY.......",
    "..YYWKYWYY......",
    "..YYWKYWYY......",
    "..YYYYYYYY......",
    "...YYYYYY.......",
    "....YYYY.GGGG...",
    ".....YYYGGGGGG..",
    ".....YYGGGLGGGG.",
    ".....YYGGGLGGGG.",
    ".....YYGGGGGGGG.",
    ".....YYGGGGGGGG.",
    ".....YYGWWWWWWG.",
    "......YWWWWWWWW.",
    "......YYYYYYYY..",
    ".....YYY....YYY.",
    "....YYY......YYY",
    "....KKK......KKK",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

const KOOPA_WALK2: &[&str] = &[
    "....YYYY........",
    "...YYYYYY.......",
    "..YYWKYWYY......",
    "..YYWKYWYY......",
    "..YYYYYYYY......",
    "...YYYYYY.......",
    "....YYYY.GGGG...",
    ".....YYYGGGGGG..",
    ".....YYGGGLGGGG.",
    ".....YYGGGLGGGG.",
    ".....YYGGGGGGGG.",
    ".....YYGGGGGGGG.",
    ".....YYGWWWWWWG.",
    "......YWWWWWWWW.",
    "......YYYYYYYY..",
    "......YYY..YYY..",
    "......YYY..YYY..",
    "......KKK..KKK..",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

const KOOPA_SHELL: &[&str] = &[
    "....GGGGGGGG....",
    "..GGGGLLLLGGGG..",
    ".GGGLLGGGGLLGGG.",
    ".GGGGGGGGGGGGGG.",
    "GGGGGGGGGGGGGGGG",
    "GGGLGGGGGGGGLGGG",
    "GGGGGGGGGGGGGGGG",
    ".GGGGGGGGGGGGGG.",
    ".GWWWWWWWWWWWWG.",
    "..WWWWWWWWWWWW..",
    "...KKKKKKKKKK...",
    "................",
    "................",
    "................",
];

const MUSHROOM_SPRITE: &[&str] = &[
    ".....RRRRRR.....",
    "...RRRRRRRRRR...",
    "..RRWWRRRRWWWR..",
    ".RRWWWWRRWWWWWR.",
    ".RRWWWWRRWWWWWR.",
    "RRRRWWRRRRWWWRRR",
    "RRRRRRRRRRRRRRRR",
    "RRRRRRRRRRRRRRRR",
    ".KKKKKKKKKKKKKK.",
    "...SSSSSSSSSS...",
    "...SSSKSSKSSS...",
    "...SSSKSSKSSS...",
    "...SSSSSSSSSS...",
    "....SSSSSSSS....",
    ".....KKKKKK.....",
    "................",
];

const COIN_SPRITE: &[&str] = &[
    "....OOOOOO......",
    "...OYYYYYYO.....",
    "..OYYWWWWYYO....",
    "..OYWYYYYYYO....",
    "..OYWYYYYYYO....",
    "..OYWYYYYYYO....",
    "..OYWYYYYYYO....",
    "..OYWYYYYYYO....",
    "..OYWYYYYYYO....",
    "..OYYYYYYYYO....",
    "...OYYYYYYO.....",
    "....OOOOOO......",
];

const FIRE_FLOWER_SPRITE: &[&str] = &[
    "....OOOOOOOO....",
    "..OOYYYYYYYYOO..",
    ".OYYWWWWWWWWYYO.",
    ".OYWWKWKKWKWWYO.",
    ".OYWWKWKKWKWWYO.",
    ".OYYWWWWWWWWYYO.",
    "..OOYYYYYYYYOO..",
    "....OOOOOOOO....",
    ".......GG.......",
    "..GG...GG...GG..",
    ".GLLG..GG..GLLG.",
    ".GLLGGGGGGGGLLG.",
    "..GGGGGGGGGGGG..",
    "....GGGGGGGG....",
    "......GGGG......",
    "................",
];

const FIREBALL_SPRITE: &[&str] = &[
    "..RRRR..",
    ".ROOOOR.",
    "ROYYYYOR",
    "ROYYYYOR",
    "ROYYYYOR",
    "ROYYYYOR",
    ".ROOOOR.",
    "..RRRR..",
];

const BOWSER_SPRITE_1: &[&str] = &[
    "......WW..RR....",
    "....GGGGWRRR....",
    "..GGWKKGGGGW....",
    ".GGGWWKGGGGGG...",
    "GGGGGGGGGGWWGG..",
    "GYYYYGGGGGLLGGG.",
    ".YYYYYYYYGLLGGGG",
    "..YYYYYYGGLLGGWG",
    "...YYYYGGGLLGGWG",
    "...YYYYGGGLLGGG.",
    "..GYYYYGGGLLGGG.",
    ".GGYYYYGGGGGGGG.",
    ".GGYYYYGGGGG....",
    "..GYYYYGG.......",
    "..GGG..GGG......",
    ".WWKK..WWKK.....",
];

const BOWSER_SPRITE_2: &[&str] = &[
    "......WW..RR....",
    "....GGGGWRRR....",
    "..GGWKKGGGGW....",
    ".GGGWWKGGGGGG...",
    "GGGGGGGGGGWWGG..",
    "GYYYYGGGGGLLGGG.",
    ".YYYYYYYYGLLGGGG",
    "..YYYYYYGGLLGGWG",
    "...YYYYGGGLLGGWG",
    "...YYYYGGGLLGGG.",
    "..GYYYYGGGLLGGG.",
    ".GGYYYYGGGGGGGG.",
    ".GGYYYYGGGGG....",
    "...GYYYYGG......",
    "...GGG.GGG......",
    "..WWKK.WWKK.....",
];

const BOWSER_FLAME_SPRITE: &[&str] = &[
    "....RRRRRRRR....",
    "..RROOOOOOOORR..",
    ".ROOYYYYYYYYOOR.",
    "ROYYYYYYYYYYYYOR",
    "ROYYYYYYYYYYYYOR",
    ".ROOYYYYYYYYOOR.",
    "..RROOOOOOOORR..",
    "....RRRRRRRR....",
];

const AXE_SPRITE: &[&str] = &[
    "......OOOO......",
    "....OOYYYYOO....",
    "...OYYWWWWYYO...",
    "..OYYWYYYYWYYO..",
    "..OYYYYYYYYYYO..",
    "...OOYYYYYYOO...",
    ".....OOHHOO.....",
    ".......HH.......",
    ".......HH.......",
    ".......HH.......",
    ".......HH.......",
    ".......HH.......",
    "......HHHH......",
    "................",
    "................",
    "................",
];

const PRINCESS_SPRITE: &[&str] = &[
    "......YYYY......",
    ".....YWWWWY.....",
    ".....YYYYYY.....",
    "....YYYYYYYY....",
    "....YSSKSSSY....",
    "....YSSSSSSY....",
    ".....SSSSSS.....",
    "....PPPPPPPP....",
    "...PPPWWWWPPP...",
    "...PPPPPPPPPP...",
    "..PPPPPPPPPPPP..",
    "..PPPPWWWWPPPP..",
    "..PPPPPPPPPPPP..",
    ".PPPPPPPPPPPPPP.",
    ".WWWWWWWWWWWWWW.",
    "....KK....KK....",
];
