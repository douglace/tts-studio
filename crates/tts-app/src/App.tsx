import { BrowserRouter, Routes, Route, NavLink } from "react-router-dom";
import GeneratePage from "./pages/GeneratePage";
import ScriptPage from "./pages/ScriptPage";
import ScriptScenesPage from "./pages/ScriptScenesPage";
import QueuePage from "./pages/QueuePage";
import VoicesPage from "./pages/VoicesPage";
import SettingsPage from "./pages/SettingsPage";
import "./App.css";

const navItems = [
  { path: "/", label: "Generate", icon: "🎙" },
  { path: "/script", label: "Script", icon: "🎭" },
  { path: "/scenes", label: "Scènes", icon: "🎬" },
  { path: "/queue", label: "Queue", icon: "📋" },
  { path: "/voices", label: "Voices", icon: "🗣" },
  { path: "/settings", label: "Settings", icon: "⚙" },
];

export default function App() {
  return (
    <BrowserRouter>
      <div className="flex h-screen bg-zinc-950 text-zinc-100">
        <nav className="w-48 border-r border-zinc-800 p-4 flex flex-col gap-1">
          <h1 className="text-lg font-bold mb-4 px-2">TTS Studio</h1>
          {navItems.map((item) => (
            <NavLink
              key={item.path}
              to={item.path}
              end={item.path === "/"}
              className={({ isActive }) =>
                `flex items-center gap-2 px-3 py-2 rounded-md text-sm transition-colors ${
                  isActive
                    ? "bg-zinc-800 text-white"
                    : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-900"
                }`
              }
            >
              <span>{item.icon}</span>
              {item.label}
            </NavLink>
          ))}
        </nav>
        <main className="flex-1 overflow-y-auto p-6">
          <Routes>
            <Route path="/" element={<GeneratePage />} />
            <Route path="/script" element={<ScriptPage />} />
            <Route path="/scenes" element={<ScriptScenesPage />} />
            <Route path="/queue" element={<QueuePage />} />
            <Route path="/voices" element={<VoicesPage />} />
            <Route path="/settings" element={<SettingsPage />} />
          </Routes>
        </main>
      </div>
    </BrowserRouter>
  );
}
