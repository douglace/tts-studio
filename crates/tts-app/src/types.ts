export interface Voice {
  id: string;
  name: string;
  lang: string;
  gender: string;
  engine: string;
}

export interface Job {
  id: string;
  status: string;
  progress: number;
  output_path: string;
  text_preview: string;
  voice_id: string;
  created_at: string;
}

export interface AppConfig {
  default_engine: string;
  default_voice: string;
  default_format: string;
  default_speed: number;
  default_pitch: number;
  default_volume: number;
  output_dir: string;
  max_concurrent_jobs: number;
  fish_api_key: string | null;
  kokoro_endpoint: string | null;
  google_tts_api_key: string | null;
}
