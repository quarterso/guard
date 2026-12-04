def on_event(event):
    if event.get("type") in ("payment_intent.succeeded", "charge.refunded"):
        record_payment(event["data"]["object"]["id"])
