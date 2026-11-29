impl Solution {
    pub fn check_valid_string(s: String) -> bool {
        // bit k set = "k unmatched '(' is possible"; s.len() <= 100, so u128 holds every count
        s.bytes().fold(1u128, |x, c| match c {
            b'(' => x << 1,
            b')' => x >> 1,
            _ => x | (x << 1) | (x >> 1),
        }) & 1 == 1
    }
}
