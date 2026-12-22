export const RELEASES_URL =
  "https://github.com/andresjmorales/spanright-calibrate/releases/latest";
const LATEST_RELEASE_API =
  "https://api.github.com/repos/andresjmorales/spanright-calibrate/releases/latest";
const DISABLED_KEY = "spanright-calibrate:skip-update-check";

function parseVersion(v: string): number[] | null {
  const m = /^v?(\d+)\.(\d+)\.(\d+)$/.exec(v.trim());
  return m ? m.slice(1).map(Number) : null;
}

/** True if `latest` is a higher release version than `current`. */
export function isNewerVersion(latest: string, current: string): boolean {
  const a = parseVersion(latest);
  const b = parseVersion(current);
  if (!a || !b) return false;
  for (const [i, n] of a.entries()) {
    const m = b[i] ?? 0;
    if (n !== m) return n > m;
  }
  return false;
}

export function updateCheckEnabled(): boolean {
  try {
    return localStorage.getItem(DISABLED_KEY) === null;
  } catch {
    return true;
  }
}

export function setUpdateCheckEnabled(enabled: boolean): void {
  try {
    if (enabled) localStorage.removeItem(DISABLED_KEY);
    else localStorage.setItem(DISABLED_KEY, "1");
  } catch (e) {
    console.warn("Could not save the update check setting", e);
  }
}

/** The latest release's version if it is newer than this app, else null (also when offline). */
export async function findUpdate(): Promise<string | null> {
  try {
    const res = await fetch(LATEST_RELEASE_API);
    if (!res.ok) return null;
    const tag: unknown = (await res.json()).tag_name;
    return typeof tag === "string" && isNewerVersion(tag, __APP_VERSION__)
      ? tag.replace(/^v/, "")
      : null;
  } catch {
    return null;
  }
}
