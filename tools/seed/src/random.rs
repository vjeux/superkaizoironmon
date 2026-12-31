//! Java Random, limited to the operations used by the fixed profile.
#[derive(Clone, Debug)]
pub struct Random {
    state: u64,
    pub calls: usize,
    pub steps: usize,
}
const A: u64 = 0x5deece66d;
const MASK: u64 = (1 << 48) - 1;
impl Random {
    pub fn new(seed: u64) -> Self {
        Self {
            state: (seed ^ A) & MASK,
            calls: 0,
            steps: 0,
        }
    }
    fn bits(&mut self, n: u32) -> u64 {
        self.steps += 1;
        self.state = self.state.wrapping_mul(A).wrapping_add(11) & MASK;
        self.state >> (48 - n)
    }
    pub fn index(&mut self, bound: usize) -> usize {
        assert!((1..=i32::MAX as usize).contains(&bound));
        self.calls += 1;
        if bound.is_power_of_two() {
            return ((self.bits(31) * bound as u64) >> 31) as usize;
        }
        // Reject the last incomplete group of residues, including Java's
        // signed-overflow case, without relying on wrapping i32 arithmetic.
        let limit = (1 << 31) / bound * bound;
        loop {
            let x = self.bits(31) as usize;
            if x < limit {
                return x % bound;
            }
        }
    }
    pub fn fraction(&mut self) -> f64 {
        self.calls += 1;
        ((self.bits(26) << 27) | self.bits(27)) as f64 / (1u64 << 53) as f64
    }
    /// Advance six nextDouble calls, returning a lower bound for each weight
    /// in 2^-26 units. The all-integer test avoids 6 divisions and roundings
    /// on every species except the small set that can overflow.
    #[inline(always)]
    pub fn coarse_six(&mut self) -> [u32; 6] {
        self.calls += 6;
        self.steps += 12;
        let mut s = self.state;
        let v = std::array::from_fn(|_| {
            let t = s.wrapping_mul(A).wrapping_add(11);
            s = t.wrapping_mul(A).wrapping_add(11);
            ((t >> 22) & 0x3ff_ffff) as u32
        });
        self.state = s & MASK;
        v
    }
    pub fn shuffle<T>(&mut self, a: &mut [T]) {
        for i in (1..a.len()).rev() {
            a.swap(i, self.index(i + 1));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_vectors() {
        let mut r = Random::new(0);
        assert_eq!(r.fraction(), 0.730967787376657);
        assert_eq!(r.fraction(), 0.24053641567148587);
        let mut r = Random::new(42);
        assert_eq!(
            (0..5).map(|_| r.index(100)).collect::<Vec<_>>(),
            [30, 63, 48, 84, 70]
        );
        let mut a = [1, 2, 3, 4, 5];
        Random::new(42).shuffle(&mut a);
        assert_eq!(a, [2, 3, 4, 5, 1]);
    }
    #[test]
    fn java_rejection() {
        let mut r = Random::new(0);
        assert_eq!(r.index(1_073_741_825), 516548029);
        assert_eq!((r.calls, r.steps), (1, 3));
    }
}
