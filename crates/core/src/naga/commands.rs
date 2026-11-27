use super::{
    bindings::MouseBinding,
    controls::CONTROL_IDS,
    protocol::{Request, request},
};
use crate::Result;

pub fn set_polling(hz: u16) -> Result<Request> {
    let code = match hz {
        125 => 8,
        500 => 2,
        1000 => 1,
        _ => return Err("Unsupported polling rate".into()),
    };
    Ok(request(0, 5, 1, &[code]))
}

pub fn set_dpi(dpi: u16) -> Result<Request> {
    set_dpi_axes(dpi, dpi)
}

pub fn set_dpi_axes(x: u16, y: u16) -> Result<Request> {
    if !(100..=18000).contains(&x) || !(100..=18000).contains(&y) {
        return Err("DPI outside 100-18000".into());
    }
    let [xh, xl] = x.to_be_bytes();
    let [yh, yl] = y.to_be_bytes();
    Ok(request(4, 5, 7, &[0, xh, xl, yh, yl, 0, 0]))
}

pub fn set_binding(control: usize, binding: &MouseBinding) -> Result<Request> {
    binding.validate()?;
    let id = *CONTROL_IDS.get(control).ok_or("Unknown Naga X control")?;
    let mut args = [0; 10];
    args[1] = id;
    // The base layer is 0. Replies report 1 here; never copy that byte into writes.
    args[3..].copy_from_slice(&binding.function());
    Ok(request(2, 0x0c, 10, &args))
}
