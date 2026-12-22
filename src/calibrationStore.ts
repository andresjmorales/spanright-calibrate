import type { CalibrationResult, Monitor } from "./types";

type MeasuredMonitor = Pick<
  Monitor,
  "id" | "hardwareKey" | "resolutionX" | "resolutionY" | "positionX" | "positionY"
>;

/** A calibration together with the monitors it was measured on. */
export interface SavedCalibration {
  savedAt: number;
  monitors: MeasuredMonitor[];
  results: CalibrationResult[];
}

const STORAGE_KEY = "spanright-calibrate:calibration";

export function makeCalibration(
  monitors: Monitor[],
  results: CalibrationResult[],
  savedAt = Date.now()
): SavedCalibration {
  return {
    savedAt,
    results,
    monitors: monitors.map(
      ({ id, hardwareKey, resolutionX, resolutionY, positionX, positionY }) => ({
        id,
        hardwareKey,
        resolutionX,
        resolutionY,
        positionX,
        positionY,
      })
    ),
  };
}

/**
 * The calibration's results for the monitors connected now, or null if they no
 * longer describe the desk: a monitor was added, removed or swapped, changed
 * resolution or rotation (offsets are in pixels), or moved to the other side of
 * its partner. Results refer to monitors by enumeration index, which can change
 * between runs, so ids are translated to the current ones.
 */
export function resultsFor(
  saved: SavedCalibration | null,
  current: Monitor[]
): CalibrationResult[] | null {
  if (!saved || saved.monitors.length !== current.length) return null;

  const pairs = new Map<number, { before: MeasuredMonitor; now: Monitor }>();
  for (const before of saved.monitors) {
    const now = current.find((m) => m.hardwareKey === before.hardwareKey);
    if (
      !now ||
      now.resolutionX !== before.resolutionX ||
      now.resolutionY !== before.resolutionY
    ) {
      return null;
    }
    pairs.set(before.id, { before, now });
  }

  const results: CalibrationResult[] = [];
  for (const r of saved.results) {
    const a = pairs.get(r.monitorId);
    const b = pairs.get(r.boundTo);
    if (!a || !b) return null;
    const axis = r.bindHorizontal ? "positionX" : "positionY";
    if (a.before[axis] < b.before[axis] !== a.now[axis] < b.now[axis]) return null;
    results.push({ ...r, monitorId: a.now.id, boundTo: b.now.id });
  }
  return results;
}

export function parseCalibration(text: string | null): SavedCalibration | null {
  if (!text) return null;
  try {
    const c = JSON.parse(text) as Partial<SavedCalibration> | null;
    if (
      typeof c?.savedAt !== "number" ||
      !Array.isArray(c.monitors) ||
      !Array.isArray(c.results) ||
      c.results.length === 0
    ) {
      return null;
    }
    return c as SavedCalibration;
  } catch {
    return null;
  }
}

export function loadCalibration(): SavedCalibration | null {
  try {
    return parseCalibration(localStorage.getItem(STORAGE_KEY));
  } catch {
    return null;
  }
}

export function storeCalibration(calibration: SavedCalibration | null): void {
  try {
    if (calibration) localStorage.setItem(STORAGE_KEY, JSON.stringify(calibration));
    else localStorage.removeItem(STORAGE_KEY);
  } catch (e) {
    console.warn("Could not save the calibration", e);
  }
}
