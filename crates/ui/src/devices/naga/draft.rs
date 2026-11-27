use macro_core::naga::{
    bindings::MouseBinding,
    controls::default_function,
    lighting::DEFAULT_COLOR,
    model::{MouseChange, MouseSnapshot, brightness_value},
};

#[derive(Clone, PartialEq, Eq)]
pub struct Draft {
    pub bindings: [MouseBinding; 18],
    pub polling_rate: u16,
    pub dpi: u16,
    pub brightness: u8,
    pub color: Option<[u8; 3]>,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            bindings: std::array::from_fn(|i| MouseBinding::from_function(default_function(i))),
            polling_rate: 1000,
            dpi: 1000,
            brightness: brightness_value(10),
            color: None,
        }
    }
}

impl Draft {
    pub fn from_snapshot(snapshot: &MouseSnapshot, color: Option<[u8; 3]>) -> Self {
        Self {
            bindings: snapshot.functions.map(MouseBinding::from_function),
            polling_rate: snapshot.polling_rate,
            dpi: snapshot.dpi_x,
            brightness: snapshot.brightness,
            color,
        }
    }
    pub fn change(&mut self, change: &MouseChange) {
        match change {
            MouseChange::Binding { control, binding } => self.bindings[*control] = binding.clone(),
            MouseChange::PollingRate { hz } => self.polling_rate = *hz,
            MouseChange::Dpi { dpi } => self.dpi = *dpi,
            MouseChange::Brightness { percent } => self.brightness = brightness_value(*percent),
            MouseChange::Lighting { color, level } => {
                self.brightness = *level;
                self.color = *color;
            }
            MouseChange::Defaults => {
                self.polling_rate = 1000;
                self.dpi = 1000;
                self.brightness = brightness_value(10);
                self.color = Some(DEFAULT_COLOR);
            }
        }
    }
}
