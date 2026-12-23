use crate::paint::color;
use macroquad::prelude::Color;

pub struct Theme {
    pub accent: Color,
    pub spotlight: Color,
    pub beam: f32,
    pub riser: Color,
    pub riser_top: Color,
    pub riser_trim: Color,
    pub chair: Color,
}

const DAYDREAM: Theme = Theme {
    accent: color(0xFFCB47),
    spotlight: color(0xFFFFFF),
    beam: 0.0,
    riser: color(0xA9603B),
    riser_top: color(0xD99A63),
    riser_trim: color(0xF6C995),
    chair: color(0x8A5A44),
};

const NIGHT_DRIVE: Theme = Theme {
    accent: color(0xFF5CA8),
    spotlight: color(0x7FE9FF),
    beam: 0.8,
    riser: color(0x241650),
    riser_top: color(0x3A2474),
    riser_trim: color(0x4FE6FF),
    chair: color(0x6A4FB0),
};

const LULLABY: Theme = Theme {
    accent: color(0xA9B8FF),
    spotlight: color(0xFFF1C2),
    beam: 0.7,
    riser: color(0x6673B8),
    riser_top: color(0x93A0DC),
    riser_trim: color(0xD5DBFF),
    chair: color(0x8B96D6),
};

const GRAND_FINALE: Theme = Theme {
    accent: color(0xF2B84B),
    spotlight: color(0xFFE2A8),
    beam: 1.3,
    riser: color(0x4A1226),
    riser_top: color(0x7C2038),
    riser_trim: color(0xF2B84B),
    chair: color(0xC89340),
};

const THEMES: [Theme; 4] = [DAYDREAM, NIGHT_DRIVE, LULLABY, GRAND_FINALE];

pub fn of(style: usize) -> &'static Theme {
    &THEMES[style % THEMES.len()]
}
