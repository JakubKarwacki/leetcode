# 1. Two Sum

- Link: https://leetcode.com/problems/two-sum/
- Difficulty: Easy
- Topics: Array, Hash Table
- Language: Rust

## Approach

One pass with a hash map from value to index: for each `x`, look up `target - x` among the
values seen so far, otherwise remember `x`. `target - x` uses `wrapping_sub`, and a hit is
confirmed with the exact sum in `i64`, so overflow can never produce a false match.

Instead of `std::collections::HashMap`, the map is a small SwissTable-style open-addressing
table (`mod table`):

- **Control bytes:** one byte per bucket, `0xFF` for empty or a 7-bit tag from the hash.
  Buckets are probed in groups of 16; on x86_64 a group is compared in one SSE2 instruction
  (`_mm_cmpeq_epi8` + `_mm_movemask_epi8`), elsewhere with a portable byte loop.
- **Slots store indices, not values:** a slot holds the index into `nums`, and the key is
  read back from `nums`, so a bucket costs 5 bytes (4-byte slot + 1 control byte).
- **Hash:** multiply by an odd 64-bit constant and fold the halves; the top 7 bits become the tag.
- **Probing:** triangular steps over a power-of-two number of groups, which visits every
  group. The table is sized for 7/8 load and always keeps one bucket empty, so lookups end.

## Complexity

- Time: O(n) expected
- Space: O(n)
