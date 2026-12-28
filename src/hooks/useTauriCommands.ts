import { invoke } from "@tauri-apps/api/core";
import type { RGB } from "../color";
import type { CalibrationResult, Monitor } from "../types";

export async function discoverMonitors(): Promise<Monitor[]> {
  return invoke<Monitor[]>("discover_monitors");
}

export async function startCalibration(): Promise<CalibrationResult[]> {
  return invoke<CalibrationResult[]>("start_calibration");
}

export async function setMonitorDiagonal(
  id: number,
  diagonal: number
): Promise<void> {
  return invoke<void>("set_monitor_diagonal", { id, diagonal });
}

/** Remove a manual diagonal override, reverting to the EDID/estimated size. */
export async function clearMonitorDiagonal(id: number): Promise<void> {
  return invoke<void>("clear_monitor_diagonal", { id });
}

export async function exportCalibrationJson(
  results: CalibrationResult[],
  includeVirtualLayout = false
): Promise<string> {
  return invoke<string>("export_calibration_json", { results, includeVirtualLayout });
}

export async function saveCalibrationFile(
  results: CalibrationResult[],
  includeVirtualLayout = false
): Promise<string> {
  return invoke<string>("save_calibration_file", { results, includeVirtualLayout });
}

export async function openUrl(url: string): Promise<void> {
  return invoke<void>("open_url", { url });
}

/** Line 1, line 2 and background of the calibration overlay. */
export async function getOverlayColors(): Promise<[RGB, RGB, RGB]> {
  return invoke<[RGB, RGB, RGB]>("get_overlay_colors");
}

export async function setOverlayColors(
  color1: RGB,
  color2: RGB,
  background: RGB
): Promise<void> {
  return invoke<void>("set_overlay_colors", { color1, color2, background });
}

/** Match the title bar and native dialogs to the app theme. */
export async function setWindowTheme(theme: "system" | "light" | "dark"): Promise<void> {
  return invoke<void>("set_window_theme", { theme });
}

export interface EdidInfo {
  manufacturer: string;
  productCode: number;
  serialNumber: number;
  manufactureWeek: number;
  manufactureYear: number;
  edidVersion: string;
  widthMm: number;
  heightMm: number;
  gamma: number | null;
  displayType: string;
  dpmsStandby: boolean;
  dpmsSuspend: boolean;
  dpmsOff: boolean;
  bitDepth: number | null;
  monitorName: string | null;
  monitorSerial: string | null;
  minVRateHz: number | null;
  maxVRateHz: number | null;
  minHRateKhz: number | null;
  maxHRateKhz: number | null;
  maxPixelClockMhz: number | null;
  nativeResolution: [number, number] | null;
}

export interface MonitorDetailInfo {
  edid: EdidInfo | null;
  refreshRateHz: number | null;
  connectionType: string | null;
}

export async function getMonitorInfo(
  id: number
): Promise<MonitorDetailInfo | null> {
  return invoke<MonitorDetailInfo | null>("get_monitor_info", { id });
}

/**
 * Move monitors in the Windows virtual desktop (positions only). Returns the
 * monitors as Windows reports them after applying.
 */
export async function applyMonitorPositions(
  positions: { id: number; x: number; y: number }[]
): Promise<Monitor[]> {
  return invoke<Monitor[]>("apply_monitor_positions", { positions });
}
