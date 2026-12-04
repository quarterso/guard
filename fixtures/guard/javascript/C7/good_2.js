app.post("/webhook", express.text({ type: "*/*" }), async (req, res) => {
  verifyWebhookSignature(req.body, req.headers["x-signature"], secret);
  const event = JSON.parse(req.body);
  if (await seen(event.id)) return res.sendStatus(200);
  if (event.type === "payment_intent.succeeded") {
    await recordPayment(event.data.object);
  }
  await markSeen(event.id);
  res.sendStatus(200);
});
