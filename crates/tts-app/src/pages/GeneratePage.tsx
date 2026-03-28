import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Voice } from "../types";

export default function GeneratePage() {
  const [voices, setVoices] = useState<Voice[]>([]);
  const [selectedVoice, setSelectedVoice] = useState("");
  const [text, setText] = useState("");
  const [speed, setSpeed] = useState(1.0);
  const [pitch, setPitch] = useState(0);
  const [volume, setVolume] = useState(1.0);
  const [format, setFormat] = useState("mp3");
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<string | null>(null);
  const [langFilter, setLangFilter] = useState<string>("fr");

  useEffect(() => {
    invoke<Voice[]>("list_voices", { lang: langFilter || null }).then((v) => {
      setVoices(v);
      if (v.length > 0 && !selectedVoice) setSelectedVoice(v[0].id);
    });
  }, [langFilter]);

  const handlePreview = async () => {
    if (!selectedVoice) return;
    const previewText = text || "Bonjour, ceci est un test de synthèse vocale.";
    try {
      await invoke("preview_voice", { voiceId: selectedVoice, text: previewText });
    } catch (e) { alert(`Preview failed: ${e}`); }
  };

  const handleGenerate = async () => {
    if (!selectedVoice || !text.trim()) return;
    setLoading(true);
    setResult(null);
    try {
      const path = await invoke<string>("generate_audio", {
        voiceId: selectedVoice, text, speed, pitch, volume, format, outputPath: null,
      });
      setResult(path);
    } catch (e) { alert(`Generation failed: ${e}`); }
    finally { setLoading(false); }
  };

  return (
    <div className="max-w-2xl space-y-6">
      <h2 className="text-2xl font-bold">Generate Audio</h2>
      <div className="flex gap-3">
        <select value={langFilter} onChange={(e) => setLangFilter(e.target.value)}
          className="bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm">
          <option value="">All languages</option>
          <option value="fr">Français</option>
          <option value="en">English</option>
        </select>
        <select value={selectedVoice} onChange={(e) => setSelectedVoice(e.target.value)}
          className="flex-1 bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm">
          {voices.map((v) => (<option key={v.id} value={v.id}>{v.id} ({v.gender})</option>))}
        </select>
        <button onClick={handlePreview} className="bg-zinc-800 hover:bg-zinc-700 px-4 py-2 rounded text-sm">Preview</button>
      </div>
      <textarea value={text} onChange={(e) => setText(e.target.value)}
        placeholder="Enter text to convert to speech..." rows={8}
        className="w-full bg-zinc-900 border border-zinc-700 rounded p-3 text-sm resize-y" />
      <div className="grid grid-cols-3 gap-4">
        <label className="space-y-1">
          <span className="text-xs text-zinc-400">Speed: {speed.toFixed(1)}x</span>
          <input type="range" min={0.5} max={2.0} step={0.1} value={speed}
            onChange={(e) => setSpeed(parseFloat(e.target.value))} className="w-full" />
        </label>
        <label className="space-y-1">
          <span className="text-xs text-zinc-400">Pitch: {pitch}%</span>
          <input type="range" min={-50} max={50} step={5} value={pitch}
            onChange={(e) => setPitch(parseInt(e.target.value))} className="w-full" />
        </label>
        <label className="space-y-1">
          <span className="text-xs text-zinc-400">Volume: {Math.round(volume * 100)}%</span>
          <input type="range" min={0} max={1} step={0.05} value={volume}
            onChange={(e) => setVolume(parseFloat(e.target.value))} className="w-full" />
        </label>
      </div>
      <div className="flex items-center gap-4">
        <div className="flex gap-3 text-sm">
          {["mp3", "wav", "ogg", "flac"].map((f) => (
            <label key={f} className="flex items-center gap-1">
              <input type="radio" name="format" value={f} checked={format === f} onChange={() => setFormat(f)} />
              {f.toUpperCase()}
            </label>
          ))}
        </div>
        <div className="flex-1" />
        <button onClick={handleGenerate} disabled={loading || !text.trim()}
          className="bg-blue-600 hover:bg-blue-500 disabled:opacity-50 px-6 py-2 rounded text-sm font-medium">
          {loading ? "Generating..." : "Generate"}
        </button>
      </div>
      {result && (
        <div className="bg-green-900/30 border border-green-800 rounded p-3 text-sm text-green-300">
          Saved to: {result}
        </div>
      )}
    </div>
  );
}
