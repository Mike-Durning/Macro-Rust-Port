use super::{
    Configure, MacroBindings,
    execution::{self, Job},
};
use macro_core::{bindings::trigger, model::RuntimeStatus};
use std::{
    ptr::null_mut,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    time::Duration,
};
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::{MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey},
    WindowsAndMessaging::{MSG, PM_REMOVE, PeekMessageW, WM_HOTKEY},
};

pub fn start(
    commands: mpsc::Receiver<Configure>,
    status: Arc<Mutex<RuntimeStatus>>,
    generation: Arc<AtomicU64>,
) -> u32 {
    let (ready_sender, ready) = mpsc::channel();
    let (jobs, receiver) = mpsc::sync_channel(1);
    execution::start(receiver, status.clone(), generation.clone());
    std::thread::Builder::new()
        .name("macro-hotkeys".into())
        .spawn(move || {
            let mut initial: MSG = unsafe { std::mem::zeroed() };
            unsafe {
                PeekMessageW(&mut initial, null_mut(), 0, 0, 0);
            }
            let _ = ready_sender
                .send(unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() });
            let mut active: MacroBindings = Vec::new();
            loop {
                match commands.recv_timeout(Duration::from_millis(10)) {
                    Ok(command) => {
                        let result = replace(&active, &command.bindings);
                        if result.is_ok() {
                            generation.fetch_add(1, Ordering::SeqCst);
                            active = command.bindings;
                            let mut s = status.lock().unwrap();
                            s.enabled_macros = active.len();
                            s.last_error = None;
                        }
                        let _ = command.reply.send(result);
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => (),
                }
                let mut message: MSG = unsafe { std::mem::zeroed() };
                while unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) } != 0 {
                    if message.message != WM_HOTKEY {
                        continue;
                    }
                    let slot = message.wParam;
                    if let Some((_, steps)) = active.iter().find(|(id, _)| *id == slot) {
                        let mut s = status.lock().unwrap();
                        if s.busy {
                            continue;
                        }
                        s.busy = true;
                        drop(s);
                        if jobs
                            .try_send(Job {
                                slot,
                                steps: steps.clone(),
                                generation: generation.load(Ordering::SeqCst),
                            })
                            .is_err()
                        {
                            status.lock().unwrap().busy = false;
                        }
                    }
                }
            }
            unregister(&active);
        })
        .expect("Create hotkey thread");
    ready.recv().expect("Initialize hotkey message queue")
}

fn unregister(bindings: &MacroBindings) {
    for (slot, _) in bindings {
        unsafe {
            UnregisterHotKey(null_mut(), *slot as i32);
        }
    }
}
fn register(bindings: &MacroBindings) -> anyhow::Result<()> {
    for (slot, _) in bindings {
        let (m, key) = trigger(*slot);
        let flags = (if m & 1 != 0 { 2 } else { 0 })
            | (if m & 2 != 0 { 4 } else { 0 })
            | (if m & 4 != 0 { 1 } else { 0 });
        let vk = 0x7C + (key - 104) as u32;
        if unsafe { RegisterHotKey(null_mut(), *slot as i32, flags | MOD_NOREPEAT, vk) } == 0 {
            return Err(anyhow::anyhow!(
                "The macro trigger for {} is already reserved by another program: {}",
                macro_core::control_name(*slot),
                std::io::Error::last_os_error()
            ));
        }
    }
    Ok(())
}
fn replace(before: &MacroBindings, next: &MacroBindings) -> anyhow::Result<()> {
    unregister(before);
    if let Err(error) = register(next) {
        unregister(next);
        if let Err(restore) = register(before) {
            return Err(anyhow::anyhow!(
                "{error:#}; previous macro registration could not be restored: {restore:#}"
            ));
        }
        return Err(error);
    }
    Ok(())
}
