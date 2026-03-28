import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Job } from "../types";

export default function QueuePage() {
  const [jobs, setJobs] = useState<Job[]>([]);
  const loadJobs = async () => { setJobs(await invoke<Job[]>("get_queue")); };
  useEffect(() => { loadJobs(); }, []);

  const handleClear = async () => {
    const removed = await invoke<number>("clear_queue");
    alert(`Cleared ${removed} job(s)`);
    loadJobs();
  };

  const statusColor = (status: string) => {
    if (status === "pending") return "text-yellow-400";
    if (status === "processing") return "text-blue-400";
    if (status === "completed") return "text-green-400";
    return "text-red-400";
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <h2 className="text-2xl font-bold">Queue</h2>
        <button onClick={handleClear} className="bg-zinc-800 hover:bg-zinc-700 px-4 py-2 rounded text-sm">Clear completed</button>
      </div>
      {jobs.length === 0 ? (
        <p className="text-zinc-500">Queue is empty.</p>
      ) : (
        <div className="space-y-2">
          {jobs.map((job) => (
            <div key={job.id} className="bg-zinc-900 border border-zinc-800 rounded p-4 space-y-2">
              <div className="flex justify-between text-sm">
                <span className="text-zinc-400 font-mono text-xs">{job.id}</span>
                <span className={statusColor(job.status)}>{job.status}</span>
              </div>
              <p className="text-sm truncate">{job.text_preview}</p>
              <div className="w-full bg-zinc-800 rounded-full h-2">
                <div className="bg-blue-500 h-2 rounded-full transition-all" style={{ width: `${job.progress * 100}%` }} />
              </div>
              <p className="text-xs text-zinc-500">{job.output_path}</p>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
