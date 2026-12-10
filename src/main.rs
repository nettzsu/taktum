use std::thread;
use std::time::Duration;
use std::time::Instant;

use rodio::DeviceSinkBuilder;
use rodio::source::{SineWave, Source};

fn main() {
    let bpm = 120;
    let interval = Duration::from_secs_f64(60.0 / bpm as f64);
    let beats_per_measure = 4;
    let mut beat = 0;

    let stream = DeviceSinkBuilder::open_default_sink().expect("Failed to open audio device");

    let mut next_tick = Instant::now();

    loop {
        let (frequency, label) = if beat == 0 {
            (880.0, "Tick")
        } else {
            (440.0, "Tock")
        };

        let sound = SineWave::new(frequency)
            .take_duration(Duration::from_millis(30))
            .amplify(0.2);

        println!("{label}");
        stream.mixer().add(sound);

        beat = (beat + 1) % beats_per_measure;

        next_tick += interval;
        thread::sleep(next_tick.saturating_duration_since(Instant::now()));
    }
}
