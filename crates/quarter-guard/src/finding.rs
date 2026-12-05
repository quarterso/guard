//! The one shared Finding type, the rule catalogue (ids, names, fixes, sources, help), and a
//! small source helper that turns tree-sitter byte offsets into 1-based character positions.

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Rule {
    C0,
    C1,
    C2,
    C3,
    C4,
    C5,
    C6,
    C7,
    C8,
    C9,
    C10,
}

pub const ALL_RULES: [Rule; 11] = [
    Rule::C0,
    Rule::C1,
    Rule::C2,
    Rule::C3,
    Rule::C4,
    Rule::C5,
    Rule::C6,
    Rule::C7,
    Rule::C8,
    Rule::C9,
    Rule::C10,
];

impl Rule {
    pub fn id(self) -> &'static str {
        match self {
            Rule::C0 => "C0",
            Rule::C1 => "C1",
            Rule::C2 => "C2",
            Rule::C3 => "C3",
            Rule::C4 => "C4",
            Rule::C5 => "C5",
            Rule::C6 => "C6",
            Rule::C7 => "C7",
            Rule::C8 => "C8",
            Rule::C9 => "C9",
            Rule::C10 => "C10",
        }
    }

    pub fn parse(id: &str) -> Option<Rule> {
        ALL_RULES.into_iter().find(|r| r.id() == id)
    }

    /// Short name. Printed before the first period of a text line, so it carries no period itself.
    pub fn name(self) -> &'static str {
        match self {
            Rule::C0 => "Suppression without a reason",
            Rule::C1 => "Money in a float",
            Rule::C2 => "Rounding with no rule",
            Rule::C3 => "A text amount turned into minor units through a float",
            Rule::C4 => "An amount with no currency",
            Rule::C5 => "Business days from local time or plain days",
            Rule::C6 => "A payment webhook with no duplicate check",
            Rule::C7 => "A payment webhook acted on before its signature is checked",
            Rule::C8 => "A money move with no idempotency key",
            Rule::C9 => "A currency conversion in a float or with no rate date",
            Rule::C10 => "Money divided with the remainder dropped",
        }
    }

    /// One-sentence fix, ending in a period.
    pub fn fix(self) -> &'static str {
        match self {
            Rule::C0 => "Add a reason after because, or remove the suppression comment.",
            Rule::C1 => "Read the amount as a Decimal and keep integer minor units.",
            Rule::C2 => "Quantize with an explicit rounding mode instead of round or toFixed.",
            Rule::C3 => "Convert with the currency's exponent, not a float times 100.",
            Rule::C4 => "Add a currency field beside the amount.",
            Rule::C5 => "Use an explicit time zone and a business-day calendar.",
            Rule::C6 => "Record and check the event id so a repeated event runs once.",
            Rule::C7 => "Verify the signature on the raw body before reading the event.",
            Rule::C8 => "Pass an idempotency key so a retried request runs once.",
            Rule::C9 => "Convert with a Decimal rate and keep the rate's as-of date.",
            Rule::C10 => "Split with divmod or an allocate helper and assign the remainder.",
        }
    }

    pub fn source(self) -> &'static str {
        match self {
            Rule::C0 => "https://github.com/quarterso/quarter/blob/main/docs/guard/C0.md",
            Rule::C1 => "https://docs.python.org/3/library/decimal.html",
            Rule::C2 => "https://docs.python.org/3/library/decimal.html#rounding-modes",
            Rule::C3 => "https://docs.stripe.com/currencies#zero-decimal",
            Rule::C4 => "https://github.com/quarterso/quarter/blob/main/docs/guard/C4.md",
            Rule::C5 => "https://www.federalreserve.gov/aboutthefed/k8.htm",
            Rule::C6 => "https://docs.stripe.com/webhooks#handle-duplicate-events",
            Rule::C7 => "https://docs.stripe.com/webhooks#verify-events",
            Rule::C8 => "https://docs.stripe.com/api/idempotent_requests",
            Rule::C9 => "https://docs.stripe.com/currencies/conversions",
            Rule::C10 => "https://martinfowler.com/eaaDev/money.html",
        }
    }

    /// Fuller help text for SARIF. Integration wording only; no security framing.
    pub fn help(self) -> &'static str {
        match self {
            Rule::C0 => {
                "A quarter-guard ignore comment needs a reason after because; without one it does not take effect."
            }
            Rule::C1 => {
                "An amount read through a float loses exact digits. Read it as a Decimal and keep integer minor units."
            }
            Rule::C2 => {
                "round, Math.round by a power of ten, or toFixed hides the rounding rule. Quantize with an explicit mode."
            }
            Rule::C3 => {
                "Turning a text amount into minor units through a float can drift. Use the currency's exponent instead."
            }
            Rule::C4 => {
                "An amount field needs a currency beside it, or the number has no meaning across currencies."
            }
            Rule::C5 => {
                "Settlement and arrival dates need an explicit time zone and a business-day calendar, not local time or plain days."
            }
            Rule::C6 => {
                "The processor delivers an event at least once, so record its id and check it before doing the work again."
            }
            Rule::C7 => {
                "The processor's docs require verifying the signature on the raw body before trusting the event."
            }
            Rule::C8 => {
                "A refund, payout, transfer or payment create retried without an idempotency key can run twice. Pass one."
            }
            Rule::C9 => {
                "A rate in a float loses digits, and a rate with no date cannot be audited. Use a Decimal rate carrying its as-of date."
            }
            Rule::C10 => {
                "Dividing an amount by a count with / or // drops the remainder, so the parts do not sum to the whole. Allocate the remainder."
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub rule: Rule,
    pub path: String,
    pub line: usize,
    pub column: usize,
    /// The one source line the finding sits on, verbatim (key hiding is applied at report time).
    pub match_line: String,
}

/// Source text plus the byte offset of each line start, for turning byte offsets into
/// 1-based character columns and for pulling a whole source line.
pub struct Source {
    pub text: String,
    line_starts: Vec<usize>,
}

impl Source {
    pub fn new(text: String) -> Self {
        let mut line_starts = vec![0];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i + 1);
            }
        }
        Source { text, line_starts }
    }

    /// 1-based character column of a byte offset (columns count characters, per the spec).
    pub fn char_column(&self, byte: usize) -> usize {
        let li = self
            .line_starts
            .partition_point(|&s| s <= byte)
            .saturating_sub(1);
        let line_start = self.line_starts[li];
        self.text[line_start..byte].chars().count() + 1
    }

    /// The source line at a 0-based row, without its trailing newline.
    pub fn line(&self, row0: usize) -> &str {
        let start = self.line_starts[row0];
        let end = self
            .line_starts
            .get(row0 + 1)
            .map_or(self.text.len(), |&s| s - 1);
        self.text[start..end].trim_end_matches('\r')
    }
}
