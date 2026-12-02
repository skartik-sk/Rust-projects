#[allow(unused_imports)]
use crate::{
    Asr, AudioBuffer, AudioError, AudioNode, AudioPipeline, Gain, Limiter, MockAsr, MockTranslator,
    MockTts, NoiseGate, SpeechOutput, SpeechPipeline, Translator, Tts, WindowResampler,
};

#[cfg(feature = "asr-integrations")]
pub trait ExternalAsr: Asr {
    fn model_name(&self) -> &str;
}
#[cfg(feature = "translator-integrations")]
pub trait ExternalTranslator: Translator {
    fn provider_name(&self) -> &str;
}
#[cfg(feature = "tts-integrations")]
pub trait ExternalTts: Tts {
    fn voice_name(&self) -> &str;
}
