use crate::*;

#[test]
fn dsp_chain_produces_finite_unclipped_samples() {
    let mut chain = AudioPipeline::new(vec![
        Box::new(Gain::new(2.0)),
        Box::new(NoiseGate::new(0.05)),
        Box::new(Limiter::new(0.8)),
        Box::new(WindowResampler::new(2)),
    ]);

    let output = chain
        .process(AudioBuffer::new(48_000, vec![0.0, 0.02, 0.5, -0.9]))
        .unwrap();

    assert_eq!(output.sample_rate, 24_000);
    assert!(output.samples.iter().all(|sample| sample.is_finite()));
    assert!(output.samples.iter().all(|sample| sample.abs() <= 0.8));
}

#[test]
fn mock_speech_pipeline_returns_translated_audio() {
    let asr = MockAsr::new("hello world");
    let translator = MockTranslator::new("hola mundo");
    let tts = MockTts;
    let pipeline = SpeechPipeline::new(asr, translator, tts);

    let output = pipeline
        .translate_to_speech(AudioBuffer::new(16_000, vec![0.1, 0.2]), "es")
        .unwrap();

    assert_eq!(output.transcript, "hello world");
    assert_eq!(output.translation, "hola mundo");
    assert!(!output.audio.samples.is_empty());
}
