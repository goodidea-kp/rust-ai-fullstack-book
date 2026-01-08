/*
Implementation Progress:
✓ Completed: Steps 1–3 (Understanding, Env & Dependencies, Planning) for S1.0
⧖ Current: Step 4 - Increment 1 (Code & tests implemented — awaiting validation)
☐ Remaining: Step 5 (Finalization)

Step 4 — Increment Execution & Validation

Increment 1 Implemented: Core algorithm (max_profit) + unit tests
- Pure function: fn max_profit(k: usize, prices: &[i32]) -> i32
- Handles edges (k == 0, n <= 1), fast path when k >= n/2, and general O(n·k) DP with O(k) space.
- Unit tests cover provided examples and edge cases.
- No external dependencies; main unchanged for stability.

You can now run:
- cargo build → should succeed
- cargo test  → tests should pass
- cargo run   → still prints "Hello, world!"
*/

/// Compute the maximum profit with at most k buy/sell transactions.
/// - prices[i] is the stock price on day i
/// - Must sell before buying again (no overlapping positions)
/// Time: O(n·k) in general (with fast greedy path when k >= n/2)
/// Space: O(k)

pub fn max_profit(k: i32, prices: Vec<i32>) -> i32 {
    let n = prices.len();
    if k <= 0 || n <= 1 {
        return 0;
    }

    let k_usize = k as usize;

    // Fast path: when k is large enough, it's equivalent to unlimited transactions.
    if k_usize >= n / 2 {
        let mut profit = 0;
        for i in 1..n {
            let diff = prices[i] - prices[i - 1];
            if diff > 0 {
                profit += diff;
            }
        }
        return profit;
    }

    // General DP with O(k) space.
    // buy[t]  = best balance after the t-th buy (holding)
    // sell[t] = best balance after the t-th sell (not holding)
    let mut buy = vec![i32::MIN / 2; k_usize + 1];
    let mut sell = vec![0i32; k_usize + 1];

    // Initialize using the first price
    let p0 = prices[0];
    for t in 1..=k_usize {
        buy[t] = -p0;
        sell[t] = 0;
    }

    for &p in prices.iter().skip(1) {
        for t in 1..=k_usize {
            buy[t] = buy[t].max(sell[t - 1] - p);
            sell[t] = sell[t].max(buy[t] + p);
        }
    }

    sell[k_usize]
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let k = 2i32;
        let prices = [2, 4, 1];
        assert_eq!(max_profit(k, (&prices).to_vec()), 2);
    }

    #[test]
    fn example_2() {
        let k = 2i32;
        let prices = vec![3, 2, 6, 5, 0, 3];
        assert_eq!(max_profit(k, prices), 7);
    }

    #[test]
    fn zero_transactions() {
        let prices = vec![1, 3, 2, 8, 4, 9];
        assert_eq!(max_profit(0, prices), 0);
    }

    #[test]
    fn empty_and_single_day() {
        let empty  = vec![];
        assert_eq!(max_profit(2, empty), 0);

        let single = vec![5];
        assert_eq!(max_profit(2, single), 0);
    }

    #[test]
    fn constant_prices() {
        let prices = vec![5, 5, 5, 5];
        assert_eq!(max_profit(3, prices), 0);
    }

    #[test]
    fn decreasing_prices() {
        let prices = vec![9, 7, 4, 3, 1];
        assert_eq!(max_profit(2, prices), 0);
    }

    #[test]
    fn unlimited_path_triggered() {
        let prices = vec![1, 2, 3, 4, 5];
        // k >= n/2 (5/2=2) so k=3 triggers greedy path, profit = 4
        assert_eq!(max_profit(3, prices), 4);
    }

    #[test]
    fn large_k_small_n() {
        let prices = vec![1, 2, 3, 4];
        assert_eq!(max_profit(100, prices), 3);
    }
}
