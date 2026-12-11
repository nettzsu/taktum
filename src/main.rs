use std::f32::consts::TAU;
use std::num::{NonZeroU16, NonZeroU32};
use std::thread;
use std::time::{Duration, Instant};

use rodio::DeviceSinkBuilder;
use rodio::buffer::SamplesBuffer;

use clap::Parser;

#[derive(Parser)]
struct Args {
    /// Tempo in beats per minute
    #[arg(
        short = 't',
        long = "tempo",
        default_value_t = 120,
        value_parser = clap::value_parser!(u32).range(1..=400)
    )]
    bpm: u32,

    /// Number of beats per measure
    #[arg(
        short = 'b',
        long = "beats",
        default_value_t = 4,
        value_parser = clap::value_parser!(u32).range(1..=32)
    )]
    n_beats: u32,
}

fn generate_sine(frequency: f32, amplitude: f32, duration: f32, sample_rate: u32) -> Vec<f32> {
    let n_samples = (duration * sample_rate as f32).round() as usize;
    let mut samples = Vec::with_capacity(n_samples);

    for n in 0..n_samples {
        let t = n as f32 / sample_rate as f32;
        let sample = amplitude * (TAU * frequency * t).sin();

        samples.push(sample);
    }

    samples
}

fn main() {
    let args = Args::parse();
    let bpm = args.bpm;
    let interval = Duration::from_secs_f64(60.0 / bpm as f64);
    let beats_per_measure = args.n_beats;
    let mut beat = 0;

    let stream = DeviceSinkBuilder::open_default_sink().expect("Failed to open audio device");

    let mut next_tick = Instant::now();

    loop {
        let (frequency, label) = if beat == 0 {
            (880.0, "Tick")
        } else {
            (440.0, "Tock")
        };

        let samples = generate_sine(frequency, 0.2, 0.03, 48000);

        let sound = SamplesBuffer::new(
            NonZeroU16::new(1).unwrap(),
            NonZeroU32::new(48000).unwrap(),
            samples,
        );

        println!("{label}");
        stream.mixer().add(sound);

        beat = (beat + 1) % beats_per_measure;

        next_tick += interval;
        thread::sleep(next_tick.saturating_duration_since(Instant::now()));
    }
}
