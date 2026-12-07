//! JavaScript and TypeScript rules C1 to C7, from the F4 rules note. The same walk serves both
//! grammars; TypeScript adds interfaces, type aliases, class property types and `as` casts.
use tree_sitter::Node;

use super::{Ctx, each, unwrap_parens};
use crate::finding::Rule;
use crate::names;

const FUNCTION_KINDS: &[&str] = &[
    "function_declaration",
    "function_expression",
    "arrow_function",
    "method_definition",
    "generator_function_declaration",
];

pub fn detect(ctx: &mut Ctx, root: Node) {
    let mut functions = Vec::new();
    let mut values = Vec::new();
    let mut c2_calls = Vec::new();
    let mut c2_divs = Vec::new();
    let mut models = Vec::new();
    each(root, |n| {
        let k = n.kind();
        if FUNCTION_KINDS.contains(&k) {
            functions.push(n);
        }
        match k {
            "variable_declarator"
            | "assignment_expression"
            | "pair"
            | "field_definition"
            | "public_field_definition" => values.push(n),
            "call_expression" => c2_calls.push(n),
            "binary_expression" => c2_divs.push(n),
            "new_expression"
            | "class_declaration"
            | "interface_declaration"
            | "type_alias_declaration" => models.push(n),
            _ => {}
        }
        if k == "call_expression"
            && let Some(obj) = zod_like(ctx, n)
        {
            models.push(obj);
        }
    });

    for v in values {
        value_rules(ctx, v);
    }
    for c in &c2_calls {
        c2_tofixed(ctx, *c);
    }
    for d in &c2_divs {
        c2_round_over_k(ctx, *d);
    }
    for m in models {
        rule_c4(ctx, m);
    }
    for f in &functions {
        rule_c5(ctx, *f);
    }
    rules_c6_c7(ctx, root);
    for c in &c2_calls {
        rule_c8(ctx, *c);
        rule_c1_float_of_an_amount(ctx, *c);
    }
    for d in &c2_divs {
        rule_c9(ctx, *d, root);
        rule_c10(ctx, *d, root);
    }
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

/// (object, property-name) of a member expression.
fn member_parts<'a>(ctx: &Ctx<'a>, n: Node<'a>) -> Option<(Node<'a>, &'a str)> {
    if n.kind() != "member_expression" {
        return None;
    }
    Some((field(n, "object")?, text(ctx, field(n, "property")?)))
}

fn string_value(ctx: &Ctx<'_>, n: Node) -> Option<String> {
    if n.kind() != "string" {
        return None;
    }
    for ch in named(n) {
        if ch.kind() == "string_fragment" {
            return Some(text(ctx, ch).to_string());
        }
    }
    Some(String::new())
}

fn callee_name<'a>(ctx: &Ctx<'a>, call: Node<'a>) -> Option<&'a str> {
    let f = field(call, "function")?;
    match f.kind() {
        "identifier" => Some(text(ctx, f)),
        "member_expression" => Some(text(ctx, field(f, "property")?)),
        _ => None,
    }
}

/// C1 also when an amount is turned into a float inside an expression: `parseFloat(amount)`, `Number(order.total)`,
/// `parseFloat(row["price"])`. The argument names the money; where the result goes does not matter. A call already
/// reported by the assignment rule is not reported twice.
fn rule_c1_float_of_an_amount(ctx: &mut Ctx, call: Node) {
    if call.kind() != "call_expression" || !is_float_producer(ctx, call) {
        return;
    }
    let Some(args) = field(call, "arguments") else {
        return;
    };
    let items = named(args);
    let Some(arg) = items.first().copied() else {
        return;
    };
    let name = match arg.kind() {
        "identifier" => Some(text(ctx, arg).to_string()),
        "member_expression" => field(arg, "property").map(|p| text(ctx, p).to_string()),
        "subscript_expression" => field(arg, "index").and_then(|i| string_value(ctx, i)),
        _ => None,
    };
    if !name.is_some_and(|n| names::is_amount_name(&n, ctx.extra)) {
        return;
    }
    if already_reported(ctx, call) {
        return;
    }
    ctx.push(Rule::C1, call);
}

/// True when this call is already a C1, or sits inside a C3 (C3 wins over C1 on the same value).
fn already_reported(ctx: &Ctx, call: Node) -> bool {
    let at = |n: Node| {
        (
            n.start_position().row + 1,
            ctx.src.char_column(n.start_byte()),
        )
    };
    let here = at(call);
    if ctx
        .findings
        .iter()
        .any(|x| x.rule == Rule::C1 && (x.line, x.column) == here)
    {
        return true;
    }
    let mut up = call.parent();
    while let Some(n) = up {
        let there = at(n);
        if ctx
            .findings
            .iter()
            .any(|x| x.rule == Rule::C3 && (x.line, x.column) == there)
        {
            return true;
        }
        up = n.parent();
    }
    false
}

fn is_number_literal(ctx: &Ctx, n: Node) -> bool {
    n.kind() == "number" && {
        let t = text(ctx, n);
        t.contains('.') || t.contains('e') || t.contains('E')
    }
}

fn is_float_producer(ctx: &Ctx, call: Node) -> bool {
    let Some(f) = field(call, "function") else {
        return false;
    };
    match f.kind() {
        "identifier" => matches!(text(ctx, f), "parseFloat" | "Number"),
        "member_expression" => {
            member_parts(ctx, f).is_some_and(|(o, p)| text(ctx, o) == "Number" && p == "parseFloat")
        }
        _ => false,
    }
}

fn target_name<'a>(ctx: &Ctx<'a>, value: Node<'a>) -> Option<String> {
    let parent = value.parent()?;
    match parent.kind() {
        "variable_declarator" | "field_definition" | "public_field_definition"
            if field(parent, "value") == Some(value) =>
        {
            Some(text(ctx, field(parent, "name")?).to_string())
        }
        "assignment_expression" if field(parent, "right") == Some(value) => {
            let left = field(parent, "left")?;
            match left.kind() {
                "identifier" => Some(text(ctx, left).to_string()),
                "member_expression" => Some(text(ctx, field(left, "property")?).to_string()),
                _ => None,
            }
        }
        "pair" if field(parent, "value") == Some(value) => {
            let key = field(parent, "key")?;
            match key.kind() {
                "property_identifier" => Some(text(ctx, key).to_string()),
                "string" => string_value(ctx, key),
                _ => None,
            }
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
        if matches!(n.kind(), "identifier" | "property_identifier") {
            found = names::is_amount_name(text(ctx, n), ctx.extra);
        }
    });
    found
}

fn mult_by_k<'a>(ctx: &Ctx<'a>, n: Node<'a>, k: &str) -> bool {
    n.kind() == "binary_expression"
        && field(n, "operator").map(|o| text(ctx, o)) == Some("*")
        && [field(n, "left"), field(n, "right")]
            .into_iter()
            .flatten()
            .any(|c| c.kind() == "number" && text(ctx, c) == k)
}

fn has_float_times_100(ctx: &Ctx, root: Node) -> bool {
    let mut found = false;
    each(root, |n| {
        if found || n.kind() != "binary_expression" {
            return;
        }
        if field(n, "operator").map(|o| text(ctx, o)) != Some("*") {
            return;
        }
        let operands: Vec<Node> = [field(n, "left"), field(n, "right")]
            .into_iter()
            .flatten()
            .collect();
        let has_100 = operands
            .iter()
            .any(|c| c.kind() == "number" && text(ctx, *c) == "100");
        let has_float = operands
            .iter()
            .any(|c| c.kind() == "call_expression" && is_float_producer(ctx, *c));
        found = has_100 && has_float;
    });
    found
}

fn value_rules(ctx: &mut Ctx, pos: Node) {
    let value = match pos.kind() {
        "variable_declarator" | "pair" | "field_definition" | "public_field_definition" => {
            field(pos, "value")
        }
        "assignment_expression" => field(pos, "right"),
        _ => None,
    };
    let Some(value) = value else { return };
    let target = target_name(ctx, value);
    let v = unwrap_parens(value, "parenthesized_expression");

    // C3 wins over C1 on the same value.
    if v.kind() == "call_expression"
        && matches!(
            callee_name(ctx, v),
            Some("Math.round" | "round" | "parseInt")
        )
        && is_round_or_parseint(ctx, v)
        && has_float_times_100(ctx, v)
    {
        ctx.push(Rule::C3, v);
        return;
    }
    if mult_by_k(ctx, v, "100")
        && target
            .as_deref()
            .is_some_and(|t| names::is_minor_name(t, ctx.extra))
    {
        ctx.push(Rule::C3, v);
        return;
    }
    let is_float_call = v.kind() == "call_expression" && is_float_producer(ctx, v);
    let is_float_lit = is_number_literal(ctx, v);
    if (is_float_call || is_float_lit)
        && target
            .as_deref()
            .is_some_and(|t| names::is_amount_name(t, ctx.extra))
    {
        ctx.push(Rule::C1, v);
    }
}

fn is_round_or_parseint(ctx: &Ctx, call: Node) -> bool {
    let Some(f) = field(call, "function") else {
        return false;
    };
    match f.kind() {
        "identifier" => text(ctx, f) == "parseInt",
        "member_expression" => {
            member_parts(ctx, f).is_some_and(|(o, p)| text(ctx, o) == "Math" && p == "round")
        }
        _ => false,
    }
}

fn expr_target<'a>(ctx: &Ctx<'a>, node: Node<'a>) -> Option<String> {
    let parent = node.parent()?;
    match parent.kind() {
        "variable_declarator" | "pair" | "field_definition" | "public_field_definition" => {
            target_name(ctx, node)
        }
        "assignment_expression" => target_name(ctx, node),
        _ => None,
    }
}

fn c2_tofixed(ctx: &mut Ctx, call: Node) {
    let Some(f) = field(call, "function") else {
        return;
    };
    if f.kind() != "member_expression" {
        return;
    }
    let Some((receiver, prop)) = member_parts(ctx, f) else {
        return;
    };
    if prop != "toFixed" {
        return;
    }
    let ok_n = field(call, "arguments")
        .and_then(|a| named(a).into_iter().next())
        .is_some_and(|n| n.kind() == "number" && text(ctx, n).parse::<i64>().is_ok_and(|v| v >= 1));
    if !ok_n {
        return;
    }
    let target_amount = expr_target(ctx, call)
        .as_deref()
        .is_some_and(|t| names::is_amount_name(t, ctx.extra));
    if mentions_amount(ctx, receiver) || target_amount {
        ctx.push(Rule::C2, call);
    }
}

fn c2_round_over_k(ctx: &mut Ctx, div: Node) {
    if field(div, "operator").map(|o| text(ctx, o)) != Some("/") {
        return;
    }
    let (left, right) = (field(div, "left"), field(div, "right"));
    let Some(k) = right.filter(|r| r.kind() == "number").map(|r| text(ctx, r)) else {
        return;
    };
    if !matches!(k, "10" | "100" | "1000") {
        return;
    }
    let Some(call) = left.filter(|l| l.kind() == "call_expression") else {
        return;
    };
    let is_math_round = field(call, "function")
        .and_then(|f| member_parts(ctx, f))
        .is_some_and(|(o, p)| text(ctx, o) == "Math" && p == "round");
    if !is_math_round {
        return;
    }
    let Some(arg) = field(call, "arguments").and_then(|a| named(a).into_iter().next()) else {
        return;
    };
    if !mult_by_k(ctx, arg, k) {
        return;
    }
    let target_amount = expr_target(ctx, div)
        .as_deref()
        .is_some_and(|t| names::is_amount_name(t, ctx.extra));
    if mentions_amount(ctx, arg) || target_amount {
        ctx.push(Rule::C2, div);
    }
}

// ---- C4 ----

struct F<'a> {
    name_node: Node<'a>,
    name: &'a str,
    money_type: bool,
}

fn zod_like<'a>(ctx: &Ctx<'a>, call: Node<'a>) -> Option<Node<'a>> {
    let f = field(call, "function")?;
    let (obj, prop) = member_parts(ctx, f)?;
    if prop == "object" && matches!(text(ctx, obj), "z" | "Joi" | "yup") {
        return field(call, "arguments")
            .and_then(|a| named(a).into_iter().find(|n| n.kind() == "object"));
    }
    None
}

fn type_is_money(ctx: &Ctx, annotation: Option<Node>) -> bool {
    annotation.is_some_and(|a| {
        // A `type_annotation` wraps the real type (and a leading colon); unwrap to the type node.
        let ty = if a.kind() == "type_annotation" {
            a.named_child(0).unwrap_or(a)
        } else {
            a
        };
        names::has_money_segment(text(ctx, ty))
    })
}

fn collect_model_fields<'a>(ctx: &Ctx<'a>, model: Node<'a>) -> Option<Vec<F<'a>>> {
    let mut fields = Vec::new();
    match model.kind() {
        "object" => {
            for p in named(model) {
                if p.kind() == "pair" {
                    let key = field(p, "key")?;
                    let name = match key.kind() {
                        "property_identifier" => text(ctx, key),
                        _ => continue,
                    };
                    fields.push(F {
                        name_node: key,
                        name,
                        money_type: false,
                    });
                }
            }
        }
        "new_expression" => {
            let ctor = field(model, "constructor")?;
            let is_schema = match ctor.kind() {
                "identifier" => text(ctx, ctor) == "Schema",
                "member_expression" => member_parts(ctx, ctor).is_some_and(|(_, p)| p == "Schema"),
                _ => false,
            };
            if !is_schema {
                return None;
            }
            let obj = field(model, "arguments")?
                .named_children(&mut model.walk())
                .find(|n| n.kind() == "object");
            return obj.and_then(|o| collect_model_fields(ctx, o));
        }
        "class_declaration" => {
            let body = field(model, "body")?;
            each(body, |n| match n.kind() {
                "field_definition" | "public_field_definition" => {
                    if let Some(name) =
                        field(n, "name").filter(|nm| nm.kind() == "property_identifier")
                    {
                        fields.push(F {
                            name_node: name,
                            name: text(ctx, name),
                            money_type: type_is_money(ctx, field(n, "type")),
                        });
                    }
                }
                "assignment_expression" => {
                    if let Some(left) = field(n, "left").filter(|l| l.kind() == "member_expression")
                        && field(left, "object").map(|o| o.kind()) == Some("this")
                        && let Some(prop) = field(left, "property")
                    {
                        fields.push(F {
                            name_node: prop,
                            name: text(ctx, prop),
                            money_type: false,
                        });
                    }
                }
                _ => {}
            });
        }
        "interface_declaration" | "type_alias_declaration" => {
            let body = if model.kind() == "interface_declaration" {
                field(model, "body")?
            } else {
                let v = field(model, "value")?;
                if v.kind() != "object_type" {
                    return None;
                }
                v
            };
            for p in named(body) {
                if p.kind() == "property_signature"
                    && let Some(name) =
                        field(p, "name").filter(|nm| nm.kind() == "property_identifier")
                {
                    fields.push(F {
                        name_node: name,
                        name: text(ctx, name),
                        money_type: type_is_money(ctx, field(p, "type")),
                    });
                }
            }
        }
        _ => return None,
    }
    Some(fields)
}

fn rule_c4(ctx: &mut Ctx, model: Node) {
    let Some(mut fields) = collect_model_fields(ctx, model) else {
        return;
    };
    if fields.is_empty() {
        return;
    }
    fields.sort_by_key(|f| f.name_node.start_byte());
    let currency_present = fields
        .iter()
        .any(|f| names::has_currency_segment(f.name) || f.money_type);
    if currency_present {
        return;
    }
    if let Some(first) = fields
        .iter()
        .find(|f| names::is_amount_name(f.name, ctx.extra))
    {
        ctx.push(Rule::C4, first.name_node);
    }
}

// ---- C5 ----

fn function_name<'a>(ctx: &Ctx<'a>, func: Node<'a>) -> (Option<&'a str>, Option<Node<'a>>) {
    if let Some(name) = field(func, "name") {
        return (Some(text(ctx, name)), Some(name));
    }
    // Anonymous: the variable it is assigned to names it for C5, but is not a point for C6.
    if let Some(parent) = func.parent()
        && parent.kind() == "variable_declarator"
        && let Some(name) = field(parent, "name")
    {
        return (Some(text(ctx, name)), None);
    }
    (None, None)
}

fn rule_c5(ctx: &mut Ctx, func: Node) {
    let (Some(name), _) = function_name(ctx, func) else {
        return;
    };
    if !names::is_qualifying_fn(name) {
        return;
    }
    let business = names::has_business_segment(name);
    let mut hits = Vec::new();
    each(func, |n| {
        // new Date() with no arguments.
        if n.kind() == "new_expression" {
            let is_date = field(n, "constructor")
                .is_some_and(|c| c.kind() == "identifier" && text(ctx, c) == "Date");
            let no_args = field(n, "arguments").is_none_or(|a| a.named_child_count() == 0);
            if is_date && no_args {
                hits.push(n);
            }
            return;
        }
        // X.setDate(getDate() + N) with N not literal 1.
        if business
            && n.kind() == "call_expression"
            && let Some((_, prop)) = field(n, "function").and_then(|f| member_parts(ctx, f))
            && matches!(prop, "setDate" | "setUTCDate")
            && let Some(arg) = field(n, "arguments").and_then(|a| named(a).into_iter().next())
            && is_getdate_plus_n(ctx, arg)
        {
            hits.push(arg);
        }
    });
    for h in hits {
        ctx.push(Rule::C5, h);
    }
}

fn is_getdate_plus_n(ctx: &Ctx, arg: Node) -> bool {
    if arg.kind() != "binary_expression"
        || field(arg, "operator").map(|o| text(ctx, o)) != Some("+")
    {
        return false;
    }
    let Some(left) = field(arg, "left") else {
        return false;
    };
    let left_is_getdate = left.kind() == "call_expression"
        && field(left, "function")
            .and_then(|f| member_parts(ctx, f))
            .is_some_and(|(_, p)| matches!(p, "getDate" | "getUTCDate"));
    if !left_is_getdate {
        return false;
    }
    let Some(right) = field(arg, "right") else {
        return false;
    };
    !(right.kind() == "number" && text(ctx, right) == "1")
}

// ---- C6 and C7 ----

fn type_access_base<'a>(ctx: &Ctx<'a>, n: Node<'a>) -> Option<&'a str> {
    match n.kind() {
        "member_expression" => {
            let (obj, prop) = member_parts(ctx, n)?;
            if obj.kind() != "identifier" {
                return None;
            }
            matches!(prop, "type" | "event_type").then_some(text(ctx, obj))
        }
        "subscript_expression" => {
            let obj = field(n, "object")?;
            if obj.kind() != "identifier" {
                return None;
            }
            let key = string_value(ctx, field(n, "index")?)?;
            matches!(key.as_str(), "type" | "event_type").then_some(text(ctx, obj))
        }
        "call_expression" => {
            let f = field(n, "function")?;
            let (obj, prop) = member_parts(ctx, f)?;
            if prop != "get" || obj.kind() != "identifier" {
                return None;
            }
            let arg = string_value(ctx, named(field(n, "arguments")?).into_iter().next()?)?;
            matches!(arg.as_str(), "type" | "event_type").then_some(text(ctx, obj))
        }
        _ => None,
    }
}

fn event_shaped(ctx: &Ctx, n: Node) -> bool {
    n.kind() == "string" && string_value(ctx, n).is_some_and(|s| names::is_event_type_literal(&s))
}

fn enclosing_function(mut n: Node<'_>) -> Option<Node<'_>> {
    while let Some(p) = n.parent() {
        if FUNCTION_KINDS.contains(&p.kind()) {
            return Some(p);
        }
        n = p;
    }
    None
}

fn handlers<'a>(ctx: &Ctx<'a>, root: Node<'a>) -> Vec<(Node<'a>, String)> {
    let mut out: Vec<(Node, String)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut sites = Vec::new();
    each(root, |n| match n.kind() {
        "binary_expression" | "switch_statement" => sites.push(n),
        _ => {}
    });
    for n in sites {
        let x = match n.kind() {
            "binary_expression" => {
                if matches!(
                    field(n, "operator").map(|o| text(ctx, o)),
                    Some("===" | "==")
                ) {
                    let ops = [field(n, "left"), field(n, "right")];
                    let x = ops.iter().flatten().find_map(|o| type_access_base(ctx, *o));
                    let shaped = ops.iter().flatten().any(|o| event_shaped(ctx, *o));
                    match (x, shaped) {
                        (Some(x), true) => Some(x.to_string()),
                        _ => None,
                    }
                } else {
                    None
                }
            }
            "switch_statement" => {
                let value = field(n, "value").map(|v| unwrap_parens(v, "parenthesized_expression"));
                let x = value.and_then(|v| type_access_base(ctx, v));
                let mut shaped = false;
                each(n, |c| {
                    if c.kind() == "switch_case"
                        && let Some(v) = field(c, "value")
                    {
                        shaped |= event_shaped(ctx, v);
                    }
                });
                match (x, shaped) {
                    (Some(x), true) => Some(x.to_string()),
                    _ => None,
                }
            }
            _ => None,
        };
        if let (Some(x), Some(func)) = (x, enclosing_function(n))
            && seen.insert(func.id())
        {
            out.push((func, x));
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
            "member_expression" => member_parts(ctx, n)
                .is_some_and(|(o, p)| o.kind() == "identifier" && text(ctx, o) == x && p == "id"),
            "subscript_expression" => {
                field(n, "object").is_some_and(|o| o.kind() == "identifier" && text(ctx, o) == x)
                    && field(n, "index")
                        .and_then(|i| string_value(ctx, i))
                        .as_deref()
                        == Some("id")
            }
            "call_expression" => {
                let f = field(n, "function");
                let get_id = f.and_then(|f| member_parts(ctx, f)).is_some_and(|(o, p)| {
                    o.kind() == "identifier" && text(ctx, o) == x && p == "get"
                }) && field(n, "arguments")
                    .and_then(|a| named(a).into_iter().next())
                    .and_then(|s| string_value(ctx, s))
                    .as_deref()
                    == Some("id");
                let dedupe = callee_name(ctx, n).is_some_and(names::is_dedupe_name)
                    && field(n, "arguments")
                        .map_or_default(named)
                        .iter()
                        .any(|a| a.kind() == "identifier" && text(ctx, *a) == x);
                get_id || dedupe
            }
            _ => false,
        };
        found |= hit;
    });
    found
}

fn has_verifier(ctx: &Ctx, func: Node) -> bool {
    let mut found = false;
    each(func, |n| {
        if found || n.kind() != "call_expression" {
            return;
        }
        if callee_name(ctx, n).is_some_and(names::is_verifier_name) {
            found = true;
        }
    });
    found
}

fn body_source(ctx: &Ctx, rhs: Node) -> bool {
    let mut v = rhs;
    while matches!(
        v.kind(),
        "as_expression"
            | "satisfies_expression"
            | "non_null_expression"
            | "parenthesized_expression"
            | "await_expression"
    ) {
        match v.named_child(0) {
            Some(inner) => v = inner,
            None => break,
        }
    }
    match v.kind() {
        "call_expression" => {
            let Some(f) = field(v, "function") else {
                return false;
            };
            if let Some((obj, prop)) = member_parts(ctx, f) {
                return (text(ctx, obj) == "JSON" && prop == "parse") || prop == "json";
            }
            false
        }
        "member_expression" => {
            member_parts(ctx, v).is_some_and(|(_, p)| matches!(p, "body" | "rawBody"))
        }
        _ => false,
    }
}

fn rules_c6_c7(ctx: &mut Ctx, root: Node) {
    for (func, x) in handlers(ctx, root) {
        if !reads_event_id(ctx, func, &x) {
            let point = field(func, "name").unwrap_or(func);
            ctx.push(Rule::C6, point);
        }
        if has_verifier(ctx, func) {
            continue;
        }
        let mut rhs_hit: Option<Node> = None;
        each(func, |n| {
            if rhs_hit.is_some() {
                return;
            }
            let (target, rhs) = match n.kind() {
                "variable_declarator" => (field(n, "name"), field(n, "value")),
                "assignment_expression" => (field(n, "left"), field(n, "right")),
                _ => return,
            };
            if let (Some(t), Some(rhs)) = (target, rhs)
                && t.kind() == "identifier"
                && text(ctx, t) == x
                && body_source(ctx, rhs)
            {
                rhs_hit = Some(rhs);
            }
        });
        if let Some(rhs) = rhs_hit {
            ctx.push(Rule::C7, rhs);
        }
    }
}

// ---- C8: a money move with no idempotency key ----

fn mentions_named(ctx: &Ctx, node: Node, pred: fn(&str) -> bool) -> bool {
    let mut found = false;
    each(node, |n| {
        if found {
            return;
        }
        if matches!(n.kind(), "identifier" | "property_identifier") {
            found = pred(text(ctx, n));
        }
    });
    found
}

fn mentions_rate(ctx: &Ctx, node: Node) -> bool {
    mentions_named(ctx, node, names::is_rate_name)
}

fn mentions_count(ctx: &Ctx, node: Node) -> bool {
    mentions_named(ctx, node, names::is_count_name)
}

fn call_has_idempotency(ctx: &Ctx, call: Node) -> bool {
    let Some(args) = field(call, "arguments") else {
        return false;
    };
    let mut found = false;
    each(args, |n| {
        if found {
            return;
        }
        let hit = match n.kind() {
            "pair" => {
                let key = field(n, "key");
                key.is_some_and(|k| match k.kind() {
                    "property_identifier" => names::has_idempotency_segment(text(ctx, k)),
                    "string" => {
                        string_value(ctx, k).is_some_and(|s| names::has_idempotency_segment(&s))
                    }
                    _ => false,
                })
            }
            "shorthand_property_identifier" => names::has_idempotency_segment(text(ctx, n)),
            _ => false,
        };
        found |= hit;
    });
    found
}

fn rule_c8(ctx: &mut Ctx, call: Node) {
    let Some(f) = field(call, "function") else {
        return;
    };
    if f.kind() != "member_expression" {
        return;
    }
    let Some((obj, prop)) = member_parts(ctx, f) else {
        return;
    };
    if prop != "create" {
        return;
    }
    let resource = match obj.kind() {
        "identifier" => text(ctx, obj),
        "member_expression" => match field(obj, "property") {
            Some(p) => text(ctx, p),
            None => return,
        },
        _ => return,
    };
    if !names::is_money_move_resource(resource) {
        return;
    }
    if call_has_idempotency(ctx, call) {
        return;
    }
    ctx.push(Rule::C8, call);
}

// ---- C9: a currency conversion in a float or with no rate date ----

fn is_float_value(ctx: &Ctx, n: Node) -> bool {
    is_number_literal(ctx, n) || (n.kind() == "call_expression" && is_float_producer(ctx, n))
}

fn float_var(ctx: &Ctx, scope: Node, name: &str) -> bool {
    let mut found = false;
    each(scope, |n| {
        if found {
            return;
        }
        let (target, value) = match n.kind() {
            "variable_declarator" => (field(n, "name"), field(n, "value")),
            "assignment_expression" => (field(n, "left"), field(n, "right")),
            _ => return,
        };
        if let (Some(t), Some(v)) = (target, value)
            && t.kind() == "identifier"
            && text(ctx, t) == name
            && is_float_value(ctx, v)
        {
            found = true;
        }
    });
    found
}

fn rate_is_float(ctx: &Ctx, rate: Node, scope: Node) -> bool {
    if is_float_value(ctx, rate) {
        return true;
    }
    rate.kind() == "identifier" && float_var(ctx, scope, text(ctx, rate))
}

fn scope_has_date_marker(ctx: &Ctx, scope: Node) -> bool {
    let mut found = false;
    each(scope, |n| {
        if found {
            return;
        }
        if matches!(n.kind(), "identifier" | "property_identifier") {
            found = names::has_date_marker(text(ctx, n));
        }
    });
    found
}

fn enclosing_scope<'a>(node: Node<'a>, root: Node<'a>) -> Node<'a> {
    let mut n = node;
    while let Some(p) = n.parent() {
        if FUNCTION_KINDS.contains(&p.kind()) {
            return p;
        }
        n = p;
    }
    root
}

fn rule_c9(ctx: &mut Ctx, node: Node, root: Node) {
    let Some(op) = field(node, "operator").map(|o| text(ctx, o)) else {
        return;
    };
    if op != "*" && op != "/" {
        return;
    }
    let (Some(l), Some(r)) = (field(node, "left"), field(node, "right")) else {
        return;
    };
    let rate = if mentions_rate(ctx, l) {
        l
    } else if mentions_rate(ctx, r) {
        r
    } else {
        return;
    };
    if !(mentions_amount(ctx, l) || mentions_amount(ctx, r)) {
        return;
    }
    let scope = enclosing_scope(node, root);
    if rate_is_float(ctx, rate, scope) || !scope_has_date_marker(ctx, scope) {
        ctx.push(Rule::C9, node);
    }
}

// ---- C10: money divided with the remainder dropped ----

fn scope_has_remainder(ctx: &Ctx, scope: Node) -> bool {
    let mut found = false;
    each(scope, |n| {
        if found {
            return;
        }
        let hit = match n.kind() {
            "binary_expression" => field(n, "operator").is_some_and(|o| text(ctx, o) == "%"),
            "call_expression" => callee_name(ctx, n).is_some_and(names::is_allocate_name),
            _ => false,
        };
        found |= hit;
    });
    found
}

fn rule_c10(ctx: &mut Ctx, node: Node, root: Node) {
    if field(node, "operator").map(|o| text(ctx, o)) != Some("/") {
        return;
    }
    let (Some(l), Some(r)) = (field(node, "left"), field(node, "right")) else {
        return;
    };
    if r.kind() == "number" && text(ctx, r) == "1" {
        return;
    }
    if !mentions_amount(ctx, l) || !mentions_count(ctx, r) {
        return;
    }
    let scope = enclosing_scope(node, root);
    if scope_has_remainder(ctx, scope) {
        return;
    }
    ctx.push(Rule::C10, node);
}
