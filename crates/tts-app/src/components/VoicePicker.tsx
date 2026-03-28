import { useState, useRef, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Voice } from "../types";

interface VoicePickerProps {
  voices: Voice[];
  selectedId: string;
  onSelect: (voiceId: string) => void;
}

// Engine badge styles
const ENGINE_STYLES: Record<string, { label: string; bg: string; text: string }> = {
  "kokoro": { label: "Kokoro", bg: "bg-emerald-500/20", text: "text-emerald-400" },
  "edge-tts": { label: "Edge", bg: "bg-blue-500/20", text: "text-blue-400" },
  "fish-speech": { label: "Fish", bg: "bg-purple-500/20", text: "text-purple-400" },
  "google-tts": { label: "Google", bg: "bg-amber-500/20", text: "text-amber-400" },
};

function EngineBadge({ engine }: { engine: string }) {
  const style = ENGINE_STYLES[engine] || { label: engine, bg: "bg-zinc-500/20", text: "text-zinc-400" };
  return (
    <span className={`${style.bg} ${style.text} text-[9px] font-medium px-1.5 py-0.5 rounded-full shrink-0 uppercase tracking-wider`}>
      {style.label}
    </span>
  );
}

// Group voices by language family
function groupByLang(voices: Voice[]): Record<string, Voice[]> {
  const groups: Record<string, Voice[]> = {};
  for (const v of voices) {
    const lang = v.lang.split("-").slice(0, 2).join("-");
    if (!groups[lang]) groups[lang] = [];
    groups[lang].push(v);
  }
  return groups;
}

const LANG_LABELS: Record<string, string> = {
  "fr-FR": "Français (France)",
  "fr-CA": "Français (Canada)",
  "en-US": "English (US)",
  "en-GB": "English (UK)",
  "en-AU": "English (Australia)",
  "de-DE": "Deutsch",
  "es-ES": "Español (España)",
  "es-MX": "Español (México)",
  "it-IT": "Italiano",
  "pt-BR": "Português (Brasil)",
  "pt-PT": "Português (Portugal)",
  "nl-NL": "Nederlands",
  "ja-JP": "日本語",
  "zh-CN": "中文 (简体)",
  "ko-KR": "한국어",
  "ar-SA": "العربية",
  "ru-RU": "Русский",
  "hi-IN": "हिन्दी",
  "af-ZA": "Afrikaans",
};

const POPULAR_LANGS = ["fr-FR", "fr-CA", "en-US", "en-GB"];

export default function VoicePicker({ voices, selectedId, onSelect }: VoicePickerProps) {
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState("");
  const [previewingId, setPreviewingId] = useState<string | null>(null);
  const [langFilter, setLangFilter] = useState<string | null>(null);
  const [engineFilter, setEngineFilter] = useState<string | null>(null);
  const ref = useRef<HTMLDivElement>(null);

  // Close on outside click
  useEffect(() => {
    function handleClick(e: MouseEvent) {
      if (ref.current && !ref.current.contains(e.target as Node)) {
        setOpen(false);
      }
    }
    if (open) document.addEventListener("mousedown", handleClick);
    return () => document.removeEventListener("mousedown", handleClick);
  }, [open]);

  const selected = voices.find((v) => v.id === selectedId);

  // Available engines from voices
  const availableEngines = [...new Set(voices.map((v) => v.engine))];

  // Filter voices
  const filtered = voices.filter((v) => {
    if (engineFilter && v.engine !== engineFilter) return false;
    if (langFilter && !v.lang.startsWith(langFilter.split("-")[0])) return false;
    if (!search) return true;
    const q = search.toLowerCase();
    return (
      v.id.toLowerCase().includes(q) ||
      v.name.toLowerCase().includes(q) ||
      v.lang.toLowerCase().includes(q) ||
      v.engine.toLowerCase().includes(q)
    );
  });

  const groups = groupByLang(filtered);

  // Sort: popular langs first, then alphabetical
  const sortedLangs = Object.keys(groups).sort((a, b) => {
    const aIdx = POPULAR_LANGS.indexOf(a);
    const bIdx = POPULAR_LANGS.indexOf(b);
    if (aIdx >= 0 && bIdx >= 0) return aIdx - bIdx;
    if (aIdx >= 0) return -1;
    if (bIdx >= 0) return 1;
    return a.localeCompare(b);
  });

  const handlePreview = async (voice: Voice) => {
    setPreviewingId(voice.id);
    try {
      await invoke("preview_voice", {
        voiceId: voice.id,
        text: voice.lang.startsWith("fr")
          ? "Bonjour, ceci est un aperçu de ma voix."
          : "Hello, this is a preview of my voice.",
      });
    } catch {
      // ignore preview errors
    } finally {
      setPreviewingId(null);
    }
  };

  return (
    <div ref={ref} className="relative">
      {/* Trigger button */}
      <button
        onClick={() => setOpen(!open)}
        className="w-full flex items-center gap-2 bg-zinc-800 border border-zinc-700 rounded px-2 py-1.5 text-left hover:border-zinc-600 transition-colors"
      >
        {selected ? (
          <>
            <EngineBadge engine={selected.engine} />
            <span className={`w-1.5 h-1.5 rounded-full shrink-0 ${selected.gender === "Male" ? "bg-blue-400" : selected.gender === "Female" ? "bg-pink-400" : "bg-zinc-400"}`} />
            <span className="text-[11px] truncate flex-1">{selected.name}</span>
            <span className="text-[10px] text-zinc-500 shrink-0">{selected.lang}</span>
          </>
        ) : (
          <span className="text-[11px] text-zinc-500">Choisir une voix...</span>
        )}
        <span className="text-[10px] text-zinc-600 ml-1">{open ? "▲" : "▼"}</span>
      </button>

      {/* Dropdown panel */}
      {open && (
        <div className="absolute z-50 top-full left-0 mt-1 w-80 bg-zinc-900 border border-zinc-700 rounded-lg shadow-xl overflow-hidden">
          {/* Search + lang filter */}
          <div className="p-2 border-b border-zinc-800 space-y-2">
            <input
              autoFocus
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Rechercher une voix..."
              className="w-full bg-zinc-800 border border-zinc-700 rounded px-2 py-1.5 text-xs outline-none focus:border-zinc-500 placeholder-zinc-600"
            />
            {/* Engine filter */}
            <div className="flex flex-wrap gap-1">
              <button
                onClick={() => setEngineFilter(null)}
                className={`text-[10px] px-2 py-0.5 rounded-full transition-colors ${
                  !engineFilter ? "bg-zinc-700 text-white" : "text-zinc-500 hover:text-zinc-300"
                }`}
              >
                Tous moteurs
              </button>
              {availableEngines.map((eng) => {
                const style = ENGINE_STYLES[eng];
                return (
                  <button
                    key={eng}
                    onClick={() => setEngineFilter(engineFilter === eng ? null : eng)}
                    className={`text-[10px] px-2 py-0.5 rounded-full transition-colors ${
                      engineFilter === eng
                        ? `${style?.bg || "bg-zinc-700"} ${style?.text || "text-white"}`
                        : "text-zinc-500 hover:text-zinc-300"
                    }`}
                  >
                    {style?.label || eng}
                  </button>
                );
              })}
            </div>
            {/* Language filter */}
            <div className="flex flex-wrap gap-1">
              <button
                onClick={() => setLangFilter(null)}
                className={`text-[10px] px-2 py-0.5 rounded-full transition-colors ${
                  !langFilter ? "bg-zinc-700 text-white" : "text-zinc-500 hover:text-zinc-300"
                }`}
              >
                Toutes langues
              </button>
              {POPULAR_LANGS.map((lang) => (
                <button
                  key={lang}
                  onClick={() => setLangFilter(langFilter === lang ? null : lang)}
                  className={`text-[10px] px-2 py-0.5 rounded-full transition-colors ${
                    langFilter === lang ? "bg-zinc-700 text-white" : "text-zinc-500 hover:text-zinc-300"
                  }`}
                >
                  {lang.split("-")[0].toUpperCase()}
                </button>
              ))}
            </div>
          </div>

          {/* Voice list */}
          <div className="max-h-64 overflow-y-auto">
            {sortedLangs.length === 0 && (
              <p className="text-xs text-zinc-600 p-3 text-center">Aucune voix trouvée</p>
            )}
            {sortedLangs.map((lang) => (
              <div key={lang}>
                {/* Lang group header */}
                <div className="sticky top-0 bg-zinc-900/95 backdrop-blur px-3 py-1 text-[10px] text-zinc-500 uppercase tracking-wider border-b border-zinc-800/50">
                  {LANG_LABELS[lang] || lang} ({groups[lang].length})
                </div>
                {groups[lang].map((voice) => (
                  <div
                    key={voice.id}
                    onClick={() => {
                      onSelect(voice.id);
                      setOpen(false);
                      setSearch("");
                    }}
                    className={`flex items-center gap-2 px-3 py-1.5 cursor-pointer transition-colors ${
                      voice.id === selectedId
                        ? "bg-blue-600/10 border-l-2 border-blue-500"
                        : "hover:bg-zinc-800/50 border-l-2 border-transparent"
                    }`}
                  >
                    {/* Gender dot */}
                    <span className={`w-1.5 h-1.5 rounded-full shrink-0 ${
                      voice.gender === "Male" ? "bg-blue-400" : voice.gender === "Female" ? "bg-pink-400" : "bg-zinc-400"
                    }`} />
                    {/* Name + ID */}
                    <div className="flex-1 min-w-0">
                      <div className="flex items-center gap-1.5">
                        <span className="text-xs truncate">{voice.name}</span>
                        <EngineBadge engine={voice.engine} />
                      </div>
                      <div className="text-[10px] text-zinc-600 truncate">{voice.id}</div>
                    </div>
                    {/* Gender label */}
                    <span className="text-[10px] text-zinc-600 shrink-0">
                      {voice.gender === "Male" ? "♂" : voice.gender === "Female" ? "♀" : "◎"}
                    </span>
                    {/* Preview button */}
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        handlePreview(voice);
                      }}
                      disabled={previewingId === voice.id}
                      className="text-zinc-600 hover:text-white text-[10px] p-0.5 rounded hover:bg-zinc-700 shrink-0 disabled:opacity-50"
                    >
                      {previewingId === voice.id ? "..." : "▶"}
                    </button>
                  </div>
                ))}
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
