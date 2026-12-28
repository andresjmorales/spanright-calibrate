import { describe, expect, it } from "vitest";
import { contrast, hexToRgb, rgbToHex } from "./color";

describe("color", () => {
  it("converts between hex and RGB", () => {
    expect(hexToRgb("#00e5ff")).toEqual([0, 229, 255]);
    expect(rgbToHex([22, 25, 32])).toBe("#161920");
  });

  it("measures contrast in either order", () => {
    expect(contrast([0, 0, 0], [255, 255, 255])).toBeCloseTo(21);
    expect(contrast([255, 255, 255], [0, 0, 0])).toBeCloseTo(21);
    expect(contrast([22, 25, 32], [22, 25, 32])).toBe(1);
  });
});
