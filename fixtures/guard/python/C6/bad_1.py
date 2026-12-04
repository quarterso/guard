import stripe


def stripe_webhook(request):
    event = stripe.Webhook.construct_event(request.body, request.headers["Stripe-Signature"], SECRET)
    if event["type"] == "invoice.paid":
        grant_access(event["data"]["object"]["customer"])
    return 200
