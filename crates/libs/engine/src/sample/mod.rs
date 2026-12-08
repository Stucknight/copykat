pub mod decode;

pub struct Sample {
    samples: Box<[f32]>,
    sample_rate: u32,
    channels: usize
}

impl Sample {
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn channels(&self) -> usize {
        self.channels
    }

    pub fn frames(&self) -> usize {
        self.samples.len() / self.channels
    }
}
