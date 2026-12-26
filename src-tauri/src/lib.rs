mod ai;
mod connectors;
mod db;
mod filter;
mod models;
mod secrets;

use crate::connectors::{
    microsoft::{self, MicrosoftGraphConnector},
    mock::MockPmConnector,
    SourceConnector,
};
use crate::db::Database;
use crate::models::{
    AppSettings, AskResult, AuthPollResult, CatchupBrief, DeviceCodeResponse, EmailAuthStart,
    OllamaStatus, WindowPos,
};
use crate::secrets::{has_secret, set_secret, KEY_GEMINI, KEY_GROQ, KEY_MS_REFRESH};
use std::sync::Mutex;
use tokio::sync::oneshot;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, LogicalSize, Manager, PhysicalPosition, Size, State, WebviewWindow,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const EXPANDED_W: f64 = 520.0;
const EXPANDED_H: f64 = 620.0;
const PILL_W: f64 = 136.0;
const PILL_H: f64 = 40.0;

struct AppState {
    db: Database,
    window_mode: Mutex<String>,
    pending_ms_auth: Mutex<Option<oneshot::Receiver<Result<AuthPollResult, String>>>>,
}

fn hydrate_settings(mut settings: AppSettings) -> AppSettings {
    settings.gemini_key_set = has_secret(KEY_GEMINI);
    settings.groq_key_set = has_secret(KEY_GROQ);
    settings.ms_connected = has_secret(KEY_MS_REFRESH);
    settings.ms_builtin_client_configured = microsoft::has_builtin_client_id();
    settings
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> AppSettings {
    hydrate_settings(state.db.load_settings())
}

#[tauri::command]
fn save_settings(state: State<'_, AppState>, settings: AppSettings) -> Result<AppSettings, String> {
    let hydrated = hydrate_settings(settings);
    state.db.save_settings(&hydrated)?;
    Ok(hydrated)
}

#[tauri::command]
fn save_api_key(
    state: State<'_, AppState>,
    provider: String,
    api_key: String,
) -> Result<AppSettings, String> {
    match provider.as_str() {
        "gemini" => set_secret(KEY_GEMINI, &api_key)?,
        "groq" => set_secret(KEY_GROQ, &api_key)?,
        _ => return Err("Unsupported provider".to_string()),
    }
    Ok(hydrate_settings(state.db.load_settings()))
}

#[tauri::command]
async fn get_catchup_brief(
    state: State<'_, AppState>,
    force_refresh: bool,
) -> Result<CatchupBrief, String> {
    let settings = hydrate_settings(state.db.load_settings());
    let dismissed = state.db.get_dismissed_ids();

    if !force_refresh {
        if let Some(mut cached) = state.db.load_brief() {
            for item in &mut cached.attention {
                item.dismissed = dismissed.contains(&item.id);
            }
            for item in &mut cached.key_points {
                item.dismissed = dismissed.contains(&item.id);
            }
            for item in &mut cached.sources {
                item.dismissed = dismissed.contains(&item.id);
            }
            return Ok(cached);
        }
    }

    let lookback_hours = if settings.use_demo_data { 14 } else { 18 };
    let since_dt = chrono::Utc::now() - chrono::Duration::hours(lookback_hours);
    let since_iso = state
        .db
        .get_cursor("ms_last_sync")
        .filter(|_| !force_refresh)
        .unwrap_or_else(|| since_dt.to_rfc3339());

    let (raw_items, is_demo, away_label) = if settings.use_demo_data || !settings.ms_connected {
        let connector = MockPmConnector;
        let items = connector.fetch_since(&since_iso).await?;
        (items, true, "14h 12m away · Demo".to_string())
    } else {
        let connector = MicrosoftGraphConnector::new(
            settings.ms_client_id.clone(),
            settings.ms_tenant_id.clone(),
            settings.include_teams_channels,
        );
        let items = connector.fetch_since(&since_iso).await?;
        state
            .db
            .set_cursor("ms_last_sync", &chrono::Utc::now().to_rfc3339());
        (items, false, format!("Last {lookback_hours}h · Live M365"))
    };

    let stats = filter::filter_and_score(raw_items, &dismissed);
    state.db.replace_items(&stats.items)?;

    let brief = ai::generate_brief(stats, away_label, is_demo, &settings).await;
    state.db.save_brief(&brief)?;
    Ok(brief)
}

#[tauri::command]
fn dismiss_item(state: State<'_, AppState>, item_id: String, dismissed: bool) -> Result<(), String> {
    state.db.set_dismissed(&item_id, dismissed)
}

#[tauri::command]
async fn ask_follow_up(state: State<'_, AppState>, question: String) -> Result<AskResult, String> {
    let settings = hydrate_settings(state.db.load_settings());
    let matches = state.db.search_items(&question, 6);
    Ok(ai::answer_follow_up(&question, matches, &settings).await)
}

#[tauri::command]
async fn check_ollama_status(state: State<'_, AppState>) -> Result<OllamaStatus, String> {
    let settings = state.db.load_settings();
    Ok(ai::detect_ollama(&settings.ollama_url).await)
}

#[tauri::command]
fn clear_cache(state: State<'_, AppState>) -> Result<(), String> {
    state.db.clear_cache()
}

#[tauri::command]
fn set_window_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    mode: String,
) -> Result<(), String> {
    let win = app
        .get_webview_window("main")
        .ok_or("Main window not found")?;

    let prev_mode = {
        let mut current = state.window_mode.lock().map_err(|_| "State lock error")?;
        let old = current.clone();
        *current = mode.clone();
        old
    };

    // Remember the window position before morphing between HUD <-> Floating Pill
    if let Ok(pos) = win.outer_position() {
        state.db.set_window_pos(
            &prev_mode,
            &WindowPos {
                x: pos.x,
                y: pos.y,
            },
        );
    }

    if mode == "pill" {
        let _ = win.set_resizable(false);
        let _ = win.set_size(Size::Logical(LogicalSize {
            width: PILL_W,
            height: PILL_H,
        }));
        if let Some(saved) = state.db.get_window_pos("pill") {
            let _ = win.set_position(PhysicalPosition::new(saved.x, saved.y));
        }
    } else {
        let _ = win.set_resizable(true);
        let _ = win.set_size(Size::Logical(LogicalSize {
            width: EXPANDED_W,
            height: EXPANDED_H,
        }));
        if let Some(saved) = state.db.get_window_pos("expanded") {
            let _ = win.set_position(PhysicalPosition::new(saved.x, saved.y));
        }
        let _ = win.set_focus();
    }

    Ok(())
}

#[tauri::command]
fn set_always_on_top(app: AppHandle, value: bool) -> Result<(), String> {
    let win = app
        .get_webview_window("main")
        .ok_or("Main window not found")?;
    win.set_always_on_top(value)
        .map_err(|e| format!("Failed toggling pin: {e}"))
}

#[tauri::command]
fn hide_to_tray(app: AppHandle) -> Result<(), String> {
    let win = app
        .get_webview_window("main")
        .ok_or("Main window not found")?;
    win.hide().map_err(|e| format!("Failed hiding window: {e}"))
}

#[tauri::command]
async fn start_ms_email_login(
    state: State<'_, AppState>,
    email: String,
) -> Result<EmailAuthStart, String> {
    let mut settings = state.db.load_settings();
    settings.ms_email = email.trim().to_string();
    let _ = state.db.save_settings(&settings);

    let (start, rx) = microsoft::begin_email_pkce_flow(
        &settings.ms_email,
        &settings.ms_client_id,
        &settings.ms_tenant_id,
        settings.include_teams_channels,
    )
    .await?;

    if let Ok(mut pending) = state.pending_ms_auth.lock() {
        *pending = Some(rx);
    }

    Ok(start)
}

#[tauri::command]
async fn finish_ms_email_login(state: State<'_, AppState>) -> Result<AuthPollResult, String> {
    let rx = state
        .pending_ms_auth
        .lock()
        .map_err(|_| "Auth lock error")?
        .take()
        .ok_or("No Microsoft sign-in is currently waiting.")?;

    let res = rx
        .await
        .map_err(|_| "Microsoft sign-in listener stopped unexpectedly.".to_string())??;

    if res.status == "authorized" {
        let mut updated = hydrate_settings(state.db.load_settings());
        updated.use_demo_data = false;
        if let Some(ref acct) = res.account_email {
            updated.ms_email = acct.clone();
        }
        state.db.save_settings(&updated)?;
    }

    Ok(res)
}

#[tauri::command]
async fn start_ms_device_login(state: State<'_, AppState>) -> Result<DeviceCodeResponse, String> {
    let settings = state.db.load_settings();
    microsoft::start_device_code_flow(
        &settings.ms_client_id,
        &settings.ms_tenant_id,
        settings.include_teams_channels,
    )
    .await
}

#[tauri::command]
async fn poll_ms_device_login(
    state: State<'_, AppState>,
    device_code: String,
) -> Result<AuthPollResult, String> {
    let settings = state.db.load_settings();
    let res = microsoft::poll_device_code(&settings.ms_client_id, &settings.ms_tenant_id, &device_code)
        .await?;
    if res.status == "authorized" {
        let mut updated = hydrate_settings(settings);
        updated.use_demo_data = false;
        state.db.save_settings(&updated)?;
    }
    Ok(res)
}

#[tauri::command]
fn disconnect_ms(state: State<'_, AppState>) -> Result<AppSettings, String> {
    microsoft::disconnect();
    let mut updated = hydrate_settings(state.db.load_settings());
    updated.use_demo_data = true;
    state.db.save_settings(&updated)?;
    Ok(updated)
}

fn apply_native_glass(win: &WebviewWindow) {
    // Force light appearance so macOS/Windows native glass stays bright, airy & Cluely-like
    // even when the OS is in Dark Mode.
    let _ = win.set_theme(Some(tauri::Theme::Light));
    #[cfg(target_os = "macos")]
    {
        use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
        let _ = apply_vibrancy(win, NSVisualEffectMaterial::Popover, None, Some(20.0));
    }
    #[cfg(target_os = "windows")]
    {
        use window_vibrancy::apply_acrylic;
        let _ = apply_acrylic(win, Some((242, 245, 251, 155)));
    }
}

fn toggle_window_visibility(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let visible = win.is_visible().unwrap_or(false);
        if visible {
            let _ = win.hide();
        } else {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

fn setup_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let toggle_item = MenuItem::with_id(app, "toggle", "Show / Hide Recap", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit Recap", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle_item, &quit_item])?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("Recap — Cmd/Ctrl+Shift+Space")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => toggle_window_visibility(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_window_visibility(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let _ = builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::Space);

    #[cfg(not(target_os = "macos"))]
    let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space);

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_window_visibility(app);
                    }
                })
                .build(),
        )
        .setup(move |app| {
            let data_dir = app.path().app_data_dir()?;
            let db_path = data_dir.join("recap.sqlite");
            let db = Database::open(&db_path)?;
            app.manage(AppState {
                db,
                window_mode: Mutex::new("expanded".to_string()),
                pending_ms_auth: Mutex::new(None),
            });

            if let Some(win) = app.get_webview_window("main") {
                apply_native_glass(&win);
                let _ = win.set_always_on_top(true);
            }

            let _ = setup_tray(app.handle());
            let _ = app.global_shortcut().register(shortcut);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            save_api_key,
            get_catchup_brief,
            dismiss_item,
            ask_follow_up,
            check_ollama_status,
            clear_cache,
            set_window_mode,
            set_always_on_top,
            hide_to_tray,
            start_ms_email_login,
            finish_ms_email_login,
            start_ms_device_login,
            poll_ms_device_login,
            disconnect_ms,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Recap");
}
