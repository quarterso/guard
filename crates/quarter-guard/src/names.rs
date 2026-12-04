//! Segmenting names, and the segment sets each rule asks about. The rules note
//! (f4-guard-rules) fixes exactly which segments make a name an amount, a minor-unit
//! amount, a currency, a verifier and so on; this module is the single place that knows them.
use std::collections::HashSet;

/// Split a name into lowercase segments at `_` and at camelCase boundaries.
pub fn segments(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut prev: Option<char> = None;
    for ch in name.chars() {
        if ch == '_' {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            prev = None;
            continue;
        }
        if ch.is_uppercase()
            && matches!(prev, Some(p) if p.is_lowercase() || p.is_ascii_digit())
            && !current.is_empty()
        {
            out.push(std::mem::take(&mut current));
        }
        current.push(ch.to_ascii_lowercase());
        prev = Some(ch);
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

const AMOUNT: &[&str] = &[
    "amount", "amounts", "price", "prices", "total", "totals", "balance", "balances", "fee",
    "fees", "cost", "costs", "subtotal", "tax", "taxes", "payout", "payouts",
];
const FORBIDDEN: &[&str] = &[
    "rate",
    "rates",
    "percent",
    "percentage",
    "pct",
    "ratio",
    "bps",
    "count",
    "id",
    "ids",
    "qty",
    "quantity",
    "currency",
    "name",
    "type",
    "label",
    "url",
    "date",
];
const MINOR: &[&str] = &["cents", "minor", "pence"];
const QUALIFYING: &[&str] = &["business", "settle", "settles", "settlement", "arrival"];
const DEDUPE: &[&str] = &[
    "seen",
    "processed",
    "dedupe",
    "dedup",
    "idempotent",
    "idempotency",
    "duplicate",
    "already",
];

/// Extra amount segments from `guard.toml`.
pub type Extra = HashSet<String>;

fn has(segs: &[String], set: &[&str]) -> bool {
    segs.iter().any(|s| set.contains(&s.as_str()))
}

pub fn is_amount_name(name: &str, extra: &Extra) -> bool {
    let segs = segments(name);
    if has(&segs, FORBIDDEN) {
        return false;
    }
    has(&segs, AMOUNT) || segs.iter().any(|s| extra.contains(s))
}

pub fn is_minor_name(name: &str, extra: &Extra) -> bool {
    is_amount_name(name, extra) || has(&segments(name), MINOR)
}

pub fn has_currency_segment(name: &str) -> bool {
    segments(name).iter().any(|s| s == "currency")
}

pub fn has_money_segment(type_name: &str) -> bool {
    segments(type_name).iter().any(|s| s == "money")
}

pub fn is_qualifying_fn(name: &str) -> bool {
    has(&segments(name), QUALIFYING)
}

pub fn has_business_segment(name: &str) -> bool {
    segments(name).iter().any(|s| s == "business")
}

pub fn is_dedupe_name(name: &str) -> bool {
    has(&segments(name), DEDUPE)
}

pub fn is_verifier_name(name: &str) -> bool {
    if matches!(
        name,
        "construct_event"
            | "constructEvent"
            | "constructEventAsync"
            | "verify_header"
            | "verifyHeader"
    ) {
        return true;
    }
    let segs = segments(name);
    segs.iter().any(|s| s == "verify")
        && segs
            .iter()
            .any(|s| matches!(s.as_str(), "signature" | "sig" | "webhook"))
}

/// An event-type-shaped literal, as in `invoice.paid` or `PAYMENT.CAPTURE.COMPLETED`:
/// `^[A-Za-z_]+(\.[A-Za-z_]+)+$`.
pub fn is_event_type_literal(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    if parts.len() < 2 {
        return false;
    }
    parts
        .iter()
        .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphabetic() || c == '_'))
}
