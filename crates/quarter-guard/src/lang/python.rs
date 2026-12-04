//! Python rules C1 to C7, from the F4 rules note.
use tree_sitter::Node;

use super::{Ctx, each, unwrap_parens};
use crate::finding::Rule;
use crate::names;

pub fn detect(ctx: &mut Ctx, root: Node) {
    let mut functions = Vec::new();
    let mut classes = Vec::new();
    let mut rounds = Vec::new();
    let mut values = Vec::new();
    each(root, |n| match n.kind() {
        "function_definition" => functions.push(n),
        "class_definition" => classes.push(n),
        "call" if callee_name(ctx, n) == Some("round") => rounds.push(n),
        "assignment" | "keyword_argument" | "pair" => values.push(n),
        _ => {}
    });

    for v in values {
        value_rules(ctx, v);
    }
    for r in rounds {
        rule_c2(ctx, r);
    }
    for c in classes {
        rule_c4(ctx, c);
    }
    for f in &functions {
        rule_c5(ctx, *f);
    }
    rules_c6_c7(ctx, &functions, root);
}

fn text<'a>(ctx: &Ctx<'a>, n: Node) -> &'a str {
    ctx.text(n)
}

fn field<'t>(n: Node<'t>, name: &str) -> Option<Node<'t>> {
    n.child_by_field_name(name)
}

fn named(n: Node) -> Vec<Node> {
    let mut cur = n.walk();
    n.named_children(&mut cur).collect()
}

fn string_content(ctx: &Ctx, n: Node) -> Option<String> {
    if n.kind() != "string" {
        return None;
    }
    for ch in named(n) {
        if ch.kind() == "string_content" {
            return Some(text(ctx, ch).to_string());
        }
    }
    Some(String::new())
}

fn callee_name<'a>(ctx: &Ctx<'a>, call: Node) -> Option<&'a str> {
    let f = field(call, "function")?;
    match f.kind() {
        "identifier" => Some(text(ctx, f)),
        "attribute" => Some(text(ctx, field(f, "attribute")?)),
        _ => None,
    }
}

/// `object.attr` where object is a plain identifier: returns (object, attr).
fn attr_parts<'a>(ctx: &Ctx<'a>, n: Node) -> Option<(&'a str, &'a str)> {
    if n.kind() != "attribute" {
        return None;
    }
    let obj = field(n, "object")?;
    if obj.kind() != "identifier" {
        return None;
    }
    Some((text(ctx, obj), text(ctx, field(n, "attribute")?)))
}

/// The amount-name target of a value node (right of an assignment, a keyword arg, or a dict pair).
fn target_name(ctx: &Ctx<'_>, value: Node) -> Option<String> {
    let parent = value.parent()?;
    match parent.kind() {
        "assignment" if field(parent, "right") == Some(value) => {
            let left = field(parent, "left")?;
            match left.kind() {
                "identifier" => Some(text(ctx, left).to_string()),
                "attribute" => Some(text(ctx, field(left, "attribute")?).to_string()),
                _ => None,
            }
        }
        "keyword_argument" if field(parent, "value") == Some(value) => {
            Some(text(ctx, field(parent, "name")?).to_string())
        }
        "pair" if field(parent, "value") == Some(value) => {
            string_content(ctx, field(parent, "key")?)
        }
        _ => None,
    }
}

fn mentions_amount(ctx: &Ctx, node: Node) -> bool {
    let mut found = false;
    each(node, |n| {
        if found {
            return;
        }
        let hit = match n.kind() {
            "identifier" => names::is_amount_name(text(ctx, n), ctx.extra),
            "attribute" => field(n, "attribute")
                .is_some_and(|a| names::is_amount_name(text(ctx, a), ctx.extra)),
            "subscript" => field(n, "subscript")
                .and_then(|s| string_content(ctx, s))
                .is_some_and(|k| names::is_amount_name(&k, ctx.extra)),
            _ => false,
        };
        found |= hit;
    });
    found
}

fn is_mult_by_100(ctx: &Ctx, n: Node) -> bool {
    n.kind() == "binary_operator"
        && field(n, "operator").is_some_and(|o| text(ctx, o) == "*")
        && [field(n, "left"), field(n, "right")]
            .into_iter()
            .flatten()
            .any(|c| c.kind() == "integer" && text(ctx, c) == "100")
}

fn has_float_times_100(ctx: &Ctx, root: Node) -> bool {
    let mut found = false;
    each(root, |n| {
        if found || n.kind() != "binary_operator" {
            return;
        }
        if field(n, "operator").map(|o| text(ctx, o)) != Some("*") {
            return;
        }
        let (l, r) = (field(n, "left"), field(n, "right"));
        let operands: Vec<Node> = [l, r].into_iter().flatten().collect();
        let has_100 = operands
            .iter()
            .any(|c| c.kind() == "integer" && text(ctx, *c) == "100");
        let has_float = operands
            .iter()
            .any(|c| c.kind() == "call" && callee_name(ctx, *c) == Some("float"));
        found = has_100 && has_float;
    });
    found
}

fn value_rules(ctx: &mut Ctx, value_pos: Node) {
    let value = match value_pos.kind() {
        "assignment" => match field(value_pos, "right") {
            Some(v) => v,
            None => return,
        },
        "keyword_argument" | "pair" => match field(value_pos, "value") {
            Some(v) => v,
            None => return,
        },
        _ => return,
    };
    let target = target_name(ctx, value);
    let v = unwrap_parens(value, "parenthesized_expression");

    // C3 wins over C1 on the same value.
    if v.kind() == "call"
        && matches!(callee_name(ctx, v), Some("int" | "round"))
        && has_float_times_100(ctx, v)
    {
        ctx.push(Rule::C3, v);
        return;
    }
    if is_mult_by_100(ctx, v)
        && target
            .as_deref()
            .is_some_and(|t| names::is_minor_name(t, ctx.extra))
    {
        ctx.push(Rule::C3, v);
        return;
    }
    let is_float_call = v.kind() == "call" && callee_name(ctx, v) == Some("float");
    let is_float_lit = v.kind() == "float";
    if (is_float_call || is_float_lit)
        && target
            .as_deref()
            .is_some_and(|t| names::is_amount_name(t, ctx.extra))
    {
        ctx.push(Rule::C1, v);
    }
}

fn rule_c2(ctx: &mut Ctx, call: Node) {
    let Some(args) = field(call, "arguments") else {
        return;
    };
    let items = named(args);
    if items.len() < 2 {
        return;
    }
    let n = items[1];
    let ok_n = n.kind() == "integer" && text(ctx, n).parse::<i64>().is_ok_and(|v| v >= 1);
    if !ok_n {
        return;
    }
    let e = items[0];
    let target_amount = target_name(ctx, call)
        .as_deref()
        .is_some_and(|t| names::is_amount_name(t, ctx.extra));
    if mentions_amount(ctx, e) || target_amount {
        ctx.push(Rule::C2, call);
    }
}

fn rule_c4(ctx: &mut Ctx, class: Node) {
    let Some(body) = field(class, "body") else {
        return;
    };
    let mut first_amount: Option<Node> = None;
    let mut has_amount = false;
    let mut currency_present = false;
    for stmt in named(body) {
        if stmt.kind() != "expression_statement" {
            continue;
        }
        let Some(a) = stmt.named_child(0) else {
            continue;
        };
        if a.kind() != "assignment" {
            continue;
        }
        let Some(left) = field(a, "left") else {
            continue;
        };
        if left.kind() != "identifier" {
            continue;
        }
        let name = text(ctx, left);
        if names::has_currency_segment(name) {
            currency_present = true;
        }
        if let Some(ty) = field(a, "type")
            && names::has_money_segment(text(ctx, ty))
        {
            currency_present = true;
        }
        if names::is_amount_name(name, ctx.extra) {
            has_amount = true;
            first_amount.get_or_insert(left);
        }
    }
    if has_amount
        && !currency_present
        && let Some(node) = first_amount
    {
        ctx.push(Rule::C4, node);
    }
}

/// Whether a call object denotes the `datetime` or `date` type, bare (`datetime.now()`,
/// `date.today()`), double-dotted (`datetime.datetime.now()`, `datetime.date.today()`) or
/// aliased (`import datetime as dt; dt.datetime.now()`). The object is the final type component,
/// so for a qualified object it is the attribute name that matters, not the module in front of it.
fn is_clock_type(ctx: &Ctx, obj: Node) -> bool {
    match obj.kind() {
        "identifier" => matches!(text(ctx, obj), "datetime" | "date"),
        "attribute" => {
            field(obj, "attribute").is_some_and(|a| matches!(text(ctx, a), "datetime" | "date"))
        }
        _ => false,
    }
}

/// Whether a `timedelta(days=...)` value is a single business-day step: the literal `1`, its
/// signed forms `+1` and `-1`, or a conditional whose branches are each a single-day step
/// (`1 if forward else -1`). A two-day jump such as `-2` is not a single-day step.
fn is_single_day_step(ctx: &Ctx, value: Node) -> bool {
    let v = unwrap_parens(value, "parenthesized_expression");
    match v.kind() {
        "integer" => text(ctx, v) == "1",
        "unary_operator" => {
            text(ctx, v).starts_with(['+', '-'])
                && v.named_child(0).is_some_and(|a| is_single_day_step(ctx, a))
        }
        "conditional_expression" => {
            let branches = named(v);
            branches
                .first()
                .is_some_and(|b| is_single_day_step(ctx, *b))
                && branches.last().is_some_and(|b| is_single_day_step(ctx, *b))
        }
        _ => false,
    }
}

fn rule_c5(ctx: &mut Ctx, func: Node) {
    let Some(name_node) = field(func, "name") else {
        return;
    };
    let name = text(ctx, name_node);
    if !names::is_qualifying_fn(name) {
        return;
    }
    let business = names::has_business_segment(name);
    let mut hits = Vec::new();
    each(func, |n| {
        if n.kind() != "call" {
            return;
        }
        let Some(f) = field(n, "function") else {
            return;
        };
        if f.kind() == "attribute"
            && let Some(attr) = field(f, "attribute")
            && matches!(text(ctx, attr), "now" | "today" | "utcnow")
            && field(f, "object").is_some_and(|o| is_clock_type(ctx, o))
            && field(n, "arguments").is_some_and(|a| a.named_child_count() == 0)
        {
            hits.push(n);
            return;
        }
        if business
            && f.kind() == "identifier"
            && text(ctx, f) == "timedelta"
            && let Some(days) = field(n, "arguments").and_then(|a| {
                named(a).into_iter().find(|k| {
                    k.kind() == "keyword_argument"
                        && field(*k, "name").map(|nm| text(ctx, nm)) == Some("days")
                })
            })
            && let Some(val) = field(days, "value")
            && !is_single_day_step(ctx, val)
        {
            hits.push(n);
        }
    });
    for h in hits {
        ctx.push(Rule::C5, h);
    }
}

// ---- C6 and C7: payment webhook handlers ----

fn type_access_base<'a>(ctx: &Ctx<'a>, n: Node) -> Option<&'a str> {
    match n.kind() {
        "attribute" => {
            let (obj, attr) = attr_parts(ctx, n)?;
            matches!(attr, "type" | "event_type").then_some(obj)
        }
        "subscript" => {
            let obj = field(n, "value")?;
            if obj.kind() != "identifier" {
                return None;
            }
            let key = string_content(ctx, field(n, "subscript")?)?;
            matches!(key.as_str(), "type" | "event_type").then_some(text(ctx, obj))
        }
        "call" => {
            let f = field(n, "function")?;
            let (obj, attr) = attr_parts(ctx, f)?;
            if attr != "get" {
                return None;
            }
            let arg = string_content(ctx, named(field(n, "arguments")?).into_iter().next()?)?;
            matches!(arg.as_str(), "type" | "event_type").then_some(obj)
        }
        _ => None,
    }
}

fn event_shaped_in(ctx: &Ctx, n: Node) -> bool {
    match n.kind() {
        "string" => string_content(ctx, n).is_some_and(|s| names::is_event_type_literal(&s)),
        "tuple" | "list" | "set" => named(n).into_iter().any(|c| event_shaped_in(ctx, c)),
        _ => false,
    }
}

fn enclosing_function(mut n: Node<'_>) -> Option<Node<'_>> {
    while let Some(p) = n.parent() {
        if p.kind() == "function_definition" {
            return Some(p);
        }
        n = p;
    }
    None
}

/// (function node, event variable name) for each webhook handler.
fn handlers<'a>(ctx: &Ctx<'a>, root: Node<'a>) -> Vec<(Node<'a>, String)> {
    let mut out: Vec<(Node, String)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut record = |func: Node<'a>, x: String| {
        if seen.insert(func.id()) {
            out.push((func, x));
        }
    };
    let mut sites = Vec::new();
    each(root, |n| match n.kind() {
        "comparison_operator" | "match_statement" => sites.push(n),
        _ => {}
    });
    for n in sites {
        let x = match n.kind() {
            "comparison_operator" => {
                let ops = named(n);
                let x = ops.iter().find_map(|o| type_access_base(ctx, *o));
                let shaped = ops.iter().any(|o| event_shaped_in(ctx, *o));
                match (x, shaped) {
                    (Some(x), true) => Some(x.to_string()),
                    _ => None,
                }
            }
            "match_statement" => {
                let subject = field(n, "subject");
                let x = subject.and_then(|s| type_access_base(ctx, s));
                let shaped = named(n).iter().any(|c| {
                    c.kind() == "block"
                        && named(*c).iter().any(|cc| {
                            cc.kind() == "case_clause"
                                && named(*cc).iter().any(|p| {
                                    p.kind() == "case_pattern"
                                        && named(*p).iter().any(|s| event_shaped_in(ctx, *s))
                                })
                        })
                });
                match (x, shaped) {
                    (Some(x), true) => Some(x.to_string()),
                    _ => None,
                }
            }
            _ => None,
        };
        if let (Some(x), Some(func)) = (x, enclosing_function(n)) {
            record(func, x);
        }
    }
    out
}

fn reads_event_id(ctx: &Ctx, func: Node, x: &str) -> bool {
    let mut found = false;
    each(func, |n| {
        if found {
            return;
        }
        let hit = match n.kind() {
            "attribute" => attr_parts(ctx, n) == Some((x, "id")),
            "subscript" => {
                field(n, "value").is_some_and(|o| o.kind() == "identifier" && text(ctx, o) == x)
                    && field(n, "subscript")
                        .and_then(|s| string_content(ctx, s))
                        .as_deref()
                        == Some("id")
            }
            "call" => {
                let f = field(n, "function");
                // X.get("id")
                let get_id = f.and_then(|f| attr_parts(ctx, f)) == Some((x, "get"))
                    && field(n, "arguments")
                        .and_then(|a| named(a).into_iter().next())
                        .and_then(|s| string_content(ctx, s))
                        .as_deref()
                        == Some("id");
                // getattr(X, "id")
                let getattr =
                    f.is_some_and(|f| f.kind() == "identifier" && text(ctx, f) == "getattr") && {
                        let args = field(n, "arguments").map_or_default(named);
                        args.first()
                            .is_some_and(|a| a.kind() == "identifier" && text(ctx, *a) == x)
                            && args.get(1).and_then(|a| string_content(ctx, *a)).as_deref()
                                == Some("id")
                    };
                // dedupe_fn(..., X, ...)
                let dedupe = f
                    .and_then(|f| callee_name_of(ctx, f))
                    .is_some_and(names::is_dedupe_name)
                    && field(n, "arguments")
                        .map_or_default(named)
                        .iter()
                        .any(|a| a.kind() == "identifier" && text(ctx, *a) == x);
                get_id || getattr || dedupe
            }
            _ => false,
        };
        found |= hit;
    });
    found
}

fn callee_name_of<'a>(ctx: &Ctx<'a>, f: Node) -> Option<&'a str> {
    match f.kind() {
        "identifier" => Some(text(ctx, f)),
        "attribute" => Some(text(ctx, field(f, "attribute")?)),
        _ => None,
    }
}

fn has_verifier(ctx: &Ctx, func: Node) -> bool {
    let mut found = false;
    each(func, |n| {
        if found || n.kind() != "call" {
            return;
        }
        if let Some(f) = field(n, "function")
            && callee_name_of(ctx, f).is_some_and(names::is_verifier_name)
        {
            found = true;
        }
    });
    found
}

fn body_source(ctx: &Ctx, rhs: Node) -> bool {
    let v = unwrap_parens(rhs, "parenthesized_expression");
    match v.kind() {
        "call" => {
            let Some(f) = field(v, "function") else {
                return false;
            };
            if let Some((obj, attr)) = attr_parts(ctx, f) {
                return (obj == "json" && attr == "loads") || attr == "get_json";
            }
            if f.kind() == "attribute" {
                return text(ctx, field(f, "attribute").unwrap()) == "get_json";
            }
            false
        }
        "attribute" => field(v, "attribute").map(|a| text(ctx, a)) == Some("json"),
        _ => false,
    }
}

fn rules_c6_c7(ctx: &mut Ctx, _functions: &[Node], root: Node) {
    let handlers = handlers(ctx, root);
    for (func, x) in handlers {
        // C6: no event-id read.
        if !reads_event_id(ctx, func, &x)
            && let Some(name) = field(func, "name")
        {
            ctx.push(Rule::C6, name);
        }
        // C7: event assigned from the body with no signature check.
        if has_verifier(ctx, func) {
            continue;
        }
        let mut rhs_hit: Option<Node> = None;
        each(func, |n| {
            if rhs_hit.is_some() || n.kind() != "assignment" {
                return;
            }
            let left = field(n, "left");
            let right = field(n, "right");
            if let (Some(left), Some(right)) = (left, right)
                && left.kind() == "identifier"
                && text(ctx, left) == x
                && body_source(ctx, right)
            {
                rhs_hit = Some(right);
            }
        });
        if let Some(rhs) = rhs_hit {
            ctx.push(Rule::C7, rhs);
        }
    }
}
