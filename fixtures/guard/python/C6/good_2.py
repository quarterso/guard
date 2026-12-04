def on_event(event):
    if already_processed(event):
        return
    if event["type"] == "invoice.paid":
        grant_access(event["data"]["object"]["customer"])
