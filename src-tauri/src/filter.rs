use crate::models::{PriorityLevel, SourceItem};
use std::collections::HashSet;

const NOISE_SENDERS: &[&str] = &[
    "no-reply@",
    "noreply@",
    "notifications@",
    "newsletter",
    "automated",
    "github-actions",
    "do-not-reply",
];

const CRITICAL_TERMS: &[&str] = &[
    "blocker",
    "blocked",
    "outage",
    "down",
    "urgent",
    "escalat",
    "sev1",
    "p0",
    "504",
    "500",
    "incident",
    "cannot ship",
];

const HIGH_TERMS: &[&str] = &[
    "deadline",
    "eod",
    "by noon",
    "by 12",
    "approval",
    "approve",
    "sign-off",
    "sign off",
    "sow",
    "budget",
    "delayed",
    "delay",
    "slip",
    "pushed back",
    "need your",
    "decision",
    "launch",
];

const DECISION_TERMS: &[&str] = &[
    "decided",
    "agreed",
    "approved",
    "froze",
    "finalized",
    "signed off",
    "confirmed",
    "moved to",
    "rescheduled",
    "shipped",
];

pub struct FilterStats {
    pub items: Vec<SourceItem>,
    pub total_scanned: usize,
    pub filtered_noise: usize,
}

/// Deterministic zero-cost pre-filter and urgency scorer.
/// Drops automated chatter and scores PM-relevant signals before any AI call.
pub fn filter_and_score(raw: Vec<SourceItem>, dismissed: &HashSet<String>) -> FilterStats {
    let total_scanned = raw.len();
    let mut seen_keys = HashSet::new();
    let mut kept = Vec::new();
    let mut filtered_noise = 0usize;

    for mut item in raw {
        let sender_l = item.sender.to_lowercase();
        let text_l = format!("{} {}", item.title, item.preview).to_lowercase();

        // Drop obvious automated noise unless directly mentioning the user
        let is_bot_noise = NOISE_SENDERS.iter().any(|n| sender_l.contains(n));
        if is_bot_noise && !item.is_mention && !CRITICAL_TERMS.iter().any(|t| text_l.contains(t)) {
            filtered_noise += 1;
            continue;
        }

        // Deduplicate identical subject + sender pairs
        let dedup_key = format!("{}|{}", sender_l.trim(), item.title.to_lowercase().trim());
        if !seen_keys.insert(dedup_key) {
            filtered_noise += 1;
            continue;
        }

        let mut score: u32 = 25;
        let mut tags: Vec<String> = item.tags.clone();

        if item.is_mention {
            score += 24;
            push_unique(&mut tags, "@mention");
        }
        if item.is_dm {
            score += 18;
            push_unique(&mut tags, "DM");
        }
        if CRITICAL_TERMS.iter().any(|t| text_l.contains(t)) {
            score += 36;
            push_unique(&mut tags, "blocker");
        }
        if HIGH_TERMS.iter().any(|t| text_l.contains(t)) {
            score += 22;
            if text_l.contains("deadline") || text_l.contains("noon") || text_l.contains("eod") {
                push_unique(&mut tags, "deadline");
            }
            if text_l.contains("approv") || text_l.contains("sign-off") || text_l.contains("sow") {
                push_unique(&mut tags, "approval");
            }
        }
        if DECISION_TERMS.iter().any(|t| text_l.contains(t)) {
            score += 14;
            push_unique(&mut tags, "decision");
        }
        if text_l.contains('?') {
            score += 10;
            push_unique(&mut tags, "question");
        }

        score = score.min(99);
        item.score = score;
        item.tags = tags;
        item.priority = if score >= 80 {
            PriorityLevel::Critical
        } else if score >= 58 {
            PriorityLevel::High
        } else {
            PriorityLevel::Normal
        };
        item.dismissed = dismissed.contains(&item.id);

        kept.push(item);
    }

    kept.sort_by(|a, b| b.score.cmp(&a.score));

    FilterStats {
        items: kept,
        total_scanned,
        filtered_noise,
    }
}

fn push_unique(tags: &mut Vec<String>, label: &str) {
    if !tags.iter().any(|t| t.eq_ignore_ascii_case(label)) {
        tags.push(label.to_string());
    }
}
