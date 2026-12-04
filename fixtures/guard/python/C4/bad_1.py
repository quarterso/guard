from dataclasses import dataclass


@dataclass
class Invoice:
    id: str
    amount: int
