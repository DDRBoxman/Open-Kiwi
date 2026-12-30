//! This Mac's end of the Kiwi+ Net's wired network: a USB Ethernet adapter that is only
//! there while the network link is on.

use std::process::Command;

use crate::protocol::mac_text;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adapter {
    /// BSD name, e.g. `en12`.
    pub name: String,
    pub ipv4: Option<String>,
}

/// Find the adapter by its MAC address. Runs two system tools, so keep it off the UI thread.
/// (`networksetup` because macOS hides MAC addresses from apps that ask in other ways.)
pub fn find(mac: [u8; 6]) -> Option<Adapter> {
    let name = device_with_mac(&run("/usr/sbin/networksetup", &["-listallhardwareports"])?, &mac_text(mac))?;
    let ipv4 = run("/usr/sbin/ipconfig", &["getifaddr", &name]).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    Some(Adapter { name, ipv4 })
}

fn run(tool: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(tool).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn device_with_mac(ports: &str, mac: &str) -> Option<String> {
    let mut device = None;
    for line in ports.lines() {
        if let Some(d) = line.strip_prefix("Device: ") {
            device = Some(d.trim());
        } else if let Some(m) = line.strip_prefix("Ethernet Address: ") {
            if m.trim().eq_ignore_ascii_case(mac) {
                return device.map(str::to_string);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_device() {
        let ports = "\nHardware Port: Wi-Fi\nDevice: en0\nEthernet Address: 02:00:00:00:00:09\n\n\
                     Hardware Port: AX88772E\nDevice: en12\nEthernet Address: 02:00:00:00:00:0A\n";
        assert_eq!(device_with_mac(ports, "02:00:00:00:00:0a").as_deref(), Some("en12"));
        assert_eq!(device_with_mac(ports, "02:00:00:00:00:0b"), None);
    }
}
