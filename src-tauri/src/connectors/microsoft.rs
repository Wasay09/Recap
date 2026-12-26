use crate::connectors::SourceConnector;
use crate::models::{
    AuthPollResult, DeviceCodeResponse, EmailAuthStart, PriorityLevel, SourceItem, SourceKind,
};
use crate::secrets::{delete_secret, get_secret, set_secret, KEY_MS_ACCESS, KEY_MS_REFRESH};
use async_trait::async_trait;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use reqwest::Client;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use uuid::Uuid;

const GRAPH_BASE: &str = "https://graph.microsoft.com/v1.0";

/// Public Microsoft Entra ID (Application Client ID) for official Recap builds.
/// Register ONE free public-client app in Microsoft Entra Admin Center ($0 forever),
/// enable "Allow public client flows", add redirect URI `http://127.0.0.1`, and paste
/// the Client ID here once before shipping. End users will ONLY ever enter their email.
pub const DEFAULT_MS_CLIENT_ID: &str = "";

pub fn has_builtin_client_id() -> bool {
    !DEFAULT_MS_CLIENT_ID.trim().is_empty()
}

pub fn resolve_client_id(user_override: &str) -> Option<String> {
    let custom = user_override.trim();
    if !custom.is_empty() {
        return Some(custom.to_string());
    }
    let builtin = DEFAULT_MS_CLIENT_ID.trim();
    if !builtin.is_empty() {
        return Some(builtin.to_string());
    }
    None
}

fn build_scopes(include_channels: bool) -> &'static str {
    if include_channels {
        "offline_access User.Read Mail.Read Chat.Read ChannelMessage.Read.All Team.ReadBasic.All Channel.ReadBasic.All"
    } else {
        "offline_access User.Read Mail.Read Chat.Read"
    }
}

fn pct_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn pct_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(10 + b - b'a'),
        b'A'..=b'F' => Some(10 + b - b'A'),
        _ => None,
    }
}

fn parse_query_param(target: &str, key: &str) -> Option<String> {
    let query = target.split_once('?')?.1;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            return Some(pct_decode(v));
        }
    }
    None
}

/// Email-first OAuth 2.0 Authorization Code + PKCE loopback flow ($0 server cost).
/// Pre-fills the user's Outlook/Teams email via `login_hint`, listens on a temporary
/// local port (`127.0.0.1:<port>/callback`), exchanges the code with PKCE, and closes.
pub async fn begin_email_pkce_flow(
    email: &str,
    override_client_id: &str,
    tenant_id: &str,
    include_channels: bool,
) -> Result<(EmailAuthStart, oneshot::Receiver<Result<AuthPollResult, String>>), String> {
    let trimmed_email = email.trim();
    if !trimmed_email.contains('@') || !trimmed_email.contains('.') {
        return Err("Enter a valid Outlook or Microsoft Teams email address.".to_string());
    }

    let client_id = resolve_client_id(override_client_id).ok_or_else(|| {
        "Microsoft requires one free app registration before sign-in works. \
         For a public release, paste Recap's single free Entra App ID once into \
         DEFAULT_MS_CLIENT_ID (so users never see it). To test right now, expand \
         Advanced below and paste a free Client ID."
            .to_string()
    })?;

    let tenant = if tenant_id.trim().is_empty() {
        "common".to_string()
    } else {
        tenant_id.trim().to_string()
    };

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Could not start local sign-in callback: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Could not read local callback port: {e}"))?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");

    // 64-char cryptographically random PKCE verifier + CSRF state
    let verifier = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let csrf_state = Uuid::new_v4().simple().to_string();
    let scopes = build_scopes(include_channels);

    let auth_url = format!(
        "https://login.microsoftonline.com/{tenant}/oauth2/v2.0/authorize\
         ?client_id={}&response_type=code&redirect_uri={}&response_mode=query\
         &scope={}&state={}&code_challenge={}&code_challenge_method=S256\
         &login_hint={}&prompt=select_account",
        pct_encode(&client_id),
        pct_encode(&redirect_uri),
        pct_encode(scopes),
        pct_encode(&csrf_state),
        pct_encode(&challenge),
        pct_encode(trimmed_email),
    );

    let (tx, rx) = oneshot::channel();
    tokio::spawn(async move {
        let outcome = tokio::time::timeout(
            Duration::from_secs(180),
            handle_oauth_callback(listener, client_id, tenant, redirect_uri, verifier, csrf_state, scopes),
        )
        .await;

        let result = match outcome {
            Ok(inner) => inner,
            Err(_) => Err("Microsoft sign-in timed out. Please try again.".to_string()),
        };
        let _ = tx.send(result);
    });

    Ok((
        EmailAuthStart {
            auth_url,
            email: trimmed_email.to_string(),
        },
        rx,
    ))
}

async fn handle_oauth_callback(
    listener: TcpListener,
    client_id: String,
    tenant: String,
    redirect_uri: String,
    code_verifier: String,
    expected_state: String,
    scopes: &'static str,
) -> Result<AuthPollResult, String> {
    let (mut stream, _) = listener
        .accept()
        .await
        .map_err(|e| format!("Sign-in callback error: {e}"))?;

    let mut buf = [0u8; 4096];
    let n = stream
        .read(&mut buf)
        .await
        .map_err(|e| format!("Failed reading browser callback: {e}"))?;
    let req = String::from_utf8_lossy(&buf[..n]);
    let target = req
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    let respond = |ok: bool, msg: &str| {
        let color = if ok { "#2b7a6e" } else { "#b34b5e" };
        let html = format!(
            "<!doctype html><html><body style=\"font-family:-apple-system,system-ui,sans-serif;\
             background:linear-gradient(155deg,#f4f6fb 0%,#e6ebf5 100%);color:#1b2434;\
             display:flex;align-items:center;justify-content:center;height:100vh;margin:0\">\
             <div style=\"text-align:center;max-width:420px;padding:28px;\
             border:1px solid rgba(255,255,255,0.85);border-radius:18px;\
             background:rgba(255,255,255,0.72);backdrop-filter:blur(16px);\
             box-shadow:0 12px 32px rgba(27,36,52,0.08)\">\
             <div style=\"width:12px;height:12px;border-radius:50%;background:{color};margin:0 auto 12px\"></div>\
             <h2 style=\"margin:0 0 8px;font-size:18px;letter-spacing:-0.02em\">Recap</h2>\
             <p style=\"margin:0;color:#3d4960;font-size:14px;line-height:1.45\">{msg}</p></div></body></html>"
        );
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            html.len(),
            html
        )
    };

    if let Some(err) = parse_query_param(target, "error_description")
        .or_else(|| parse_query_param(target, "error"))
    {
        let _ = stream.write_all(respond(false, "Sign-in was canceled or blocked.").as_bytes()).await;
        return Err(err);
    }

    let state = parse_query_param(target, "state").unwrap_or_default();
    if state != expected_state {
        let _ = stream.write_all(respond(false, "Invalid sign-in state.").as_bytes()).await;
        return Err("OAuth state mismatch — sign-in aborted for security.".to_string());
    }

    let Some(code) = parse_query_param(target, "code") else {
        let _ = stream.write_all(respond(false, "Missing authorization code.").as_bytes()).await;
        return Err("Microsoft did not return an authorization code.".to_string());
    };

    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let token_url = format!("https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token");
    let resp = client
        .post(token_url)
        .form(&[
            ("grant_type", "authorization_code"),
            ("client_id", client_id.as_str()),
            ("code", code.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("code_verifier", code_verifier.as_str()),
            ("scope", scopes),
        ])
        .send()
        .await
        .map_err(|e| format!("Token exchange failed: {e}"))?;

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid token response: {e}"))?;

    if let Some(err) = body.get("error_description").and_then(|v| v.as_str()) {
        let _ = stream.write_all(respond(false, "Could not complete Microsoft sign-in.").as_bytes()).await;
        return Err(err.to_string());
    }

    let access_token = body
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or("Missing access_token")?;
    set_secret(KEY_MS_ACCESS, access_token)?;
    if let Some(refresh_token) = body.get("refresh_token").and_then(|v| v.as_str()) {
        set_secret(KEY_MS_REFRESH, refresh_token)?;
    }

    let email = fetch_profile_email(&client, access_token).await;
    let _ = stream
        .write_all(respond(true, "Connected! You can close this tab and return to Recap.").as_bytes())
        .await;

    Ok(AuthPollResult {
        status: "authorized".to_string(),
        message: "Connected to Microsoft 365.".to_string(),
        account_email: email,
    })
}

pub async fn start_device_code_flow(
    override_client_id: &str,
    tenant_id: &str,
    include_channels: bool,
) -> Result<DeviceCodeResponse, String> {
    let cid = resolve_client_id(override_client_id)
        .ok_or("Microsoft Entra Application (Client) ID is not configured yet.")?;
    let tenant = if tenant_id.trim().is_empty() {
        "common"
    } else {
        tenant_id.trim()
    };

    let url = format!("https://login.microsoftonline.com/{tenant}/oauth2/v2.0/devicecode");
    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .post(url)
        .form(&[("client_id", cid.as_str()), ("scope", build_scopes(include_channels))])
        .send()
        .await
        .map_err(|e| format!("Failed contacting Microsoft login: {e}"))?;

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid Microsoft login response: {e}"))?;

    if let Some(err) = body.get("error_description").and_then(|v| v.as_str()) {
        return Err(err.to_string());
    }

    Ok(DeviceCodeResponse {
        device_code: body
            .get("device_code")
            .and_then(|v| v.as_str())
            .ok_or("Missing device_code")?
            .to_string(),
        user_code: body
            .get("user_code")
            .and_then(|v| v.as_str())
            .ok_or("Missing user_code")?
            .to_string(),
        verification_uri: body
            .get("verification_uri")
            .and_then(|v| v.as_str())
            .unwrap_or("https://microsoft.com/devicelogin")
            .to_string(),
        expires_in: body.get("expires_in").and_then(|v| v.as_u64()).unwrap_or(900),
        interval: body.get("interval").and_then(|v| v.as_u64()).unwrap_or(5),
        message: body
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Open the link and enter the code to authorize Recap.")
            .to_string(),
    })
}

pub async fn poll_device_code(
    override_client_id: &str,
    tenant_id: &str,
    device_code: &str,
) -> Result<AuthPollResult, String> {
    let cid = resolve_client_id(override_client_id)
        .ok_or("Microsoft Entra Application (Client) ID is not configured yet.")?;
    let tenant = if tenant_id.trim().is_empty() {
        "common"
    } else {
        tenant_id.trim()
    };
    let url = format!("https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token");
    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .post(url)
        .form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", cid.as_str()),
            ("device_code", device_code),
        ])
        .send()
        .await
        .map_err(|e| format!("Token polling failed: {e}"))?;

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid token response: {e}"))?;

    if let Some(error) = body.get("error").and_then(|v| v.as_str()) {
        return Ok(match error {
            "authorization_pending" | "slow_down" => AuthPollResult {
                status: "pending".to_string(),
                message: "Waiting for browser approval…".to_string(),
                account_email: None,
            },
            "expired_token" => AuthPollResult {
                status: "expired".to_string(),
                message: "Device code expired. Please try connecting again.".to_string(),
                account_email: None,
            },
            _ => AuthPollResult {
                status: "error".to_string(),
                message: body
                    .get("error_description")
                    .and_then(|v| v.as_str())
                    .unwrap_or(error)
                    .to_string(),
                account_email: None,
            },
        });
    }

    let access_token = body
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or("Missing access_token")?;
    set_secret(KEY_MS_ACCESS, access_token)?;
    if let Some(refresh_token) = body.get("refresh_token").and_then(|v| v.as_str()) {
        set_secret(KEY_MS_REFRESH, refresh_token)?;
    }

    let email = fetch_profile_email(&client, access_token).await;

    Ok(AuthPollResult {
        status: "authorized".to_string(),
        message: "Connected to Microsoft 365.".to_string(),
        account_email: email,
    })
}

pub fn disconnect() {
    delete_secret(KEY_MS_ACCESS);
    delete_secret(KEY_MS_REFRESH);
}

async fn refresh_access_token(
    client: &Client,
    override_client_id: &str,
    tenant_id: &str,
    include_channels: bool,
) -> Result<String, String> {
    let cid = resolve_client_id(override_client_id)
        .ok_or("Microsoft Entra Application (Client) ID is not configured.")?;
    let refresh = get_secret(KEY_MS_REFRESH)
        .ok_or("Not signed in to Microsoft 365. Connect in Settings.")?;
    let tenant = if tenant_id.trim().is_empty() {
        "common"
    } else {
        tenant_id.trim()
    };
    let url = format!("https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token");

    let resp = client
        .post(url)
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", cid.as_str()),
            ("refresh_token", refresh.as_str()),
            ("scope", build_scopes(include_channels)),
        ])
        .send()
        .await
        .map_err(|e| format!("Microsoft token refresh failed: {e}"))?;

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid refresh response: {e}"))?;

    if let Some(err) = body.get("error_description").and_then(|v| v.as_str()) {
        return Err(format!("Session expired — please reconnect: {err}"));
    }

    let access = body
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or("Missing refreshed access_token")?
        .to_string();

    set_secret(KEY_MS_ACCESS, &access)?;
    if let Some(new_refresh) = body.get("refresh_token").and_then(|v| v.as_str()) {
        set_secret(KEY_MS_REFRESH, new_refresh)?;
    }

    Ok(access)
}

async fn fetch_profile_email(client: &Client, token: &str) -> Option<String> {
    let resp = client
        .get(format!("{GRAPH_BASE}/me?$select=mail,userPrincipalName"))
        .bearer_auth(token)
        .send()
        .await
        .ok()?;
    let body: Value = resp.json().await.ok()?;
    body.get("mail")
        .or_else(|| body.get("userPrincipalName"))
        .and_then(|v| v.as_str())
        .map(String::from)
}

pub struct MicrosoftGraphConnector {
    client_id: String,
    tenant_id: String,
    include_channels: bool,
}

impl MicrosoftGraphConnector {
    pub fn new(client_id: String, tenant_id: String, include_channels: bool) -> Self {
        Self {
            client_id,
            tenant_id,
            include_channels,
        }
    }

    async fn get_valid_token(&self, client: &Client) -> Result<String, String> {
        if let Some(tok) = get_secret(KEY_MS_ACCESS) {
            return Ok(tok);
        }
        refresh_access_token(client, &self.client_id, &self.tenant_id, self.include_channels).await
    }

    async fn graph_get(&self, client: &Client, token: &mut String, url: &str) -> Result<Value, String> {
        let resp = client
            .get(url)
            .bearer_auth(token.as_str())
            .send()
            .await
            .map_err(|e| format!("Graph request failed: {e}"))?;

        if resp.status().as_u16() == 401 {
            *token = refresh_access_token(
                client,
                &self.client_id,
                &self.tenant_id,
                self.include_channels,
            )
            .await?;
            let retry = client
                .get(url)
                .bearer_auth(token.as_str())
                .send()
                .await
                .map_err(|e| format!("Graph retry failed: {e}"))?;
            if !retry.status().is_success() {
                return Err(format!("Microsoft Graph error HTTP {}", retry.status()));
            }
            return retry
                .json()
                .await
                .map_err(|e| format!("Graph JSON error: {e}"));
        }

        if !resp.status().is_success() {
            return Err(format!("Microsoft Graph error HTTP {}", resp.status()));
        }

        resp.json()
            .await
            .map_err(|e| format!("Graph JSON error: {e}"))
    }

    async fn fetch_outlook_mail(
        &self,
        client: &Client,
        token: &mut String,
        since_iso: &str,
    ) -> Vec<SourceItem> {
        let url = format!(
            "{GRAPH_BASE}/me/messages?$select=id,subject,bodyPreview,from,receivedDateTime,webLink,isRead&$filter=receivedDateTime ge {since_iso}&$orderby=receivedDateTime desc&$top=25"
        );
        let Ok(body) = self.graph_get(client, token, &url).await else {
            return Vec::new();
        };
        body.get("value")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .map(|m| {
                        let id = m.get("id").and_then(|v| v.as_str()).unwrap_or_default();
                        let sender = m
                            .get("from")
                            .and_then(|f| f.get("emailAddress"))
                            .and_then(|e| e.get("name").or_else(|| e.get("address")))
                            .and_then(|v| v.as_str())
                            .unwrap_or("Unknown Sender");
                        let subject = m
                            .get("subject")
                            .and_then(|v| v.as_str())
                            .unwrap_or("(No subject)");
                        let preview = m
                            .get("bodyPreview")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .trim();
                        let received = m
                            .get("receivedDateTime")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        let web_link = m
                            .get("webLink")
                            .and_then(|v| v.as_str())
                            .unwrap_or("https://outlook.office.com");

                        SourceItem {
                            id: format!("outlook-{id}"),
                            source: SourceKind::Outlook,
                            channel_or_folder: "Outlook · Inbox".to_string(),
                            sender: sender.to_string(),
                            title: subject.to_string(),
                            preview: truncate_chars(preview, 220),
                            timestamp: short_time_label(received),
                            url: web_link.to_string(),
                            priority: PriorityLevel::Normal,
                            score: 0,
                            tags: vec![],
                            is_mention: false,
                            is_dm: true,
                            dismissed: false,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    async fn fetch_teams_chats(
        &self,
        client: &Client,
        token: &mut String,
        since_iso: &str,
    ) -> Vec<SourceItem> {
        let mut results = Vec::new();
        let chats_url = format!("{GRAPH_BASE}/me/chats?$select=id,topic,chatType&$top=12");
        let Ok(chats_body) = self.graph_get(client, token, &chats_url).await else {
            return results;
        };

        let Some(chats) = chats_body.get("value").and_then(|v| v.as_array()) else {
            return results;
        };

        for chat in chats.iter().take(8) {
            let Some(chat_id) = chat.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            let chat_type = chat
                .get("chatType")
                .and_then(|v| v.as_str())
                .unwrap_or("chat");
            let topic = chat
                .get("topic")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(if chat_type == "oneOnOne" {
                    "Direct Message"
                } else {
                    "Group Chat"
                });

            let msgs_url = format!("{GRAPH_BASE}/me/chats/{chat_id}/messages?$top=6");
            let Ok(msgs_body) = self.graph_get(client, token, &msgs_url).await else {
                continue;
            };
            let Some(msgs) = msgs_body.get("value").and_then(|v| v.as_array()) else {
                continue;
            };

            for m in msgs {
                let created = m
                    .get("createdDateTime")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if !created.is_empty() && created < since_iso {
                    continue;
                }
                let id = m.get("id").and_then(|v| v.as_str()).unwrap_or_default();
                let sender = m
                    .get("from")
                    .and_then(|f| f.get("user"))
                    .and_then(|u| u.get("displayName"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Teammate");
                let raw_html = m
                    .get("body")
                    .and_then(|b| b.get("content"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let clean = strip_html(raw_html);
                if clean.trim().is_empty() {
                    continue;
                }
                let has_mentions = m
                    .get("mentions")
                    .and_then(|v| v.as_array())
                    .map(|a| !a.is_empty())
                    .unwrap_or(false);
                let web_url = m
                    .get("webUrl")
                    .and_then(|v| v.as_str())
                    .unwrap_or("https://teams.microsoft.com");

                results.push(SourceItem {
                    id: format!("teams-{chat_id}-{id}"),
                    source: SourceKind::Teams,
                    channel_or_folder: format!("Teams · {topic}"),
                    sender: sender.to_string(),
                    title: truncate_chars(&clean, 68),
                    preview: truncate_chars(&clean, 220),
                    timestamp: short_time_label(created),
                    url: web_url.to_string(),
                    priority: PriorityLevel::Normal,
                    score: 0,
                    tags: vec![],
                    is_mention: has_mentions,
                    is_dm: chat_type == "oneOnOne",
                    dismissed: false,
                });
            }
        }

        if self.include_channels {
            results.extend(self.fetch_teams_channels(client, token, since_iso).await);
        }

        results
    }

    async fn fetch_teams_channels(
        &self,
        client: &Client,
        token: &mut String,
        since_iso: &str,
    ) -> Vec<SourceItem> {
        let mut results = Vec::new();
        let Ok(teams_body) = self
            .graph_get(client, token, &format!("{GRAPH_BASE}/me/joinedTeams?$select=id,displayName"))
            .await
        else {
            return results;
        };
        let Some(teams) = teams_body.get("value").and_then(|v| v.as_array()) else {
            return results;
        };

        for team in teams.iter().take(4) {
            let Some(team_id) = team.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            let team_name = team
                .get("displayName")
                .and_then(|v| v.as_str())
                .unwrap_or("Team");
            let Ok(ch_body) = self
                .graph_get(
                    client,
                    token,
                    &format!("{GRAPH_BASE}/teams/{team_id}/channels?$select=id,displayName"),
                )
                .await
            else {
                continue;
            };
            let Some(channels) = ch_body.get("value").and_then(|v| v.as_array()) else {
                continue;
            };

            for ch in channels.iter().take(3) {
                let Some(ch_id) = ch.get("id").and_then(|v| v.as_str()) else {
                    continue;
                };
                let ch_name = ch
                    .get("displayName")
                    .and_then(|v| v.as_str())
                    .unwrap_or("General");
                let Ok(msgs_body) = self
                    .graph_get(
                        client,
                        token,
                        &format!("{GRAPH_BASE}/teams/{team_id}/channels/{ch_id}/messages?$top=5"),
                    )
                    .await
                else {
                    continue;
                };
                let Some(msgs) = msgs_body.get("value").and_then(|v| v.as_array()) else {
                    continue;
                };
                for m in msgs {
                    let created = m
                        .get("createdDateTime")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if !created.is_empty() && created < since_iso {
                        continue;
                    }
                    let id = m.get("id").and_then(|v| v.as_str()).unwrap_or_default();
                    let sender = m
                        .get("from")
                        .and_then(|f| f.get("user"))
                        .and_then(|u| u.get("displayName"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("Teammate");
                    let clean = strip_html(
                        m.get("body")
                            .and_then(|b| b.get("content"))
                            .and_then(|v| v.as_str())
                            .unwrap_or(""),
                    );
                    if clean.trim().is_empty() {
                        continue;
                    }
                    results.push(SourceItem {
                        id: format!("teams-ch-{ch_id}-{id}"),
                        source: SourceKind::Teams,
                        channel_or_folder: format!("Teams · {team_name} / #{ch_name}"),
                        sender: sender.to_string(),
                        title: truncate_chars(&clean, 68),
                        preview: truncate_chars(&clean, 220),
                        timestamp: short_time_label(created),
                        url: m
                            .get("webUrl")
                            .and_then(|v| v.as_str())
                            .unwrap_or("https://teams.microsoft.com")
                            .to_string(),
                        priority: PriorityLevel::Normal,
                        score: 0,
                        tags: vec![],
                        is_mention: false,
                        is_dm: false,
                        dismissed: false,
                    });
                }
            }
        }
        results
    }
}

#[async_trait]
impl SourceConnector for MicrosoftGraphConnector {
    fn name(&self) -> &'static str {
        "Microsoft Graph (Outlook & Teams)"
    }

    async fn fetch_since(&self, since_iso: &str) -> Result<Vec<SourceItem>, String> {
        let client = Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;

        let mut token = self.get_valid_token(&client).await?;
        let mut items = self.fetch_outlook_mail(&client, &mut token, since_iso).await;
        items.extend(self.fetch_teams_chats(&client, &mut token, since_iso).await);
        Ok(items)
    }
}

fn strip_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let truncated: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{truncated}…")
}

fn short_time_label(iso: &str) -> String {
    let Ok(dt) = chrono::DateTime::parse_from_rfc3339(iso) else {
        return "recent".to_string();
    };
    let utc = dt.with_timezone(&chrono::Utc);
    let mins = (chrono::Utc::now() - utc).num_minutes();
    if mins < 1 {
        "just now".to_string()
    } else if mins < 60 {
        format!("{mins}m ago")
    } else if mins < 1440 {
        format!("{}h ago", mins / 60)
    } else if mins < 1440 * 7 {
        format!("{}d ago", mins / 1440)
    } else {
        // Switch to absolute date after a week (ui-cheatsheet.md)
        utc.format("%b %-d").to_string()
    }
}
