import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type ProfileInfo = {
  id: string;
  name: string;
  path: string;
};

type CleanupResult = {
  attempted: number;
  deleted: number;
  failed: number;
  warnings: string[];
  details: string[];
};

function App() {
  const [profiles, setProfiles] = useState<ProfileInfo[]>([]);
  const [selectedProfile, setSelectedProfile] = useState("");
  const [clearHistory, setClearHistory] = useState(true);
  const [clearCookies, setClearCookies] = useState(true);
  const [clearCache, setClearCache] = useState(true);
  const [isLoadingProfiles, setIsLoadingProfiles] = useState(true);
  const [isCleaning, setIsCleaning] = useState(false);
  const [status, setStatus] = useState("Ready");
  const [result, setResult] = useState<CleanupResult | null>(null);
  const [error, setError] = useState("");

  const hasAtLeastOneSelection = useMemo(
    () => clearHistory || clearCookies || clearCache,
    [clearHistory, clearCookies, clearCache],
  );

  async function loadProfiles() {
    setIsLoadingProfiles(true);
    setError("");
    try {
      const data = await invoke<ProfileInfo[]>("list_profiles");
      setProfiles(data);
      setSelectedProfile((current) => current || data[0]?.id || "");
      setStatus(`Loaded ${data.length} profile(s)`);
    } catch (err) {
      setError(String(err));
      setStatus("Could not load Chrome profiles");
    } finally {
      setIsLoadingProfiles(false);
    }
  }

  async function runCleanup() {
    if (!selectedProfile || !hasAtLeastOneSelection || isCleaning) {
      return;
    }
    setIsCleaning(true);
    setError("");
    setResult(null);
    setStatus("Running cleanup...");
    try {
      const data = await invoke<CleanupResult>("cleanup_profile", {
        request: {
          profileId: selectedProfile,
          clearHistory,
          clearCookies,
          clearCache,
        },
      });
      setResult(data);
      setStatus(data.failed > 0 ? "Cleanup finished with warnings" : "Cleanup successful");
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
          <p>Professional one-click cleaner for Chrome profiles on Windows.</p>
        </div>
        <button className="ghost-button" onClick={loadProfiles} disabled={isLoadingProfiles}>
          {isLoadingProfiles ? "Refreshing..." : "Refresh Profiles"}
        </button>
      </section>

      <section className="grid">
        <article className="panel">
          <h2>Profile Selection</h2>
          <label className="field-label" htmlFor="profileSelect">
            Chrome Profile
          </label>
          <select
            id="profileSelect"
            value={selectedProfile}
            onChange={(e) => setSelectedProfile(e.currentTarget.value)}
            disabled={isLoadingProfiles || profiles.length === 0}
          >
            {profiles.length === 0 ? (
              <option value="">No profiles found</option>
            ) : (
              profiles.map((profile) => (
                <option key={profile.id} value={profile.id}>
                  {profile.name}
                </option>
              ))
            )}
          </select>
          <p className="caption">
            {selectedProfile
              ? profiles.find((profile) => profile.id === selectedProfile)?.path
              : "Select a profile to continue"}
          </p>
        </article>

        <article className="panel">
          <h2>Cleanup Targets</h2>
          <label className="check-row">
            <input
              type="checkbox"
              checked={clearHistory}
              onChange={(e) => setClearHistory(e.currentTarget.checked)}
            />
            <span>Browsing History</span>
          </label>
          <label className="check-row">
            <input
              type="checkbox"
              checked={clearCookies}
              onChange={(e) => setClearCookies(e.currentTarget.checked)}
            />
            <span>Cookies</span>
          </label>
          <label className="check-row">
            <input
              type="checkbox"
              checked={clearCache}
              onChange={(e) => setClearCache(e.currentTarget.checked)}
            />
            <span>Cache Files</span>
          </label>

          <button
            className="primary-button"
            onClick={runCleanup}
            disabled={!selectedProfile || !hasAtLeastOneSelection || isCleaning}
          >
            {isCleaning ? "Cleaning..." : "Clean Now"}
          </button>
          <p className="hint">Tip: Close Chrome fully for best cleanup results.</p>
        </article>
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
