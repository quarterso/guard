def on_event(db, event):
    with db.transaction():
        db.insert("processed_events", event.id)
        if event.type == "invoice.paid":
            grant_access(event.data.object.customer)
