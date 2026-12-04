from datetime import datetime, timedelta


def expected_arrival(created):
    today = datetime.now()
    return max(today, created) + timedelta(days=2)
