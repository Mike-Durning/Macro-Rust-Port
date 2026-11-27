mod execution;
mod hotkeys;
mod input;
#[cfg(test)]
mod tests;
use macro_core::{
    bindings::{Binding, MacroStep},
    model::RuntimeStatus,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
    mpsc,
};

pub type MacroBindings = Vec<(usize, Vec<MacroStep>)>;
pub(super) struct Configure {
    bindings: MacroBindings,
    reply: mpsc::Sender<anyhow::Result<()>>,
}
#[derive(Clone)]
pub struct Runtime {
    commands: mpsc::Sender<Configure>,
    pub(super) status: Arc<Mutex<RuntimeStatus>>,
    pub(super) generation: Arc<AtomicU64>,
    #[cfg(test)]
    thread_id: u32,
}
impl Runtime {
    pub fn new() -> Self {
        let (commands, receiver) = mpsc::channel();
        let status = Arc::new(Mutex::new(RuntimeStatus::default()));
        let generation = Arc::new(AtomicU64::new(0));
        let _thread_id = hotkeys::start(receiver, status.clone(), generation.clone());
        Self {
            commands,
            status,
            generation,
            #[cfg(test)]
            thread_id: _thread_id,
        }
    }
    pub fn configure(&self, bindings: &[Binding]) -> anyhow::Result<()> {
        let bindings = bindings
            .iter()
            .enumerate()
            .filter_map(|(slot, b)| match b {
                Binding::Macro { steps } => Some((slot, steps.clone())),
                _ => None,
            })
            .collect();
        let (reply, response) = mpsc::channel();
        self.commands.send(Configure { bindings, reply })?;
        response.recv_timeout(std::time::Duration::from_secs(3))??;
        Ok(())
    }
    pub fn status(&self) -> RuntimeStatus {
        self.status.lock().unwrap().clone()
    }
    pub fn cancel(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }
}
