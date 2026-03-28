import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { AppConfig } from "../types";

export default function SettingsPage() {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [saved, setSaved] = useState(false);

  useEffect(() => { invoke<AppConfig>("get_config").then(setConfig); }, []);

  const handleSave = async () => {
    if (!config) return;
    try {
      await invoke("save_config", { configJson: JSON.stringify(config) });
      setSaved(true);
      setTimeout(() => setSaved(false), 2000);
    } catch (e) { alert(`Save failed: ${e}`); }
  };

  if (!config) return <p className="text-zinc-500">Loading...</p>;

  return (
    <div className="max-w-lg space-y-6">
      <h2 className="text-2xl font-bold">Settings</h2>
      <label className="block space-y-1">
        <span className="text-sm text-zinc-400">Default voice</span>
        <input value={config.default_voice} onChange={(e) => setConfig({ ...config, default_voice: e.target.value })}
          className="w-full bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm" />
      </label>
      <label className="block space-y-1">
        <span className="text-sm text-zinc-400">Output directory</span>
        <input value={config.output_dir} onChange={(e) => setConfig({ ...config, output_dir: e.target.value })}
          className="w-full bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm" />
      </label>
      <label className="block space-y-1">
        <span className="text-sm text-zinc-400">Default format</span>
        <select value={config.default_format} onChange={(e) => setConfig({ ...config, default_format: e.target.value })}
          className="w-full bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm">
          <option value="Mp3">MP3</option>
          <option value="Wav">WAV</option>
          <option value="Ogg">OGG</option>
          <option value="Flac">FLAC</option>
        </select>
      </label>
      <label className="block space-y-1">
        <span className="text-sm text-zinc-400">Max concurrent jobs: {config.max_concurrent_jobs}</span>
        <input type="range" min={1} max={5} value={config.max_concurrent_jobs}
          onChange={(e) => setConfig({ ...config, max_concurrent_jobs: parseInt(e.target.value) })} className="w-full" />
      </label>
      <label className="block space-y-1">
        <span className="text-sm text-zinc-400">Fish Audio API Key</span>
        <input
          type="password"
          value={config.fish_api_key || ""}
          onChange={(e) => setConfig({ ...config, fish_api_key: e.target.value || null })}
          placeholder="Obtenir sur fish.audio (gratuit)"
          className="w-full bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm"
        />
        <span className="text-xs text-zinc-600">Tier gratuit : 10 000 caractères/mois. Voix haute qualité + voice cloning.</span>
      </label>
      <label className="block space-y-1">
        <span className="text-sm text-zinc-400">Kokoro TTS Endpoint</span>
        <input
          value={config.kokoro_endpoint || ""}
          onChange={(e) => setConfig({ ...config, kokoro_endpoint: e.target.value || null })}
          placeholder="http://localhost:8880"
          className="w-full bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm"
        />
        <span className="text-xs text-zinc-600">Local Kokoro-FastAPI server. 100% gratuit, illimité, offline. Qualité #1.</span>
      </label>
      <label className="block space-y-1">
        <span className="text-sm text-zinc-400">Google Cloud TTS API Key</span>
        <input
          type="password"
          value={config.google_tts_api_key || ""}
          onChange={(e) => setConfig({ ...config, google_tts_api_key: e.target.value || null })}
          placeholder="Clé API Google Cloud"
          className="w-full bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm"
        />
        <span className="text-xs text-zinc-600">1M caractères/mois gratuit (WaveNet). Voix Studio ultra-naturelles.</span>
      </label>
      <button onClick={handleSave} className="bg-blue-600 hover:bg-blue-500 px-6 py-2 rounded text-sm font-medium">
        {saved ? "Saved!" : "Save settings"}
      </button>
    </div>
  );
}
