use super::Board;
use anyhow::{Context, anyhow, ensure};
use macro_core::{
    bindings::Binding,
    model::{Profile, Snapshot},
};

pub fn target(profile: &Profile, current: &Snapshot) -> anyhow::Result<Snapshot> {
    profile.validate().map_err(|e| anyhow!(e))?;
    for (slot, binding) in profile.bindings.iter().enumerate() {
        if let Binding::Raw { bytes } = binding {
            ensure!(
                *bytes == current.entries[slot],
                "Unknown raw entries can only be preserved in their original control."
            );
        }
    }
    Ok(Snapshot {
        device: current.device.clone(),
        entries: profile.entries(),
        lighting: if profile.lighting
            == macro_core::lighting::LightingSettings::from_block(&current.lighting)
        {
            current.lighting
        } else {
            profile
                .lighting
                .block(current.lighting)
                .map_err(|e| anyhow!(e))?
        },
    })
}

pub fn apply(
    board: &mut dyn Board,
    before: &Snapshot,
    target: &Snapshot,
) -> anyhow::Result<Snapshot> {
    ensure!(
        board.snapshot()? == *before,
        "The board changed since the UI read it. Refresh before applying."
    );
    write_changes(board, before, target)?;
    let actual = board.snapshot()?;
    ensure!(
        actual == *target,
        "Board readback did not match all 25 assignments and lighting."
    );
    Ok(actual)
}

pub fn apply_lighting(
    board: &mut dyn Board,
    before: &Snapshot,
    target: &Snapshot,
) -> anyhow::Result<Snapshot> {
    ensure!(
        before.device == target.device && before.entries == target.entries,
        "Lighting updates cannot change control entries"
    );
    let (device, lighting) = board.lighting_snapshot()?;
    ensure!(
        device == before.device && lighting == before.lighting,
        "The board changed since the UI read it. Refresh before applying."
    );
    if lighting != target.lighting {
        // A single final-state write: no Off command, table reads or handle reopen.
        board.write_lighting(target.lighting)?;
    }
    // The strict acknowledgement echoes the normalized lighting block.
    Ok(target.clone())
}

fn write_changes(board: &mut dyn Board, from: &Snapshot, to: &Snapshot) -> anyhow::Result<()> {
    ensure!(
        from.device == to.device && from.entries.len() == 25 && to.entries.len() == 25,
        "Snapshot shape changed"
    );
    for slot in 0..25 {
        if from.entries[slot] != to.entries[slot] {
            board
                .write_entry(slot, to.entries[slot])
                .with_context(|| format!("Writing control {}", slot + 1))?;
        }
    }
    if from.lighting != to.lighting {
        board.write_lighting(to.lighting)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "transaction_tests.rs"]
mod tests;
