impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let (b, n) = (s.as_bytes(), s.len());
        let (mut mask, mut left, mut best) = (0u128, 0, 0);
        for (right, &c) in b.iter().enumerate() {
            if n - left <= best { break; }
            while mask >> c & 1 == 1 { mask ^= 1 << b[left]; left += 1; }
            mask |= 1 << c;
            best = best.max(right - left + 1);
        }
        best as i32
    }
}
