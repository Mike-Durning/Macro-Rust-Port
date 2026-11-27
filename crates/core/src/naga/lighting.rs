use super::protocol::{Request, request};
use crate::Result;

/// Naga X lighting selectors documented by OpenRazer for this exact model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightingZone {
    ScrollWheel,
    SideButtons,
}

impl LightingZone {
    pub const ALL: [Self; 2] = [Self::ScrollWheel, Self::SideButtons];

    pub fn selector(self) -> u8 {
        match self {
            Self::ScrollWheel => 0x01,
            Self::SideButtons => 0x11,
        }
    }
}

pub fn brightness(zone: LightingZone) -> Request {
    request(0x0f, 0x84, 3, &[1, zone.selector()])
}

pub fn decode_brightness(zone: LightingZone, args: &[u8; 80]) -> Result<u8> {
    if args[..2] != [1, zone.selector()] {
        return Err(format!(
            "Naga X brightness response refers to another zone ({zone:?})"
        ));
    }
    Ok(args[2])
}

pub fn set_brightness(zone: LightingZone, level: u8) -> Request {
    request(0x0f, 4, 3, &[1, zone.selector(), level])
}

pub const DEFAULT_COLOR: [u8; 3] = [0, 255, 0];

pub fn static_color(zone: LightingZone, rgb: [u8; 3]) -> Request {
    request(
        0x0f,
        2,
        9,
        &[1, zone.selector(), 1, 0, 0, 1, rgb[0], rgb[1], rgb[2]],
    )
}
