import json

from flask import request


@app.post("/webhooks/payments")
def payment_events():
    verify_webhook_signature(request.data, request.headers["X-Signature"], SECRET)
    event = json.loads(request.data)
    if seen(event["id"]):
        return "", 200
    if event["type"] == "payment_intent.succeeded":
        record_payment(event["data"]["object"])
    mark_seen(event["id"])
    return "", 200
