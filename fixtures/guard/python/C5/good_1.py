from calendar_days import add_business_days


def expected_arrival(created_on, calendar):
    return add_business_days(created_on, 2, calendar)
