/// Attack, decay, sustain and release, in seconds and levels.
#[derive(Clone, Copy, Debug)]
pub struct AdsrSpec {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stage {
    #[default]
    Off,
    Attack,
    Decay,
    Release,
}

/// Attack and release follow an S-curve, so there is no corner to hear.
#[derive(Clone, Copy, Debug, Default)]
pub struct Adsr {
    stage: Stage,
    position: f32,
    start: f32,
    level: f32,
    sustain: f32,
    steps: [f32; 2],
    decay: f32,
}

pub fn smoothstep(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Adsr {
    /// `rate` is how many times per second `next` will be called.
    pub fn start(spec: &AdsrSpec, rate: f32) -> Self {
        let step = |seconds: f32| if seconds > 0.0 { (1.0 / (seconds * rate)).min(1.0) } else { 1.0 };
        Self {
            stage: Stage::Attack,
            position: 0.0,
            start: 0.0,
            level: 0.0,
            sustain: spec.sustain.clamp(0.0, 1.0),
            steps: [step(spec.attack), step(spec.release)],
            // `decay` is the time to fall by 60 dB towards the sustain level.
            decay: if spec.decay > 0.0 { (-6.908 / (spec.decay * rate)).exp() } else { 0.0 },
        }
    }

    pub fn release(&mut self) {
        if self.is_active() && self.stage != Stage::Release {
            (self.stage, self.position, self.start) = (Stage::Release, 0.0, self.level);
        }
    }

    pub fn is_active(&self) -> bool {
        self.stage != Stage::Off
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        match self.stage {
            Stage::Off => self.level = 0.0,
            Stage::Attack => {
                self.position += self.steps[0];
                self.level = smoothstep(self.position);
                if self.position >= 1.0 {
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                self.level = self.sustain + (self.level - self.sustain) * self.decay;
                if self.level < 1e-5 {
                    self.stage = Stage::Off;
                }
            }
            Stage::Release => {
                self.position += self.steps[1];
                self.level = self.start * (1.0 - smoothstep(self.position));
                if self.position >= 1.0 {
                    self.stage = Stage::Off;
                }
            }
        }
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: AdsrSpec = AdsrSpec { attack: 0.1, decay: 0.2, sustain: 0.5, release: 0.3 };

    #[test]
    fn passes_through_every_stage_without_jumps() {
        let mut e = Adsr::start(&SPEC, 1000.0);
        let mut x: Vec<f32> = (0..500).map(|_| e.next()).collect();
        assert!((x[99] - 1.0).abs() < 1e-3, "peak after the attack: {}", x[99]);
        assert!((x[499] - 0.5).abs() < 1e-3, "sustain: {}", x[499]);
        e.release();
        x.extend((0..301).map(|_| e.next()));
        assert!(!e.is_active() && x.last() == Some(&0.0));
        assert!(x.windows(2).all(|w| (w[1] - w[0]).abs() < 0.04));
    }

    #[test]
    fn release_in_the_attack_starts_from_the_current_level() {
        let mut e = Adsr::start(&SPEC, 1000.0);
        let before = (0..40).map(|_| e.next()).last().unwrap();
        e.release();
        assert!((e.next() - before).abs() < 0.01);
    }

    #[test]
    fn zero_sustain_ends_and_zero_times_are_safe() {
        let zero = AdsrSpec { attack: 0.0, decay: 0.0, sustain: 0.0, release: 0.0 };
        let mut e = Adsr::start(&zero, 1000.0);
        assert!((0..5).all(|_| e.next().is_finite()));
        assert!(!e.is_active());
    }
}
