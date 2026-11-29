// Definition for singly-linked list (provided by LeetCode):
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//   pub val: i32,
//   pub next: Option<Box<ListNode>>
// }
//
// impl ListNode {
//   #[inline]
//   fn new(val: i32) -> Self {
//     ListNode {
//       next: None,
//       val
//     }
//   }
// }
impl Solution {
    pub fn add_two_numbers(
        mut l1: Option<Box<ListNode>>,
        mut l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (mut head, mut carry) = (None, 0);
        let mut tail = &mut head;

        while l1.is_some() || l2.is_some() || carry != 0 {
            if l1.is_none() { std::mem::swap(&mut l1, &mut l2); }
            let mut node = l1.take().unwrap_or_else(|| Box::new(ListNode::new(0)));
            l1 = node.next.take();
            let sum = node.val + carry + l2.take().map_or(0, |n| { l2 = n.next; n.val });

            carry = sum / 10;
            node.val = sum % 10;
            tail = &mut tail.insert(node).next;
        }

        head
    }
}
