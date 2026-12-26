export type SourceKind = "outlook" | "teams";

export type PriorityLevel = "critical" | "high" | "normal";

export type AiEngineMode =
  | "auto"
  | "ollama"
  | "gemini"
  | "groq"
  | "extractive";

export interface SourceItem {
  id: string;
  source: SourceKind;
  channel_or_folder: string;
  sender: string;
  title: string;
  preview: string;
  timestamp: string;
  url: string;
  priority: PriorityLevel;
  score: number;
  tags: string[];
  is_mention: boolean;
  is_dm: boolean;
  dismissed: boolean;
}

export interface BriefItem {
  id: string;
  source: SourceKind;
  category: "attention" | "key_point" | "decision";
  priority: PriorityLevel;
  title: string;
  summary: string;
  sender: string;
  channel_or_folder: string;
  timestamp: string;
  url: string;
  tags: string[];
  dismissed: boolean;
}

export interface CatchupBrief {
  generated_at: string;
  away_label: string;
  engine_used: string;
  is_demo_data: boolean;
  headline: string;
  total_scanned: number;
  filtered_noise: number;
  attention: BriefItem[];
  key_points: BriefItem[];
  sources: SourceItem[];
}

export interface AppSettings {
  opacity: number;
  always_on_top: boolean;
  away_threshold_minutes: number;
  sync_on_wake: boolean;
  use_demo_data: boolean;
  ai_mode: AiEngineMode;
  ollama_url: string;
  ollama_model: string;
  ms_email: string;
  ms_client_id: string;
  ms_tenant_id: string;
  include_teams_channels: boolean;
  gemini_key_set: boolean;
  groq_key_set: boolean;
  ms_connected: boolean;
  ms_builtin_client_configured: boolean;
}

export interface OllamaStatus {
  available: boolean;
  models: string[];
  recommended_model: string;
}

export interface EmailAuthStart {
  auth_url: string;
  email: string;
}

export interface DeviceCodeResponse {
  device_code: string;
  user_code: string;
  verification_uri: string;
  expires_in: number;
  interval: number;
  message: string;
}

export interface AuthPollResult {
  status: "pending" | "authorized" | "expired" | "error";
  message: string;
  account_email?: string | null;
}

export interface AskResult {
  answer: string;
  engine_used: string;
  matches: SourceItem[];
}
