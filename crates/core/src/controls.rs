/// Firmware 101 stores each encoder as press, counter-clockwise, clockwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnobAction {
    Press,
    CounterClockwise,
    Clockwise,
}

impl KnobAction {
    const WIRE_ORDER: [Self; 3] = [Self::Press, Self::CounterClockwise, Self::Clockwise];

    pub fn slot(self, knob: usize) -> usize {
        assert!(knob < 3, "Only three knobs are supported");
        let offset = match self {
            Self::Press => 0,
            Self::CounterClockwise => 1,
            Self::Clockwise => 2,
        };
        16 + knob * 3 + offset
    }

    pub fn from_slot(slot: usize) -> Option<Self> {
        (16..25)
            .contains(&slot)
            .then(|| Self::WIRE_ORDER[(slot - 16) % 3])
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Press => "Press",
            Self::CounterClockwise => "Counter-clockwise",
            Self::Clockwise => "Clockwise",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Press => "●",
            Self::CounterClockwise => "↺",
            Self::Clockwise => "↻",
        }
    }
}

pub fn control_name(slot: usize) -> String {
    if slot < 16 {
        return format!("Key {}", slot + 1);
    }
    let action = KnobAction::WIRE_ORDER[(slot - 16) % 3].label();
    format!("Knob {} · {action}", (slot - 16) / 3 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_encoder_directions_keep_their_firmware_slots() {
        for (knob, press, counterclockwise, clockwise) in
            [(0, 16, 17, 18), (1, 19, 20, 21), (2, 22, 23, 24)]
        {
            for (action, slot, label, symbol) in [
                (KnobAction::Press, press, "Press", "●"),
                (
                    KnobAction::CounterClockwise,
                    counterclockwise,
                    "Counter-clockwise",
                    "↺",
                ),
                (KnobAction::Clockwise, clockwise, "Clockwise", "↻"),
            ] {
                assert_eq!(action.slot(knob), slot);
                assert_eq!(KnobAction::from_slot(slot), Some(action));
                assert_eq!(control_name(slot), format!("Knob {} · {label}", knob + 1));
                assert_eq!(action.symbol(), symbol);
            }
        }
        for slot in 0..16 {
            assert_eq!(KnobAction::from_slot(slot), None);
        }
        assert_eq!(KnobAction::from_slot(25), None);
    }
}
