use super::input;
use macro_core::{
    bindings::{MacroStep, trigger},
    model::RuntimeStatus,
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

pub struct Job {
    pub slot: usize,
    pub steps: Vec<MacroStep>,
    pub generation: u64,
}

pub fn start(
    jobs: mpsc::Receiver<Job>,
    status: Arc<Mutex<RuntimeStatus>>,
    generation: Arc<AtomicU64>,
) {
    std::thread::Builder::new()
        .name("macro-executor".into())
        .spawn(move || {
            while let Ok(job) = jobs.recv() {
                let result = execute(&job, &generation);
                let mut s = status.lock().unwrap();
                s.busy = false;
                match result {
                    Ok(()) => {
                        s.completed += 1;
                        s.last_error = None;
                    }
                    Err(e) => s.last_error = Some(format!("{e:#}")),
                }
            }
        })
        .expect("Create macro execution thread");
}

fn execute(job: &Job, generation: &AtomicU64) -> anyhow::Result<()> {
    // Let the physical trigger release so its modifiers cannot leak into the sequence.
    let deadline = Instant::now() + Duration::from_secs(2);
    let key = 0x7C + (trigger(job.slot).1 - 104) as i32;
    loop {
        check(job, generation)?;
        let held = [0x10, 0x11, 0x12, 0x5B, 0x5C, key]
            .iter()
            .any(|v| unsafe { GetAsyncKeyState(*v) } < 0);
        if !held {
            break;
        }
        anyhow::ensure!(
            Instant::now() < deadline,
            "Release the macro key and modifiers before the macro can run."
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    for step in &job.steps {
        check(job, generation)?;
        match step {
            MacroStep::Hotkey { modifiers, key } => input::chord(*modifiers, *key)?,
            MacroStep::Media { usage } => input::media(*usage)?,
            MacroStep::Text { text } => {
                for character in text.chars() {
                    check(job, generation)?;
                    input::text(&character.to_string())?;
                }
            }
            MacroStep::Delay { ms } => {
                let deadline = Instant::now() + Duration::from_millis(*ms as u64);
                while Instant::now() < deadline {
                    check(job, generation)?;
                    std::thread::sleep(
                        Duration::from_millis(10)
                            .min(deadline.saturating_duration_since(Instant::now())),
                    );
                }
            }
        }
    }
    Ok(())
}
fn check(job: &Job, generation: &AtomicU64) -> anyhow::Result<()> {
    anyhow::ensure!(
        job.generation == generation.load(Ordering::SeqCst),
        "Macro cancelled"
    );
    Ok(())
}
