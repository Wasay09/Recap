pub mod microsoft;
pub mod mock;

use crate::models::SourceItem;
use async_trait::async_trait;

/// Modular connector trait.
/// Implement this trait to add Gmail, Slack, Jira, Linear, Asana, or Notion
/// without touching core sync or UI logic.
#[async_trait]
pub trait SourceConnector: Send + Sync {
    #[allow(dead_code)]
    fn name(&self) -> &'static str;
    async fn fetch_since(&self, since_iso: &str) -> Result<Vec<SourceItem>, String>;
}
