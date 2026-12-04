import json

from flask import request


@app.post("/webhooks/stripe")
def stripe_events():
    event = json.loads(request.data)
    if seen(event["id"]):
        return "", 200
    if event["type"] == "invoice.paid":
        grant_access(event["data"]["object"]["customer"])
    mark_seen(event["id"])
    return "", 200
