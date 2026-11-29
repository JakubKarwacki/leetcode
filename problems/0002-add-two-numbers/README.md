# 2. Add Two Numbers

- Link: https://leetcode.com/problems/add-two-numbers/
- Difficulty: Medium
- Topics: Linked List, Math, Recursion
- Language: Rust

## Approach

Walk both lists digit by digit, adding the carry. Nodes of `l1` are reused for the result
instead of allocating new ones: when `l1` runs out first, the lists are swapped so the longer
one keeps supplying nodes, and a new node is allocated only for a final carry. `tail` is a
mutable reference to the `next` slot of the last node, so appending is O(1) without a dummy head.

## Complexity

- Time: O(max(m, n))
- Space: O(1) extra (the result reuses input nodes; at most one new node for the carry)
