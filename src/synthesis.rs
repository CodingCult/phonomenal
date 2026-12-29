pub struct ImpulseTrain {
    amplitude: f32,
    frequency: i32,
    sample_rate: i32,
    prev_sample_index: i32,
}

impl ImpulseTrain {
    pub fn new(amplitude: f32, frequency: i32, sample_rate: i32) -> Self {
        ImpulseTrain {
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
