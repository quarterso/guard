import json

from django.http import HttpResponse


def webhook(request):
    payload = json.loads(request.body)
    if seen(payload["id"]):
        return HttpResponse(status=200)
    if payload["type"] == "charge.refunded":
        record_refund(payload["data"]["object"])
    mark_seen(payload["id"])
    return HttpResponse(status=200)
