mod buffer;
mod dsp;
mod features;
mod speech;

pub use buffer::{AudioBuffer, AudioError};
pub use dsp::{AudioNode, AudioPipeline, Gain, Limiter, NoiseGate, WindowResampler};
#[cfg(feature = "asr-integrations")]
pub use features::ExternalAsr;
#[cfg(feature = "translator-integrations")]
pub use features::ExternalTranslator;
#[cfg(feature = "tts-integrations")]
pub use features::ExternalTts;
pub use speech::{
    Asr, MockAsr, MockTranslator, MockTts, SpeechOutput, SpeechPipeline, Translator, Tts,
};

#[cfg(test)]
mod tests;
