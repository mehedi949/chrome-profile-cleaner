import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type ProfileOverview = {
  id: string;
  name: string;
  path: string;
  historyCount: number;
  downloadCount: number;
  cookieCount: number;
  cacheBytes: number;
};

type DashboardData = {
  profiles: ProfileOverview[];
  totalHistoryCount: number;
  totalDownloadCount: number;
  totalCookieCount: number;
  totalCacheBytes: number;
};

type CleanupProfileResult = {
  profileId: string;
  attempted: number;
  deleted: number;
  failed: number;
  warnings: string[];
};

type CleanupResult = {
  attempted: number;
  deleted: number;
  failed: number;
  warnings: string[];
  profileResults: CleanupProfileResult[];
};

function App() {
  const [profiles, setProfiles] = useState<ProfileOverview[]>([]);
  const [selectedProfiles, setSelectedProfiles] = useState<string[]>([]);
  const [clearHistory, setClearHistory] = useState(true);
  const [clearDownloads, setClearDownloads] = useState(true);
  const [clearCookies, setClearCookies] = useState(true);
  const [clearCache, setClearCache] = useState(true);
  const [clearSiteStorage, setClearSiteStorage] = useState(true);
  const [clearSessions, setClearSessions] = useState(false);
  const [closeChromeFirst, setCloseChromeFirst] = useState(true);
  const [cardView, setCardView] = useState(true);
  const [isLoadingProfiles, setIsLoadingProfiles] = useState(true);
  const [isCleaning, setIsCleaning] = useState(false);
  const [status, setStatus] = useState("Ready");
  const [result, setResult] = useState<CleanupResult | null>(null);
  const [error, setError] = useState("");
  const [totals, setTotals] = useState({
    totalHistoryCount: 0,
    totalDownloadCount: 0,
    totalCookieCount: 0,
    totalCacheBytes: 0,
  });

  const hasAtLeastOneSelection = useMemo(
    () =>
      clearHistory ||
      clearDownloads ||
      clearCookies ||
      clearCache ||
      clearSiteStorage ||
      clearSessions,
    [clearHistory, clearDownloads, clearCookies, clearCache, clearSiteStorage, clearSessions],
  );

  const selectedCount = selectedProfiles.length;

  function formatBytes(bytes: number): string {
    if (!bytes) {
      return "0 B";
    }
    const units = ["B", "KB", "MB", "GB"];
    let value = bytes;
    let unitIndex = 0;
    while (value >= 1024 && unitIndex < units.length - 1) {
      value /= 1024;
      unitIndex += 1;
    }
    return `${value.toFixed(unitIndex === 0 ? 0 : 1)} ${units[unitIndex]}`;
  }

  function toggleProfile(profileId: string) {
    setSelectedProfiles((current) =>
      current.includes(profileId) ? current.filter((id) => id !== profileId) : [...current, profileId],
    );
  }

  function selectAllProfiles() {
    setSelectedProfiles(profiles.map((profile) => profile.id));
  }

  function clearSelection() {
    setSelectedProfiles([]);
  }

  async function loadProfiles() {
    setIsLoadingProfiles(true);
    setError("");
    try {
      const data = await invoke<DashboardData>("get_dashboard_data");
      setProfiles(data.profiles);
      setTotals({
        totalHistoryCount: data.totalHistoryCount,
        totalDownloadCount: data.totalDownloadCount,
        totalCookieCount: data.totalCookieCount,
        totalCacheBytes: data.totalCacheBytes,
      });
      setSelectedProfiles((current) => {
        if (current.length === 0 && data.profiles.length > 0) {
          return [data.profiles[0].id];
        }
        return current.filter((id) => data.profiles.some((profile) => profile.id === id));
      });
      setStatus(`Loaded ${data.profiles.length} profile(s) with live stats`);
    } catch (err) {
      setError(String(err));
      setStatus("Could not load Chrome profiles");
    } finally {
      setIsLoadingProfiles(false);
    }
  }

  async function runCleanup() {
    if (selectedProfiles.length === 0 || !hasAtLeastOneSelection || isCleaning) {
      return;
    }
    setIsCleaning(true);
    setError("");
    setResult(null);
    setStatus("Running cleanup...");
    try {
      const data = await invoke<CleanupResult>("cleanup_profiles", {
        request: {
          profileIds: selectedProfiles,
          clearHistory,
          clearDownloads,
          clearCookies,
          clearCache,
          clearSiteStorage,
          clearSessions,
          closeChromeFirst,
        },
      });
      setResult(data);
      setStatus(
        data.failed > 0 ? "Cleanup finished with warnings (check profile details)" : "Cleanup successful",
      );
      await loadProfiles();
    } catch (err) {
      setError(String(err));
      setStatus("Cleanup failed");
    } finally {
      setIsCleaning(false);
    }
  }

  useEffect(() => {
    loadProfiles();
  }, []);

  return (
    <main className="app-shell">
      <section className="header-card">
        <div>
          <h1>Chrome Cleanup</h1>
          <p>Professional multi-profile cleanup dashboard for Chrome on Windows.</p>
          <div className="chip-row">
            <span className="chip">Profiles: {profiles.length}</span>
            <span className="chip">Selected: {selectedCount}</span>
            <span className="chip">Cache: {formatBytes(totals.totalCacheBytes)}</span>
          </div>
        </div>
        <div className="header-actions">
          <button className="ghost-button" onClick={loadProfiles} disabled={isLoadingProfiles}>
            {isLoadingProfiles ? "Refreshing..." : "Refresh Stats"}
          </button>
          <button className="ghost-button" onClick={() => setCardView((v) => !v)}>
            {cardView ? "List View" : "Card View"}
          </button>
        </div>
      </section>

      <section className="grid">
        <article className="panel">
          <h2>Targets</h2>
          <label className="check-row">
            <input type="checkbox" checked={clearHistory} onChange={(e) => setClearHistory(e.currentTarget.checked)} />
            <span>Browsing History</span>
          </label>
          <label className="check-row">
            <input
              type="checkbox"
              checked={clearDownloads}
              onChange={(e) => setClearDownloads(e.currentTarget.checked)}
            />
            <span>Download History</span>
          </label>
          <label className="check-row">
            <input type="checkbox" checked={clearCookies} onChange={(e) => setClearCookies(e.currentTarget.checked)} />
            <span>Cookies</span>
          </label>
          <label className="check-row">
            <input type="checkbox" checked={clearCache} onChange={(e) => setClearCache(e.currentTarget.checked)} />
            <span>Cache & Code Cache</span>
          </label>
          <label className="check-row">
            <input
              type="checkbox"
              checked={clearSiteStorage}
              onChange={(e) => setClearSiteStorage(e.currentTarget.checked)}
            />
            <span>Site Storage (IndexedDB/LocalStorage)</span>
          </label>
          <label className="check-row">
            <input
              type="checkbox"
              checked={clearSessions}
              onChange={(e) => setClearSessions(e.currentTarget.checked)}
            />
            <span>Sessions/Tabs</span>
          </label>
          <label className="check-row">
            <input
              type="checkbox"
              checked={closeChromeFirst}
              onChange={(e) => setCloseChromeFirst(e.currentTarget.checked)}
            />
            <span>Close Chrome first (recommended)</span>
          </label>
        </article>

        <article className="panel">
          <h2>Global Metrics</h2>
          <div className="result-grid">
            <div>
              <h3>History URLs</h3>
              <p>{totals.totalHistoryCount}</p>
            </div>
            <div>
              <h3>Downloads</h3>
              <p>{totals.totalDownloadCount}</p>
            </div>
            <div>
              <h3>Cookies</h3>
              <p>{totals.totalCookieCount}</p>
            </div>
          </div>
          <p className="metric-line">Estimated cache footprint: {formatBytes(totals.totalCacheBytes)}</p>

          <button
            className="primary-button"
            onClick={runCleanup}
            disabled={selectedProfiles.length === 0 || !hasAtLeastOneSelection || isCleaning}
          >
            {isCleaning ? "Cleaning..." : `Clean ${selectedProfiles.length || 0} Selected Profiles`}
          </button>
          <div className="inline-actions">
            <button className="ghost-button" onClick={selectAllProfiles} disabled={profiles.length === 0}>
              Select All
            </button>
            <button className="ghost-button" onClick={clearSelection} disabled={selectedProfiles.length === 0}>
              Clear Selection
            </button>
          </div>
          <p className="hint">Use multi-select to clean all active profiles in one run.</p>
        </article>
      </section>

      <section className={`panel profile-panel ${cardView ? "card-mode" : "list-mode"}`}>
        <h2>Profiles</h2>
        <div className="profile-grid">
          {profiles.map((profile) => {
            const selected = selectedProfiles.includes(profile.id);
            return (
              <article
                key={profile.id}
                className={`profile-card ${selected ? "selected" : ""}`}
                onClick={() => toggleProfile(profile.id)}
              >
                <div className="profile-head">
                  <label className="check-row">
                    <input
                      type="checkbox"
                      checked={selected}
                      onChange={() => toggleProfile(profile.id)}
                      onClick={(event) => event.stopPropagation()}
                    />
                    <span>{profile.name}</span>
                  </label>
                  <span className="profile-id">{profile.id}</span>
                </div>
                <div className="profile-metrics">
                  <span>History: {profile.historyCount}</span>
                  <span>Downloads: {profile.downloadCount}</span>
                  <span>Cookies: {profile.cookieCount}</span>
                  <span>Cache: {formatBytes(profile.cacheBytes)}</span>
                </div>
                <p className="caption">{profile.path}</p>
              </article>
            );
          })}
        </div>
      </section>

      <section className="panel status-panel">
        <h2>Status</h2>
        <p className="status-line">{status}</p>
        {error ? <p className="error">{error}</p> : null}
        {result ? (
          <div className="result-grid">
            <div>
              <h3>Attempted</h3>
              <p>{result.attempted}</p>
            </div>
            <div>
              <h3>Deleted</h3>
              <p>{result.deleted}</p>
            </div>
            <div>
              <h3>Failed</h3>
              <p>{result.failed}</p>
            </div>
          </div>
        ) : null}
        {result ? (
          <div className="profile-result-list">
            {result.profileResults.map((item) => (
              <div key={item.profileId} className="profile-result-row">
                <strong>{item.profileId}</strong>
                <span>A: {item.attempted}</span>
                <span>D: {item.deleted}</span>
                <span>F: {item.failed}</span>
              </div>
            ))}
          </div>
        ) : null}
        {result && result.warnings.length > 0 ? (
          <div className="warning-box">
            {result.warnings.map((item) => (
              <p key={item}>{item}</p>
            ))}
          </div>
        ) : null}
      </section>
    </main>
  );
}

export default App;
