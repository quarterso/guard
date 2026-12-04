from datetime import timedelta


def next_business_day(day, holidays):
    day = day + timedelta(days=1)
    while day.weekday() >= 5 or day in holidays:
        day = day + timedelta(days=1)
    return day
