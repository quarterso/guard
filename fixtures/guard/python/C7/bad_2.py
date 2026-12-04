from flask import request


@app.post("/webhooks/payments")
def payment_events():
    event = request.get_json()
    if seen(event["id"]):
        return "", 200
    if event["type"] == "payment_intent.succeeded":
        record_payment(event["data"]["object"])
    mark_seen(event["id"])
    return "", 200
