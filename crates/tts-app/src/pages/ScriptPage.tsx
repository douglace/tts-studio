import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Voice } from "../types";

interface CharacterMapping {
  name: string;
  voiceId: string;
  speed: number;
  pitch: number;
  volume: number;
  defaultStyle: string;
}

export default function ScriptPage() {
  const [scriptText, setScriptText] = useState(
    "[Narrateur] Il était une fois un roi.\n[Roi, style=angry] Je veux plus de pouvoir !\n[pause 1.5s]\n[Serviteur, style=fearful] Oui... votre majesté."
  );
  const [characters, setCharacters] = useState<CharacterMapping[]>([]);
  const [voices, setVoices] = useState<Voice[]>([]);
  const [defaultPause, setDefaultPause] = useState(0.5);
  const [format, setFormat] = useState("mp3");
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<string | null>(null);
  const [expandedChar, setExpandedChar] = useState<string | null>(null);

  // Load voices once
  useEffect(() => {
    invoke<Voice[]>("list_voices", { lang: null }).then(setVoices);
  }, []);

  // Parse script to detect characters whenever text changes
  useEffect(() => {
    const timer = setTimeout(() => {
      if (!scriptText.trim()) return;
      invoke<{ characters: string[]; line_count: number }>("parse_script", {
        text: scriptText,
      }).then((parsed) => {
        setCharacters((prev) => {
          return parsed.characters.map((name) => {
            const existing = prev.find(
              (c) => c.name.toLowerCase() === name.toLowerCase()
            );
            if (existing) return existing;
            // Default mapping
            const defaultVoice =
              name.toLowerCase() === "narrateur"
                ? "fr-FR-HenriNeural"
                : voices.length > 0
                  ? voices[0].id
                  : "fr-FR-HenriNeural";
            return {
              name,
              voiceId: defaultVoice,
              speed: 1.0,
              pitch: 0,
              volume: 1.0,
              defaultStyle: "",
            };
          });
        });
      });
    }, 500);
    return () => clearTimeout(timer);
  }, [scriptText, voices]);

  const updateCharacter = (name: string, field: string, value: unknown) => {
    setCharacters((prev) =>
      prev.map((c) => (c.name === name ? { ...c, [field]: value } : c))
    );
  };

  const handlePreviewLine = async (text: string, char: CharacterMapping) => {
    try {
      await invoke("preview_script_line", {
        text,
        voiceId: char.voiceId,
        speed: char.speed,
        pitch: char.pitch,
        volume: char.volume,
      });
    } catch (e) {
      alert(`Preview failed: ${e}`);
    }
  };

  const handleRender = async () => {
    setLoading(true);
    setResult(null);
    try {
      const path = await invoke<string>("render_script_audio", {
        text: scriptText,
        characters: characters.map((c) => ({
          name: c.name,
          voice_id: c.voiceId,
          speed: c.speed,
          pitch: c.pitch,
          volume: c.volume,
          default_style: c.defaultStyle || null,
        })),
        defaultPause,
        format,
      });
      setResult(path);
    } catch (e) {
      alert(`Render failed: ${e}`);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="space-y-6 max-w-3xl">
      <h2 className="text-2xl font-bold">Script — Multi-voix</h2>

      {/* Character panel */}
      {characters.length > 0 && (
        <div className="bg-zinc-900 border border-zinc-800 rounded p-4 space-y-3">
          <h3 className="text-sm font-semibold text-zinc-400">
            Personnages ({characters.length})
          </h3>
          {characters.map((char) => (
            <div key={char.name} className="space-y-2">
              <div className="flex items-center gap-3">
                <span className="text-sm font-medium w-28 text-cyan-400">
                  {char.name}
                </span>
                <select
                  value={char.voiceId}
                  onChange={(e) =>
                    updateCharacter(char.name, "voiceId", e.target.value)
                  }
                  className="flex-1 bg-zinc-800 border border-zinc-700 rounded px-2 py-1 text-xs"
                >
                  {voices.map((v) => (
                    <option key={v.id} value={v.id}>
                      {v.id} ({v.gender})
                    </option>
                  ))}
                </select>
                <button
                  onClick={() =>
                    setExpandedChar(
                      expandedChar === char.name ? null : char.name
                    )
                  }
                  className="text-xs bg-zinc-800 hover:bg-zinc-700 px-2 py-1 rounded"
                >
                  {expandedChar === char.name ? "▲" : "⚙"}
                </button>
                <button
                  onClick={() =>
                    handlePreviewLine(
                      `Bonjour, je suis ${char.name}.`,
                      char
                    )
                  }
                  className="text-xs bg-zinc-800 hover:bg-zinc-700 px-2 py-1 rounded"
                >
                  ▶
                </button>
              </div>
              {expandedChar === char.name && (
                <div className="grid grid-cols-4 gap-3 pl-28">
                  <label className="space-y-1">
                    <span className="text-xs text-zinc-500">
                      Speed: {char.speed.toFixed(1)}x
                    </span>
                    <input
                      type="range"
                      min={0.5}
                      max={2}
                      step={0.1}
                      value={char.speed}
                      onChange={(e) =>
                        updateCharacter(
                          char.name,
                          "speed",
                          parseFloat(e.target.value)
                        )
                      }
                      className="w-full"
                    />
                  </label>
                  <label className="space-y-1">
                    <span className="text-xs text-zinc-500">
                      Pitch: {char.pitch}%
                    </span>
                    <input
                      type="range"
                      min={-50}
                      max={50}
                      step={5}
                      value={char.pitch}
                      onChange={(e) =>
                        updateCharacter(
                          char.name,
                          "pitch",
                          parseInt(e.target.value)
                        )
                      }
                      className="w-full"
                    />
                  </label>
                  <label className="space-y-1">
                    <span className="text-xs text-zinc-500">
                      Volume: {Math.round(char.volume * 100)}%
                    </span>
                    <input
                      type="range"
                      min={0}
                      max={1}
                      step={0.05}
                      value={char.volume}
                      onChange={(e) =>
                        updateCharacter(
                          char.name,
                          "volume",
                          parseFloat(e.target.value)
                        )
                      }
                      className="w-full"
                    />
                  </label>
                  <label className="space-y-1">
                    <span className="text-xs text-zinc-500">Style</span>
                    <input
                      value={char.defaultStyle}
                      onChange={(e) =>
                        updateCharacter(
                          char.name,
                          "defaultStyle",
                          e.target.value
                        )
                      }
                      placeholder="angry, happy..."
                      className="w-full bg-zinc-800 border border-zinc-700 rounded px-2 py-1 text-xs"
                    />
                  </label>
                </div>
              )}
            </div>
          ))}
        </div>
      )}

      {/* Script editor */}
      <textarea
        value={scriptText}
        onChange={(e) => setScriptText(e.target.value)}
        placeholder="[Narrateur] Il était une fois...&#10;[Roi] Bonjour !&#10;[pause 1s]&#10;[Serviteur] Oui sire."
        rows={12}
        className="w-full bg-zinc-900 border border-zinc-700 rounded p-3 text-sm font-mono resize-y"
      />

      {/* Options */}
      <div className="flex items-center gap-4">
        <label className="space-y-1">
          <span className="text-xs text-zinc-400">
            Pause défaut: {defaultPause}s
          </span>
          <input
            type="range"
            min={0}
            max={3}
            step={0.1}
            value={defaultPause}
            onChange={(e) => setDefaultPause(parseFloat(e.target.value))}
            className="w-24"
          />
        </label>
        <div className="flex gap-2 text-sm">
          {["mp3", "wav", "ogg", "flac"].map((f) => (
            <label key={f} className="flex items-center gap-1">
              <input
                type="radio"
                name="script-format"
                value={f}
                checked={format === f}
                onChange={() => setFormat(f)}
              />
              {f.toUpperCase()}
            </label>
          ))}
        </div>
        <div className="flex-1" />
        <button
          onClick={handleRender}
          disabled={loading || !scriptText.trim()}
          className="bg-blue-600 hover:bg-blue-500 disabled:opacity-50 px-6 py-2 rounded text-sm font-medium"
        >
          {loading ? "Rendering..." : "Générer audio"}
        </button>
      </div>

      {result && (
        <div className="bg-green-900/30 border border-green-800 rounded p-3 text-sm text-green-300">
          Audio saved to: {result}
        </div>
      )}
    </div>
  );
}
