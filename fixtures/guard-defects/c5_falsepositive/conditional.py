# Defect 1b (C5 false positive): a one-day step whose sign is chosen at runtime.
# timedelta(days=1 if forward else -1) MUST NOT fire; on cff44a4 it wrongly fires
# because the value is a conditional_expression, not the integer literal 1.
from datetime import timedelta


def business_day_pick(forward):
    return timedelta(days=1 if forward else -1)
