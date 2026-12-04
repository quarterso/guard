from decimal import Decimal

from pydantic import BaseModel


class Refund(BaseModel):
    charge_id: str
    refund_amount: Decimal
    reason: str
