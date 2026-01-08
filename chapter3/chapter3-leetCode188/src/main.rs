use std::collections::HashMap;

struct Solution;

impl Solution {
    fn max_profit(&self, k: i32, prices: Vec<i32>) -> i32 {
        sol1(prices, k)
    }
}

fn sol1(prices: Vec<i32>, k: i32) -> i32 {
    let n = prices.len();
    let inf = 1_000_000_000;
    let mut memo: HashMap<(usize, bool, i32), i32> = HashMap::new();

    fn run(
        index: usize,
        taken: bool,
        cnt: i32,
        prices: &Vec<i32>,
        k: i32,
        n: usize,
        inf: i32,
        memo: &mut HashMap<(usize, bool, i32), i32>
    ) -> i32 {
        if let Some(&cached) = memo.get(&(index, taken, cnt)) {
            return cached;
        }

        let result = if index == n && taken {
            -inf
        } else if index == n {
            0
        } else if cnt == k {
            0
        } else if taken {
            std::cmp::max(
                run(index + 1, true, cnt, prices, k, n, inf, memo),
                run(index + 1, false, cnt + 1, prices, k, n, inf, memo) + prices[index]
            )
        } else {
            std::cmp::max(
                run(index + 1, false, cnt, prices, k, n, inf, memo),
                run(index + 1, true, cnt, prices, k, n, inf, memo) - prices[index]
            )
        };

        memo.insert((index, taken, cnt), result);
        result
    }

    run(0, false, 0, &prices, k, n, inf, &mut memo)
}

fn main() {
    let solution = Solution;
    let result = solution.max_profit(2, vec![3, 2, 6, 5, 0, 3]);
    println!("{}", result);
}