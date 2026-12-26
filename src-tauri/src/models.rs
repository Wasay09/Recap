use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    Outlook,
    Teams,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PriorityLevel {
    Critical,
    High,
    Normal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AiEngineMode {
    Auto,
    Ollama,
    Gemini,
    Groq,
    Extractive,
}

impl Default for AiEngineMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceItem {
    pub id: String,
    pub source: SourceKind,
    pub channel_or_folder: String,
    pub sender: String,
    pub title: String,
    pub preview: String,
    pub timestamp: String,
    pub url: String,
    pub priority: PriorityLevel,
    pub score: u32,
    pub tags: Vec<String>,
    pub is_mention: bool,
    pub is_dm: bool,
    pub dismissed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BriefItem {
    pub id: String,
    pub source: SourceKind,
    pub category: String,
    pub priority: PriorityLevel,
    pub title: String,
    pub summary: String,
    pub sender: String,
    pub channel_or_folder: String,
    pub timestamp: String,
    pub url: String,
    pub tags: Vec<String>,
    pub dismissed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatchupBrief {
    pub generated_at: String,
    pub away_label: String,
    pub engine_used: String,
    pub is_demo_data: bool,
    pub headline: String,
    pub total_scanned: usize,
    pub filtered_noise: usize,
    pub attention: Vec<BriefItem>,
    pub key_points: Vec<BriefItem>,
    pub sources: Vec<SourceItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub opacity: f64,
    pub always_on_top: bool,
    pub away_threshold_minutes: u32,
    pub sync_on_wake: bool,
    pub use_demo_data: bool,
    pub ai_mode: AiEngineMode,
    pub ollama_url: String,
    pub ollama_model: String,
    pub ms_email: String,
    pub ms_client_id: String,
    pub ms_tenant_id: String,
    pub include_teams_channels: bool,
    pub gemini_key_set: bool,
    pub groq_key_set: bool,
    pub ms_connected: bool,
    pub ms_builtin_client_configured: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            opacity: 0.62,
            always_on_top: true,
            away_threshold_minutes: 30,
            sync_on_wake: true,
            use_demo_data: true,
            ai_mode: AiEngineMode::Auto,
            ollama_url: "http://127.0.0.1:11434".to_string(),
            ollama_model: "qwen2.5:3b".to_string(),
            ms_email: String::new(),
            ms_client_id: String::new(),
            ms_tenant_id: "common".to_string(),
            include_teams_channels: false,
            gemini_key_set: false,
            groq_key_set: false,
            ms_connected: false,
            ms_builtin_client_configured: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaStatus {
    pub available: bool,
    pub models: Vec<String>,
    pub recommended_model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCodeResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailAuthStart {
    pub auth_url: String,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthPollResult {
    pub status: String,
    pub message: String,
    pub account_email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AskResult {
    pub answer: String,
    pub engine_used: String,
    pub matches: Vec<SourceItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowPos {
    pub x: i32,
    pub y: i32,
}
