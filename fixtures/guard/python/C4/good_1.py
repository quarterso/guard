from dataclasses import dataclass


@dataclass
class Invoice:
    id: str
    amount_minor: int
    currency: str
