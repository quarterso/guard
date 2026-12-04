import json

from flask import request


@app.post("/settings")
def save_settings():
    config = json.loads(request.data)
    store(config)
    return "", 204
