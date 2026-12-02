#[allow(unused_imports)]
use crate::{
    AudioBuffer, AudioError, AudioNode, AudioPipeline, Gain, Limiter, NoiseGate, WindowResampler,
};

pub trait Asr {
    fn transcribe(&self, input: &AudioBuffer) -> Result<String, AudioError>;
}
pub trait Translator {
    fn translate(&self, text: &str, target_language: &str) -> Result<String, AudioError>;
}
pub trait Tts {
    fn synthesize(&self, text: &str, sample_rate: u32) -> Result<AudioBuffer, AudioError>;
}
#[derive(Clone, Debug)]
pub struct MockAsr {
    transcript: String,
}
impl MockAsr {
    pub fn new(transcript: impl Into<String>) -> Self {
        Self {
            transcript: transcript.into(),
        }
    }
}
impl Asr for MockAsr {
    fn transcribe(&self, input: &AudioBuffer) -> Result<String, AudioError> {
        input.validate()?;
        Ok(self.transcript.clone())
    }
}
#[derive(Clone, Debug)]
pub struct MockTranslator {
    translation: String,
}
impl MockTranslator {
    pub fn new(translation: impl Into<String>) -> Self {
        Self {
            translation: translation.into(),
        }
    }
}
impl Translator for MockTranslator {
    fn translate(&self, _text: &str, target_language: &str) -> Result<String, AudioError> {
        if target_language.trim().is_empty() {
            return Err(AudioError::InvalidParameter("target language is required"));
        }
        Ok(self.translation.clone())
    }
}
#[derive(Clone, Debug, Default)]
pub struct MockTts;
impl Tts for MockTts {
    fn synthesize(&self, text: &str, sample_rate: u32) -> Result<AudioBuffer, AudioError> {
        if sample_rate == 0 {
            return Err(AudioError::InvalidSampleRate);
        }
        let samples = text
            .bytes()
            .map(|byte| (f32::from(byte) / 255.0).mul_add(0.4, -0.2))
            .collect::<Vec<_>>();
        let buffer = AudioBuffer::new(sample_rate, samples);
        buffer.validate()?;
        Ok(buffer)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SpeechOutput {
    pub transcript: String,
    pub translation: String,
    pub audio: AudioBuffer,
}
pub struct SpeechPipeline<A, Tr, T> {
    asr: A,
    translator: Tr,
    tts: T,
}
impl<A, Tr, T> SpeechPipeline<A, Tr, T>
where
    A: Asr,
    Tr: Translator,
    T: Tts,
{
    pub fn new(asr: A, translator: Tr, tts: T) -> Self {
        Self {
            asr,
            translator,
            tts,
        }
    }

    pub fn translate_to_speech(
        &self,
        input: AudioBuffer,
        target_language: &str,
    ) -> Result<SpeechOutput, AudioError> {
        input.validate()?;
        let transcript = self.asr.transcribe(&input)?;
        let translation = self.translator.translate(&transcript, target_language)?;
        let audio = self.tts.synthesize(&translation, input.sample_rate)?;
        Ok(SpeechOutput {
            transcript,
            translation,
            audio,
        })
    }
}
