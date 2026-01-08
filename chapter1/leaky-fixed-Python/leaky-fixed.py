import threading
import time
import sys
# Increase thread switching frequency so the race happens more often.
sys.setswitchinterval(1e-6)

N_THREADS = 32
INCREMENTS_PER_THREAD = 200_000

counter = 0  # shared mutable state
lock = threading.Lock()


def worker(tid: int):
    global counter
    # Force a larger race window: split read-modify-write and yield occasionally.
    for i in range(INCREMENTS_PER_THREAD):
        tmp = counter            # read
        if (i & 0x3FF) == 0:     # every 1024 increments
            time.sleep(0)        # yield: releases GIL, lets other threads run
        with lock:
            counter += 1         # serialized update: no lost increments


def main():
    threads = [threading.Thread(target=worker, args=(i,)) for i in range(N_THREADS)]
    for t in threads: t.start()
    for t in threads: t.join()

    expected = N_THREADS * INCREMENTS_PER_THREAD
    print(f"[NO LOCK] expected={expected:,} actual={counter:,} lost={expected - counter:,}")

if __name__ == "__main__":
    main()