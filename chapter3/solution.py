from functools import cache
from typing import List

class Solution:
    def maxProfit(self, k: int, prices: List[int]) -> int:
        return sol1(prices, k)


def sol1(prices, k):
    N = len(prices)
    INF = 10 ** 10

    @cache
    def run(index, taken, cnt):
        if index == N and taken: return -INF
        if index == N: return 0
        if cnt == k: return 0
        if taken: return max(run(index + 1, True, cnt), run(index + 1, False, cnt + 1) + prices[index])
        return max(run(index + 1, False, cnt), run(index + 1, True, cnt) - prices[index])

    return run(0, False, 0)


if __name__ == '__main__':
    print(Solution().maxProfit(2, [3, 2, 6, 5, 0, 3]))
