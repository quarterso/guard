# Quarter Guard rules C8, C9, C10 (spec)

Three static, name-and-shape money rules, in the same engine as C0-C7: no model, no
network, tree-sitter over Python, JavaScript and TypeScript. Written spec-first, then
fixtures placed by hand (at least three `bad_*` and three tricky-but-correct `good_*` per
rule per language), then `fixtures/guard/expected.json`, then the code.

Each finding carries a one-line fix and a source URL, as C1-C7 do. At one position the
higher-numbered rule wins (existing `dedupe` in `main.rs`); C8-C10 rarely co-fire with the
earlier rules.

## C8 - A money move with no idempotency key

**Fires on:** a *create* call on a money-moving resource that is not given an idempotency
key.

- Shape: a call whose callee is an attribute/member named exactly `create`, whose receiver
  (the object the `.create` hangs off) has a name segment in the money-move set
  `{refund(s), payout(s), transfer(s), payment(s), paymentIntent(s), charge(s),
  disbursement(s)}` and no disqualifying segment `{method(s), source(s), token(s), link(s),
  session(s)}`. This matches `stripe.Refund.create`, `stripe.refunds.create`,
  `client.refunds.create`, `payouts.create`, `paymentIntents.create`,
  `transfers.create`, `stripe.PaymentIntent.create` in all three languages.
- The receiver name is the last component of the object: for `stripe.Refund.create` it is
  `Refund`; for `payouts.create` it is `payouts`.
- **Idempotency key present** silences it. Recognised:
  - Python: a `keyword_argument` whose name segments contain `idempotency`
    (`idempotency_key=...`), or a dict `pair` whose key string segments contain
    `idempotency`.
  - JS/TS: an object property (`pair` key, or shorthand property identifier) in any
    argument whose segments contain `idempotency` (`{ idempotencyKey }`,
    `{ idempotency_key }`).
- Fires at the call node.

**Good (silent) fixtures:** key passed as a kwarg / options object; a money-move create
routed through a wrapper function whose own body sets the key (the call site is not a
`.create`, so it is not inspected); a non-money-move create (`customers.create`,
`products.create`) with no key.

**False-positive / limit notes:**
- Name-and-shape only. A money move routed through a helper whose name is not `.create`
  on a money resource (`create_refund(order)`, `issueRefund(...)`) is NOT inspected, so a
  wrapper that *forgets* the key reads as a true negative - the key must be verified in the
  wrapper. This is the documented blind spot.
- The key is recognised by the name `idempotency*` only; a key passed under any other name
  is not seen (would still fire).
- Resource is matched by name segment, so an SDK that names the resource generically
  (`api.post("/refunds", ...)`) is not seen.

## C9 - A currency conversion in a float or with no rate date

**Fires on:** an amount multiplied or divided by a *rate*, when the rate is held in a float
**or** the enclosing function carries no date/as-of marker.

- Shape: a binary `*` or `/` where one operand mentions an amount name (the C4/C1 amount
  set) and the other mentions a rate name (segment `rate` or `fx`: `rate`, `fxRate`,
  `exchange_rate`, `conversionRate`).
- Condition A (float rate): the rate operand is a float literal, a float producer
  (`float(...)`, `parseFloat(...)`, `Number(...)`), or an identifier assigned such a value
  in the same function.
- Condition B (no date): the enclosing function (or module top level) contains no
  date-marker name - no name whose segments include `date`, `timestamp`, `datetime` or
  `asof`, and no name containing `as_of`/`asOf`.
- Fires if **A or B**, at the binary expression.

**Good (silent) fixtures:** a `Decimal` rate with an `as_of` / `rate_date` beside it; an
integer-scaled rate (parts-per-million, kept as `int`) with a date; a rate object carrying
its own date (`fx.rate` used with `fx.as_of`). Every good file has a non-float rate **and**
a date marker.

**False-positive / limit notes:**
- Condition B keys off any date-marker name anywhere in the function, so an unrelated
  `created_date` silences the rule (false negative), and a conversion with a date but a
  Decimal rate is correctly silent.
- Both operands must be named (amount and rate); a conversion through generic names
  (`x * r`) is not seen.
- Float detection follows only a direct assignment in the same function; a float rate that
  arrives as a parameter or from a call with a non-float-looking name is not proven float,
  so only condition B can catch it.

## C10 - Money divided with the remainder dropped

**Fires on:** an amount divided by a count with `/` or `//` when the enclosing function does
no remainder allocation.

- Shape: a binary division (`/` or `//` in Python; `/` in JS/TS, including inside
  `Math.floor(...)`) whose left operand mentions an amount name and whose right operand
  mentions a count name (segment in `{count, parts, splits, installments, people, persons,
  recipients, employees, payees, members, divisor, ways, heads}`, or the exact identifier
  `n`).
- **Remainder allocation present** silences it, anywhere in the same function: a `divmod`
  call, a `%` modulo operator, or a call whose name segments include `allocate`,
  `distribute`, `remainder` or `largest`.
- A denominator that is the integer literal `1` never fires (a single-item split has no
  remainder).
- Fires at the division expression.

**Good (silent) fixtures:** `base, rem = divmod(total, count)` with the remainder
distributed; `per = total // count` paired with `rem = total % count`; an `allocate_evenly`
helper that owns the `divmod` (the call site has no raw division).

**False-positive / limit notes:**
- The denominator must be count-named; `total / 2` (a literal count with no name) is not
  seen.
- Remainder handling is detected by presence anywhere in the function, so a `%` used for an
  unrelated purpose silences the rule (false negative).
- Both operands must be named; a split through generic names is not seen.
