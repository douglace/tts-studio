import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Voice } from "../types";

export default function VoicesPage() {
  const [voices, setVoices] = useState<Voice[]>([]);
  const [langFilter, setLangFilter] = useState("");
  const [genderFilter, setGenderFilter] = useState("");
  const [previewing, setPreviewing] = useState<string | null>(null);

  useEffect(() => {
    invoke<Voice[]>("list_voices", { lang: langFilter || null }).then(setVoices);
  }, [langFilter]);

  const filtered = voices.filter((v) => !genderFilter || v.gender.toLowerCase() === genderFilter.toLowerCase());

  const handlePreview = async (voiceId: string) => {
    setPreviewing(voiceId);
    try {
      await invoke("preview_voice", { voiceId, text: "Bonjour, ceci est un aperçu de cette voix." });
    } catch (e) { alert(`Preview failed: ${e}`); }
    finally { setPreviewing(null); }
  };

  return (
    <div className="space-y-4">
      <h2 className="text-2xl font-bold">Voice Explorer</h2>
      <div className="flex gap-3">
        <select value={langFilter} onChange={(e) => setLangFilter(e.target.value)}
          className="bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm">
          <option value="">All languages</option>
          <option value="fr">Français</option>
          <option value="en">English</option>
        </select>
        <select value={genderFilter} onChange={(e) => setGenderFilter(e.target.value)}
          className="bg-zinc-900 border border-zinc-700 rounded px-3 py-2 text-sm">
          <option value="">All genders</option>
          <option value="male">Male</option>
          <option value="female">Female</option>
        </select>
        <span className="text-sm text-zinc-500 self-center">{filtered.length} voice(s)</span>
      </div>
      <div className="grid grid-cols-2 gap-3">
        {filtered.map((voice) => (
          <div key={voice.id} className="bg-zinc-900 border border-zinc-800 rounded p-4 flex justify-between items-center">
            <div>
              <p className="font-medium text-sm">{voice.id}</p>
              <p className="text-xs text-zinc-500">{voice.lang} · {voice.gender} · {voice.engine}</p>
            </div>
            <button onClick={() => handlePreview(voice.id)} disabled={previewing === voice.id}
              className="bg-zinc-800 hover:bg-zinc-700 disabled:opacity-50 px-3 py-1.5 rounded text-xs">
              {previewing === voice.id ? "Playing..." : "Preview"}
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
