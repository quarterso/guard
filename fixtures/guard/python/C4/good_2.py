from typing import TypedDict


class LineItem(TypedDict):
    price_cents: int
    currency_code: str
