app.post("/webhook", express.raw({ type: "application/json" }), async (req, res) => {
  const event = stripe.webhooks.constructEvent(req.body, req.headers["stripe-signature"], secret);
  if (await seen(event.id)) return res.sendStatus(200);
  if (event.type === "invoice.paid") {
    await grantAccess(event.data.object.customer);
  }
  await markSeen(event.id);
  res.sendStatus(200);
});
