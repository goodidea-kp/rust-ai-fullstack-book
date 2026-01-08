# Leaky Counter — Fixed (Python)

This example demonstrates fixing a classic race condition in a shared counter using a `threading.Lock` in Python. The script launches multiple threads that increment a global counter safely.

## Prerequisites

- Python 3.8 or newer (tested on macOS; should work on Linux and Windows)
- No external dependencies

## How to Run

1. Open a terminal and navigate to this directory:

   ```bash
   cd chapter1/leaky-fixed-Python
   ```

2. Run the script with Python:

   ```bash
   python leaky-fixed.py
   ```

   On some systems you may need to use `python3` instead of `python`:

   ```bash
   python3 leaky-fixed.py
   ```

## What You Should See

You should get a single summary line similar to:

```text
[NO LOCK] expected=6,400,000 actual=6,400,000 lost=0
```

- The label `[NO LOCK]` is a leftover string in the print message; the code does use a lock, so `lost` should be `0` when the script finishes.
- If you change the constants at the top of `leaky-fixed.py` (`N_THREADS`, `INCREMENTS_PER_THREAD`), the expected value will change accordingly.

## Notes

- The script sets a very small thread switch interval (`sys.setswitchinterval(1e-6)`) to encourage frequent context switches, widening the race window; the critical update is still protected by the lock.
- Execution may take a few seconds depending on your machine and the chosen constants.
