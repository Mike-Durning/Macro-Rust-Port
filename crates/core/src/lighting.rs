use crate::Result;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightingSettings {
    pub mode: u8,
    pub speed: u8,
    pub hue: u8,
    pub saturation: u8,
    pub value: u8,
}

impl LightingSettings {
    pub fn from_block(block: &[u8; 11]) -> Self {
        Self {
            mode: block[2],
            speed: block[4],
            hue: block[8],
            saturation: block[9],
            value: block[10],
        }
    }
    pub fn validate(&self) -> Result<()> {
        if self.mode > 4 || self.speed > 4 || (self.mode == 4 && self.speed > 2) {
            return Err("Unsupported lighting effect or speed.".into());
        }
        Ok(())
    }
    pub fn block(&self, current: [u8; 11]) -> Result<[u8; 11]> {
        self.validate()?;
        let mut next = current;
        next[2] = self.mode;
        if self.mode == 0 {
            next[3..].fill(0);
            return Ok(next);
        }
        if current[2] == 0 {
            next[3] = 4;
        }
        next[4] = self.speed;
        next[6] = u8::from(self.mode <= 3);
        next[7] = if self.mode <= 3 { 255 } else { 7 };
        next[8..11].copy_from_slice(&if self.mode <= 3 {
            [self.hue, self.saturation, self.value]
        } else {
            [255; 3]
        });
        Ok(next)
    }
    pub fn color_hex(&self) -> String {
        let (r, g, b) = hsv_rgb(self.hue, self.saturation, 255);
        format!("#{r:02x}{g:02x}{b:02x}")
    }
    pub fn set_color(&mut self, hex: &str) {
        if hex.len() != 7 || !hex.starts_with('#') {
            return;
        }
        let Ok(rgb) = u32::from_str_radix(&hex[1..], 16) else {
            return;
        };
        let (h, s, _) = rgb_hsv((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
        self.hue = h;
        self.saturation = s;
    }
}

pub fn rgb_hsv(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let (r, g, b) = (r as f64 / 255., g as f64 / 255., b as f64 / 255.);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let diff = max - min;
    let hue = if diff == 0. {
        0.
    } else if max == r {
        ((g - b) / diff).rem_euclid(6.)
    } else if max == g {
        (b - r) / diff + 2.
    } else {
        (r - g) / diff + 4.
    };
    (
        (hue / 6. * 255.).round() as u8,
        if max == 0. {
            0
        } else {
            (diff / max * 255.).round() as u8
        },
        (max * 255.).round() as u8,
    )
}

pub fn hsv_rgb(h: u8, s: u8, v: u8) -> (u8, u8, u8) {
    let h = h as f64 / 255. * 6.;
    let s = s as f64 / 255.;
    let v = v as f64 / 255.;
    let c = v * s;
    let x = c * (1. - ((h % 2.) - 1.).abs());
    let m = v - c;
    let (r, g, b) = match h as u8 {
        0 | 6 => (c, x, 0.),
        1 => (x, c, 0.),
        2 => (0., c, x),
        3 => (0., x, c),
        4 => (x, 0., c),
        _ => (c, 0., x),
    };
    (
        ((r + m) * 255.).round() as u8,
        ((g + m) * 255.).round() as u8,
        ((b + m) * 255.).round() as u8,
    )
}
