use hidapi::DeviceInfo;
use macro_core::peripherals::{NAGA_X_PRODUCT_ID, NAGA_X_VENDOR_ID};

pub(super) fn is_naga_x(info: &DeviceInfo) -> bool {
    matches_identity(info.vendor_id(), info.product_id())
}

pub(super) fn is_configuration_interface(info: &DeviceInfo) -> bool {
    is_naga_x(info)
        && configuration_path(&info.path().to_string_lossy())
        && info.interface_number() == 3
        && info.usage_page() == 0x0c
        && info.usage() == 1
}

fn matches_identity(vendor: u16, product: u16) -> bool {
    vendor == NAGA_X_VENDOR_ID && product == NAGA_X_PRODUCT_ID
}

fn configuration_path(path: &str) -> bool {
    path.to_ascii_lowercase()
        .starts_with(r"\\?\hid#vid_1532&pid_0096&mi_03#")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_nagas_and_the_keyboard_are_never_mouse_targets() {
        assert!(matches_identity(0x1532, 0x0096));
        assert!(!matches_identity(0x1532, 0x0090));
        assert!(!matches_identity(0x6d7d, 0xdcfc));
        assert!(!matches_identity(0x0096, 0x1532));
    }

    #[test]
    fn only_the_physical_configuration_interface_can_be_opened() {
        assert!(configuration_path(
            r"\\?\HID#VID_1532&PID_0096&MI_03#7&abc&0&0000"
        ));
        for path in [
            r"\\?\hid#vid_1532&pid_0096&mi_00#mouse",
            r"\\?\hid#vid_1532&pid_0096&mi_02#keyboard",
            r"\\?\rzvirtual#vid_1532&pid_0096&mi_03#virtual",
            r"\\?\hid#vid_1532&pid_0096&mi_03&col01#other",
            r"\\?\hid#vid_1532&pid_0090&mi_03#other",
        ] {
            assert!(!configuration_path(path), "{path}");
        }
    }
}
