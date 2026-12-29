use cpal::{
    Stream,
    traits::{DeviceTrait, HostTrait},
};

pub struct AudioStream {
    device: cpal::Device,
    config: cpal::SupportedStreamConfig,
}

impl Default for AudioStream {
    fn default() -> Self {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .expect("no output device available");
        let config = device.default_output_config().unwrap();
        Self { device, config }
    }
}

impl AudioStream {
    pub fn sample_rate(&self) -> i32 {
        self.config.sample_rate() as i32
    }

    pub fn create_output_stream(
        &self,
        mut next_sample: impl FnMut() -> f32 + std::marker::Send + 'static,
    ) -> Stream {
        self.device
            .build_output_stream(
                self.config.into(),
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    for sample in data {
                        *sample = next_sample();
                    }
                },
                |err| {
                    log::error!("{}", err);
                },
                None,
            )
            .unwrap()
    }
}
