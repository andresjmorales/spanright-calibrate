#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod calibration;
mod export;
#[cfg(target_os = "linux")]
mod gtk_main;
#[cfg(target_os = "linux")]
mod linux_env;
mod monitors;
mod settings;

use settings::SettingsStore;
use tauri::Manager;

fn get_monitors(settings: &SettingsStore) -> Result<Vec<monitors::Monitor>, String> {
    let mut mons = monitors::discover_all()?;
    let settings = settings.get();
    for m in &mut mons {
        if let Some(&diag) = settings.diagonals.get(&m.hardware_key) {
            monitors::set_physical_from_diagonal(m, diag);
            m.size_source = "manual".into();
            m.compute_derived();
        }
    }
    Ok(mons)
}

fn hardware_key(id: usize) -> Result<String, String> {
    monitors::discover_all()?
        .into_iter()
        .find(|m| m.id == id)
        .map(|m| m.hardware_key)
        .ok_or_else(|| "Monitor not found".into())
}

#[tauri::command]
fn discover_monitors(
    settings: tauri::State<'_, SettingsStore>,
) -> Result<Vec<monitors::Monitor>, String> {
    get_monitors(&settings)
}

#[tauri::command]
fn set_monitor_diagonal(
    id: usize,
    diagonal: f64,
    settings: tauri::State<'_, SettingsStore>,
) -> Result<(), String> {
    if !settings::valid_diagonal(diagonal) {
        return Err("Diagonal must be between 0 and 200 inches".into());
    }
    // EDID sizes can be overridden too (the UI asks for an explicit "override"),
    // since some TVs and projectors report bogus physical sizes.
    let key = hardware_key(id)?;
    settings.update(|s| {
        s.diagonals.insert(key, diagonal);
    });
    Ok(())
}

#[tauri::command]
fn clear_monitor_diagonal(
    id: usize,
    settings: tauri::State<'_, SettingsStore>,
) -> Result<(), String> {
    let key = hardware_key(id)?;
    settings.update(|s| {
        s.diagonals.remove(&key);
    });
    Ok(())
}

#[tauri::command]
fn set_overlay_colors(
    color1: [u8; 3],
    color2: [u8; 3],
    background: [u8; 3],
    settings: tauri::State<'_, SettingsStore>,
) -> Result<(), String> {
    settings.update(|s| {
        s.overlay_colors = [color1, color2];
        s.overlay_background = background;
    });
    Ok(())
}

#[tauri::command]
fn get_overlay_colors(
    settings: tauri::State<'_, SettingsStore>,
) -> Result<[[u8; 3]; 3], String> {
    let s = settings.get();
    let [color1, color2] = s.overlay_colors;
    Ok([color1, color2, s.overlay_background])
}

/// Match the window frame and native dialogs to the theme chosen in Settings:
/// "light", "dark", or anything else to follow the system.
#[tauri::command]
fn set_window_theme(window: tauri::WebviewWindow, theme: String) -> Result<(), String> {
    use tauri::Theme;
    let chosen = match theme.as_str() {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    };
    window.set_theme(chosen).map_err(|e| e.to_string())?;
    // On Linux "no theme" means light rather than the system's. Set the system's
    // explicitly; later system changes still come through and replace it.
    #[cfg(target_os = "linux")]
    if chosen.is_none() {
        let system = window.theme().map_err(|e| e.to_string())?;
        window.set_theme(Some(system)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn overlay_colors(settings: &SettingsStore) -> calibration::OverlayColors {
    let s = settings.get();
    calibration::OverlayColors::new(s.overlay_colors, s.overlay_background)
}

#[cfg(windows)]
#[tauri::command]
fn start_calibration(
    settings: tauri::State<'_, SettingsStore>,
) -> Result<Vec<calibration::CalibrationResult>, String> {
    let monitors = get_monitors(&settings)?;
    let colors = overlay_colors(&settings);
    calibration::run_calibration(&monitors, colors)
}

/// On Linux the overlay windows are driven by the GTK main loop, so calibration
/// must wait for them on a worker thread rather than block the main thread.
#[cfg(not(windows))]
#[tauri::command]
async fn start_calibration(
    settings: tauri::State<'_, SettingsStore>,
) -> Result<Vec<calibration::CalibrationResult>, String> {
    let monitors = get_monitors(&settings)?;
    let colors = overlay_colors(&settings);
    tauri::async_runtime::spawn_blocking(move || calibration::run_calibration(&monitors, colors))
        .await
        .map_err(|e| format!("Calibration failed: {e}"))?
}

/// The calibration step an overlay window should draw (Linux overlay only).
#[tauri::command]
fn overlay_view() -> Option<calibration::overlay::OverlayView> {
    calibration::overlay::current_view()
}

/// An overlay window confirmed (Enter) or cancelled (Esc) the step `token`.
#[tauri::command]
fn overlay_finish(token: u64, cancelled: bool, segments: [i32; 4], gap: i32) {
    calibration::overlay::finish(token, cancelled, segments, gap);
}

#[tauri::command]
fn export_calibration_json(
    results: Vec<calibration::CalibrationResult>,
    include_virtual_layout: bool,
    settings: tauri::State<'_, SettingsStore>,
) -> Result<String, String> {
    let monitors = get_monitors(&settings)?;
    export::export_json(&monitors, &results, include_virtual_layout)
}

#[tauri::command]
fn save_calibration_file(
    results: Vec<calibration::CalibrationResult>,
    include_virtual_layout: bool,
    settings: tauri::State<'_, SettingsStore>,
) -> Result<String, String> {
    let monitors = get_monitors(&settings)?;
    let json = export::export_json(&monitors, &results, include_virtual_layout)?;

    let file = rfd::FileDialog::new()
        .set_title("Save Spanright Layout")
        .add_filter("JSON", &["json"])
        .set_file_name("spanright-calibration.json")
        .save_file();

    match file {
        Some(path) => {
            std::fs::write(&path, &json).map_err(|e| format!("Write failed: {e}"))?;
            Ok(path.display().to_string())
        }
        None => Ok("cancelled".to_string()),
    }
}

/// Move monitors in the virtual desktop. `positions` must cover every
/// connected monitor. Positions are normalized so the primary sits at (0, 0) and
/// validated before anything is applied. Returns the monitors as Windows reports
/// them afterwards (Windows may still nudge a layout it doesn't like).
#[tauri::command]
fn apply_monitor_positions(
    positions: Vec<monitors::layout::MonitorPosition>,
    settings: tauri::State<'_, SettingsStore>,
) -> Result<Vec<monitors::Monitor>, String> {
    use monitors::layout::{apply_positions, validate_layout, Rect};

    let current = get_monitors(&settings)?;
    if positions.len() != current.len()
        || current.iter().any(|m| positions.iter().filter(|p| p.id == m.id).count() != 1)
    {
        return Err("Monitors changed since the layout was loaded. Refresh and try again.".into());
    }
    let primary = current
        .iter()
        .position(|m| m.is_primary)
        .ok_or("No primary monitor found")?;
    let pos_of = |id: usize| positions.iter().find(|p| p.id == id).unwrap();
    let (ox, oy) = {
        let p = pos_of(current[primary].id);
        (p.x, p.y)
    };

    let rects: Vec<Rect> = current
        .iter()
        .map(|m| {
            let p = pos_of(m.id);
            Rect {
                x: p.x - ox,
                y: p.y - oy,
                w: m.resolution_x as i32,
                h: m.resolution_y as i32,
            }
        })
        .collect();
    validate_layout(&rects, primary)?;
    apply_positions(&current, &rects)?;

    #[allow(unused_mut)]
    let mut updated = get_monitors(&settings)?;
    // GDK only sees the new X11 layout once the main loop has handled the change
    // events, after this command returns, so report the layout xrandr was given.
    #[cfg(target_os = "linux")]
    for (m, r) in updated.iter_mut().zip(&rects) {
        m.position_x = r.x;
        m.position_y = r.y;
    }
    Ok(updated)
}

#[tauri::command]
fn get_monitor_info(id: usize) -> Result<Option<monitors::MonitorDetailInfo>, String> {
    monitors::monitor_details(id)
}

/// Open an http(s) URL in the default browser. Uses ShellExecuteW directly rather than
/// `cmd /C start`, which would treat characters like `&`, `|` or `%` in the URL as shell syntax.
#[cfg(windows)]
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    use windows::core::{w, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("Only http(s) URLs can be opened".into());
    }
    let wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecuteW returns a value > 32 on success.
    if result.0 as isize <= 32 {
        return Err(format!("Failed to open URL (ShellExecute error {})", result.0 as isize));
    }
    Ok(())
}

/// Open an http(s) URL in the default browser with `xdg-open`. The URL is passed
/// as a single argument (no shell), so `&` and friends are not interpreted.
#[cfg(not(windows))]
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("Only http(s) URLs can be opened".into());
    }
    linux_env::system_command("xdg-open")
        .arg(&url)
        .spawn()
        .map_err(|e| format!("Failed to open URL (xdg-open: {e})"))?;
    Ok(())
}

pub fn run() {
    #[cfg(target_os = "linux")]
    linux_env::apply_nvidia_workaround();

    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "linux")]
            gtk_main::set_app(app.handle().clone());
            let path = app.path().app_config_dir().ok().map(|dir| dir.join("settings.json"));
            app.manage(SettingsStore::load(path));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            discover_monitors,
            set_monitor_diagonal,
            clear_monitor_diagonal,
            get_monitor_info,
            set_overlay_colors,
            get_overlay_colors,
            set_window_theme,
            start_calibration,
            export_calibration_json,
            save_calibration_file,
            apply_monitor_positions,
            open_url,
            overlay_view,
            overlay_finish
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
