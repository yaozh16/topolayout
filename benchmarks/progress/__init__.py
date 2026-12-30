"""Write benchmark progress to stderr without changing worker data streams."""
import os
import sys
import time


STARTED = float(os.environ.get("TOPOLAYOUT_BENCH_START", time.time()))


def log(message):
    elapsed = int(time.time() - STARTED)
    print(f"[{elapsed // 60:02d}:{elapsed % 60:02d}] {message}",
          file=sys.stderr, flush=True)
