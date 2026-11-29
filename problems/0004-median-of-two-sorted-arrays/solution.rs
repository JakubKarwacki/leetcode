impl Solution {
    pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
        if nums1.len() > nums2.len() { return Self::find_median_sorted_arrays(nums2, nums1); }
        let (a, b, half) = (&nums1, &nums2, (nums1.len() + nums2.len()).div_ceil(2));
        let at = |v: &[i32], k: usize, d: i32| v.get(k).copied().unwrap_or(d);
        let (mut lo, mut hi) = (0, a.len());
        while lo < hi {
            let i = (lo + hi) / 2;
            if a[i] < b[half - i - 1] { lo = i + 1 } else { hi = i }
        }
        let (i, j) = (lo, half - lo);
        let l = at(a, i.wrapping_sub(1), i32::MIN).max(at(b, j.wrapping_sub(1), i32::MIN)) as f64;
        if (a.len() + b.len()) & 1 == 1 { l } else { (l + at(a, i, i32::MAX).min(at(b, j, i32::MAX)) as f64) * 0.5 }
    }
}
