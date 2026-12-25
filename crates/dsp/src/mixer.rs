use core::f32::consts::FRAC_PI_4;

pub fn db(gain_db: f32) -> f32 {
    10f32.powf(gain_db / 20.0)
}

/// Equal-power pan. -1 is left and 1 is right.
pub fn pan(position: f32) -> [f32; 2] {
    let angle = (position.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
    [angle.cos(), angle.sin()]
}

/// MIDI note number to frequency in equal temperament.
pub fn note_hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

/// Moves to a target in a straight line over a fixed number of calls.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    value: f32,
    target: f32,
    step: f32,
}

impl Glide {
    pub fn new(value: f32) -> Self {
        Self { value, target: value, step: 0.0 }
    }

    pub fn to(&mut self, target: f32, calls: f32) {
        self.target = target;
        self.step = (target - self.value).abs() / calls.max(1.0);
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        let gap = self.target - self.value;
        self.value = if gap.abs() <= self.step { self.target } else { self.value + self.step.copysign(gap) };
        self.value
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn is_settled(&self) -> bool {
        self.value == self.target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pan_keeps_constant_power() {
        for p in [-2.0, -1.0, -0.3, 0.0, 0.7, 1.0] {
            let [l, r] = pan(p);
            assert!((l * l + r * r - 1.0).abs() < 1e-6);
        }
        assert!(pan(-1.0)[1].abs() < 1e-6 && pan(1.0)[0].abs() < 1e-6);
    }

    #[test]
    fn glide_arrives_exactly() {
        let mut g = Glide::new(0.0);
        g.to(1.0, 10.0);
        let x: Vec<f32> = (0..11).map(|_| g.next()).collect();
        assert!(x.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.11));
        assert!(g.is_settled() && g.value() == 1.0);
    }

    #[test]
    fn note_frequencies() {
        assert_eq!(note_hz(69.0), 440.0);
        assert!((note_hz(60.0) - 261.63).abs() < 0.01);
    }
}
