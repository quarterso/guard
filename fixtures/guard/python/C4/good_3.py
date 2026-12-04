from dataclasses import dataclass

from money import Money


@dataclass
class Order:
    id: str
    total: Money
