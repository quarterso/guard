from django.db import models


class Payout(models.Model):
    payout_total = models.BigIntegerField()
    arrived_on = models.DateField()
