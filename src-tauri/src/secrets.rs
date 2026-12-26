use keyring::Entry;

const SERVICE: &str = "com.pulsebrief.desktop";

pub const KEY_GEMINI: &str = "gemini_api_key";
pub const KEY_GROQ: &str = "groq_api_key";
pub const KEY_MS_REFRESH: &str = "ms_refresh_token";
pub const KEY_MS_ACCESS: &str = "ms_access_token";

pub fn set_secret(account: &str, value: &str) -> Result<(), String> {
    let entry = Entry::new(SERVICE, account).map_err(|e| format!("Keychain error: {e}"))?;
    if value.trim().is_empty() {
        let _ = entry.delete_credential();
        Ok(())
    } else {
        entry
            .set_password(value.trim())
            .map_err(|e| format!("Failed saving secret to OS Keychain: {e}"))
    }
}

pub fn get_secret(account: &str) -> Option<String> {
    let entry = Entry::new(SERVICE, account).ok()?;
    entry.get_password().ok().filter(|v| !v.trim().is_empty())
}

pub fn delete_secret(account: &str) {
    if let Ok(entry) = Entry::new(SERVICE, account) {
        let _ = entry.delete_credential();
    }
}

pub fn has_secret(account: &str) -> bool {
    get_secret(account).is_some()
}
