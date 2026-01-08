Leaky Broken Python — Race Condition Demo

This tiny app demonstrates how Python threads can lose updates on shared mutable state when you don’t use synchronization.

Prerequisites
- Python 3.9+ (CPython recommended)

How to run
1. Optional: create and activate a virtual environment
   - macOS/Linux:
     ```bash
     python3 -m venv .venv
     source .venv/bin/activate
     ```
   - Windows (PowerShell):
     ```powershell
     py -3 -m venv .venv
     .\.venv\Scripts\Activate.ps1
     ```
2. Run the script from this directory
   ```bash
   python leaky.py
   ```

Expected output (numbers will vary each run):
```
[NO LOCK] expected=6,400,000 actual=5,972,314 lost=427,686
```

What the program does
- Spawns multiple threads (`N_THREADS = 32`).
- Each thread increments a shared global counter `INCREMENTS_PER_THREAD = 200_000` times.
- Intentionally widens the race window and yields (`time.sleep(0)`) so lost updates are likely.

Tweak the demo
- Edit `N_THREADS` and `INCREMENTS_PER_THREAD` at the top of `leaky.py` to change workload.

Troubleshooting
- If `python` runs Python 2 on your system, use `python3 leaky.py`.
- On slower machines or VMs, run the script a few times to observe non‑zero `lost` values.

Next steps
This demo shows the problem without synchronization. To fix it, protect the increment with a `threading.Lock`, use atomics, or other synchronization primitives.