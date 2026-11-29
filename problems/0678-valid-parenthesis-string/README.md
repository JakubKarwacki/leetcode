# 678. Valid Parenthesis String

- Link: https://leetcode.com/problems/valid-parenthesis-string/
- Difficulty: Medium
- Topics: String, Dynamic Programming, Stack, Greedy
- Language: Rust

## Approach

Track every possible number of unmatched `(` at once as a bitset: bit `k` is set when some
reading of the `*` characters so far leaves exactly `k` open brackets. Start with `{0}`.

- `(` shifts every count up by one (`x << 1`).
- `)` shifts every count down by one (`x >> 1`); count 0 falls off, so a `)` with nothing
  open drops that branch.
- `*` can be `(`, `)` or empty, so it takes the union of all three.

The string is valid when count 0 is still possible at the end. With `s.len() <= 100`, a
`u128` holds every count without losing bits.

## Complexity

- Time: O(n)
- Space: O(1)
