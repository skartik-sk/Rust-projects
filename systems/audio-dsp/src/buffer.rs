#[allow(unused_imports)]
use crate::{
    Asr, AudioNode, AudioPipeline, Gain, Limiter, MockAsr, MockTranslator, MockTts, NoiseGate,
    SpeechOutput, SpeechPipeline, Translator, Tts, WindowResampler,
};

#[derive(Clone, Debug, PartialEq)]
pub struct AudioBuffer {
    pub sample_rate: u32,
    pub samples: Vec<f32>,
}
impl AudioBuffer {
    pub fn new(sample_rate: u32, samples: Vec<f32>) -> Self {
        Self {
            sample_rate,
            samples,
        }
    }

    pub(crate) fn validate(&self) -> Result<(), AudioError> {
        if self.sample_rate == 0 {
            return Err(AudioError::InvalidSampleRate);
        }
        if self.samples.iter().any(|sample| !sample.is_finite()) {
            return Err(AudioError::InvalidSample);
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudioError {
    InvalidSampleRate,
    InvalidSample,
    InvalidParameter(&'static str),
}
