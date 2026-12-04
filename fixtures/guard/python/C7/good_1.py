import stripe
from flask import request


@app.post("/webhooks/stripe")
def stripe_events():
    event = stripe.Webhook.construct_event(request.data, request.headers["Stripe-Signature"], SECRET)
    if seen(event["id"]):
        return "", 200
    if event["type"] == "invoice.paid":
        grant_access(event["data"]["object"]["customer"])
    mark_seen(event["id"])
    return "", 200
