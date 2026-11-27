use super::*;
use macro_core::{bindings::Binding, model::DeviceInfo};

struct Fake {
    state: Snapshot,
    writes: usize,
    fail: Option<usize>,
    damage: bool,
    full_reads: usize,
    lighting_reads: usize,
    lighting_writes: Vec<[u8; 11]>,
}
impl Board for Fake {
    fn snapshot(&mut self) -> anyhow::Result<Snapshot> {
        self.full_reads += 1;
        Ok(self.state.clone())
    }
    fn lighting_snapshot(&mut self) -> anyhow::Result<(DeviceInfo, [u8; 11])> {
        self.lighting_reads += 1;
        Ok((self.state.device.clone(), self.state.lighting))
    }
    fn write_entry(&mut self, slot: usize, entry: [u8; 4]) -> anyhow::Result<()> {
        self.writes += 1;
        self.state.entries[slot] = entry;
        if self.damage {
            self.state.entries[24] = [0x20, 0, 4, 0];
            self.damage = false;
        }
        if self.fail == Some(self.writes) {
            self.fail = None;
            anyhow::bail!("ack timeout after device changed");
        }
        Ok(())
    }
    fn write_lighting(&mut self, light: [u8; 11]) -> anyhow::Result<()> {
        self.lighting_writes.push(light);
        self.state.lighting = light;
        Ok(())
    }
}
fn fake() -> Fake {
    Fake {
        state: Snapshot {
            device: DeviceInfo {
                product_id: 0xDCFC,
                firmware: 101,
                profile_count: 6,
                current_profile: 0,
                layer_count: 1,
                current_layer: 1,
                serial: "test".into(),
            },
            entries: vec![[0x13, 0, 0, 0]; 25],
            lighting: [1, 0, 1, 4, 2, 0, 1, 255, 85, 255, 128],
        },
        writes: 0,
        fail: None,
        damage: false,
        full_reads: 0,
        lighting_reads: 0,
        lighting_writes: Vec::new(),
    }
}

#[test]
fn changed_controls_and_lighting_apply_and_verify() {
    let mut board = fake();
    let before = board.state.clone();
    let mut profile = Profile::from_snapshot(&before);
    profile.bindings[0] = Binding::Hotkey {
        modifiers: 3,
        key: 115,
    };
    profile.bindings[24] = Binding::Media { usage: 0xE9 };
    profile.lighting.value = 0;
    let expected = target(&profile, &before).unwrap();
    assert_eq!(apply(&mut board, &before, &expected).unwrap(), expected);
    assert_eq!(board.writes, 2);
}
#[test]
fn timeout_stops_without_retries_or_restoration_writes() {
    let mut board = fake();
    let before = board.state.clone();
    let mut expected = before.clone();
    expected.entries[0] = [0x20, 3, 115, 0];
    expected.entries[1] = [0x20, 0, 114, 0];
    board.fail = Some(2);
    assert!(apply(&mut board, &before, &expected).is_err());
    assert_eq!(board.writes, 2);
    assert_eq!(board.state, expected);
}
#[test]
fn unrelated_mutation_is_reported_without_more_writes() {
    let mut board = fake();
    let before = board.state.clone();
    let mut expected = before.clone();
    expected.entries[0] = [0x20, 0, 115, 0];
    board.damage = true;
    assert!(apply(&mut board, &before, &expected).is_err());
    assert_eq!(board.writes, 1);
}
#[test]
fn stale_state_causes_zero_writes() {
    let mut board = fake();
    let before = board.state.clone();
    board.state.entries[4] = [0x20, 0, 4, 0];
    assert!(apply(&mut board, &before, &before).is_err());
    assert_eq!(board.writes, 0);
}
#[test]
fn unknown_entry_cannot_be_moved_or_injected() {
    let board = fake();
    let mut profile = Profile::from_snapshot(&board.state);
    profile.bindings[0] = Binding::Raw {
        bytes: [0x60, 0, 0, 0],
    };
    assert!(target(&profile, &board.state).is_err());
}

#[test]
fn brightness_uses_one_final_write_without_table_reads_or_off() {
    let mut board = fake();
    let before = board.state.clone();
    let mut profile = Profile::from_snapshot(&before);
    profile.lighting.value = 13;
    let expected = target(&profile, &before).unwrap();
    assert_eq!(
        apply_lighting(&mut board, &before, &expected).unwrap(),
        expected
    );
    assert_eq!(board.full_reads, 0);
    assert_eq!(board.lighting_reads, 1);
    assert_eq!(board.lighting_writes, vec![expected.lighting]);
    assert_eq!(board.lighting_writes[0][2], 1);
    assert_eq!(board.state.entries, before.entries);
}

#[test]
fn stale_lighting_or_profile_rejects_the_fast_path_without_writing() {
    let mut board = fake();
    let before = board.state.clone();
    let mut expected = before.clone();
    expected.lighting[10] = 13;
    board.state.lighting[10] = 64;
    assert!(apply_lighting(&mut board, &before, &expected).is_err());
    board.state.lighting = before.lighting;
    board.state.device.current_profile = 1;
    assert!(apply_lighting(&mut board, &before, &expected).is_err());
    assert!(board.lighting_writes.is_empty());
    assert_eq!(board.writes, 0);
}
