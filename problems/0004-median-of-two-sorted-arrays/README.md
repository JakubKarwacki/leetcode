# 4. Median of Two Sorted Arrays

- Link: https://leetcode.com/problems/median-of-two-sorted-arrays/
- Difficulty: Hard
- Topics: Array, Binary Search, Divide and Conquer
- Language: Rust

## Approach

Binary search for the partition of the shorter array `a`. Taking `i` elements from `a` and
`j = half - i` from `b` (with `half = ceil((m + n) / 2)`) splits the merged order into a left
half and a right half. The search finds the smallest `i` with `a[i] >= b[j - 1]`, which makes
every element on the left no greater than every element on the right. The median is then the
largest left element (odd total) or the mean of that and the smallest right element (even total).

Out-of-range neighbours are read through `get`, defaulting to `i32::MIN` on the left and
`i32::MAX` on the right; `wrapping_sub(1)` turns index `0 - 1` into an out-of-range index
instead of an underflow panic.

## Complexity

- Time: O(log(min(m, n)))
- Space: O(1)
