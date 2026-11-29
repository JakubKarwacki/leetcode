# 3. Longest Substring Without Repeating Characters

- Link: https://leetcode.com/problems/longest-substring-without-repeating-characters/
- Difficulty: Medium
- Topics: Hash Table, String, Sliding Window
- Language: Rust

## Approach

Sliding window over the bytes. The input is ASCII (letters, digits, symbols, spaces), so the
set of characters in the window fits in one `u128` bitmask instead of a hash set. When the next
byte is already in the mask, the left edge moves right, clearing bits, until the duplicate is
gone. The loop stops early once the characters left from `left` to the end cannot beat `best`.

## Complexity

- Time: O(n), each byte enters and leaves the window at most once
- Space: O(1), a single 128-bit mask
