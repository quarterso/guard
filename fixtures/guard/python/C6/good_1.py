import stripe


def stripe_webhook(request):
    event = stripe.Webhook.construct_event(request.body, request.headers["Stripe-Signature"], SECRET)
    if seen(event["id"]):
        return 200
    if event["type"] == "invoice.paid":
        grant_access(event["data"]["object"]["customer"])
    mark_seen(event["id"])
    return 200
