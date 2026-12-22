import { useCallback, useEffect, useMemo, useState } from "react";
import MonitorLayoutMap from "./components/MonitorLayoutMap";
import PhysicalLayoutMap from "./components/PhysicalLayoutMap";
import MonitorList from "./components/MonitorList";
import CalibrationPanel from "./components/CalibrationPanel";
import ExportPanel from "./components/ExportPanel";
import StatusBar from "./components/StatusBar";
import {
  discoverMonitors,
  startCalibration,
  exportCalibrationJson,
  saveCalibrationFile,
  openUrl,
} from "./hooks/useTauriCommands";
import AboutDialog from "./components/AboutDialog";
import SettingsDialog from "./components/SettingsDialog";
import { buildSpanrightUrl, SPANRIGHT_BASE_URL } from "./spanrightUrl";
import {
  loadCalibration,
  makeCalibration,
  resultsFor,
  storeCalibration,
  type SavedCalibration,
} from "./calibrationStore";
import { findUpdate, RELEASES_URL, updateCheckEnabled } from "./updateCheck";
import type { CalibrationStatus, Monitor } from "./types";

export default function App() {
  const [monitors, setMonitors] = useState<Monitor[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [calibrating, setCalibrating] = useState(false);
  const [calibrationFailed, setCalibrationFailed] = useState(false);
  const [calibration, setCalibration] = useState(loadCalibration);
  const [newVersion, setNewVersion] = useState<string | null>(null);
  const [showAbout, setShowAbout] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [includeVirtualLayout, setIncludeVirtualLayout] = useState(false);

  // Only results that still describe the connected monitors are shown. The
  // calibration itself is kept, so docking a laptop again brings it back.
  const matchingResults = useMemo(
    () => resultsFor(calibration, monitors),
    [calibration, monitors]
  );
  const calibrationResults = matchingResults ?? [];
  const calibrationStatus: CalibrationStatus = calibrating
    ? "in_progress"
    : matchingResults
      ? "complete"
      : calibrationFailed
        ? "error"
        : "idle";

  const changeCalibration = (next: SavedCalibration | null) => {
    setCalibration(next);
    storeCalibration(next);
  };

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const result = await discoverMonitors();
      setMonitors(result);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (updateCheckEnabled()) findUpdate().then(setNewVersion);
  }, []);

  const handleCalibrate = async () => {
    setCalibrating(true);
    setCalibrationFailed(false);
    setError(null);
    try {
      const results = await startCalibration();
      const freshMonitors = await discoverMonitors();
      setMonitors(freshMonitors);
      changeCalibration(makeCalibration(freshMonitors, results));
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      if (!msg.includes("cancelled")) {
        setError(msg);
        setCalibrationFailed(true);
      }
    } finally {
      setCalibrating(false);
    }
  };

  const handleLayoutApplied = (updated: Monitor[], isUndo: boolean) => {
    // Someone who just set a precise layout wants Spanright to use it rather
    // than its auto arrangement, so include it in exports from now on.
    if (!isUndo) setIncludeVirtualLayout(true);
    setMonitors(updated);
  };

  const [copyFeedback, setCopyFeedback] = useState(false);

  const handleCopyJson = async () => {
    try {
      const json = await exportCalibrationJson(calibrationResults, includeVirtualLayout);
      await navigator.clipboard.writeText(json);
      setError(null);
      setCopyFeedback(true);
      setTimeout(() => setCopyFeedback(false), 2000);
    } catch (e) {
      setError(
        `Export failed: ${e instanceof Error ? e.message : String(e)}`
      );
    }
  };

  const handleSaveFile = async () => {
    try {
      const result = await saveCalibrationFile(calibrationResults, includeVirtualLayout);
      if (result !== "cancelled") {
        setError(null);
      }
    } catch (e) {
      setError(
        `Save failed: ${e instanceof Error ? e.message : String(e)}`
      );
    }
  };

  const handleOpenSpanright = async () => {
    const url = buildSpanrightUrl(monitors, calibrationResults, includeVirtualLayout);
    if (!url) {
      setError("Could not build Spanright URL. Make sure every monitor has a diagonal size set.");
      return;
    }
    try {
      await openUrl(url);
    } catch (e) {
      setError(`Failed to open Spanright: ${e instanceof Error ? e.message : String(e)}`);
    }
  };

  return (
    <div className="app">
      <div className="app-header">
        <div>
          <h1>Spanright Calibrate</h1>
          <div className="subtitle">
            Multi-monitor layout calibration for{" "}
            <a
              href="#"
              className="subtle-link"
              onClick={(e) => {
                e.preventDefault();
                openUrl(SPANRIGHT_BASE_URL);
              }}
            >
              Spanright
            </a>
          </div>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-secondary btn-small"
            onClick={() => setShowSettings(true)}
          >
            Settings
          </button>
          <button
            className="btn btn-secondary btn-small"
            onClick={() => setShowAbout(true)}
          >
            About
          </button>
          <a
            href="#"
            className="github-link"
            onClick={(e) => {
              e.preventDefault();
              openUrl("https://github.com/andresjmorales/spanright-calibrate");
            }}
            title="View on GitHub"
          >
            <svg viewBox="0 0 16 16" width="20" height="20" fill="currentColor">
              <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/>
            </svg>
          </a>
        </div>
      </div>

      {newVersion && (
        <div className="update-notice">
          <span>Spanright Calibrate {newVersion} is available.</span>
          <button className="btn btn-secondary" onClick={() => openUrl(RELEASES_URL)}>
            Download
          </button>
          <button
            className="info-close"
            aria-label="Dismiss update notice"
            onClick={() => setNewVersion(null)}
          >
            ✕
          </button>
        </div>
      )}

      <StatusBar
        monitorCount={monitors.length}
        loading={loading}
        error={error}
        onRefresh={refresh}
      />

      <MonitorLayoutMap
        monitors={monitors}
        onApplied={handleLayoutApplied}
        results={calibrationStatus === "complete" ? calibrationResults : []}
      />

      <div>
        <div className="section-title">Detected Monitors</div>
        <MonitorList monitors={monitors} onRefresh={refresh} />
      </div>

      <CalibrationPanel
        monitorCount={monitors.length}
        status={calibrationStatus}
        results={calibrationResults}
        monitors={monitors}
        onCalibrate={handleCalibrate}
        onClear={() => changeCalibration(null)}
        measuredAt={monitors.length > 0 ? (calibration?.savedAt ?? null) : null}
      />

      {calibrationStatus === "complete" && calibrationResults.length > 0 && (
        <>
          <PhysicalLayoutMap
            monitors={monitors}
            results={calibrationResults}
          />
          <ExportPanel
            onCopyJson={handleCopyJson}
            onSaveFile={handleSaveFile}
            onOpenSpanright={handleOpenSpanright}
            spanrightReady={monitors.some((m) => m.ppi != null)}
            copied={copyFeedback}
            includeVirtualLayout={includeVirtualLayout}
            onToggleVirtualLayout={() => setIncludeVirtualLayout((v) => !v)}
          />
        </>
      )}

      {showAbout && (
        <AboutDialog
          onClose={() => setShowAbout(false)}
          onOpenUrl={openUrl}
        />
      )}
      {showSettings && (
        <SettingsDialog onClose={() => setShowSettings(false)} />
      )}
    </div>
  );
}
