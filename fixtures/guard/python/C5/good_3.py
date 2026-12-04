from datetime import datetime, timedelta


def retry_after(attempt):
    return datetime.now() + timedelta(days=attempt)
