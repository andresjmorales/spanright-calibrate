import { useState, useEffect } from "react";
import {
  getOverlayColors,
  setOverlayColors,
} from "../hooks/useTauriCommands";
import { contrast, hexToRgb, rgbToHex } from "../color";
import { changeTheme, savedTheme, type Theme } from "../theme";
import { setUpdateCheckEnabled, updateCheckEnabled } from "../updateCheck";

interface Props {
  onClose: () => void;
}

/** Below this contrast with the background, a line is hard to see. */
const MIN_LINE_CONTRAST = 3;

export default function SettingsDialog({ onClose }: Props) {
  const [color1, setColor1] = useState("#00e5ff");
  const [color2, setColor2] = useState("#ff6d00");
  const [background, setBackground] = useState("#161920");
  const [theme, setTheme] = useState(savedTheme);
  const [checkUpdates, setCheckUpdates] = useState(updateCheckEnabled);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    getOverlayColors().then(([c1, c2, bg]) => {
      setColor1(rgbToHex(c1));
      setColor2(rgbToHex(c2));
      setBackground(rgbToHex(bg));
    });
  }, []);

  const handleSave = async () => {
    setSaving(true);
    try {
      await setOverlayColors(hexToRgb(color1), hexToRgb(color2), hexToRgb(background));
      changeTheme(theme);
      setUpdateCheckEnabled(checkUpdates);
      onClose();
    } catch (e) {
      console.error(e);
    } finally {
      setSaving(false);
    }
  };

  const lineFields = [
    { name: "Line 1", value: color1, set: setColor1 },
    { name: "Line 2", value: color2, set: setColor2 },
  ];
  const colorFields = [
    ...lineFields,
    { name: "Background", value: background, set: setBackground },
  ];
  const faintLines = lineFields
    .filter((l) => contrast(hexToRgb(l.value), hexToRgb(background)) < MIN_LINE_CONTRAST)
    .map((l) => l.name);

  return (
    <div className="info-overlay" onClick={onClose}>
      <div
        className="info-popup settings-popup"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="info-popup-header">
          <span className="info-popup-title">Settings</span>
          <button className="info-close" onClick={onClose}>
            ✕
          </button>
        </div>
        <div className="settings-body">
          <div className="settings-section">
            <div className="settings-section-title">Appearance</div>
            <label className="settings-row">
              <span>Theme</span>
              <select
                className="settings-select"
                value={theme}
                onChange={(e) => setTheme(e.target.value as Theme)}
              >
                <option value="system">Match system</option>
                <option value="light">Light</option>
                <option value="dark">Dark</option>
              </select>
            </label>
          </div>
          <div className="settings-section">
            <div className="settings-section-title">Calibration Colors</div>
            {colorFields.map(({ name, value, set }) => (
              <div className="color-row" key={name}>
                <label className="color-label">
                  <input
                    type="color"
                    value={value}
                    onChange={(e) => set(e.target.value)}
                    className="color-input"
                  />
                  <span>{name}</span>
                  <span className="color-hex">{value}</span>
                </label>
              </div>
            ))}
            <div className="settings-hint">
              A dark background is recommended. Glare from bright screens makes
              the lines harder to match up.
            </div>
            {faintLines.length > 0 && (
              <div className="settings-warning">
                {faintLines.join(" and ")} will be hard to see on this background.
              </div>
            )}
          </div>
          <div className="settings-section">
            <div className="settings-section-title">Updates</div>
            <label className="color-label">
              <input
                type="checkbox"
                checked={checkUpdates}
                onChange={(e) => setCheckUpdates(e.target.checked)}
              />
              <span>Check GitHub for a new version on startup</span>
            </label>
          </div>
          <div className="settings-actions">
            <button
              className="btn btn-accent"
              onClick={handleSave}
              disabled={saving}
            >
              Save
            </button>
            <button className="btn btn-secondary" onClick={onClose}>
              Cancel
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
