use super::*;
use macro_core::naga::controls::default_function;

pub(super) struct Fake {
    pub(super) state: MouseSnapshot,
    pub(super) writes: Vec<[u8; 90]>,
    pub(super) fail_at: Option<usize>,
    pub(super) corrupt: bool,
    pub(super) ignored_brightness: Option<u8>,
}
impl Fake {
    pub(super) fn new() -> Self {
        Self {
            state: MouseSnapshot {
                firmware: [1, 0],
                serial: "TEST-NAGA".into(),
                polling_rate: 1000,
                dpi_x: 1000,
                dpi_y: 1000,
                brightness: 26,
                side_brightness: 51,
                functions: std::array::from_fn(default_function),
            },
            writes: vec![],
            fail_at: None,
            corrupt: false,
            ignored_brightness: None,
        }
    }
    pub(super) fn request(&self, change: MouseChange) -> MouseApplyRequest {
        MouseApplyRequest {
            expected: self.state.clone(),
            change,
        }
    }
}
impl MouseIo for Fake {
    fn read_settings(&mut self) -> anyhow::Result<MouseSnapshot> {
        Ok(self.state.clone())
    }
    fn send(&mut self, request: Request) -> anyhow::Result<()> {
        let b = *request.bytes();
        self.writes.push(b);
        ensure!(self.fail_at != Some(self.writes.len()), "Simulated failure");
        let a = &b[8..];
        match (b[6], b[7]) {
            (0, 5) => {
                self.state.polling_rate = match a[0] {
                    1 => 1000,
                    2 => 500,
                    8 => 125,
                    _ => panic!(),
                }
            }
            (4, 5) => {
                self.state.dpi_x = u16::from_be_bytes([a[1], a[2]]);
                self.state.dpi_y = u16::from_be_bytes([a[3], a[4]]);
            }
            (15, 4) if self.ignored_brightness == Some(a[1]) => {}
            (15, 4) => match a[1] {
                1 => self.state.brightness = a[2],
                0x11 => self.state.side_brightness = a[2],
                _ => panic!("Unexpected lighting zone"),
            },
            (15, 2) => {}
            (2, 12) => {
                ensure!(a[0] == 0 && a[2] == 0, "Wrong profile/layer");
                let index = macro_core::naga::controls::CONTROL_IDS
                    .iter()
                    .position(|id| *id == a[1])
                    .unwrap();
                self.state.functions[index].copy_from_slice(&a[3..10]);
            }
            _ => panic!("Unexpected mutation"),
        }
        if self.corrupt {
            self.state.functions[0][6] ^= 1;
        }
        Ok(())
    }
}
