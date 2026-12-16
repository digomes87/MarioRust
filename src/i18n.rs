use serde::Deserialize;

const EN_JSON: &str = include_str!("../assets/i18n/en.json");
const PT_BR_JSON: &str = include_str!("../assets/i18n/pt-BR.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    En,
    PtBr,
}

impl Locale {
    pub fn toggle(self) -> Self {
        match self {
            Locale::En => Locale::PtBr,
            Locale::PtBr => Locale::En,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TextCatalog {
    pub window_title: String,
    pub hud_mario: String,
    pub hud_world: String,
    pub hud_time: String,
    pub hud_lives: String,
    pub title_heading: String,
    pub title_stage_select: String,
    pub title_prompt: String,
    pub controls_hint: String,
    pub game_over_heading: String,
    pub game_over_prompt: String,
    pub stage_clear_heading: String,
    pub stage_clear_subtitle: String,
    pub stage_clear_score: String,
    pub stage_clear_prompt: String,
    pub castle_clear_heading: String,
    pub castle_clear_subtitle: String,
    pub world_clear_heading: String,
    pub world_clear_subtitle: String,
    pub world_clear_prompt: String,
}

impl TextCatalog {
    pub fn load(locale: Locale) -> Self {
        let raw = match locale {
            Locale::En => EN_JSON,
            Locale::PtBr => PT_BR_JSON,
        };
        serde_json::from_str(raw).expect("embedded i18n catalog must be valid JSON")
    }
}
