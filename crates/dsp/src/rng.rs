/// Small seeded generator (SplitMix64). The same seed gives the same sequence on
/// every platform.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// An independent stream, so that one consumer cannot shift another.
    pub fn fork(&self, stream: u64) -> Self {
        let mut r = Self(self.0 ^ stream.wrapping_add(1).wrapping_mul(0xD6E8_FEB8_6659_FD93));
        r.next();
        Self(r.next())
    }

    #[inline]
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in `[-1, 1)`.
    #[inline]
    pub fn bipolar(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    pub fn range(&mut self, (low, high): (f32, f32)) -> f32 {
        low + (high - low) * self.unit()
    }

    /// Uniform in `0..n`. Returns 0 when `n` is 0.
    pub fn below(&mut self, n: usize) -> usize {
        ((u128::from(self.next()) * n as u128) >> 64) as usize
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        self.unit() < probability
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_repeats_and_streams_differ() {
        let take = |mut r: Rng| (0..64).map(|_| r.unit()).collect::<Vec<_>>();
        let root = Rng::new(7);
        assert_eq!(take(root.fork(1)), take(Rng::new(7).fork(1)));
        assert_ne!(take(root.fork(1)), take(root.fork(2)));
        assert_ne!(take(Rng::new(7)), take(Rng::new(8)));
    }

    #[test]
    fn below_stays_in_range_and_reaches_every_value() {
        let (mut r, mut seen) = (Rng::new(1), [false; 5]);
        (0..500).for_each(|_| seen[r.below(5)] = true);
        assert_eq!(seen, [true; 5]);
        assert_eq!(r.below(0), 0);
    }
}
