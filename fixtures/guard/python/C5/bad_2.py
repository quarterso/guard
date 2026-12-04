from datetime import timedelta


def add_business_days(day, n):
    return day + timedelta(days=n)
