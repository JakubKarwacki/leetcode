impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut seen = table::IndexTable::new(&nums, nums.len());
        nums.iter()
            .zip(0u32..)
            .find_map(|(&x, i)| match seen.get(target.wrapping_sub(x)) {
                Some(j) if i64::from(x) + i64::from(nums[j as usize]) == i64::from(target) => {
                    Some(vec![j as i32, i as i32])
                }
                _ => {
                    seen.insert(i, x);
                    None
                }
            })
            .unwrap_or_default()
    }
}

mod table {
    const GROUP: usize = 16;
    const EMPTY: u8 = 0xFF;
    const K: u64 = 0x517C_C1B7_2722_0A95;

    #[derive(Clone, Copy)]
    struct BitMask(u16);

    impl BitMask {
        #[inline(always)]
        fn any(self) -> bool {
            self.0 != 0
        }

        #[inline(always)]
        fn lowest(self) -> Option<usize> {
            self.any().then(|| self.0.trailing_zeros() as usize)
        }
    }

    impl Iterator for BitMask {
        type Item = usize;

        #[inline(always)]
        fn next(&mut self) -> Option<usize> {
            let bit = self.lowest()?;
            self.0 &= self.0 - 1;
            Some(bit)
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[derive(Clone, Copy)]
    struct Group(std::arch::x86_64::__m128i);

    #[cfg(target_arch = "x86_64")]
    impl Group {
        #[inline(always)]
        unsafe fn load(p: *const u8) -> Self {
            use std::arch::x86_64::*;
            Group(unsafe { _mm_loadu_si128(p.cast()) })
        }

        #[inline(always)]
        fn match_byte(self, b: u8) -> BitMask {
            use std::arch::x86_64::*;
            BitMask(unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(self.0, _mm_set1_epi8(b as i8))) as u16 })
        }

        #[inline(always)]
        fn match_empty(self) -> BitMask {
            use std::arch::x86_64::*;
            BitMask(unsafe { _mm_movemask_epi8(self.0) as u16 })
        }
    }

    #[cfg(not(target_arch = "x86_64"))]
    #[derive(Clone, Copy)]
    struct Group([u8; GROUP]);

    #[cfg(not(target_arch = "x86_64"))]
    impl Group {
        #[inline(always)]
        unsafe fn load(p: *const u8) -> Self {
            Group(unsafe { p.cast::<[u8; GROUP]>().read_unaligned() })
        }

        #[inline(always)]
        fn mask(self, f: impl Fn(u8) -> bool) -> BitMask {
            BitMask(self.0.iter().enumerate().fold(0, |m, (i, &c)| m | (f(c) as u16) << i))
        }

        #[inline(always)]
        fn match_byte(self, b: u8) -> BitMask {
            self.mask(|c| c == b)
        }

        #[inline(always)]
        fn match_empty(self) -> BitMask {
            self.mask(|c| c & 0x80 != 0)
        }
    }

    pub struct IndexTable<'a> {
        nums: &'a [i32],
        ctrl: Box<[u8]>,
        slots: Box<[u32]>,
        mask: usize,
        free: usize,
    }

    impl<'a> IndexTable<'a> {
        pub fn new(nums: &'a [i32], capacity: usize) -> Self {
            let buckets = (capacity * 8 / 7 + 1).max(GROUP).next_power_of_two();
            Self {
                nums,
                ctrl: vec![EMPTY; buckets].into_boxed_slice(),
                slots: vec![0; buckets].into_boxed_slice(),
                mask: buckets / GROUP - 1,
                free: buckets - 1,
            }
        }

        #[inline(always)]
        fn locate(&self, x: i32) -> (usize, u8) {
            let h = (x as u32 as u64).wrapping_mul(K);
            (((h ^ (h >> 32)) as usize) & self.mask, (h >> 57) as u8)
        }

        #[inline(always)]
        fn group(&self, g: usize) -> Group {
            unsafe { Group::load(self.ctrl.as_ptr().add(g * GROUP)) }
        }

        #[inline(always)]
        pub fn get(&self, x: i32) -> Option<u32> {
            let (mut g, tag) = self.locate(x);
            let mut stride = 0;
            loop {
                let group = self.group(g);
                let base = g * GROUP;
                if let Some(i) = group
                    .match_byte(tag)
                    .map(|b| unsafe { *self.slots.get_unchecked(base + b) })
                    .find(|&i| self.nums[i as usize] == x)
                {
                    return Some(i);
                }
                if group.match_empty().any() {
                    return None;
                }
                stride += 1;
                g = (g + stride) & self.mask;
            }
        }

        #[inline(always)]
        pub fn insert(&mut self, i: u32, x: i32) {
            assert!(self.free > 0, "IndexTable full");
            self.free -= 1;
            let (mut g, tag) = self.locate(x);
            let mut stride = 0;
            let slot = loop {
                if let Some(b) = self.group(g).match_empty().lowest() {
                    break g * GROUP + b;
                }
                stride += 1;
                g = (g + stride) & self.mask;
            };
            self.ctrl[slot] = tag;
            self.slots[slot] = i;
        }
    }
}
