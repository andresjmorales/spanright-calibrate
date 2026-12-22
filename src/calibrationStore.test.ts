import { describe, expect, it } from "vitest";
import { makeCalibration, parseCalibration, resultsFor } from "./calibrationStore";
import { buildSpanrightUrl } from "./spanrightUrl";
import { isNewerVersion } from "./updateCheck";
import LZString from "lz-string";
import type { CalibrationResult, Monitor } from "./types";

const mon = (id: number, hardwareKey: string, x: number, w = 1920, h = 1080): Monitor => ({
  id,
  hardwareKey,
  deviceName: "",
  friendlyName: "",
  monitorName: "",
  adapterName: "",
  monitorDeviceId: "",
  isPrimary: x === 0,
  resolutionX: w,
  resolutionY: h,
  positionX: x,
  positionY: 0,
  orientation: 0,
  physicalWidthMm: null,
  physicalHeightMm: null,
  physicalWidthIn: null,
  physicalHeightIn: null,
  diagonalIn: null,
  ppi: 90,
  sizeSource: "edid",
});

const result: CalibrationResult = {
  monitorId: 0,
  boundTo: 1,
  scale: 1.1,
  relativeX: 0,
  relativeY: 0,
  gap: 40,
  bindHorizontal: true,
  alignOffsetUnbound: 500,
  alignOffsetBound: 520,
};

const left = mon(0, "A", -1920);
const right = mon(1, "B", 0);
const desk = [left, right];
const saved = makeCalibration(desk, [result], 1);

describe("resultsFor", () => {
  it("keeps results for the same monitors, also after a save and reload", () => {
    expect(resultsFor(parseCalibration(JSON.stringify(saved)), desk)).toEqual([result]);
  });

  it("keeps results when a monitor moves but stays on its side", () => {
    const moved = [{ ...left, positionX: -1900, positionY: 200 }, right];
    expect(resultsFor(saved, moved)).toEqual([result]);
  });

  it("translates ids when the monitors are enumerated in another order", () => {
    const reordered = [mon(0, "B", 0), mon(1, "A", -1920)];
    expect(resultsFor(saved, reordered)).toEqual([{ ...result, monitorId: 1, boundTo: 0 }]);
  });

  it("drops results that no longer describe the desk", () => {
    expect(resultsFor(saved, [mon(0, "C", -1920), right])).toBeNull(); // swapped
    expect(resultsFor(saved, [right])).toBeNull(); // removed
    expect(resultsFor(saved, [...desk, mon(2, "C", 1920)])).toBeNull(); // added
    expect(resultsFor(saved, [mon(0, "A", -1080, 1080, 1920), right])).toBeNull(); // rotated
    expect(resultsFor(saved, [mon(0, "A", 1920), right])).toBeNull(); // other side
    expect(resultsFor(null, desk)).toBeNull();
  });
});

describe("parseCalibration", () => {
  it("ignores missing or damaged data", () => {
    for (const text of [null, "", "{", "null", "[]", '{"savedAt":1}']) {
      expect(parseCalibration(text)).toBeNull();
    }
  });
});

describe("isNewerVersion", () => {
  it("compares release versions numerically", () => {
    expect(isNewerVersion("v1.10.0", "1.9.3")).toBe(true);
    expect(isNewerVersion("v2.0.0", "1.9.3")).toBe(true);
    expect(isNewerVersion("v1.2.1", "1.2.1")).toBe(false);
    expect(isNewerVersion("v1.2.0", "1.2.1")).toBe(false);
    expect(isNewerVersion("nightly", "1.2.1")).toBe(false);
  });
});

describe("buildSpanrightUrl", () => {
  it("names resolutions the same way as the JSON export", () => {
    const sizes: [number, number][] = [
      [5120, 1440],
      [5120, 2160],
      [3000, 2000],
    ];
    const names = sizes.map(([w, h]) => {
      const url = buildSpanrightUrl([mon(0, "A", 0, w, h)], [])!;
      const json = LZString.decompressFromEncodedURIComponent(url.split("#layout=~")[1]!);
      return JSON.parse(json!).m[0].n.replace(/^\d+" /, "");
    });
    expect(names).toEqual(["DQHD", "5K UW", "3000x2000"]);
  });
});
