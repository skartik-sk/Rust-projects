#[allow(unused_imports)]
use crate::{
    Asr, AudioBuffer, AudioError, MockAsr, MockTranslator, MockTts, SpeechOutput, SpeechPipeline,
    Translator, Tts,
};

pub trait AudioNode {
    fn process(&mut self, input: AudioBuffer) -> Result<AudioBuffer, AudioError>;
}
#[derive(Clone, Debug)]
pub struct Gain {
    multiplier: f32,
}
impl Gain {
    pub fn new(multiplier: f32) -> Self {
        Self { multiplier }
    }
}
impl AudioNode for Gain {
    fn process(&mut self, mut input: AudioBuffer) -> Result<AudioBuffer, AudioError> {
        input.validate()?;
        if !self.multiplier.is_finite() {
            return Err(AudioError::InvalidParameter(
                "gain multiplier must be finite",
            ));
        }
        for sample in &mut input.samples {
            *sample *= self.multiplier;
        }
        input.validate()?;
        Ok(input)
    }
}
#[derive(Clone, Debug)]
pub struct NoiseGate {
    threshold: f32,
}
impl NoiseGate {
    pub fn new(threshold: f32) -> Self {
        Self {
            threshold: threshold.abs(),
        }
    }
}
impl AudioNode for NoiseGate {
    fn process(&mut self, mut input: AudioBuffer) -> Result<AudioBuffer, AudioError> {
        input.validate()?;
        for sample in &mut input.samples {
            if sample.abs() < self.threshold {
                *sample = 0.0;
            }
        }
        Ok(input)
    }
}
#[derive(Clone, Debug)]
pub struct Limiter {
    ceiling: f32,
}
impl Limiter {
    pub fn new(ceiling: f32) -> Self {
        Self {
            ceiling: ceiling.abs().min(1.0),
        }
    }
}
impl AudioNode for Limiter {
    fn process(&mut self, mut input: AudioBuffer) -> Result<AudioBuffer, AudioError> {
        input.validate()?;
        if self.ceiling <= 0.0 {
            return Err(AudioError::InvalidParameter(
                "limiter ceiling must be positive",
            ));
        }
        for sample in &mut input.samples {
            *sample = sample.clamp(-self.ceiling, self.ceiling);
        }
        Ok(input)
    }
}
#[derive(Clone, Debug)]
pub struct WindowResampler {
    decimation_factor: usize,
}
impl WindowResampler {
    pub fn new(decimation_factor: usize) -> Self {
        Self {
            decimation_factor: decimation_factor.max(1),
        }
    }
}
impl AudioNode for WindowResampler {
    fn process(&mut self, input: AudioBuffer) -> Result<AudioBuffer, AudioError> {
        input.validate()?;
        if self.decimation_factor == 1 {
            return Ok(input);
        }

        let samples = input
            .samples
            .chunks(self.decimation_factor)
            .map(|window| window.iter().sum::<f32>() / window.len() as f32)
            .collect::<Vec<_>>();
        let sample_rate = (input.sample_rate / self.decimation_factor as u32).max(1);
        let output = AudioBuffer::new(sample_rate, samples);
        output.validate()?;
        Ok(output)
    }
}
pub struct AudioPipeline {
    nodes: Vec<Box<dyn AudioNode>>,
}
impl AudioPipeline {
    pub fn new(nodes: Vec<Box<dyn AudioNode>>) -> Self {
        Self { nodes }
    }

    pub fn process(&mut self, mut input: AudioBuffer) -> Result<AudioBuffer, AudioError> {
        for node in &mut self.nodes {
            input = node.process(input)?;
        }
        input.validate()?;
        Ok(input)
    }
}
