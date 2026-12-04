from dataclasses import dataclass
from decimal import Decimal


@dataclass
class Discount:
    code: str
    percent: Decimal
