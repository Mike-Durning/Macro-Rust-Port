const STORAGE_KEY: &str = "macro-rust-port.board-orientation";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Orientation(u16);

impl Orientation {
    pub fn from_degrees(degrees: u16) -> Self {
        Self(if matches!(degrees, 90 | 180 | 270) {
            degrees
        } else {
            0
        })
    }

    pub fn degrees(self) -> u16 {
        self.0
    }

    /// Rotate positions, never firmware slots or the readable labels.
    pub fn key_position(self, slot: usize) -> (usize, usize) {
        let (row, col) = (slot / 4, slot % 4);
        let (row, col) = match self.0 {
            90 => (col, 3 - row),
            180 => (3 - row, 4 - col),
            270 => (4 - col, row),
            _ => (row, col),
        };
        (row + 1, col + 1)
    }

    pub fn load() -> Self {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
            .and_then(|s| s.parse().ok())
            .map(Self::from_degrees)
            .unwrap_or_default()
    }

    pub fn save(self) {
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = storage.set_item(STORAGE_KEY, &self.0.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Orientation;
    use std::collections::HashSet;

    #[test]
    fn all_keys_fit_without_overlapping_the_rotated_knob_edge() {
        for degrees in [0, 90, 180, 270] {
            let orientation = Orientation::from_degrees(degrees);
            let positions: HashSet<_> = (0..16).map(|s| orientation.key_position(s)).collect();
            assert_eq!(positions.len(), 16);
            for (row, col) in positions {
                match degrees {
                    90 => assert!((1..=4).contains(&row) && (1..=4).contains(&col)),
                    180 => assert!((1..=4).contains(&row) && (2..=5).contains(&col)),
                    270 => assert!((2..=5).contains(&row) && (1..=4).contains(&col)),
                    _ => assert!((1..=4).contains(&row) && (1..=4).contains(&col)),
                }
            }
        }
    }

    #[test]
    fn corner_keys_follow_the_physical_board() {
        assert_eq!(Orientation::from_degrees(90).key_position(0), (1, 4));
        assert_eq!(Orientation::from_degrees(90).key_position(15), (4, 1));
        assert_eq!(Orientation::from_degrees(180).key_position(0), (4, 5));
        assert_eq!(Orientation::from_degrees(270).key_position(0), (5, 1));
        assert_eq!(Orientation::from_degrees(999), Orientation::default());
    }
}
