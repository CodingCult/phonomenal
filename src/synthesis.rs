use std::f32::consts::PI;

pub struct ImpulseTrain {
    amplitude: f32,
    frequency: i32,
    sample_rate: i32,
    prev_sample_index: i32,
}

impl ImpulseTrain {
    pub fn new(amplitude: f32, frequency: i32, sample_rate: i32) -> Self {
        Self {
            amplitude,
            frequency,
            sample_rate,
            prev_sample_index: -1,
        }
    }

    pub fn next_sample(&mut self) -> f32 {
        let sample_index = self.prev_sample_index + 1;
        self.prev_sample_index = sample_index;
        if sample_index % (self.sample_rate / self.frequency) == 0 {
            self.amplitude
        } else {
            0.0
        }
    }
}

pub struct Resonator {
    formant_frequency: f32,
    resonance_bandwidth: f32,
    sample_rate: i32,
    prev_samples: [f32; 2],
}

impl Resonator {
    pub fn new(formant_frequency: f32, resonance_bandwidth: f32, sample_rate: i32) -> Self {
        Self {
            formant_frequency,
            resonance_bandwidth,
            sample_rate,
            prev_samples: [0.0, 0.0],
        }
    }

    pub fn apply(&mut self, input: f32) -> f32 {
        let (f, bw, t) = (
            self.formant_frequency,
            self.resonance_bandwidth,
            1.0 / self.sample_rate as f32,
        );

        // impulse invariant transformation
        let c = -f32::exp(-2.0 * PI * bw * t);
        let b = 2.0 * f32::exp(-PI * bw * t) * f32::cos(2.0 * PI * f * t);
        let a = 1.0 - b - c;

        let sample = a * input + b * self.prev_samples[1] + c * self.prev_samples[0];
        self.prev_samples[0] = self.prev_samples[1];
        self.prev_samples[1] = sample;
        sample
    }
}

pub struct AntiResonator {
    formant_frequency: f32,
    resonance_bandwidth: f32,
    sample_rate: i32,
    prev_inputs: [f32; 2],
}

impl AntiResonator {
    pub fn new(formant_frequency: f32, resonance_bandwidth: f32, sample_rate: i32) -> Self {
        Self {
            formant_frequency,
            resonance_bandwidth,
            sample_rate,
            prev_inputs: [0.0, 0.0],
        }
    }

    pub fn apply(&mut self, input: f32) -> f32 {
        let (f, bw, t) = (
            self.formant_frequency,
            self.resonance_bandwidth,
            1.0 / self.sample_rate as f32,
        );

        // impulse invariant transformation
        let c = -f32::exp(-2.0 * PI * bw * t);
        let b = 2.0 * f32::exp(-PI * bw * t) * f32::cos(2.0 * PI * f * t);
        let a = 1.0 - b - c;
        let a_prime = 1.0 / a;
        let b_prime = -b / a;
        let c_prime = -c / a;

        let sample =
            a_prime * input + b_prime * self.prev_inputs[1] + c_prime * self.prev_inputs[0];
        self.prev_inputs[0] = self.prev_inputs[1];
        self.prev_inputs[1] = input;
        sample
    }
}
