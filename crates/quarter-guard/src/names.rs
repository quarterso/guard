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

// ---- C8, C9, C10 segment sets ----

/// Resource segments that denote a money move (a create on one needs an idempotency key).
const MONEY_MOVE: &[&str] = &[
    "refund",
    "refunds",
    "payout",
    "payouts",
    "transfer",
    "transfers",
    "payment",
    "payments",
    "charge",
    "charges",
    "disbursement",
    "disbursements",
];
/// Segments that mark a resource as setup, not a money move, even if it carries `payment`.
const MONEY_MOVE_NOT: &[&str] = &[
    "method", "methods", "source", "sources", "token", "tokens", "link", "links", "session",
    "sessions",
];
const COUNT: &[&str] = &[
    "count",
    "counts",
    "parts",
    "part",
    "splits",
    "installments",
    "installment",
    "people",
    "persons",
    "person",
    "recipients",
    "recipient",
    "employees",
    "employee",
    "payees",
    "payee",
    "members",
    "member",
    "divisor",
    "divisors",
    "ways",
    "heads",
];
const DATE_MARK: &[&str] = &["date", "dated", "timestamp", "datetime", "asof"];

/// A `<resource>.create` whose resource moves money (refund, payout, transfer, payment, charge),
/// excluding setup resources such as a payment method or a checkout session.
pub fn is_money_move_resource(name: &str) -> bool {
    let segs = segments(name);
    if has(&segs, MONEY_MOVE_NOT) {
        return false;
    }
    has(&segs, MONEY_MOVE)
}

/// A name that carries an idempotency key (`idempotency_key`, `idempotencyKey`).
pub fn has_idempotency_segment(name: &str) -> bool {
    segments(name).iter().any(|s| s == "idempotency")
}

/// An exchange-rate name (`rate`, `fx`, `fx_rate`, `exchangeRate`, `conversionRate`).
pub fn is_rate_name(name: &str) -> bool {
    segments(name).iter().any(|s| s == "rate" || s == "fx")
}

/// A count a money amount is split across (`count`, `installments`, `people`, bare `n`).
pub fn is_count_name(name: &str) -> bool {
    name == "n" || has(&segments(name), COUNT)
}

/// A date or as-of marker beside a rate (`date`, `timestamp`, `as_of`, `asOf`).
pub fn has_date_marker(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower.contains("as_of") || lower.contains("asof") {
        return true;
    }
    has(&segments(name), DATE_MARK)
}

/// A helper that allocates a remainder (`allocate`, `distribute`, `remainder`, `largest`).
pub fn is_allocate_name(name: &str) -> bool {
    segments(name).iter().any(|s| {
        matches!(
            s.as_str(),
            "allocate" | "distribute" | "remainder" | "largest"
        )
    })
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
