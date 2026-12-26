use crate::filter::FilterStats;
use crate::models::{
    AiEngineMode, AppSettings, AskResult, BriefItem, CatchupBrief, OllamaStatus, PriorityLevel,
    SourceItem,
};
use crate::secrets::{get_secret, KEY_GEMINI, KEY_GROQ};
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

const RECOMMENDED_OLLAMA_MODEL: &str = "qwen2.5:3b";

pub async fn detect_ollama(base_url: &str) -> OllamaStatus {
    let client = Client::builder()
        .timeout(Duration::from_millis(900))
        .build()
        .unwrap_or_else(|_| Client::new());

    let url = format!("{}/api/tags", base_url.trim_end_matches('/'));
    let Ok(resp) = client.get(&url).send().await else {
        return OllamaStatus {
            available: false,
            models: Vec::new(),
            recommended_model: RECOMMENDED_OLLAMA_MODEL.to_string(),
        };
    };

    if !resp.status().is_success() {
        return OllamaStatus {
            available: false,
            models: Vec::new(),
            recommended_model: RECOMMENDED_OLLAMA_MODEL.to_string(),
        };
    }

    let body: Value = resp.json().await.unwrap_or(Value::Null);
    let models = body
        .get("models")
        .and_then(|m| m.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.get("name").and_then(|n| n.as_str()).map(String::from))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    OllamaStatus {
        available: true,
        models,
        recommended_model: RECOMMENDED_OLLAMA_MODEL.to_string(),
    }
}

pub async fn generate_brief(
    stats: FilterStats,
    away_label: String,
    is_demo_data: bool,
    settings: &AppSettings,
) -> CatchupBrief {
    let mut brief = build_extractive_brief(&stats, &away_label, is_demo_data);
    let prompt = build_synthesis_prompt(&stats.items, &away_label);

    let ai_result = match settings.ai_mode {
        AiEngineMode::Extractive => None,
        AiEngineMode::Ollama => try_ollama(&settings.ollama_url, &settings.ollama_model, &prompt)
            .await
            .map(|text| (format!("Ollama · {}", settings.ollama_model), text)),
        AiEngineMode::Gemini => match get_secret(KEY_GEMINI) {
            Some(key) => try_gemini(&key, &prompt)
                .await
                .map(|text| ("Gemini Free Tier".to_string(), text)),
            None => None,
        },
        AiEngineMode::Groq => match get_secret(KEY_GROQ) {
            Some(key) => try_groq(&key, &prompt)
                .await
                .map(|text| ("Groq Free Tier".to_string(), text)),
            None => None,
        },
        AiEngineMode::Auto => {
            // 100% Free Auto cascade:
            // 1) Local Ollama (private, offline, $0)
            let ollama = detect_ollama(&settings.ollama_url).await;
            let chosen_model = pick_ollama_model(&ollama, &settings.ollama_model);
            let mut result = None;
            if ollama.available {
                if let Some(model) = chosen_model {
                    result = try_ollama(&settings.ollama_url, &model, &prompt)
                        .await
                        .map(|text| (format!("Ollama · {model}"), text));
                }
            }
            // 2) Free-tier Gemini BYOK ($0)
            if result.is_none() {
                if let Some(key) = get_secret(KEY_GEMINI) {
                    result = try_gemini(&key, &prompt)
                        .await
                        .map(|text| ("Gemini Free Tier".to_string(), text));
                }
            }
            // 3) Free-tier Groq BYOK ($0)
            if result.is_none() {
                if let Some(key) = get_secret(KEY_GROQ) {
                    result = try_groq(&key, &prompt)
                        .await
                        .map(|text| ("Groq Free Tier".to_string(), text));
                }
            }
            result
        }
    };

    if let Some((engine_label, raw_response)) = ai_result {
        if let Some(headline) = parse_headline(&raw_response) {
            brief.headline = headline;
            brief.engine_used = engine_label;
        }
    }

    brief
}

pub async fn answer_follow_up(
    question: &str,
    matches: Vec<SourceItem>,
    settings: &AppSettings,
) -> AskResult {
    if matches.is_empty() {
        return AskResult {
            answer: "No cached Outlook or Teams messages matched that yet.".to_string(),
            engine_used: "Local SQLite FTS5".to_string(),
            matches,
        };
    }

    let context = matches
        .iter()
        .take(6)
        .map(|m| {
            format!(
                "- [{:?} | {} | {} | {}]: {} — {}",
                m.source, m.channel_or_folder, m.sender, m.timestamp, m.title, m.preview
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let prompt = format!(
        "You are PulseBrief, a concise assistant for a project manager. Answer the question in 2-3 sentences strictly from these messages:\n\n{context}\n\nQuestion: {question}"
    );

    let ai_answer = match settings.ai_mode {
        AiEngineMode::Extractive => None,
        AiEngineMode::Ollama => try_ollama(&settings.ollama_url, &settings.ollama_model, &prompt)
            .await
            .map(|text| (format!("Ollama · {}", settings.ollama_model), text)),
        AiEngineMode::Gemini => match get_secret(KEY_GEMINI) {
            Some(key) => try_gemini(&key, &prompt)
                .await
                .map(|text| ("Gemini Free Tier".to_string(), text)),
            None => None,
        },
        AiEngineMode::Groq => match get_secret(KEY_GROQ) {
            Some(key) => try_groq(&key, &prompt)
                .await
                .map(|text| ("Groq Free Tier".to_string(), text)),
            None => None,
        },
        AiEngineMode::Auto => {
            let ollama = detect_ollama(&settings.ollama_url).await;
            let mut ans = None;
            if ollama.available {
                if let Some(model) = pick_ollama_model(&ollama, &settings.ollama_model) {
                    ans = try_ollama(&settings.ollama_url, &model, &prompt)
                        .await
                        .map(|text| (format!("Ollama · {model}"), text));
                }
            }
            if ans.is_none() {
                if let Some(key) = get_secret(KEY_GEMINI) {
                    ans = try_gemini(&key, &prompt)
                        .await
                        .map(|text| ("Gemini Free Tier".to_string(), text));
                }
            }
            if ans.is_none() {
                if let Some(key) = get_secret(KEY_GROQ) {
                    ans = try_groq(&key, &prompt)
                        .await
                        .map(|text| ("Groq Free Tier".to_string(), text));
                }
            }
            ans
        }
    };

    if let Some((engine_used, answer)) = ai_answer {
        return AskResult {
            answer: answer.trim().to_string(),
            engine_used,
            matches,
        };
    }

    // Zero-cost instant extractive answer
    let top = &matches[0];
    let second = matches.get(1);
    let answer = match second {
        Some(s) => format!(
            "Most relevant: {} ({}) said \"{}\". Also related: {} ({}) — \"{}\".",
            top.sender, top.channel_or_folder, top.preview, s.sender, s.channel_or_folder, s.title
        ),
        None => format!(
            "Most relevant: {} ({}) said \"{}\".",
            top.sender, top.channel_or_folder, top.preview
        ),
    };

    AskResult {
        answer,
        engine_used: "Instant Local FTS5 ($0)".to_string(),
        matches,
    }
}

fn pick_ollama_model(status: &OllamaStatus, preferred: &str) -> Option<String> {
    if status.models.is_empty() {
        return None;
    }
    if status.models.iter().any(|m| m == preferred || m.starts_with(preferred)) {
        return Some(
            status
                .models
                .iter()
                .find(|m| *m == preferred || m.starts_with(preferred))
                .cloned()
                .unwrap_or_else(|| preferred.to_string()),
        );
    }
    status.models.first().cloned()
}

fn build_synthesis_prompt(items: &[SourceItem], away_label: &str) -> String {
    let digest = items
        .iter()
        .take(12)
        .map(|item| {
            format!(
                "- [{:?} | {} | {}]: {} — {}",
                item.source, item.sender, item.timestamp, item.title, item.preview
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "You are PulseBrief, an ultra-concise catch-up agent for a busy project manager returning after {away_label}. \
Write a single crisp 2-sentence executive summary covering what they missed, the top blocker/decision, and what needs immediate attention. \
Do not use markdown headers or bullet lists.\n\nMessages:\n{digest}"
    )
}

fn parse_headline(raw: &str) -> Option<String> {
    let cleaned = raw
        .trim()
        .trim_matches('"')
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.len() >= 15 {
        Some(cleaned)
    } else {
        None
    }
}

async fn try_ollama(base_url: &str, model: &str, prompt: &str) -> Option<String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(28))
        .build()
        .ok()?;
    let url = format!("{}/api/chat", base_url.trim_end_matches('/'));
    let payload = json!({
        "model": model,
        "stream": false,
        "keep_alive": "0",
        "messages": [
            { "role": "user", "content": prompt }
        ]
    });
    let resp = client.post(url).json(&payload).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body: Value = resp.json().await.ok()?;
    body.get("message")
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .map(String::from)
}

async fn try_gemini(api_key: &str, prompt: &str) -> Option<String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(18))
        .build()
        .ok()?;
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={api_key}"
    );
    let payload = json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generationConfig": { "temperature": 0.2, "maxOutputTokens": 180 }
    });
    let resp = client.post(url).json(&payload).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body: Value = resp.json().await.ok()?;
    body.get("candidates")?
        .get(0)?
        .get("content")?
        .get("parts")?
        .get(0)?
        .get("text")?
        .as_str()
        .map(String::from)
}

async fn try_groq(api_key: &str, prompt: &str) -> Option<String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(18))
        .build()
        .ok()?;
    let payload = json!({
        "model": "llama-3.1-8b-instant",
        "messages": [{ "role": "user", "content": prompt }],
        "temperature": 0.2,
        "max_tokens": 180
    });
    let resp = client
        .post("https://api.groq.com/openai/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&payload)
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body: Value = resp.json().await.ok()?;
    body.get("choices")?
        .get(0)?
        .get("message")?
        .get("content")?
        .as_str()
        .map(String::from)
}

pub fn build_extractive_brief(
    stats: &FilterStats,
    away_label: &str,
    is_demo_data: bool,
) -> CatchupBrief {
    let mut attention = Vec::new();
    let mut key_points = Vec::new();

    for item in &stats.items {
        let brief_item = BriefItem {
            id: item.id.clone(),
            source: item.source.clone(),
            category: if matches!(item.priority, PriorityLevel::Critical | PriorityLevel::High) {
                "attention".to_string()
            } else if item.tags.iter().any(|t| t == "decision") {
                "decision".to_string()
            } else {
                "key_point".to_string()
            },
            priority: item.priority.clone(),
            title: item.title.clone(),
            summary: item.preview.clone(),
            sender: item.sender.clone(),
            channel_or_folder: item.channel_or_folder.clone(),
            timestamp: item.timestamp.clone(),
            url: item.url.clone(),
            tags: item.tags.clone(),
            dismissed: item.dismissed,
        };

        if matches!(item.priority, PriorityLevel::Critical | PriorityLevel::High) {
            attention.push(brief_item);
        } else {
            key_points.push(brief_item);
        }
    }

    let critical_count = attention
        .iter()
        .filter(|i| i.priority == PriorityLevel::Critical && !i.dismissed)
        .count();
    let high_count = attention
        .iter()
        .filter(|i| i.priority == PriorityLevel::High && !i.dismissed)
        .count();

    let plural = |n: usize, singular: &str, plural: &str| {
        if n == 1 {
            format!("{n} {singular}")
        } else {
            format!("{n} {plural}")
        }
    };

    let headline = if attention.is_empty() && key_points.is_empty() {
        "All quiet while you were away — no urgent Outlook emails or Teams messages found."
            .to_string()
    } else if critical_count > 0 {
        let top = &attention[0];
        format!(
            "{} and {} need attention. Top blocker: {} ({}) — \"{}\".",
            plural(critical_count, "urgent item", "urgent items"),
            plural(high_count, "follow-up", "follow-ups"),
            top.title,
            top.sender,
            top.channel_or_folder
        )
    } else if !attention.is_empty() {
        let top = &attention[0];
        format!(
            "{} {} your input and {} captured. Highest priority: {} from {}.",
            plural(attention.len(), "item", "items"),
            if attention.len() == 1 { "needs" } else { "need" },
            plural(key_points.len(), "key point", "key points"),
            top.title,
            top.sender
        )
    } else {
        format!(
            "No urgent blockers! {} captured while you were away.",
            plural(key_points.len(), "key update", "key updates")
        )
    };

    CatchupBrief {
        generated_at: chrono::Utc::now().to_rfc3339(),
        away_label: away_label.to_string(),
        engine_used: "Rust Extractive ($0 · Instant)".to_string(),
        is_demo_data,
        headline,
        total_scanned: stats.total_scanned,
        filtered_noise: stats.filtered_noise,
        attention,
        key_points,
        sources: stats.items.clone(),
    }
}
