import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  AskResult,
  AuthPollResult,
  CatchupBrief,
  DeviceCodeResponse,
  EmailAuthStart,
  OllamaStatus,
} from "./types";

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const DEFAULT_SETTINGS: AppSettings = {
  opacity: 0.62,
  always_on_top: true,
  away_threshold_minutes: 30,
  sync_on_wake: true,
  use_demo_data: true,
  ai_mode: "auto",
  ollama_url: "http://127.0.0.1:11434",
  ollama_model: "qwen2.5:3b",
  ms_email: "",
  ms_client_id: "",
  ms_tenant_id: "common",
  include_teams_channels: false,
  gemini_key_set: false,
  groq_key_set: false,
  ms_connected: false,
  ms_builtin_client_configured: false,
};

const BROWSER_MOCK_BRIEF: CatchupBrief = {
  generated_at: new Date().toISOString(),
  away_label: "14h 12m away · Overnight",
  engine_used: "Browser Preview (Rust Extractive)",
  is_demo_data: true,
  headline:
    "2 blockers need your call before standup, 1 budget sign-off is waiting in Outlook, and the Q1 mobile launch timeline shifted by 3 days.",
  total_scanned: 42,
  filtered_noise: 35,
  attention: [
    {
      id: "demo-1",
      source: "teams",
      category: "attention",
      priority: "critical",
      title: "Payments webhook timeout blocking staging QA",
      summary:
        "Maya escalated that checkout retries are timing out on staging. Backend needs your decision on delaying QA sign-off by 24h.",
      sender: "Maya Patel",
      channel_or_folder: "Teams · #release-war-room",
      timestamp: "23m ago",
      url: "https://teams.microsoft.com",
      tags: ["blocker", "@mention"],
      dismissed: false,
    },
    {
      id: "demo-2",
      source: "outlook",
      category: "attention",
      priority: "high",
      title: "Vendor SOW amendment needs approval by 12:00 PM",
      summary:
        "Finance asked for confirmation on the revised $14,200 analytics contractor extension before today's noon billing cutoff.",
      sender: "Daniel Brooks",
      channel_or_folder: "Outlook · Inbox",
      timestamp: "2h ago",
      url: "https://outlook.office.com",
      tags: ["deadline", "approval"],
      dismissed: false,
    },
  ],
  key_points: [
    {
      id: "demo-3",
      source: "teams",
      category: "decision",
      priority: "normal",
      title: "Design froze v2 dashboard empty states",
      summary:
        "Elena and David signed off on the new onboarding copy and handed specs to frontend. No design blockers remain for Sprint 14.",
      sender: "Elena Torres",
      channel_or_folder: "Teams · Design Sync",
      timestamp: "4h ago",
      url: "https://teams.microsoft.com",
      tags: ["decision"],
      dismissed: false,
    },
  ],
  sources: [
    {
      id: "demo-1",
      source: "teams",
      channel_or_folder: "#release-war-room",
      sender: "Maya Patel",
      title: "Payments webhook timeout blocking staging QA",
      preview:
        "@you Checkout webhook retries are hitting 504 on staging. Should we hold QA sign-off until tomorrow?",
      timestamp: "23m ago",
      url: "https://teams.microsoft.com",
      priority: "critical",
      score: 96,
      tags: ["blocker", "@mention"],
      is_mention: true,
      is_dm: false,
      dismissed: false,
    },
  ],
};

export async function getBrief(forceRefresh = false): Promise<CatchupBrief> {
  if (!isTauri()) return BROWSER_MOCK_BRIEF;
  return invoke<CatchupBrief>("get_catchup_brief", { forceRefresh });
}

export async function getSettings(): Promise<AppSettings> {
  if (!isTauri()) return DEFAULT_SETTINGS;
  return invoke<AppSettings>("get_settings");
}

export async function saveSettings(
  settings: AppSettings
): Promise<AppSettings> {
  if (!isTauri()) return settings;
  return invoke<AppSettings>("save_settings", { settings });
}

export async function saveApiKey(
  provider: "gemini" | "groq",
  apiKey: string
): Promise<AppSettings> {
  if (!isTauri()) return DEFAULT_SETTINGS;
  return invoke<AppSettings>("save_api_key", { provider, apiKey });
}

export async function dismissItem(
  itemId: string,
  dismissed: boolean
): Promise<void> {
  if (!isTauri()) return;
  return invoke("dismiss_item", { itemId, dismissed });
}

export async function askFollowUp(question: string): Promise<AskResult> {
  if (!isTauri()) {
    return {
      answer: `Searching cached messages for "${question}": Maya flagged a staging webhook timeout blocking QA sign-off.`,
      engine_used: "Browser Preview",
      matches: BROWSER_MOCK_BRIEF.sources,
    };
  }
  return invoke<AskResult>("ask_follow_up", { question });
}

export async function checkOllama(): Promise<OllamaStatus> {
  if (!isTauri()) {
    return {
      available: false,
      models: [],
      recommended_model: "qwen2.5:3b",
    };
  }
  return invoke<OllamaStatus>("check_ollama_status");
}

export async function clearCache(): Promise<void> {
  if (!isTauri()) return;
  return invoke("clear_cache");
}

export async function setWindowMode(
  mode: "expanded" | "pill"
): Promise<void> {
  if (!isTauri()) return;
  return invoke("set_window_mode", { mode });
}

export async function setAlwaysOnTop(value: boolean): Promise<void> {
  if (!isTauri()) return;
  return invoke("set_always_on_top", { value });
}

export async function hideToTray(): Promise<void> {
  if (!isTauri()) return;
  return invoke("hide_to_tray");
}

export async function startMicrosoftEmailLogin(
  email: string
): Promise<EmailAuthStart> {
  if (!isTauri()) {
    throw new Error("Microsoft sign-in runs in the desktop app.");
  }
  return invoke<EmailAuthStart>("start_ms_email_login", { email });
}

export async function finishMicrosoftEmailLogin(): Promise<AuthPollResult> {
  if (!isTauri()) {
    return { status: "error", message: "Desktop app required." };
  }
  return invoke<AuthPollResult>("finish_ms_email_login");
}

export async function startMicrosoftLogin(): Promise<DeviceCodeResponse> {
  if (!isTauri()) {
    throw new Error("Microsoft sign-in runs in the desktop app.");
  }
  return invoke<DeviceCodeResponse>("start_ms_device_login");
}

export async function pollMicrosoftLogin(
  deviceCode: string
): Promise<AuthPollResult> {
  if (!isTauri()) {
    return { status: "error", message: "Desktop app required." };
  }
  return invoke<AuthPollResult>("poll_ms_device_login", { deviceCode });
}

export async function disconnectMicrosoft(): Promise<AppSettings> {
  if (!isTauri()) return DEFAULT_SETTINGS;
  return invoke<AppSettings>("disconnect_ms");
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauri()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  try {
    const { openUrl } = await import("@tauri-apps/plugin-opener");
    await openUrl(url);
  } catch {
    window.open(url, "_blank", "noopener,noreferrer");
  }
}

export { isTauri };
