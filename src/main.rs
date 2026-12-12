use std::f32::consts::TAU;
use std::num::{NonZeroU16, NonZeroU32};
use std::thread;

use clap::Parser;
use rodio::{DeviceSinkBuilder, Source, buffer::SamplesBuffer};

// Constants that define characteristics of a sound
const SAMPLE_RATE: u32 = 48_000;
const CLICK_DURATION: f32 = 0.04;
const AMPLITUDE: f32 = 0.7;
const FADE_IN: f32 = 0.005;
const FADE_OUT: f32 = 0.03;

/// A lightweight terminal metronome
#[derive(Parser)]
struct Args {
    /// Tempo in beats per minute
    #[arg(short = 't', long = "tempo", default_value_t = 120,
        value_parser = clap::value_parser!(u32).range(1..=400))]
    bpm: u32,

    /// Number of beats per measure
    #[arg(short = 'b', long = "beats", default_value_t = 4,
        value_parser = clap::value_parser!(u32).range(1..=32))]
    n_beats: u32,
}

fn generate_sine(frequency: f32) -> Vec<f32> {
    let n_samples = (CLICK_DURATION * SAMPLE_RATE as f32).round() as usize;
    (0..n_samples)
        .map(|n| {
            let t = n as f32 / SAMPLE_RATE as f32;
            // Short fade-in and fade-out prevent discontinuities.
            let envelope = (t / FADE_IN).min(1.0)
                * ((n_samples - 1 - n) as f32 / (FADE_OUT * SAMPLE_RATE as f32)).min(1.0);
            AMPLITUDE * envelope * (TAU * frequency * t).sin()
        })
        .collect()
}

fn generate_measure(bpm: u32, beats: u32) -> Vec<f32> {
    let frames_per_beat = 60.0 * SAMPLE_RATE as f64 / bpm as f64;
    let measure_len = (frames_per_beat * beats as f64).round() as usize;
    let mut samples = vec![0.0; measure_len];
    let tick = generate_sine(698.46);
    let tock = generate_sine(349.23);

    for beat in 0..beats {
        let start = (frames_per_beat * beat as f64).round() as usize;
        let click = if beat == 0 { &tick } else { &tock };
        samples[start..start + click.len()].copy_from_slice(click);
    }

    samples
}

fn main() {
    let args = Args::parse();
    let samples = generate_measure(args.bpm, args.n_beats);
    let stream = DeviceSinkBuilder::open_default_sink().expect("Failed to open audio device");
    let sound = SamplesBuffer::new(
        NonZeroU16::new(1).unwrap(),
        NonZeroU32::new(SAMPLE_RATE).unwrap(),
        samples,
    );

    stream.mixer().add(sound.repeat_infinite());
    println!("{} BPM | {}/4 | Ctrl+C to stop", args.bpm, args.n_beats);

    // Keep the audio stream alive; playback timing is controlled by audio samples.
    loop {
        thread::park();
    }
}
