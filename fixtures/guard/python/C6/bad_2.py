import stripe


def handle(payload, sig):
    event = stripe.Webhook.construct_event(payload, sig, SECRET)
    match event.type:
        case "checkout.session.completed":
            fulfil(event.data.object)
        case "customer.subscription.deleted":
            revoke(event.data.object)
