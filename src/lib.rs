//! SigmaOS-accessory — USB/HID accessory device inventory.
//!
//! Walks /sys/bus/usb/devices, reads idVendor/idProduct/
//! product/manufacturer strings, and classifies devices
//! (hub, mass-storage, audio, hid, network...). Inspired by
//! usbutils `lsusb` conventions.

use std::path::Path;

#[derive(Debug, Clone)]
pub struct UsbDevice {
    pub name: String, // sysfs dir name e.g. "1-2"
    pub vid: String,
    pub pid: String,
    pub manufacturer: String,
    pub product: String,
    pub dev_class: u32,        // bDeviceClass
    pub speed: String,         // "480M" etc from speed file (Mbps)
    pub max_child: u32,        // bMaxPower*2 mA-ish (actually config)
    pub children: Vec<String>, // downstream port names
}

fn read_sys(root: &Path, dev: &str, file: &str) -> String {
    std::fs::read_to_string(root.join("sys/bus/usb/devices").join(dev).join(file))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Enumerate USB devices under a sysfs root.
pub fn scan(root: &Path) -> Vec<UsbDevice> {
    let base = root.join("sys/bus/usb/devices");
    let Ok(rd) = std::fs::read_dir(&base) else {
        return vec![];
    };
    let mut out = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        // device dirs look like "1-2" or "usb1"; skip interfaces "1-2:1.0"
        if name.contains(':') {
            continue;
        }
        let d = e.path();
        if !d.is_dir() {
            continue;
        }
        let vid = read_sys(root, &name, "idVendor");
        let pid = read_sys(root, &name, "idProduct");
        if vid.is_empty() && pid.is_empty() {
            continue;
        } // not a real device node
        let children: Vec<String> = std::fs::read_dir(&d)
            .ok()
            .map(|r| {
                r.flatten()
                    .map(|c| c.file_name().to_string_lossy().to_string())
                    .filter(|c| {
                        c.contains('-')
                            && !c.contains(':')
                            && c != &name
                            && c.starts_with(&name[..name.find('-').unwrap_or(1)])
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.push(UsbDevice {
            name: name.clone(),
            vid,
            pid,
            manufacturer: read_sys(root, &name, "manufacturer"),
            product: read_sys(root, &name, "product"),
            dev_class: read_sys(root, &name, "bDeviceClass").parse().unwrap_or(0),
            speed: read_sys(root, &name, "speed"),
            max_child: read_sys(root, &name, "bMaxPower").parse().unwrap_or(0),
            children,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Human class from bDeviceClass (USB spec classes).
pub fn class_name(class: u32) -> &'static str {
    match class {
        0x00 => "per-interface",
        0x01 => "audio",
        0x02 => "communications",
        0x03 => "hid",
        0x05 => "physical",
        0x06 => "image",
        0x07 => "printer",
        0x08 => "mass-storage",
        0x09 => "hub",
        0x0a => "cdc-data",
        0x0b => "smart-card",
        0x0e => "video",
        0x0f => "personal-healthcare",
        0xef => "miscellaneous",
        _ => "vendor-specific",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn mk(root: &Path, dev: &str, vid: &str, pid: &str, prod: &str) {
        let d = root.join("sys/bus/usb/devices").join(dev);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("idVendor"), vid).unwrap();
        fs::write(d.join("idProduct"), pid).unwrap();
        fs::write(d.join("product"), prod).unwrap();
        fs::write(d.join("bDeviceClass"), "0").unwrap();
    }

    #[test]
    fn scans_devices() {
        let r = std::env::temp_dir().join("acc-usb");
        fs::remove_dir_all(&r).ok();
        mk(&r, "1-1", "046d", "c52b", "USB Receiver");
        mk(&r, "1-1:1.0", "", "", ""); // interface — skipped
        mk(&r, "usb1", "1d6b", "0002", "xHCI Host Controller");
        let v = scan(&r);
        assert_eq!(v.len(), 2);
        assert!(v.iter().all(|d| !d.name.contains(':')));
        fs::remove_dir_all(&r).ok();
    }

    #[test]
    fn class_names() {
        assert_eq!(class_name(0x08), "mass-storage");
        assert_eq!(class_name(0x09), "hub");
        assert_eq!(class_name(0xff), "vendor-specific");
    }
}
