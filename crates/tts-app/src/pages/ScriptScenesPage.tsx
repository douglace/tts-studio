import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Voice } from "../types";

const DOT_COLORS = [
  "bg-blue-400",
  "bg-purple-400",
  "bg-amber-400",
  "bg-emerald-400",
  "bg-rose-400",
  "bg-cyan-400",
  "bg-orange-400",
  "bg-indigo-400",
];

interface SceneLine {
  id: string;
  type: "line" | "pause";
  character: string;
  text: string;
  style: string;
  pauseDuration: number;
}

interface CharacterVoice {
  name: string;
  voiceId: string;
  speed: number;
  pitch: number;
  volume: number;
}

let lineIdCounter = 0;
function nextId() {
  return `line-${++lineIdCounter}`;
}

export default function ScriptScenesPage() {
  const [lines, setLines] = useState<SceneLine[]>([
    { id: nextId(), type: "line", character: "Narrateur", text: "", style: "", pauseDuration: 0.5 },
  ]);
  const [charVoices, setCharVoices] = useState<CharacterVoice[]>([]);
  const [voices, setVoices] = useState<Voice[]>([]);
  const [defaultPause, setDefaultPause] = useState(0.5);
  const [format, setFormat] = useState("mp3");
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<string | null>(null);
  const [selectedLine, setSelectedLine] = useState<string | null>(null);
  const [editingCharPanel, setEditingCharPanel] = useState<string | null>(null);

  useEffect(() => {
    invoke<Voice[]>("list_voices", { lang: null }).then(setVoices);
  }, []);

  // Sync characters from lines
  useEffect(() => {
    const names = [...new Set(lines.filter((l) => l.type === "line").map((l) => l.character))];
    setCharVoices((prev) =>
      names.map((name) => {
        const existing = prev.find((c) => c.name.toLowerCase() === name.toLowerCase());
        if (existing) return existing;
        return { name, voiceId: "fr-FR-HenriNeural", speed: 1.0, pitch: 0, volume: 1.0 };
      })
    );
  }, [lines]);

  const getDotColor = useCallback(
    (name: string) => {
      const names = [...new Set(lines.filter((l) => l.type === "line").map((l) => l.character))];
      const idx = names.findIndex((n) => n.toLowerCase() === name.toLowerCase());
      return DOT_COLORS[idx >= 0 ? idx % DOT_COLORS.length : 0];
    },
    [lines]
  );

  const updateLine = (id: string, field: keyof SceneLine, value: unknown) => {
    setLines((prev) => prev.map((l) => (l.id === id ? { ...l, [field]: value } : l)));
  };

  const addLine = (afterId: string, type: "line" | "pause" = "line") => {
    const idx = lines.findIndex((l) => l.id === afterId);
    const prevChar = lines[idx]?.character || "Narrateur";
    const newLine: SceneLine =
      type === "pause"
        ? { id: nextId(), type: "pause", character: "", text: "", style: "", pauseDuration: 1.0 }
        : { id: nextId(), type: "line", character: prevChar, text: "", style: "", pauseDuration: 0.5 };
    const next = [...lines];
    next.splice(idx + 1, 0, newLine);
    setLines(next);
    setSelectedLine(newLine.id);
  };

  const removeLine = (id: string) => {
    if (lines.length <= 1) return;
    setLines((prev) => prev.filter((l) => l.id !== id));
    if (selectedLine === id) setSelectedLine(null);
  };

  const moveLine = (id: string, direction: -1 | 1) => {
    const idx = lines.findIndex((l) => l.id === id);
    const target = idx + direction;
    if (target < 0 || target >= lines.length) return;
    const next = [...lines];
    [next[idx], next[target]] = [next[target], next[idx]];
    setLines(next);
  };

  const buildScriptText = () => {
    return lines
      .map((l) => {
        if (l.type === "pause") return `[pause ${l.pauseDuration}s]`;
        const tag = l.style ? `[${l.character}, style=${l.style}]` : `[${l.character}]`;
        return `${tag} ${l.text}`;
      })
      .join("\n");
  };

  const handlePreviewLine = async (line: SceneLine) => {
    const cv = charVoices.find((c) => c.name.toLowerCase() === line.character.toLowerCase());
    if (!cv || !line.text.trim()) return;
    try {
      await invoke("preview_script_line", {
        text: line.text,
        voiceId: cv.voiceId,
        speed: cv.speed,
        pitch: cv.pitch,
        volume: cv.volume,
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
        text: buildScriptText(),
        characters: charVoices.map((c) => ({
          name: c.name,
          voice_id: c.voiceId,
          speed: c.speed,
          pitch: c.pitch,
          volume: c.volume,
          default_style: null,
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

  const uniqueCharNames = [...new Set(lines.filter((l) => l.type === "line").map((l) => l.character))];

  return (
    <div className="h-full flex flex-col">
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <div>
          <h2 className="text-xl font-semibold">Script — Scènes</h2>
          <p className="text-xs text-zinc-500 mt-0.5">
            {lines.filter((l) => l.type === "line").length} répliques · {uniqueCharNames.length} personnages
          </p>
        </div>
        <div className="flex items-center gap-2">
          <div className="flex gap-1 text-xs text-zinc-500">
            {["mp3", "wav", "ogg", "flac"].map((f) => (
              <button
                key={f}
                onClick={() => setFormat(f)}
                className={`px-2 py-1 rounded ${format === f ? "bg-zinc-700 text-white" : "hover:bg-zinc-800"}`}
              >
                {f.toUpperCase()}
              </button>
            ))}
          </div>
          <button
            onClick={handleRender}
            disabled={loading || lines.filter((l) => l.type === "line" && l.text.trim()).length === 0}
            className="bg-blue-600 hover:bg-blue-500 disabled:opacity-40 px-5 py-1.5 rounded text-sm font-medium ml-2"
          >
            {loading ? "Rendering..." : "Générer"}
          </button>
        </div>
      </div>

      {result && (
        <div className="bg-green-900/20 border border-green-800/50 rounded px-3 py-2 text-xs text-green-400 mb-3">
          {result}
        </div>
      )}

      <div className="flex gap-4 flex-1 min-h-0">
        {/* Left: Scene list (Linear-style) */}
        <div className="flex-1 overflow-y-auto">
          <div className="border border-zinc-800 rounded-lg overflow-hidden">
            {/* Column header */}
            <div className="flex items-center gap-2 px-3 py-2 bg-zinc-900/50 border-b border-zinc-800 text-[11px] text-zinc-500 uppercase tracking-wider">
              <span className="w-28">Personnage</span>
              <span className="flex-1">Texte</span>
              <span className="w-20 text-right">Actions</span>
            </div>

            {/* Lines */}
            {lines.map((line) => (
              <div key={line.id}>
                {line.type === "pause" ? (
                  /* Pause row */
                  <div
                    onClick={() => setSelectedLine(line.id)}
                    className={`flex items-center gap-2 px-3 py-1.5 border-b border-zinc-800/50 cursor-pointer transition-colors ${
                      selectedLine === line.id ? "bg-zinc-800/60" : "hover:bg-zinc-900/50"
                    }`}
                  >
                    <span className="w-28 text-[11px] text-zinc-600 italic">pause</span>
                    <div className="flex-1 flex items-center gap-2">
                      <div className="flex-1 h-px bg-zinc-800" />
                      <input
                        type="number"
                        min={0.1}
                        max={30}
                        step={0.1}
                        value={line.pauseDuration}
                        onChange={(e) => updateLine(line.id, "pauseDuration", parseFloat(e.target.value) || 0.5)}
                        className="w-14 bg-transparent text-center text-xs text-zinc-500 border-b border-zinc-700 focus:border-zinc-500 outline-none"
                      />
                      <span className="text-[11px] text-zinc-600">sec</span>
                      <div className="flex-1 h-px bg-zinc-800" />
                    </div>
                    <div className="w-20 flex justify-end gap-1">
                      <button onClick={() => removeLine(line.id)} className="text-zinc-600 hover:text-red-400 text-xs px-1">✕</button>
                    </div>
                  </div>
                ) : (
                  /* Dialogue row */
                  <div
                    onClick={() => setSelectedLine(line.id)}
                    className={`flex items-center gap-2 px-3 py-2 border-b border-zinc-800/50 cursor-pointer transition-colors group ${
                      selectedLine === line.id ? "bg-zinc-800/60" : "hover:bg-zinc-900/30"
                    }`}
                  >
                    {/* Character badge */}
                    <div className="w-28">
                      <select
                        value={line.character}
                        onChange={(e) => updateLine(line.id, "character", e.target.value)}
                        onClick={(e) => e.stopPropagation()}
                        className="bg-transparent text-xs font-medium border-none outline-none cursor-pointer w-full appearance-none"
                        style={{ color: "inherit" }}
                      >
                        {uniqueCharNames.map((n) => (
                          <option key={n} value={n} className="bg-zinc-900 text-zinc-100">{n}</option>
                        ))}
                        <option value="__new__" className="bg-zinc-900 text-zinc-400">+ Nouveau...</option>
                      </select>
                      {line.character === "__new__" && (
                        <input
                          autoFocus
                          placeholder="Nom..."
                          className="bg-zinc-800 text-xs rounded px-1 py-0.5 w-full mt-1 border border-zinc-700"
                          onBlur={(e) => {
                            if (e.target.value.trim()) updateLine(line.id, "character", e.target.value.trim());
                            else updateLine(line.id, "character", "Narrateur");
                          }}
                          onKeyDown={(e) => {
                            if (e.key === "Enter" && (e.target as HTMLInputElement).value.trim()) {
                              updateLine(line.id, "character", (e.target as HTMLInputElement).value.trim());
                            }
                          }}
                        />
                      )}
                      <div className="flex items-center gap-1 mt-0.5">
                        <div className={`w-1.5 h-1.5 rounded-full ${getDotColor(line.character)}`} />
                        {line.style && (
                          <span className="text-[10px] text-zinc-600">{line.style}</span>
                        )}
                      </div>
                    </div>

                    {/* Text */}
                    <input
                      value={line.text}
                      onChange={(e) => updateLine(line.id, "text", e.target.value)}
                      onClick={(e) => e.stopPropagation()}
                      placeholder="Entrez la réplique..."
                      className="flex-1 bg-transparent text-sm outline-none placeholder-zinc-700 border-none"
                    />

                    {/* Actions */}
                    <div className="w-20 flex justify-end gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity">
                      <button
                        onClick={(e) => { e.stopPropagation(); handlePreviewLine(line); }}
                        className="text-zinc-500 hover:text-white text-xs p-1 rounded hover:bg-zinc-700"
                        title="Preview"
                      >▶</button>
                      <button
                        onClick={(e) => { e.stopPropagation(); moveLine(line.id, -1); }}
                        className="text-zinc-500 hover:text-white text-xs p-1 rounded hover:bg-zinc-700"
                        title="Monter"
                      >↑</button>
                      <button
                        onClick={(e) => { e.stopPropagation(); moveLine(line.id, 1); }}
                        className="text-zinc-500 hover:text-white text-xs p-1 rounded hover:bg-zinc-700"
                        title="Descendre"
                      >↓</button>
                      <button
                        onClick={(e) => { e.stopPropagation(); removeLine(line.id); }}
                        className="text-zinc-500 hover:text-red-400 text-xs p-1 rounded hover:bg-zinc-700"
                        title="Supprimer"
                      >✕</button>
                    </div>
                  </div>
                )}
              </div>
            ))}

            {/* Add buttons row */}
            <div className="flex items-center gap-2 px-3 py-2 border-t border-zinc-800/30">
              <button
                onClick={() => addLine(lines[lines.length - 1]?.id || "", "line")}
                className="text-xs text-zinc-500 hover:text-zinc-300 hover:bg-zinc-800 px-2 py-1 rounded transition-colors"
              >
                + Réplique
              </button>
              <button
                onClick={() => addLine(lines[lines.length - 1]?.id || "", "pause")}
                className="text-xs text-zinc-500 hover:text-zinc-300 hover:bg-zinc-800 px-2 py-1 rounded transition-colors"
              >
                + Pause
              </button>
            </div>
          </div>
        </div>

        {/* Right: Character voice panel */}
        <div className="w-64 shrink-0 overflow-y-auto">
          <div className="border border-zinc-800 rounded-lg">
            <div className="px-3 py-2 bg-zinc-900/50 border-b border-zinc-800 text-[11px] text-zinc-500 uppercase tracking-wider">
              Voix
            </div>
            {charVoices.map((cv) => (
              <div key={cv.name} className="border-b border-zinc-800/50 last:border-0">
                <div
                  onClick={() => setEditingCharPanel(editingCharPanel === cv.name ? null : cv.name)}
                  className="flex items-center gap-2 px-3 py-2 cursor-pointer hover:bg-zinc-900/30 transition-colors"
                >
                  <div className={`w-2 h-2 rounded-full ${getDotColor(cv.name)}`} />
                  <span className="text-xs font-medium flex-1">{cv.name}</span>
                  <span className="text-[10px] text-zinc-600">{editingCharPanel === cv.name ? "▲" : "▼"}</span>
                </div>
                {editingCharPanel === cv.name && (
                  <div className="px-3 pb-3 space-y-2">
                    <select
                      value={cv.voiceId}
                      onChange={(e) =>
                        setCharVoices((prev) =>
                          prev.map((c) => (c.name === cv.name ? { ...c, voiceId: e.target.value } : c))
                        )
                      }
                      className="w-full bg-zinc-800 border border-zinc-700 rounded px-2 py-1 text-[11px]"
                    >
                      {voices.map((v) => (
                        <option key={v.id} value={v.id}>
                          {v.name} — {v.lang} ({v.gender})
                        </option>
                      ))}
                    </select>
                    <label className="block">
                      <span className="text-[10px] text-zinc-600">Vitesse {cv.speed.toFixed(1)}x</span>
                      <input type="range" min={0.5} max={2} step={0.1} value={cv.speed}
                        onChange={(e) =>
                          setCharVoices((prev) =>
                            prev.map((c) => (c.name === cv.name ? { ...c, speed: parseFloat(e.target.value) } : c))
                          )
                        }
                        className="w-full"
                      />
                    </label>
                    <label className="block">
                      <span className="text-[10px] text-zinc-600">Hauteur {cv.pitch}%</span>
                      <input type="range" min={-50} max={50} step={5} value={cv.pitch}
                        onChange={(e) =>
                          setCharVoices((prev) =>
                            prev.map((c) => (c.name === cv.name ? { ...c, pitch: parseInt(e.target.value) } : c))
                          )
                        }
                        className="w-full"
                      />
                    </label>
                    <label className="block">
                      <span className="text-[10px] text-zinc-600">Volume {Math.round(cv.volume * 100)}%</span>
                      <input type="range" min={0} max={1} step={0.05} value={cv.volume}
                        onChange={(e) =>
                          setCharVoices((prev) =>
                            prev.map((c) => (c.name === cv.name ? { ...c, volume: parseFloat(e.target.value) } : c))
                          )
                        }
                        className="w-full"
                      />
                    </label>
                    <button
                      onClick={async () => {
                        try {
                          await invoke("preview_script_line", {
                            text: `Bonjour, je suis ${cv.name}.`,
                            voiceId: cv.voiceId, speed: cv.speed, pitch: cv.pitch, volume: cv.volume,
                          });
                        } catch (e) { alert(`${e}`); }
                      }}
                      className="w-full text-[11px] bg-zinc-800 hover:bg-zinc-700 py-1 rounded transition-colors"
                    >
                      ▶ Tester la voix
                    </button>
                  </div>
                )}
              </div>
            ))}
          </div>

          {/* Pause default */}
          <div className="mt-3 border border-zinc-800 rounded-lg px-3 py-2">
            <label className="block">
              <span className="text-[10px] text-zinc-600 uppercase tracking-wider">Pause défaut</span>
              <div className="flex items-center gap-2 mt-1">
                <input type="range" min={0} max={3} step={0.1} value={defaultPause}
                  onChange={(e) => setDefaultPause(parseFloat(e.target.value))}
                  className="flex-1"
                />
                <span className="text-xs text-zinc-400 w-8 text-right">{defaultPause}s</span>
              </div>
            </label>
          </div>
        </div>
      </div>
    </div>
  );
}
