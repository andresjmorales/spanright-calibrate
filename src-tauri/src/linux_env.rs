//! Linux only: environment variables that decide whether the app, and the
//! programs it starts, run on a given system.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;
use std::process::Command;

/// WebKitGTK's DMABUF renderer can leave the window blank, or crash on Wayland,
/// with NVIDIA's own driver (https://v2.tauri.app/develop/debug/linux-graphics/).
/// This app doesn't need the faster path, so turn it off there unless the user
/// has set the variable. Must run before any window or thread is created.
pub fn apply_nvidia_workaround() {
    const VAR: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
    if Path::new("/proc/driver/nvidia/version").exists() && std::env::var_os(VAR).is_none() {
        std::env::set_var(VAR, "1");
    }
}

/// A command for a program installed on the system. An AppImage points library,
/// GTK and Python paths into itself, which can break other programs, so those
/// entries are removed.
pub fn system_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    let Some(app_dir) = std::env::var_os("APPDIR").filter(|d| !d.is_empty()) else {
        return cmd;
    };
    for (name, value) in std::env::vars_os() {
        match without_app_dir(&value, &app_dir) {
            Some(rest) if rest == value => {}
            Some(rest) => {
                cmd.env(name, rest);
            }
            None => {
                cmd.env_remove(name);
            }
        }
    }
    for name in ["APPDIR", "APPIMAGE", "ARGV0", "GTK_THEME", "PYTHONDONTWRITEBYTECODE"] {
        cmd.env_remove(name);
    }
    cmd
}

/// `value` without the `:`-separated entries inside `app_dir`; None if nothing
/// else is left. Values that don't mention `app_dir` are returned unchanged.
fn without_app_dir(value: &OsStr, app_dir: &OsStr) -> Option<OsString> {
    let inside = |entry: &[u8]| Path::new(OsStr::from_bytes(entry)).starts_with(app_dir);
    let entries: Vec<&[u8]> = value.as_bytes().split(|&b| b == b':').collect();
    if !entries.iter().any(|e| inside(e)) {
        return Some(value.to_owned());
    }
    let kept: Vec<&[u8]> = entries
        .into_iter()
        .filter(|e| !e.is_empty() && !inside(e))
        .collect();
    (!kept.is_empty()).then(|| OsString::from_vec(kept.join(&b':')))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_only_app_dir_entries() {
        let clean = |v: &str| {
            without_app_dir(OsStr::new(v), OsStr::new("/tmp/.mount_x"))
                .map(|s| s.into_string().unwrap())
        };
        assert_eq!(clean("/tmp/.mount_x/usr/bin/:/usr/bin:/bin").as_deref(), Some("/usr/bin:/bin"));
        assert_eq!(clean("/tmp/.mount_x//usr/lib/gtk-3.0"), None);
        assert_eq!(clean("/tmp/.mount_x/usr/lib/:"), None);
        assert_eq!(clean("/tmp/.mount_xy/lib:").as_deref(), Some("/tmp/.mount_xy/lib:"));
        assert_eq!(clean("").as_deref(), Some(""));
    }
}
