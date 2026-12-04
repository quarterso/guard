app.post("/webhook", express.json(), async (req, res) => {
  const event = req.body;
  if (await seen(event.id)) return res.sendStatus(200);
  if (event.type === "payment_intent.succeeded") {
    await recordPayment(event.data.object);
  }
  await markSeen(event.id);
  res.sendStatus(200);
});
