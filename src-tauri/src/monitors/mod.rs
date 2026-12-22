pub mod models;
#[cfg(windows)]
pub mod discovery;
pub mod edid;
pub mod layout;
#[cfg(target_os = "linux")]
pub mod linux;

pub use models::Monitor;

use std::collections::HashMap;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorDetailInfo {
    pub edid: Option<edid::EdidInfo>,
    pub refresh_rate_hz: Option<u32>,
    pub connection_type: Option<String>,
}

#[cfg(target_os = "linux")]
fn enumerate_with_sizes() -> Result<Vec<Monitor>, String> {
    linux::enumerate_monitors()
}

#[cfg(windows)]
fn enumerate_with_sizes() -> Result<Vec<Monitor>, String> {
    let mut monitors = discovery::enumerate_monitors()?;

    if let Err(e) = discovery::populate_friendly_names(&mut monitors) {
        eprintln!("Warning: could not get friendly names: {e}");
    }

    match edid::read_all_edid() {
        Ok(edid_map) => {
            edid::apply_edid_to_monitors(&mut monitors, &edid_map);
        }
        Err(e) => {
            eprintln!("Warning: could not read EDID data: {e}");
        }
    }

    Ok(monitors)
}

pub fn discover_all() -> Result<Vec<Monitor>, String> {
    let mut monitors = enumerate_with_sizes()?;

    for m in &mut monitors {
        if m.physical_width_mm.is_none() {
            if let Some(diag) = guess_diagonal_from_names(m) {
                set_physical_from_diagonal(m, diag);
                m.size_source = "guessed".into();
            }
        }
        m.compute_derived();
    }
    set_hardware_keys(&mut monitors);

    Ok(monitors)
}

/// Everything the OS and EDID can tell about one monitor, for its info panel.
#[cfg(target_os = "linux")]
pub fn monitor_details(id: usize) -> Result<Option<MonitorDetailInfo>, String> {
    linux::monitor_details(id)
}

#[cfg(windows)]
pub fn monitor_details(id: usize) -> Result<Option<MonitorDetailInfo>, String> {
    let mons = discover_all()?;
    let m = match mons.iter().find(|m| m.id == id) {
        Some(m) => m,
        None => return Ok(None),
    };

    let edid = {
        let info_map = edid::read_all_edid_info()?;
        info_map
            .iter()
            .find(|(key, _)| m.monitor_device_id.contains(key.as_str()))
            .map(|(_, info)| info.clone())
    };

    let (refresh_rate_hz, connection_type) = discovery::get_display_extras(&m.device_name);

    Ok(Some(MonitorDetailInfo {
        edid,
        refresh_rate_hz,
        connection_type,
    }))
}

/// The device path alone isn't enough: on Linux it is only the connector name
/// ("DP-1"), so the monitor's names are included to notice a swapped monitor.
fn set_hardware_keys(monitors: &mut [Monitor]) {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for m in monitors {
        let device = if m.monitor_device_id.is_empty() { &m.device_name } else { &m.monitor_device_id };
        let key = [device.as_str(), &m.friendly_name, &m.monitor_name].join("|");
        let n = seen.entry(key.clone()).or_default();
        *n += 1;
        m.hardware_key = if *n == 1 { key } else { format!("{key}#{n}") };
    }
}

/// Try to extract a plausible diagonal (inches) from the monitor's names.
/// The adapter name is not used: it names the graphics card, whose model number
/// (e.g. "Radeon RX 56") says nothing about the monitor.
fn guess_diagonal_from_names(m: &Monitor) -> Option<f64> {
    let candidates = [&m.friendly_name, &m.monitor_name];
    for name in &candidates {
        if let Some(diag) = extract_diagonal_from_string(name) {
            return Some(diag);
        }
    }
    None
}

fn extract_diagonal_from_string(s: &str) -> Option<f64> {
    let mut i = 0;
    let bytes = s.as_bytes();
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if let Ok(n) = s[start..i].parse::<u32>() {
                if (10..=65).contains(&n) {
                    let after = if i < bytes.len() { bytes[i] } else { 0 };
                    let before = if start > 0 { bytes[start - 1] } else { 0 };
                    // Skip if it looks like a resolution (e.g., "1920", "1080", "2560")
                    if n >= 100 {
                        i += 1;
                        continue;
                    }
                    // Skip if surrounded by digits on both sides (part of bigger number)
                    if before.is_ascii_digit() || after.is_ascii_digit() {
                        i += 1;
                        continue;
                    }
                    return Some(n as f64);
                }
            }
        }
        i += 1;
    }
    None
}

/// Set physical dimensions from a diagonal size, using the monitor's
/// pixel aspect ratio (falls back to 16:9).
pub fn set_physical_from_diagonal(m: &mut Monitor, diagonal_in: f64) {
    let aspect = if m.resolution_x > 0 && m.resolution_y > 0 {
        m.resolution_x as f64 / m.resolution_y as f64
    } else {
        16.0 / 9.0
    };
    let h_in = diagonal_in / (1.0 + aspect * aspect).sqrt();
    let w_in = h_in * aspect;
    m.physical_width_mm = Some((w_in * 25.4).round() as u32);
    m.physical_height_mm = Some((h_in * 25.4).round() as u32);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(device_id: &str, friendly: &str, monitor: &str, adapter: &str) -> Monitor {
        Monitor {
            id: 0,
            device_name: "DISPLAY1".into(),
            friendly_name: friendly.into(),
            monitor_name: monitor.into(),
            adapter_name: adapter.into(),
            monitor_device_id: device_id.into(),
            hardware_key: String::new(),
            is_primary: true,
            resolution_x: 1920,
            resolution_y: 1080,
            position_x: 0,
            position_y: 0,
            orientation: 0,
            physical_width_mm: None,
            physical_height_mm: None,
            physical_width_in: None,
            physical_height_in: None,
            diagonal_in: None,
            ppi: None,
            size_source: "none".into(),
        }
    }

    #[test]
    fn guesses_size_from_monitor_name_only() {
        let m = named("", "LG 34GN850", "Generic PnP Monitor", "Radeon RX 56");
        assert_eq!(guess_diagonal_from_names(&m), Some(34.0));
        let m = named("", "", "Generic PnP Monitor", "Radeon RX 56");
        assert_eq!(guess_diagonal_from_names(&m), None);
    }

    #[test]
    fn hardware_keys_tell_monitors_apart() {
        let mut mons = [
            named("DP-1", "HP 24", "HPN", ""),
            named("DP-1", "LG 34", "GSM", ""),
            named("", "", "", ""),
            named("", "", "", ""),
        ];
        set_hardware_keys(&mut mons);
        let keys: std::collections::HashSet<_> = mons.iter().map(|m| &m.hardware_key).collect();
        assert_eq!(keys.len(), 4);
    }
}
