use crate::{
    Result, SLOT_COUNT,
    bindings::{Binding, MacroStep, common_modifiers, trigger},
    model::{Profile, Snapshot},
};

impl Profile {
    pub fn from_snapshot(snapshot: &Snapshot) -> Self {
        Self {
            format_version: 1,
            id: String::new(),
            name: "Current board".into(),
            bindings: snapshot
                .entries
                .iter()
                .copied()
                .map(Binding::from_entry)
                .collect(),
            lighting: crate::lighting::LightingSettings::from_block(&snapshot.lighting),
        }
    }
    pub fn validate(&self) -> Result<()> {
        if self.format_version != 1 {
            return Err("Unsupported profile format.".into());
        }
        crate::profile_names::validate_name(&self.name)?;
        if self.bindings.len() != SLOT_COUNT {
            return Err("Profiles must contain all 25 controls.".into());
        }
        self.lighting.validate()?;
        let reserved: Vec<_> = self
            .bindings
            .iter()
            .enumerate()
            .filter(|(_, b)| matches!(b, Binding::Macro { .. }))
            .map(|(i, _)| trigger(i))
            .collect();
        for (slot, binding) in self.bindings.iter().enumerate() {
            binding.validate()?;
            match binding {
                Binding::Hotkey { modifiers, key }
                    if reserved.contains(&(common_modifiers(*modifiers), *key)) =>
                {
                    return Err(format!(
                        "Control {} conflicts with a macro trigger.",
                        slot + 1
                    ));
                }
                Binding::Macro { steps } => {
                    for step in steps {
                        if let MacroStep::Hotkey { modifiers, key } = step
                            && reserved.contains(&(common_modifiers(*modifiers), *key))
                        {
                            return Err("A macro cannot invoke a reserved macro trigger.".into());
                        }
                    }
                }
                _ => (),
            }
        }
        Ok(())
    }
    pub fn entries(&self) -> Vec<[u8; 4]> {
        self.bindings
            .iter()
            .enumerate()
            .map(|(i, b)| b.entry(i))
            .collect()
    }
}
