use std::f32::consts::TAU;
use std::io;
use std::num::{NonZeroU16, NonZeroU32};
use std::time::{Duration, Instant};

use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Modifier, Style},
    widgets::{Block, Borders, Paragraph},
};
use rodio::{DeviceSinkBuilder, Player, Source, buffer::SamplesBuffer};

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

struct App {
    bpm: u32,
    beats: u32,
    playing: bool,
    running: bool,
    started_at: Instant,
}

impl App {
    fn new(bpm: u32, beats: u32) -> Self {
        Self {
            bpm,
            beats,
            playing: true,
            running: true,
            started_at: Instant::now(),
        }
    }

    fn current_beat(&self) -> u32 {
        let elapsed = self.started_at.elapsed().as_secs_f64();
        ((elapsed * self.bpm as f64 / 60.0) as u64 % self.beats as u64) as u32
    }

    fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('k') => self.bpm = (self.bpm + 1).min(400),
            KeyCode::Char('j') => self.bpm = self.bpm.saturating_sub(1).max(1),
            KeyCode::Char('l') => self.beats = (self.beats + 1).min(32),
            KeyCode::Char('h') => self.beats = self.beats.saturating_sub(1).max(1),
            KeyCode::Char(' ') => self.playing = !self.playing,
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            _ => {}
        }
    }
}

fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let outer = Block::default().title(" taktum ").borders(Borders::ALL);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let layout = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(3),
    ])
    .split(inner);

    let tempo = Paragraph::new(app.bpm.to_string())
        .alignment(Alignment::Center)
        .style(Style::default().add_modifier(Modifier::BOLD));
    let current = app.current_beat();
    let indicators = (0..app.beats)
        .map(|beat| {
            if app.playing && beat == current {
                "●"
            } else {
                "○"
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let indicators = if indicators.chars().count() > inner.width as usize {
        format!(
            "Beat {} / {}",
            if app.playing { current + 1 } else { 0 },
            app.beats
        )
    } else {
        indicators
    };

    frame.render_widget(tempo, layout[1]);
    frame.render_widget(
        Paragraph::new("BPM").alignment(Alignment::Center),
        layout[2],
    );
    frame.render_widget(
        Paragraph::new(indicators).alignment(Alignment::Center),
        layout[4],
    );
    frame.render_widget(
        Paragraph::new(format!("{} beats", app.beats)).alignment(Alignment::Center),
        layout[5],
    );
    frame.render_widget(
        Paragraph::new(if app.playing { "Playing" } else { "Stopped" })
            .alignment(Alignment::Center),
        layout[6],
    );
    frame.render_widget(
        Paragraph::new("j/k Tempo   h/l Beats   Space Start/Stop\nq / Esc Quit")
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::TOP)),
        layout[8],
    );
}

fn update_audio(player: &Player, app: &mut App) {
    player.clear();
    if !app.playing {
        return;
    }
    let samples = generate_measure(app.bpm, app.beats);
    let sound = SamplesBuffer::new(
        NonZeroU16::new(1).unwrap(),
        NonZeroU32::new(SAMPLE_RATE).unwrap(),
        samples,
    );
    player.append(sound.repeat_infinite());
    player.play();
    app.started_at = Instant::now();
}

fn run(terminal: &mut DefaultTerminal, app: &mut App, player: &Player) -> io::Result<()> {
    update_audio(player, app);
    while app.running {
        terminal.draw(|frame| draw(frame, app))?;
        if event::poll(Duration::from_millis(16))?
            && let Event::Key(key) = event::read()?
        {
            if key.kind == KeyEventKind::Release {
                continue;
            }
            if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                break;
            }
            let previous = (app.bpm, app.beats, app.playing);
            app.handle_key(key.code);
            if previous != (app.bpm, app.beats, app.playing) {
                update_audio(player, app);
            }
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let mut stream = DeviceSinkBuilder::open_default_sink().expect("Failed to open audio device");
    stream.log_on_drop(false);
    let player = Player::connect_new(stream.mixer());
    let mut app = App::new(args.bpm, args.n_beats);
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app, &player);
    ratatui::restore();
    result
}
