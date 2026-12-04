app.post("/settings", express.text(), async (req, res) => {
  const config = JSON.parse(req.body);
  await store(config);
  res.sendStatus(204);
});
