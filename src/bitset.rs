use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BitSet64(u64);

impl BitSet64 {
    pub const EMPTY: BitSet64 = BitSet64(0);

    #[inline]
    pub const fn new() -> Self {
        Self(0)
    }

    #[inline]
    pub fn set(&mut self, bit: u32) {
        self.0 |= 1 << bit;
    }

    #[inline]
    pub fn clear(&mut self, bit: u32) {
        self.0 &= !(1 << bit);
    }

    #[inline]
    pub fn has(&self, bit: u32) -> bool {
        self.0 & (1 << bit) != 0
    }

    #[inline]
    pub fn is_superset(&self, other: &BitSet64) -> bool {
        self.0 & other.0 == other.0
    }

    #[inline]
    pub fn intersection(&self, other: &BitSet64) -> BitSet64 {
        BitSet64(self.0 & other.0)
    }

    #[inline]
    pub fn union(&self, other: &BitSet64) -> BitSet64 {
        BitSet64(self.0 | other.0)
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub fn count(&self) -> u32 {
        self.0.count_ones()
    }

    #[inline]
    pub fn iter(&self) -> BitIter {
        BitIter { bits: self.0 }
    }
}

impl fmt::Debug for BitSet64 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BitSet64({:b})", self.0)
    }
}

pub struct BitIter {
    bits: u64,
}

impl Iterator for BitIter {
    type Item = u32;

    #[inline]
    fn next(&mut self) -> Option<u32> {
        if self.bits == 0 {
            return None;
        }
        let tz = self.bits.trailing_zeros();
        self.bits &= self.bits - 1;
        Some(tz)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitset_basics() {
        let mut bs = BitSet64::new();
        bs.set(3);
        bs.set(7);
        assert!(bs.has(3));
        assert!(bs.has(7));
        assert!(!bs.has(0));
        assert_eq!(bs.count(), 2);
    }

    #[test]
    fn test_superset() {
        let mut a = BitSet64::new();
        a.set(0);
        a.set(1);
        let mut b = BitSet64::new();
        b.set(0);
        assert!(a.is_superset(&b));
        assert!(!b.is_superset(&a));
    }
}
